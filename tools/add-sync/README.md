# Upstream sync

`UPSTREAM_COMMIT` is the commit of storytold/deckcraft that ADD Deck was last taken from
(DeckCraft 0.19.0). The weekly sync reads it, renames the newer upstream changes the same way
and merges them, then moves it forward.

## Renames

| Upstream | ADD Deck |
|---|---|
| DeckCraft (display name) | ADD Deck |
| `deckcraft` (binaries, packages, folders, kebab ids, MCP server name) | `add-deck` (but never where `deckcraft` names the file format; see below) |
| `deckcraft_` / `_deckcraft` (Rust crate names, snake ids, log targets — log-filter directives use `add_deck*`) | `add_deck_` / `_add_deck` |
| `DeckCraft<Name>`, `Deckcraft<Name>`, `…::DeckCraft` (identifiers, WiX ids such as `DeckcraftIcon`) | `AddDeck<Name>`, `…::AddDeck` |
| `deckcraft<Name>` (camelCase) | `addDeck<Name>` |
| `DECKCRAFT_` (environment variables, e.g. `DECKCRAFT_BLESS_GOLDEN`, `DECKCRAFT_BUILD_SHA`) | `ADD_DECK_` |
| Windows ProgID `DeckCraft.Presentation` | `AddDeck.Presentation` (a ProgID takes no space) |
| `ai.storyteller.deckcraft` (bundle, app and desktop id, `.nightly-v1` included) | `com.addindividualsolutions.add-deck` |
| storytold/deckcraft (any case), getartcraft.com/apps/deckcraft | DanielPierre2023/add-deck |
| storytold/craft-libs (Cargo.toml, Cargo.lock) | DanielPierre2023/craft-libs, same revision |
| `CARGO_BIN_EXE_deckcraft…` | `CARGO_BIN_EXE_add-deck…` (Cargo keeps the dash; the test helper also accepts nextest's snake spelling) |
| `Programs\ArtCraft\DeckCraft`, MSI suite folder `ArtCraft` | `Programs\ADD\ADD Deck`, `ADD` |
| "ArtCraft Launcher" | "ADD Launcher" |
| Manufacturer / vendor / developer Learning Machines LLC | ADD Individual Solutions Ltd |
| the default theme and its colour, font and format scheme names, "DeckCraft" (`crates/model/src/theme.rs`) | "ADD Deck" (user-visible; the format crate's golden files were re-blessed once for this, see below) |

"a ADD" in English text becomes "an ADD". The WiX UpgradeCode and the `AddDeckApp` component
GUID are ADD Deck's own and must never take upstream's values, so ADD Deck installs beside
DeckCraft. The display name has a space: quote it in shell scripts.

## Kept as upstream wrote them

Presentations, user files and the shared craft-libs crates depend on these:

- the file format itself: the `.deckcraft` extension and the MIME type `application/x-deckcraft`,
  kept on purpose so presentations round-trip between both apps and double-click association
  keeps working for existing files. Every place `"deckcraft"` names the format rather than the
  app stays: the format-id parameters of `save_bytes` / `save_as_dialog` and the open/save
  format tables (`crates/engine/src/cmd/file.rs`, `crates/ui-egui/src/app/files.rs`,
  `crates/ui-egui/src/backstage/info.rs`), the extension lists and checks (the MCP `export`
  format enum, `WRITABLE_EXTENSIONS`, the file dialogs, `apps/add-deck-web`), the macOS exported
  UTI's `public.filename-extension` and the WiX `Extension Id` and `SupportedTypes` rows, and
  the Linux desktop file's `MimeType`;
- the package layer: the `craft-deckcraft-format` crate in craft-libs (names unchanged) and the
  manifest's format marker `"format": "deckcraft"`;
- the golden fixtures' generator string `DeckCraft golden`
  (`crates/format/src/golden_tests.rs`); the golden package and its loaded JSON were re-blessed
  exactly once (`ADD_DECK_BLESS_GOLDEN=1`) because the default theme name above is part of the
  document model — the package layer's bytes are otherwise upstream's;
- the web page API: `window.deckcraft` (`const APP` in `apps/add-deck-web/src/api.rs` and
  `host.rs`), so pages written against upstream keep driving the web build;
- the test fixtures, byte for byte: the fixture fonts' embedded family names ("DeckCraft
  Legacy", "DeckCraft Colr Squares") and the tests that name them, the `.pps` fixture, and the
  spelling test's misspelled sample word `deckcraft` (a hyphenated replacement would tokenize
  differently);
- the ADD Launcher's on-disk layout: the `ArtCraftLauncher` directory literals in
  `apps/add-deck/src/profile_root.rs` (the launcher's own folder names, not this app's);
- other storytold repositories: storytold/egui (`[patch.crates-io]`, URL unchanged at upstream's
  revision), storytold/craft-fonts in upstream's pinned docs, craft-contrib, and links to
  numbered upstream issues and pull requests;
- authorship: "DeckCraft contributors" in ATTRIBUTION.md, the licences, NOTICE and
  `docs/contributors.md`; upstream's screenshots in `docs/images/` (taken of DeckCraft before
  the rename).

## Not taken from upstream

- The ArtCraft brand: `docs/brand/`, the Discord links (About, backstage Info and Open pages,
  `app.links`, the CLI and the MCP instructions) and the Discord, getartcraft.com, SonarCloud
  and "Crafting Apps" parts of the README, docs and packaging metadata.
- The placeholder presentation-board icon: `assets/app-icon/` is the ADD mark with the DECK
  label (`add-deck.svg`, `add-deck-small.svg`), rendered by `packaging/icons.sh` (resvg; the
  Nightly variants are the same artwork on a deeper tile); upstream's `icon-source.deckcraft`
  and `nightly-provenance.json` are gone. The macOS DMG background (`packaging/macos/dmg/`) is
  retitled and recoloured, and its TIFF and Finder layout are regenerated from it.
- Upstream's workflows (`.github/workflows/*`), `.github/dependabot.yml`,
  `.github/actionlint.yaml`, the nightly-signing policy and Linux public key, their contract
  test (`packaging/nightly-release-tests.py`, and its line in `packaging/nightly-tests.py`),
  `docs/nightly-release-preparation.md` and `sonar-project.properties`. CI is
  `.github/workflows/build.yml`.
- LICENSE-MIT, NOTICE, README.md, AGENTS.md's "This repository" section, ATTRIBUTION.md's icon
  rows and `docs/releasing.md` carry ADD's own text: merge upstream changes into them by hand.

## ADD's own additions

- Self-update from this repository's releases, with the ADD icon, navy accent, developer and
  bundle id (`UPDATE_APP` in `crates/ui-egui/src/lib.rs`); the Windows version resource's
  CompanyName and LegalCopyright (`apps/add-deck/build.rs`).
- About and backstage links: "Source on GitHub" and "Report a problem" go to this repository
  only (`crates/engine/src/links.rs`).
- The Windows MSI installs under the `ADD` suite folder with its own upgrade code and component
  GUID (`packaging/windows/add-deck.wxs`, `install-policy.json`), and the profile-root fences
  follow those folders (`apps/add-deck/src/profile_root.rs`).

ADD Deck has no interface translation system yet (upstream is English-only); a Romanian
interface is a separate project that starts when upstream grows translations, or when ADD adds
a translation system of its own.
