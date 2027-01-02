# Verify a Dock update without launching the app

**Problem.** A running app can show Update even when its installed bundle
has no Dock plug-in. The local installer also normally refuses to replace a
running app, including the updater itself.

**Setup.** 2027-01-02, arm64 Mac, macOS 26.5 (25F71), Cargo 1.98.1.
Used a disposable Rust binary, the [bundle template](../template/), a real
ICNS and the [Dock integration](../SKILL.md#add-update-to-the-dock-menu).
The checkout and app names both contained spaces.

**What worked.** After checking both manifests, ran the following from the
probe root. Use a temporary install only with a bundler that honours
`APP_INSTALL_DIR`. The helper would still reopen its configured `installed`
path, so leave it out of this test.

```sh
(
    set -eu
    export APP_INSTALL_DIR="$(mktemp -d)"
    cargo bundle --install --plain
    DOCK_UPDATE=1 cargo bundle --install --plain
    for app in "target/release/Fieldnotes Probe.app" "$APP_INSTALL_DIR/Fieldnotes Probe.app"; do
        tile=$(plutil -extract NSDockTilePlugIn raw "$app/Contents/Info.plist")
        plugin="$app/Contents/PlugIns/$tile"
        plutil -extract DockUpdateItems json -o - "$plugin/Contents/Info.plist"
        codesign --verify --strict "$plugin"
        codesign --verify --strict "$app"
    done
)
```

Both installs succeeded. Both copies named `FieldnotesProbeDockTile.docktileplugin`.
Each plug-in declared one item, `Update` with argument `--dock-update`.
All four strict signature checks passed. This checks the packaged menu data.
The probe did not exercise the live Dock, an active process or relaunch.

**What failed.** Calling the tile builder on a staged app without a plist
failed with `no CFBundleIdentifier`. With `DOCK_UPDATE=1`, the installer still
refused a same-name app with a different bundle ID. The original ID remained
intact. Returning early from the whole target check would lose that protection.

**Source.** Local Git revisions inspected for the integration.

- dock-update e4b1058, `src/lib.rs`, `src/bundle.rs`, `src/window.rs`,
  `src/update.m` and `src/DockTile.m` for both menus and the helper.
- yt-download edcc368, `ui/updates.rs`, `ui/main.rs` and `tools/app` for the
  zsh callback. The example also works with the template's Rust 2021 edition.
- broadlands 85d33ec, `crates/bl-app/src/updates.rs` and `tools/app/src/main.rs`
  for Update Plugins and a Rust bundler that calls the tile builder directly.
- fieldnotes f8d0b93, `skills/macos-app-bundle/template` for the base installer.
