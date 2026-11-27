<div align="center">

![FTL: Multiverse — Save Editor & Trainer](docs/banner.png)

# FTL: Multiverse — Save Editor & Trainer

**A fast, standalone native Windows desktop Save Editor, Questline Unlocker & Active Run Trainer for *FTL: Multiverse* (+ *The Renegade Collection*) — built in pure Rust.**

[![Platform: Windows](https://img.shields.io/badge/Platform-Windows%20x64-0078D6?style=for-the-badge&logo=windows&logoColor=white)](#download--first-run-setup)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust%20%2B%20egui-DEA584?style=for-the-badge&logo=rust&logoColor=black)](#building-from-source)
[![Compatibility](https://img.shields.io/badge/FTL%3A%20Multiverse-5.5%20%2B%20TRC%202.6-5CE1E6?style=for-the-badge)](#features)
[![License: MIT](https://img.shields.io/badge/License-MIT-52E575?style=for-the-badge)](LICENSE)

*Zero browser/WebView runtime · Zero external DLL dependencies · Byte-exact Hyperspace save serialization · 100-file automatic backups*

</div>

> [!NOTE]
> **Personal Fan Project — Provided As-Is:** This is an unofficial fan tool casually vibe-coded with AI assistance for my own personal use. I found it helpful and wanted to share it in case other *FTL: Multiverse* players get use out of it too, but it may **not** be actively developed or maintained going forward. Feel free to use it as-is, fork it, or adapt it for your own setup!

---

## Download & First-Run Setup

1. Download the latest **`FTLMultiverseTrainer-v2.0.0-win64.zip`** from the **[Releases](../../releases)** page and extract it anywhere you like.
2. Double-click **`FTLMultiverseTrainer.exe`**.
3. On first launch, the **First-Run Asset Setup** screen automatically scans standard Steam, GOG, Epic, and Slipstream paths for your *FTL: Multiverse* `mods/` folder (or click **Browse for FTL / Mods Folder...** to point directly at your install).
4. Click **Extract Assets & Launch Trainer** — the built-in native Rust extractor pulls ship hulls, miniships, sliced system/crew badges, achievement icons, and quest metadata straight from your own local `.zip` / `.ftl` mod archives (works both **with** and **without** *The Renegade Collection*).

> [!TIP]
> **Why does it extract assets on first launch?**
> To respect Subset Games and the FTL: Multiverse / TRC mod artists, this repository and its release binaries do **not** redistribute any copyrighted game sprites or mod XML text. Everything is extracted cleanly on your own machine in a couple of seconds.

---

## Features

| Tab | What You Can Do |
| :--- | :--- |
| **1. Ship List & Hangar (18 Pages) + Inspector** | Browse all 18 Multiverse (+ TRC) Hangar pages in an authentic 5×2 layout with hull previews, sliced system & crew trait badges, 7 victory/quest ribbons, `TYPE A / B / C` toggles, clickable prerequisite ship chips, cascade unlock detection, search/status filters, and bulk unlock controls (protected by confirmation prompts & 30-step Undo). |
| **2. Questlines & Event Unlocker** | Search and filter 300+ unlock quests, story events, and boss encounters in a responsive 3-column card view with large ship previews, human-readable event headers, narrative quotes, Hangar jump buttons, and an interactive **Quest / Cascade Unlock** modal. |
| **3. Renegades & Judges' Boons** | Toggle all 16 achievement & boon sections (276 items), including Renegades, Loot Transports, and all 60 Judge Boons (`prof_*_boon_*` + Judge intro flags synced automatically). |
| **4. Career Stats & High Scores** | Edit all 10 lifetime/session records, all 5 Crew Hall of Fame entries, Global Top Scores, and Per-Ship Multiverse High Scores, plus an inline `+ ADD SCORE` form. |
| **5. Active Run (`hs_mv_continue.sav`)** | Inspect and modify an in-progress run: Ship Name, Difficulty, Hull HP, Scrap, Fuel, Missiles, Drone Parts, Reactor Power, Run Totals, and every Crew Member's Name, HP (syncing both vanilla & Hyperspace `×1000` health), and 6 Skills + 12 mastery star flags (`★` / `★★`), plus one-click boost buttons. |
| **Presets, JSON Snapshots & Backups** | Apply 6 curated progression presets, export/import human-readable `.json` profile snapshots (Merge or Replace), browse & restore up to 100 timestamped `.sav.bak` backups per save, and customize persistent UI scaling (`90%`–`150%`, default `115%`). |

### Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `←` / `→` | Previous / Next Hangar page (on Ship List tab) |
| `Ctrl + Z` | Undo last profile or active-run edit (up to 30 steps) |
| `Ctrl + S` | Backup & Save active profile (or active run on Tab 5) |
| `Ctrl + =` / `Ctrl + -` / `Ctrl + 0` | Zoom UI scale up / down / reset to `115%` |
| `Esc` | Close active modal or confirmation dialog |

---

## Save Safety & Architecture

Every write goes through a strict verification pipeline so your Multiverse profile and run saves stay safe:

```mermaid
flowchart LR
    A["In-Memory Edit<br/>(30-Step Undo Stack)"] --> B["External Disk Conflict Check<br/>(mtime guard)"]
    B --> C["Timestamped Backup<br/>(100-file rotation)"]
    C --> D["Write .sav.tmp &<br/>Re-Parse Verification"]
    D --> E["Atomic Replace<br/>hs_mv_prof.sav / hs_mv_continue.sav"]
```

- **Byte-Exact Binary Codecs**: Preserves `IndexMap` insertion order for custom ships/victories/meta-variables, parses the 272-byte `ScoreKeeper` tail (with verbatim fallback for unknown layouts), and keeps unedited Hyperspace extended crew and run tails verbatim.
- **Instant, Responsive Native UI**: Asynchronous background PNG texture decoding (`ftl-texture-loader`), viewport-visibility-gated texture loading, batched GPU uploads, virtualized `ScrollArea::show_rows` lists, and precomputed search indices keep tab switching and scrolling instantaneous.

<details>
<summary><strong>Project Structure &amp; Binary Format Details</strong></summary>

### Source Modules
| File | Role |
| :--- | :--- |
| [`src/main.rs`](src/main.rs) | Native `eframe` Windows entry point, display-adaptive window sizing, plus `--extract-assets` and `--self-test` CLI modes. |
| [`src/save_profile.rs`](src/save_profile.rs) | Byte-exact `HsProfile` (`hs_mv_prof.sav`, FileVersion `9`) parser & serializer with unit tests. |
| [`src/save_continue.rs`](src/save_continue.rs) | Byte-exact `ContinueSave` (`hs_mv_continue.sav`, FileFormat `11`) parser & serializer with Hyperspace crew & mastery syncing. |
| [`src/backup.rs`](src/backup.rs) | Save discovery, external modification detection, verified `.sav.tmp` atomic writes, and 100-file backup rotation. |
| [`src/catalog.rs`](src/catalog.rs) | Ship/variant/boon catalog models, quest catalog builder, cascade unlock engine, human-readable event formatter, and JSON snapshot codec. |
| [`src/extractor.rs`](src/extractor.rs) | Auto-detects FTL `mods/` folders and extracts sprites, octagonal `_sys.png` / `_crew.png` trait badges, Judge Boon flags, event quotes, and `ships_data.json`. |
| [`src/app_state.rs`](src/app_state.rs) | Application state, 30-step undo stacks, presets, native Win32 file dialogs (`rfd`), persistent settings, and shortcuts. |
| [`src/ui_tabs.rs`](src/ui_tabs.rs) | Native `egui` UI for First-Run Setup, Top Bar, and all 5 tabs. |
| [`src/ui_modals.rs`](src/ui_modals.rs) | Quest/Cascade modal, Presets & JSON Snapshot modal, Backup restore modals, confirmation dialogs, and toast notifications. |
| [`src/textures.rs`](src/textures.rs) | Non-blocking background PNG decoder, visibility-gated texture cache, and batched GPU uploader. |
| [`src/theme.rs`](src/theme.rs) | Custom FTL: Multiverse steel-blue/cyan/amber `egui` theme and `toolbar_row` alignment helper. |

### Binary Format Notes
- **`hs_mv_prof.sav` (`FileVersion = 9`)**: `Newbie` flag (`hs_mv_version.sav` holds Hyperspace schema `4`), vanilla `AchievementTracker`, `CustomShipUnlocks` (`UnlockedShips`, `ShipQuests`, `ShipVictories`, `TypeVictories` across `nexus`, `true`, `chaos`, `peace`, `flagship`, `slug`), `CustomAchievementTracker`, `CustomScoreKeeper` (`ShipScores` where `Sector` precedes `Score`, and `MetaVariables`), and the `ScoreKeeper` tail (`12` vanilla A/C unlocks, `TopScores`/`ShipBestScores`, `10` career stats, `5` Crew Hall of Fame records, and `12` Hyperspace v4 Layout-B unlocks).
- **`hs_mv_continue.sav` (`FileFormat = 11`)**: Header & run totals, `StateVars`, player ship header & `StartingCrew`, resources, Hyperspace-extended `CrewMember` list (`HsSelfId`, `HsHealthCurr/Max` scaled `×1000`, verbatim `CustomCrew` blocks, `12` `MasteryBools`, and `VanillaTailRawBytes`), `ReservePowerCapacity`, and verbatim `TailBytes`.

</details>

---

## Building from Source

Requires [Rust](https://rustup.rs/) (tested on `stable-x86_64-pc-windows-gnullvm` / MSVC):

```powershell
# Run unit tests
cargo test

# Build optimized standalone Windows executable
cargo build --release

# Optional CLI helpers
.\target\release\FTLMultiverseTrainer.exe --extract-assets "C:\Path\To\FTL Faster Than Light\mods"
.\target\release\FTLMultiverseTrainer.exe --self-test "$env:TEMP\ftl_verify"
```

---

## Attributions & Credits

- **FTL: Faster Than Light** — Created by **[Subset Games](https://subsetgames.com/)**.
- **FTL: Multiverse** — Created by the **FTL: Multiverse Development Team** (including Kix, TheMultiverseTeam, and community contributors).
- **The Renegade Collection (TRC)** — Created by the **TRC Mod Authors**.
- **FTL: Hyperspace** — Created by the **[FTL: Hyperspace Team](https://github.com/FTL-Hyperspace/FTL-Hyperspace)**, whose open-source save architecture makes Multiverse possible.
- **Open-Source Rust Ecosystem** — Built with [`eframe` / `egui`](https://github.com/emilk/egui), [`image`](https://github.com/image-rs/image), [`rfd`](https://github.com/PolyMeilex/rfd), [`serde`](https://github.com/serde-rs/serde), [`indexmap`](https://github.com/indexmap-rs/indexmap), [`chrono`](https://github.com/chronotope/chrono), [`zip`](https://github.com/zip-rs/zip2), and [`regex`](https://github.com/rust-lang/regex).

---

## License & Disclaimer

- Released under the **[MIT License](LICENSE)** — provided **as-is**, without warranty or guarantee of ongoing updates or support.
- This is an **unofficial, non-commercial, open-source fan project** casually vibe-coded for personal use and shared with the community; it may not be actively maintained, and is **not affiliated with or endorsed by** Subset Games, the FTL: Multiverse team, The Renegade Collection authors, or the FTL: Hyperspace team.
- **No copyrighted game files, mod archives, sprites, or in-game text are bundled** in this repository or in prebuilt releases. Users extract visual assets locally from their own legally owned copy of *FTL: Faster Than Light* and installed *FTL: Multiverse* mods.
