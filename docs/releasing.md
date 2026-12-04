# Releasing ADD Deck

ADD Deck has one workflow, `.github/workflows/build.yml`. On every push and pull request it runs
upstream's quality gate on Linux (`cargo xtask ci`) and builds the Windows x64 installer and
portable zip. On `main`, once both jobs pass, it publishes a GitHub Release tagged
`v<[workspace.package] version>` with the `.msi`, the portable `.zip` and `SHA256SUMS.txt` — if
that tag does not exist yet.

To ship a release: on a branch, bump the version with `cargo xtask version set <version>`, open a
pull request and merge it. The next run on `main` publishes the release. The files are not
code-signed, so Windows SmartScreen warns on first launch (**More info** → **Run anyway**); ADD
Launcher and the in-app updater verify every download against `SHA256SUMS.txt`.

User-facing names say **ADD Deck**. Files, binaries and ids stay lowercase
(`add-deck-<version>-<platform>-<arch>.<ext>`, `com.addindividualsolutions.add-deck`). The
fork's MSI is the same dual-scope package as upstream's, under the `ADD` suite folder
(per-user by default into `%LOCALAPPDATA%\Programs\ADD\ADD Deck`, per-machine into
`Program Files\ADD\ADD Deck`; see `packaging/windows/INSTALLATION.md`) with its own fixed
upgrade code, so it never upgrades or is upgraded by upstream's DeckCraft package.

## Local packaging

The packaging scripts for the other platforms stay in the repository and work locally, unsigned:

- **macOS:** `packaging/macos/package.sh` builds `ADD Deck.app`, signs it ad-hoc and skips
  notarization without certificates, and puts it on a DMG whose Finder window comes from
  `packaging/macos/dmg/`. The `Info.plist` declares the `.deckcraft` presentation type (MIME
  `application/x-deckcraft`, kept for compatibility with upstream) and lists `.pptx`, `.potx`,
  `.ppsx` and the PowerPoint 97–2003 types under *Open With*.
- **Windows:** `dotnet tool install -g wix --version 5.0.2`, then
  `pwsh packaging/windows/package.ps1 -Arch x64`. Builds are statically linked
  (`+crt-static`), so neither the MSI nor the portable zip needs the Visual C++ redistributable.
  `apps/add-deck/build.rs` embeds the icon and VERSIONINFO; release packaging sets
  `ADD_DECK_REQUIRE_WINRES=1` so a missing resource compiler fails the build. ADD Deck becomes
  the default app for `.deckcraft` and is listed under *Open with* for `.pptx`, `.potx`, `.ppsx`,
  `.ppt`, `.pot` and `.pps`.
- **Linux:** install [nfpm](https://nfpm.goreleaser.com/), then `packaging/linux/package.sh`
  (or `--formats "deb tar"`). It stages one FHS tree and makes the AppImage, `.deb`, `.rpm` and
  `.tar.gz` from it, with desktop entry, MIME type, metainfo and hicolor icons.
  `packaging/linux/flatpak-bundle.sh` repackages the tarball as a Flatpak bundle. Builds need
  the ALSA headers (`libasound2-dev` and `pkg-config` on Ubuntu), and run on distros whose glibc
  is at least the build host's, so build on an old one (upstream's CI used Ubuntu 22.04,
  glibc 2.35).
- **FreeBSD:** `packaging/freebsd/package.sh` stages a `/usr/local`-style tree as a `.tar.gz`.
  Run it on FreeBSD; at runtime the app needs `libxkbcommon`, Wayland or `libX11`, Mesa and
  `alsa-lib`.
- **Web:** `packaging/web/package.sh` builds `apps/add-deck-web` and zips the static site with
  sample headers and the hosting guide (see `packaging/web/README.md`).

## Icons

`assets/app-icon/add-deck.svg` is the canonical icon: the ADD brand mark with the app's label
(see [`assets/app-icon/README.md`](../assets/app-icon/README.md)). `packaging/icons.sh`
regenerates the 1024 px PNGs, the `.icns`, the `.ico` (packed by `cargo xtask ico`) and the
hicolor PNGs from it, for the release and nightly identities. It needs `resvg`, plus `iconutil`
on macOS (elsewhere a Python fallback writes the `.icns`). The outputs are committed, so
packaging never needs those tools. `apps/add-deck/src/main.rs` sets the runtime window icon from
the 256 px hicolor render, and `apps/add-deck/build.rs` embeds the `.ico` in `add-deck.exe`.

## Upstream: releasing DeckCraft

The rest of this page summarizes DeckCraft's release process upstream, whose workflows, signing
secrets and Nightly channel are not part of this fork (see `tools/add-sync/README.md`). It is
kept for a later sync.

1. On a branch, bump the version with `cargo xtask version set <version>`, then open and merge a
   pull request into `main` (the one source of truth is `[workspace.package] version`; the app
   shows it in `--version` and *About*).
2. Upstream's `release.yml` builds signed installers for macOS (universal `.dmg` + CLI zip,
   Developer ID + notarization), Windows (x64, x86 and arm64 `.msi` + portable `.zip`, code
   signing), Linux (x86_64 and aarch64 `.AppImage` with `.zsync`, `.flatpak`, `.deb`, `.rpm`,
   `.tar.gz`; riscv64 `.tar.gz`), FreeBSD (x86_64 `.tar.gz`, built in a FreeBSD VM) and the web
   (static-site zip).
3. The run drafts a GitHub Release with `SHA256SUMS.txt`; a maintainer reviews and publishes it,
   which creates the `v<version>` tag.

Upstream's `packaging-lint.yml` lints `packaging/` (actionlint, shellcheck, a PowerShell parse,
xmllint, `desktop-file-validate`, `appstreamcli validate`).

### Upstream: the Nightly channel

Upstream also has a **Nightly** channel: a build channel (`ADD_DECK_BUILD_CHANNEL=nightly-v1`)
with its own version line, identity, icon and data profile, packaged by the `nightly*` scripts
under `packaging/` and qualified by the synthetic suite `packaging/nightly-tests.py` (which runs
without an app build and is kept green in this fork). Its producer and signer workflows, signing
policy, release-dispatch contract test and preparation doc are upstream's (storytold/deckcraft)
and are not part of this fork.
