<p align="center">
  <img src="assets/app-icon/hicolor/256x256/apps/com.addindividualsolutions.add-deck.png" width="128" height="128" alt="ADD Deck icon: the ADD mark with the DECK label">
</p>

<h1 align="center">ADD Deck</h1>

<p align="center">
  <b>Presentations and slide shows; an open-source, modern presentation and slide designer, built in pure Rust.</b>
</p>

<p align="center">
  Build decks with themes, layouts, shapes, pictures, tables, charts, transitions and animations,
  open and save .pptx presentation files, open PowerPoint 97–2003 .ppt/.pot/.pps files (import
  only), and present them full screen. Native on macOS, Windows, Linux and FreeBSD, and in the
  browser. Every button is also a command that the CLI and AI agents (through MCP) can drive.<br>
  <i>ADD Individual Solutions Ltd's version of DeckCraft by the ArtCraft team.</i>
</p>

<p align="center">
  <img alt="Written in Rust" src="https://img.shields.io/badge/written%20in-Rust-2b47b5?style=flat-square&logo=rust&logoColor=white">
  <img alt="Runs on macOS, Windows, Linux, FreeBSD and the web" src="https://img.shields.io/badge/runs%20on-macOS%20%C2%B7%20Windows%20%C2%B7%20Linux%20%C2%B7%20FreeBSD%20%C2%B7%20Web-3b5bdb?style=flat-square">
  <img alt="License: MIT OR Apache-2.0" src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-2b47b5?style=flat-square">
  <img alt="Agent-drivable over MCP" src="https://img.shields.io/badge/agents-MCP%20%C2%B7%20CLI-3b5bdb?style=flat-square">
  <br>
  <a href="https://github.com/DanielPierre2023/add-deck/actions/workflows/build.yml"><img alt="Build" src="https://github.com/DanielPierre2023/add-deck/actions/workflows/build.yml/badge.svg"></a>
</p>

<p align="center">
  <a href="https://github.com/DanielPierre2023/add-deck/releases/latest"><b>Download</b></a> ·
  <a href="https://github.com/DanielPierre2023/add-deck/issues">Report a problem</a> ·
  <a href="https://github.com/DanielPierre2023/add-deck">Source</a>
</p>

