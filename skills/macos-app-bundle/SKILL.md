---
name: macos-app-bundle
description: Package, install or open a native Rust macOS .app with cargo bundle. Use for dock-update integration, including a missing Update item while the app is running or closed. Load when a transparent icon gets a white or grey border, before redrawing it or giving up on its silhouette, or when strict signing fails after installation. The template targets local single-binary builds only.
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

## Add Update to the Dock menu

Use [dock-update](https://github.com/monomadic/dock-update) only for a Mac
with a trusted local checkout. **Update** runs `cargo bundle --install` on
the checkout as it stands, including uncommitted edits. It does no Git pull.
On success the helper asks the running app to quit and opens the installed
copy. Keep `--open` out of the install path so the helper owns the restart.

### Share one configuration

First check that the root install command works without shell aliases or
prompts. The helper sets its own PATH. Add this dependency to both the app
and `tools/app/Cargo.toml`. Add `default-features = false` to the bundler's
entry only. The app needs the default `window` feature. Keep both on the same
revision. This is the version tested in [the packaging case](cases/dock-update.md).

```toml
[dependencies.dock-update]
git = "https://github.com/monomadic/dock-update"
rev = "e4b1058600972a3386213063e96f8e42325a3c1a"
```

Copy [updates.rs](dock-update/updates.rs) to `src/updates.rs`. Set `name`,
`source` (the checkout root, where `~/` works) and `installed` (the exact
.app path produced by a normal install). Include that file from both binaries.
For a workspace, adjust the relative path in the bundler. Gate the app code
and dependency on macOS when sharing a target with other platforms.

### Running app

Declare `mod updates;` in the app and make
`updates::UPDATES.run_if_requested();` the **first** statement in `main`.
The updater is another process of this executable. Argument parsing, a
single-instance check or normal window setup can intercept it.

On the main thread, once NSApp has its delegate, call
`updates::UPDATES.add_to_dock_menu();` once. With winit, put it between
`EventLoop::new()?` and `run_app`. An earlier call without a delegate returns
silently. For a menu bar shortcut, call `updates::UPDATES.start(0)` on the
main thread.

### Closed app

The Dock gets this menu from a plug-in in the installed bundle. After writing
Info.plist with CFBundleIdentifier and **before signing the outer app**, call
`updates::UPDATES.add_dock_tile(staged_app_path)?;` with the staged .app
directory as a `&Path`. It builds and signs the plug-in and writes
`NSDockTilePlugIn` in the app plist. Propagate failures.

For the [zsh template](template/tools/app/package.zsh), use
[bundler.rs](dock-update/bundler.rs) as `tools/app/src/main.rs` or merge
its callback into an existing launcher. It passes its own path as `BUNDLER`.
Insert this line immediately before `plutil -lint "$plist"` in package.zsh.

```zsh
"$BUNDLER" --dock-tile "$stage/$name.app"
```

The old app and helper can both be running during replacement. In
`check_target`, guard **only** the running-process check. Keep the symlink,
bundle ID, staging, signature and rollback protections for every install.

```zsh
    [[ "${DOCK_UPDATE:-}" == 1 ]] || \
        /usr/bin/osascript -l JavaScript tools/app/check-running.js "$app"
```

### Check the integration

Update both lockfiles with `cargo check` and
`cargo check --manifest-path tools/app/Cargo.toml` before the template's
locked build. Test the [temporary install and signatures](cases/dock-update.md)
without launching. Install the finished bundle once with `cargo bundle
--install` so the Dock has the new plug-in. When live testing is requested,
check the installed Dock item with the app both open and quit. Confirm a
successful update opens the expected path.

For build failures read `~/Library/Logs/<name>-update.log`. Print the commands
the bundler runs so the helper can track Cargo, codesign and ditto. Use
`stages` for additional output prefixes and `errors` for failures reported in
otherwise successful output. `extra` adds independent actions such as Update
Plugins. They run in the checkout without a restart. `start(1)` selects the
first extra.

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
