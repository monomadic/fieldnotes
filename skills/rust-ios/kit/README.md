# Offline iOS toolchain for an Apple Silicon Mac

Run from a project root. The kit resolves its tools relative to the launcher.
Nothing needs to be sourced. All environment changes end with the command.

```sh
kit="$HOME/Developer/iOSKit/ioskit"
"$kit" doctor
"$kit" build
"$kit" doctor --device
"$kit" run
"$kit" exec xcrun --sdk iphoneos --show-sdk-path
```

- Doctor checks the selected SDK and tools and links an ARM64 iOS executable
  with an empty Cargo home. In a Cargo project it also resolves the locked
  dependency graph offline using your normal cache and reports external paths.
  Outside a project it checks the toolchain alone.
- Missing signing identity or unlocked USB iPad gives a warning. Use
  `doctor --device` to require both for automatic device selection. This
  checks one wired iPad, even when IOS_UDID is set. It cannot confirm that
  a particular bundle ID can be provisioned.
- Build and run delegate to the project's `cargo xtask ios build` and
  `cargo xtask ios run`. Build makes an unsigned bundle. Run can contact
  Apple for signing, register a device, install and replace the running app.
  Set IOS_TEAM and IOS_UDID as required by your project.
- Exec runs a command under the same environment. CARGO_NET_OFFLINE blocks
  Cargo fetches. This is not a network sandbox for arbitrary tools.

## Assemble from installed files

Run the following from this directory in Fieldnotes. Select a complete
Xcode with DEVELOPER_DIR or the system selection. Supply a real Rust
sysroot containing cargo, rustc, rustdoc and the device standard library.
Use a new directory outside the source trees.

```sh
./ioskit pack "$HOME/Developer/iOSKit" "$(rustc --print sysroot)"
```

For the isolated toolchain installed by Broadlands, pass its sysroot instead,
for example `$HOME/src/broadlands/build/ios/rustup/toolchains/1.96.1-aarch64-apple-darwin`.
Pack leaves the originals intact. It copies the signed Xcode bundle, the
host and device Rust components and this launcher. No simulator runtime,
simulator device data, extra documentation downloads, rustup home, signing
keys, account credentials or project cache are copied. Keep the assembled
kit out of Git. It is for local use on your own compatible Macs.

## Move and verify

Use a Mac-formatted volume that preserves symlinks, permissions and extended
attributes. Copy the whole directory to a new location with ditto.

```sh
ditto "$HOME/Developer/iOSKit" "/Volumes/Dev/iOSKit"
"/Volumes/Dev/iOSKit/ioskit" doctor
```

The destination needs compatible macOS system tools including jq. Apple's
licence, first-launch components, device pairing and Keychain setup belong
to the Mac. Keep project sources, sibling path dependencies and the specific
locked Cargo dependencies available separately. Run doctor inside each
project before going offline. A clean toolchain check alone cannot establish
that all project build scripts work. Keep the original installation until
both an offline build and a device launch succeed on the destination.
