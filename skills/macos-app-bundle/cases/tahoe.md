# Tahoe and transparent app icons

**Problem.** CodeBar recorded that an ICNS referenced by CFBundleIconFile
appeared inside a grey rounded square. CoderBar wanted a wrapper outline and
Bonbon wanted a cat silhouette. Both kept the original art and used a Finder
custom icon. Could we retain a strictly verifiable build too?

**Setup.** 2026-12-27, M4 Pro, macOS 26.5 (25F71), arm64 Cargo 1.98.1,
Command Line Tools selected. Used a disposable cargo new binary with spaces
in the project and app names, Bonbon's cat.icns and a temporary install
directory. The binary recorded its own executable path.

**What worked.** Ran the [template](../template/) with --install --open.
The recorded path was inside the install directory. Compared the installed
ICNS to the input with cmp. They matched. Checked codesign exit status
on the two copies, then replaced the custom install with --install --plain.

| Copy | FinderInfo | codesign --verify | with --strict |
|---|---|---|---|
| target/release | absent | passed | passed |
| custom install | present | passed | failed |
| fresh plain reinstall | absent | passed | passed |

A six-second running probe blocked replacement. A same-name directory without
the expected ID and an unknown option were also rejected. The visual effect
comes from the projects' reports. This probe measured signing, metadata and
launch behavior only. No pixel comparison or distribution test was made.

**What failed.** Strict verification after setIcon reported resource fork or
Finder information. Copying an already decorated build would put that metadata
upstream of the install check. Bonbon delays both overrides until after the
clean copy. The template goes one step further and leaves the build untouched.
A process-list check failed inside the sandbox, so the template queries
NSWorkspace for the specific bundle path.

**Source.** Local Git commits, inspected with git show or git grep.

- coderbar 3e0cd0d, Scripts/package.sh and set-app-icon.js, JXA after signing.
- codebar 245448a, xtask/src/main.rs, Rust task and grey tile diagnosis.
- bonbon 404aef0 and dfeaeb2, package.zsh and tools/app, staged install and AppKit.
- switchblade 9f017ef, packaging/build-app.sh, ICNS generation from a 1024px source.
- abner fd1b616 and bonbon dfeaeb2, .cargo/config.toml, shared command convention.
