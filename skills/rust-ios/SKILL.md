---
name: rust-ios
description: Port a Rust desktop app to iOS or iPadOS using Cargo and Make. Load before proposing a Swift rewrite, requiring the Xcode GUI for routine builds, diagnosing a blank winit window or missing Files library, or claiming video is hardware decoded. Physical iPad evidence, not App Store distribution guidance.
---

# Porting a Rust app to iOS

| Case | Open it when |
|---|---|
| [Broadlands](cases/broadlands.md) | Getting a signed binary onto a device, attaching a scene, packaging icons or adapting window chrome |
| [Switchblade and FilmCraft](cases/switchblade.md) | Importing a media library, diagnosing blank tiles, enabling VideoToolbox or comparing frame timing |

## Start with the existing app

The user's preference is Rust plus Make, with as little Xcode GUI work as possible.
Try the existing binary first. A successful link narrows the next problem to
startup, platform services and presentation. Keep the existing event loop,
renderer and engine when they work. Put OS-specific code at their boundaries.

1. Record dirty files and the exact dependency revisions. Inspect Cargo.lock
   and the actual pinned source. A sibling checkout can be hundreds of commits
   away and lack the very codec fixes in use.
2. Check `xcode-select -p`, `xcodebuild -version`, `xcrun --sdk iphoneos --show-sdk-path`
   and the selected Rust toolchain's targets. For a physical device use
   `aarch64-apple-ios`. An Apple Silicon simulator uses `aarch64-apple-ios-sim`
   and the iphonesimulator SDK. ARM64 alone does not distinguish them.
3. Check `cargo build --locked --release --target aarch64-apple-ios --bin <name>`.
   Keep the deployment target consistent across Cargo, any native shims and
   signing. In build.rs read CARGO_CFG_TARGET_OS for the destination. Rust cfg
   there describes the build host. Audit macOS-only dependencies used by shared UI.
4. Separate the unsigned build from the signed device run. Keep the signing
   template, plist and artwork in source control. Generate the project,
   compiled assets, local team setting and derived data under ignored build paths.
   Keep credentials and device identifiers out of committed files.
5. Test a small scene first. Verify the first presented frame and then actual
   touch input, audio or playback. A successful install says nothing about
   a locked device, a blank window or which decoder produced a frame.

## Before you say it can't be done

- **Needs Xcode?** Distinguish the installed SDK and CLI from the GUI. Check
  signing identities and account setup before downloading a simulator runtime.
- **Blank winit window?** Inspect the scene manifest, actual UIWindowScene
  attachment and Metal surface creation order. Verify against the winit version.
- **Files missing?** Check the signed plist, Documents contents, launch-time
  scan and cache records separately. Test a movie with audio as well as a
  silent fixture. A JPEG can exist and still be unusable.
- **CPU decode?** Check the linked symbols, decoder registration and output
  after fallback. Record frame intervals from the real app on the device.
  A hardware session can coexist with expensive CPU copies.
- **Dependency lacks support?** Check its target tables, public registration
  path, private helpers and symbol availability at the deployment floor.
  Prefer a change in the owning library. Get approval before publishing a
  fork revision, then pin it consistently. Leave Cargo's shared checkout alone.
- **Different screen?** Derive drawing and hit testing from the same geometry.
  Check supported device families and orientations separately. An iPad-only
  landscape build supplies no evidence about iPhone or portrait behaviour.
