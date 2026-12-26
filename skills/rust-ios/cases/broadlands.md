# Broadlands on a physical iPad

## Problem and setup

In December 2026 a Rust DJ app needed a repeatable path from a Mac to an
iPad mini with A17 Pro. The device ran iPadOS 27.0.1. The build used Xcode
27.3, an iOS 17 deployment target and an isolated Rust 1.96.1 toolchain.
The Mac initially had no signing identity. The user wanted routine builds
from Make and no additional simulator downloads.

## What worked

- Pair the device, enable Developer Mode, unlock it and check
  `xcrun devicectl list devices`. When several devices are present, select
  explicitly. Both Makefiles auto-select only one wired iPad.
- Check `security find-identity -v -p codesigning`. One account sign-in
  in Xcode and creating an Apple Development certificate under Manage
  Certificates made the Personal Team usable. Supply DEVELOPMENT_TEAM
  explicitly. A visible account alone did not select a team.
- Cargo built the executable. A small signing project copied it into the
  app and let xcodebuild handle automatic provisioning. Use the physical
  device destination, a distinct bundle identifier, an explicit derived
  data path and provisioning updates. Inspect the resulting signed app.
  In these projects `make ios-device-app` prepares the binary and
  `make ios-run IOS_TEAM=<team>` signs, installs and launches it.
- Compile an AppIcon asset catalog as a resources build phase on each
  run. Check CFBundleIcons~ipad in the built Info.plist and verify the
  bundle with `codesign --verify --strict`. Keep the catalog in the Make recipe because each build
  recreates the signing project from its template.
- With winit 0.30 and a single UIKit scene, get the UIView from the window
  handle on the main thread. Attach its UIWindow to the connected scene
  before creating the Metal surface, then make it key and visible. Do not
  select an arbitrary scene if the app supports multiple windows.
- Keep platform chrome out of shared geometry. A fixed 72-point allowance
  for macOS window buttons left a hole on iPad. Query attached buttons and
  hidden ancestors on macOS. Elsewhere use the normal left margin. The
  updated iPad build launched and 21 app tests passed. The Mac full-screen
  transition was not visually checked.

## Inspect the result

After the authorized build, set APP to the signed .app directory under
DerivedData, DEVICE to the selected device identifier and BUNDLE to the
identifier from its Info.plist. Inspect the product that will be installed.
The intermediate Cargo bundle may lack both the profile and compiled icons.

```sh
codesign --verify --strict "$APP"
plutil -p "$APP/Info.plist"
xcrun devicectl device info lockState --device "$DEVICE"
xcrun devicectl device info apps --device "$DEVICE" | grep -F "$BUNDLE"
```

For a launch trace use `xcrun devicectl device process launch --device "$DEVICE" --console "$BUNDLE"`.
A console session stays attached. Capture the first presented frame and check
that the process stays alive. Avoid terminating an active user session to get a trace.

## What failed

An alternative signing CLI returned -20970. Repeated password attempts
would not diagnose it. The one-time Xcode route above worked. The SDK was
already present even while Xcode offered a large simulator download.
A locked iPad accepted an install but rejected launch. Unlock and retry
the launch before changing provisioning. Keep the bundle ID stable so
an update can use the same library. Resolve the container afresh each run.

## Source

Broadlands commits `06263b7` and `048059c` (Makefile, ios/signing.pbxproj,
ios/Info.plist and crates/bl-app/src/ios.rs), `77e6776` (shared PNG decoder),
`8207c24` (icons) and `4a9070d` (window controls). Inspect those revisions in
the source repo for the templates.
