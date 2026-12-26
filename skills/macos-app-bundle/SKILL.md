---
name: macos-app-bundle
description: Package, install or open a native Rust macOS .app with cargo bundle. Load when a transparent icon gets a white or grey border, before redrawing it or giving up on its silhouette, or when strict signing fails after installation. The template targets local single-binary builds only.
---

# Packaging a Mac app

**Preference.** Keep `cargo bundle --install --open` at the repository root.
Bare `cargo bundle` builds only. Each flag works independently. Open the exact
path just produced so a second copy with the same name doesn't win.

Use a repository Cargo alias for a small Rust app. It pins the recipe to the
checkout and needs no global cargo-bundle installation. Cargo runs a tiny
independent Rust package which hands arguments to zsh. The shell can use
Apple's own plist, copy and signing tools directly. If an xtask already owns
packaging, put the alias on that task and keep one implementation. If Xcode
already manages asset catalogs, entitlements and embedded targets, keep that
build and have the command invoke it. Recreating those steps here adds risk.

## Adopt the template

Copy [tools/app](template/tools/app/) into an unused tools/app directory and
merge the [alias](template/.cargo/config.toml) into the root .cargo/config.toml.
Include the hidden directory in a fresh checkout. Keep both Cargo.lock files.
Run `cargo generate-lockfile` in a new app if its lockfile is missing.

Edit the first six settings in [package.zsh](template/tools/app/package.zsh).
Use a stable unique bundle ID, a single filename for each name, a numeric
release version and a real multi-resolution ICNS. Set custom_icon to 0 for
standard system-shaped icons. The recipe assumes the default host target
and one release executable. Add resources and plist declarations before
signing. Sign nested code inside out if you extend it.

Try both modes outside Applications first, quitting between launches.

```sh
export APP_INSTALL_DIR="$(mktemp -d)"
cargo bundle --install --plain --open
cargo bundle --install --open
unset APP_INSTALL_DIR
```

The default install directory is /Applications. Use a writable directory.
Run one publisher at a time. The two renames allow rollback on a failed move
but leave a short gap. After interruption check the hidden .bundle directory
for previous.app. The running check covers GUI apps known to NSWorkspace.

## Rules for icons and signing

- Keep CFBundleIconFile and the ICNS in Resources. Finder metadata can vanish
  on copy. The embedded icon is the fallback.
- Stage a fresh app, lint, ad hoc sign and strictly verify it. Copy that clean
  app into a fresh install stage and strictly verify again. Merging into an
  old bundle can carry stale files or the old custom icon forward.
- For a local cutout icon, use [NSWorkspace](template/tools/app/icon.js) on
  the install stage after strict verification. Verify normally, then rename
  into place. Finder adds metadata that strict verification rejects. Preserve
  the strict build in target/release. Use --plain to reinstall without it.
- For distribution, omit the override. Use the project's release signing and
  notarization process. This ad hoc build is for local use. For a system
  tile, design the background once and let the system apply the mask. See
  [Apple's Icon Composer workflow](https://developer.apple.com/videos/play/wwdc2025/361/).
  A layered icon belongs in the Xcode asset pipeline. Renaming it to ICNS
  won't compile it.

## Before you say it can't be done

1. Extract the ICNS with `iconutil -c iconset assets/AppIcon.icns -o /tmp/check.iconset`.
   Inspect small and large representations against dark and light backgrounds.
   A baked-in white matte needs an artwork fix. Transparent corners with a
   pale enclosing tile only in Finder warrant the install test first.
2. Compare --plain and custom installs using identical bytes. Check
   `xattr My.app` for com.apple.FinderInfo and `ls -lb My.app` for Icon\\r.
   Quit the previous process, open the installed path and compare Finder
   and the running Dock icon. Check for a runtime applicationIconImage
   override if they diverge. Metadata alone doesn't prove the visual result.
3. If strict verification fails on the clean build, stop and inspect
   `xattr -lr My.app` and the signing error. Never relax that check to
   accommodate a failure before the override.

Read [the Tahoe comparison](cases/tahoe.md) for the projects, measured
verification results and the limits of this workaround.
