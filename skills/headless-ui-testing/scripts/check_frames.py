"""Check local screenshot evidence without modifying images or baselines."""
import argparse
from pathlib import Path
import re
import shutil
import subprocess
import sys


def numbers(pattern, text):
    match = re.fullmatch(pattern, text)
    if not match:
        raise ValueError("invalid dimensions or region: " + text)
    return tuple(map(int, match.groups()))


def inspect_frame(path, args):
    if not path.is_file():
        raise ValueError("missing file")
    if args.since and path.stat().st_mtime_ns < args.since.stat().st_mtime_ns:
        raise ValueError("older than marker")
    command = ["magick", "-regard-warnings", "png:" + str(path.resolve())]
    fmt = "%w %h "
    command += ["-format", fmt, "-write", "info:"]
    if args.region:
        command += ["-crop", args.region, "+repage"]
    command += ["-background", "#808080", "-alpha", "remove", "-alpha", "off",
                "-format", "%w %h %k %#", "info:"]
    result = subprocess.run(command, capture_output=True, text=True, timeout=30)
    if result.returncode:
        raise ValueError(result.stderr.strip() or "PNG decode failed")
    width, height, w, h, colors, digest = result.stdout.split()
    if args.size and args.size != f"{width}x{height}":
        raise ValueError(f"expected {args.size}, got {width}x{height}")
    if args.region:
        rw, rh, x, y = numbers(r"([1-9]\d*)x([1-9]\d*)\+(\d+)\+(\d+)", args.region)
        if rw + x > int(width) or rh + y > int(height) or (rw, rh) != (int(w), int(h)):
            raise ValueError("region outside frame")
    if int(colors) < 2:
        raise ValueError("uniform or transparent image area")
    return width, height, (w, h, digest)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("frames", nargs="+", type=Path)
    parser.add_argument("--size", help="expected full PNG dimensions WIDTHxHEIGHT")
    parser.add_argument("--region", help="area to check WIDTHxHEIGHT+X+Y")
    parser.add_argument("--since", type=Path, help="pre-run marker file")
    parser.add_argument("--distinct", action="store_true", help="require pairwise different pixels")
    args = parser.parse_args()
    if not shutil.which("magick"):
        parser.error("ImageMagick 7 (magick) required")
    if args.since and not args.since.is_file():
        parser.error("missing marker")
    if args.region and not re.fullmatch(r"[1-9]\d*x[1-9]\d*\+\d+\+\d+", args.region):
        parser.error("expected WIDTHxHEIGHT+X+Y")
    seen = {}
    failed = False
    for path in args.frames:
        try:
            width, height, key = inspect_frame(path, args)
            if args.distinct and key in seen:
                raise ValueError(f"same pixels as {seen[key]}")
            seen[key] = path
            print(f"{width}x{height} {path}")
        except (OSError, ValueError, subprocess.TimeoutExpired) as error:
            print(f"{path}: {error}", file=sys.stderr)
            failed = True
    return int(failed)


if __name__ == "__main__":
    sys.exit(main())
