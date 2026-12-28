# SDK-only iOS compilation on Apple Silicon

This mode produces a release executable for a physical iOS device. It skips
Xcode, the App Store, signing and provisioning during compilation. Use the
full kit for the existing signed app and install workflow. No automatic SDK
download, global developer directory change or system modification is needed.

## Prepare once on a Mac with Xcode

Select the installed Xcode containing the desired SDK. Run the following
from this directory. Use a new destination. Preserve the SDK as a unit,
including framework headers, linker stubs, settings and symlinks.

```sh
./ioslite pack "$HOME/Developer/iOSLite"
cd "$HOME/Developer"
COPYFILE_DISABLE=1 tar -cJf iOSLite.tar.xz iOSLite
```

Keep the resulting SDK local and out of Git. Follow Apple's licence for
your installation. The launcher and documentation alone belong in Fieldnotes.
Exclude any local rust-bin override when archiving an existing kit.

## Use on a compatible Mac

Install Apple's standalone Command Line Tools if missing. The standard
`xcode-select --install` route requires a download if absent. Supply Rust
and Cargo with the aarch64-apple-ios target installed. Check the actual
target library directory. A printed path from rustc does not prove it exists.
Use IOS_RUST to select an existing Rust bin directory or put its absolute
path in a local rust-bin file alongside ioslite. Otherwise PATH is used.

```sh
mkdir -p "$HOME/Developer"
tar -xJf iOSLite.tar.xz -C "$HOME/Developer"
kit="$HOME/Developer/iOSLite/ioslite"
cd /path/to/project
"$kit" doctor
"$kit" build
"$kit" exec xcrun --sdk iphoneos --show-sdk-path
```

Build arguments go to Cargo, e.g. `build --bin switchblade`. Output goes
under target/ios-lite/aarch64-apple-ios/release. The Broadlands adapter
uses its existing ios/figleaf.sh and jq. Project dependencies must be
cached or otherwise available locally. Offline Cargo does not prevent a
third-party build script from making network requests.

## Why the launcher exists

Standalone CLT cannot find iphoneos by name. A scoped xcrun wrapper passes
the absolute SDK path for that one lookup. Setting SDKROOT globally can
point host build scripts at the wrong platform. Absolute /usr/bin/xcrun
calls bypass this wrapper. The doctor links a tiny executable, verifies
the iOS platform with vtool and checks locked dependency resolution in
a project. It does not test asset catalogs, signing or a physical device.

The standard CLT here lacks actool, xcodebuild and devicectl. For those
steps use the full toolchain. A valid development identity and provisioning
profile remain necessary for the usual stock iPad deployment.