> **ADD Deck is ADD Individual Solutions Ltd's modified version of
> [DeckCraft](https://github.com/storytold/deckcraft)** by the ArtCraft Team, under the same
> MIT OR Apache-2.0 licence. It renames the product to ADD Deck, uses the ADD brand mark as its
> icon, removes the ArtCraft brand and community links, and builds its Windows release with its
> own workflow. Presentations round-trip between both apps: the `.deckcraft` file format and its
> MIME type are unchanged. The interface is English-only, as upstream's is. ADD Deck is not made
> or endorsed by the ArtCraft Team. Details are in [NOTICE](NOTICE) and
> [`tools/add-sync/README.md`](tools/add-sync/README.md).

<br>

<p align="center">
  <img alt="ADD Deck editing a slide: ribbon, slide thumbnails with sections, a process diagram on the canvas, notes and status bar" src="docs/images/editor.png" width="900">
  <br>
  <sub>The screenshots in this README were taken of DeckCraft, before the rename.</sub>
</p>

<p align="center">
  <a href="#what-works-today">What works</a> ·
  <a href="#getting-started">Getting started</a> ·
  <a href="#agents-cli-and-mcp">Agents, CLI and MCP</a> ·
  <a href="#roadmap">Roadmap</a> ·
  <a href="#downloads">Downloads</a> ·
  <a href="#help-and-feedback">Help and feedback</a> ·
  <a href="#license-and-credits">License</a>
</p>

## What works today

ADD Deck is in alpha, heading for beta (see the [roadmap](ROADMAP.md)).
Today it can:

- **Make decks**: slide masters and eleven layouts with placeholders that inherit position and
  formatting, eight original themes with colour and font schemes, sections, notes, comments,
  headers and footers, custom slide sizes.
- **Draw**: 150+ preset shapes with adjust handles, connectors that stay glued to shapes, freeform,
  curve and scribble tools, merge shapes (union, combine, fragment, intersect, subtract), gradient,
  picture and pattern fills, outlines with dashes and arrowheads, shadows, glow, soft edges and
  reflections.
- **Write**: in-place text editing with full font and paragraph formatting, bullets and numbering,
  columns, autofit, vertical text, fields and hyperlinks.
- **Add content**: pictures with crop and corrections, tables with styles, charts, SmartArt basics,
  audio and video (MP3, AAC, FLAC, ALAC, Ogg, Opus, WAV, AIFF; H.264, HEVC, VP9, AV1).
- **Present**: transitions (including Morph), entrance/emphasis/exit and motion-path animations,
  by-paragraph builds, full-screen slide show, presenter view, pen, rehearse timings, media playback.
- **Exchange files**: open and save .pptx presentations, open PowerPoint 97–2003 .ppt/.pot/.pps
  files (import only: Save asks for a new name), export PDF (slides, notes pages, handouts
  with selectable text), PNG/JPEG, an animated GIF of the deck and outlines. Unsaved work is kept
  by AutoRecover.
- **Automate**: 200+ commands with undo, all scriptable from the CLI, a JSON control channel and an
  MCP server for AI agents.

<table>
  <tr>
    <td width="50%"><img alt="A selected shape with the Shape Format tab" src="docs/images/shape-format.png"><br><sub>Shape Format contextual tab and selection handles</sub></td>
    <td width="50%"><img alt="The Format Shape pane editing a gradient fill" src="docs/images/format-pane.png"><br><sub>Format Shape pane: gradient type, direction and stops</sub></td>
  </tr>
  <tr>
    <td width="50%"><img alt="Slide Sorter view with transitions under each slide" src="docs/images/slide-sorter.png"><br><sub>Slide Sorter with each slide's transition</sub></td>
    <td width="50%"><img alt="ADD Deck in dark mode showing a chart slide" src="docs/images/dark-mode.png"><br><sub>Dark mode, with a native chart</sub></td>
  </tr>
</table>

<p align="center">
  <img alt="All eight slides of the Northern Lights sample deck" src="docs/images/sample-deck.png" width="900"><br>
  <sub>The built-in sample deck, rendered by <code>add-deck-cli render --sample --all</code></sub>
</p>

## Getting started

Download a build from the [releases page](https://github.com/DanielPierre2023/add-deck/releases),
or build from source:

```sh
git clone https://github.com/DanielPierre2023/add-deck
cd add-deck
cargo run --release -p add-deck-cli -- render --sample --all --scale 1 out/
```

On Linux, the build also needs the ALSA headers for slide-show sound: `alsa-lib-devel` on Fedora,
`libasound2-dev` on Debian and Ubuntu, `alsa-lib` on Arch. Without them it stops at `alsa-sys`.

PDF export uses the shared `craft-pdf` writer with import features disabled. See
[`crates/pdf/README.md`](crates/pdf/README.md) for the dependency and validation requirements.

Fonts come from [craft-fonts](https://github.com/storytold/craft-fonts): clone it next to this repo
(`../craft-fonts`) and local builds pick it up automatically; without it ADD Deck uses your system
fonts.

### Logs

The desktop app writes its `log` records to standard error and to `logs/add-deck.log` in the
settings directory, beside `ui.json` and `prefs.json` (Linux `~/.config/add-deck/logs/`, or
`$XDG_CONFIG_HOME/add-deck/logs/`; macOS `~/Library/Application Support/ADD Deck/logs/`; Windows
`%APPDATA%\ADD Deck\logs\`). A start from a desktop menu or the Dock has no terminal, so this file
is what to attach to a bug report: the crash guard's panic report, a failed crash-recovery save,
Parts skipped on import and audio output problems land there. Each launch moves the
previous log to `add-deck.1.log` (and that one to `add-deck.2.log`), so the log of a run that
crashed survives the next start. The file stops growing at 16 MiB. `--version` writes no file.

| Variable | Effect |
|---|---|
| `RUST_LOG` | Log levels for standard error and the log file. Default: `info` for ADD Deck's own crates, `warn` for everything else. env_logger-style directives replace that, e.g. `RUST_LOG=debug`, `RUST_LOG=warn,add_deck_pptx=trace` or `RUST_LOG=info,wgpu_core=warn`; a directive ending in `*` covers every target starting with it (`add_deck*=debug`). |

The logger is `apps/add-deck/src/logging.rs`; the realtime audio callback does not log. The web
app logs to the browser console instead.

## Agents, CLI and MCP

Every action in ADD Deck is a command with a stable id, so people, scripts and AI agents use the
same verbs:

```sh
add-deck-cli commands format.          # list commands
add-deck-cli run --sample --cmd 'slide.new={"layout":"titleOnly","title":"Hello"}' --save hello.deckcraft
add-deck-cli mcp                       # MCP server over stdio (headless)
add-deck-cli mcp --connect 7990        # drive the running app (add-deck --control 7990)
add-deck-cli mcp --automation-read-root DIR --automation-write-root DIR   # confine the headless agent to folders
```

## Roadmap

ADD Deck is in **alpha**. It covers **84% of the features tracked in [`docs/target-app-parity.md`](docs/target-app-parity.md) by breadth** (92% of the core
ones, measured) and is about **55% ready for real work across all tracked capabilities** (estimated).
See [ROADMAP.md](ROADMAP.md) for the stage, numbers by dimension and what's next,
[docs/target-app-parity.md](docs/target-app-parity.md) for the full assessment,
[docs/gaps.md](docs/gaps.md) for every known shortfall and
[docs/parity-checklist.md](docs/parity-checklist.md) for the feature-by-feature checklist.

## Downloads

Each new version merged to `main` is published as a [GitHub release](https://github.com/DanielPierre2023/add-deck/releases/latest) for Windows ([all releases](https://github.com/DanielPierre2023/add-deck/releases)):

| Windows | Installer | Portable |
|---|---|---|
| x64 (64-bit Intel/AMD) | `add-deck-<ver>-windows-x64.msi` | `add-deck-<ver>-windows-x64-portable.zip` |

Each release lists `SHA256SUMS.txt`, the SHA-256 checksums of both files. The files are not
code-signed yet, so Windows SmartScreen warns on first launch: choose **More info**, then **Run
anyway**. ADD Launcher and the in-app updater check every download against `SHA256SUMS.txt`.

The installer is one dual-scope package. By default it installs for your account only, into
`%LOCALAPPDATA%\Programs\ADD\ADD Deck`, and needs no administrator rights; choosing
"Everyone on this computer" on the first page installs into `C:\Program Files\ADD\ADD Deck`
and asks for an administrator. Install only one copy: a copy for another scope is refused, so
uninstall first to change who ADD Deck is installed for. The portable zip runs from any folder
and keeps its settings beside `add-deck.exe`.

ADD Deck's releases are built for Windows x64 only. The source still builds for macOS, Linux,
FreeBSD and the web, and the packaging scripts for those platforms work locally: see
[`docs/releasing.md`](docs/releasing.md).

**If the app doesn't open on Windows:** the desktop app initializes only DirectX 12 by default.
Letting wgpu also create an OpenGL instance can crash some graphics drivers (AMD's
`atio6axx.dll`) before the window appears, so the app would flash in Task Manager and quit.
`WGPU_BACKEND` overrides the default for troubleshooting (for example `dx12` or `vulkan`). In
PowerShell, from the folder containing the executable:

```powershell
$env:WGPU_BACKEND = "vulkan"
& .\add-deck.exe
Remove-Item Env:WGPU_BACKEND                     # restore the default for later launches
```

An explicit `gl` override can bring the driver crash back on affected systems. The macOS, Linux
and web backend defaults are unchanged.

DirectX 12 shaders are compiled with FXC, which is part of Windows, so no `dxcompiler.dll` or
`dxil.dll` is needed ("Parent device is lost" at start, [storytold/deckcraft#153](https://github.com/storytold/deckcraft/issues/153)). `$env:WGPU_DX12_COMPILER = "dxc"`
(or `"auto"`) selects wgpu's DXC handling again for troubleshooting.

## Help and feedback

- **Report a problem or ask for a feature:** [github.com/DanielPierre2023/add-deck/issues](https://github.com/DanielPierre2023/add-deck/issues). The About window's "Report a problem" link opens the same page.
- **Source:** [github.com/DanielPierre2023/add-deck](https://github.com/DanielPierre2023/add-deck)
- **Upstream:** [storytold/deckcraft](https://github.com/storytold/deckcraft), the project ADD Deck is based on.

## License and credits

ADD Deck is dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
Copyright (c) 2026 ArtCraft Team and the DeckCraft contributors; modifications Copyright (c) 2026
ADD Individual Solutions Ltd. Required notices are in [NOTICE](NOTICE).

Bundled fonts, icons, images and other assets keep their own open licenses; each one is listed
with its author, source and license in [ATTRIBUTION.md](ATTRIBUTION.md).

ADD Deck's themes, layouts, shape geometry, icons and sample decks are original work, drawn or
generated in code; no proprietary artwork, fonts, themes or templates are used.

The ADD name and the ADD mark (the app icon, [`assets/app-icon/`](assets/app-icon/README.md)) are
ADD Individual Solutions Ltd's. The ArtCraft name and logos of the original DeckCraft are not
part of ADD Deck.

<p align="center">
  <img alt="" src="assets/app-icon/hicolor/32x32/apps/com.addindividualsolutions.add-deck.png" width="28"><br>
  <sub>Made by ADD Individual Solutions Ltd, based on <a href="https://github.com/storytold/deckcraft">DeckCraft</a> by the ArtCraft team and community.</sub>
</p>
