<div align="center">

![FTL: Multiverse Save Editor & Trainer](docs/banner.png)

# FTL: Multiverse Save Editor & Trainer

A standalone Windows save editor, ship/quest unlocker, and active run trainer for **FTL: Multiverse** (with support for **The Renegade Collection**).

[![Platform: Windows](https://img.shields.io/badge/Platform-Windows%20x64-0078D6?style=for-the-badge&logo=windows&logoColor=white)](#download--first-run-setup)
[![Compatibility](https://img.shields.io/badge/FTL%3A%20Multiverse-5.5%20%2B%20TRC%202.6-5CE1E6?style=for-the-badge)](#what-it-does)
[![License: MIT](https://img.shields.io/badge/License-MIT-52E575?style=for-the-badge)](LICENSE)

</div>

> [!NOTE]
> **Unofficial Fan Project (Provided As-Is):** I originally put this together casually with AI assistance for my own personal use, and since it turned out pretty handy I figured I'd share it in case other FTL: Multiverse players want to use it too. It probably won't be actively developed or maintained, so feel free to use it as-is or fork it if you want to tweak anything. It is currently fully functional and up-to-date with Multiverse 5.5.X as of 11/20/2026.

---

## Why I Made This

I love FTL: Multiverse and have accidentally lost my save progress more than once after reformatting a PC or moving to a new machine. As much as I enjoy playing through the early game, sometimes I just want to get back some of the ships, quests, and boons I had already earned without starting completely from scratch.

I know a lot of this can be done with the in-game console, but looking up internal IDs and typing commands always felt overwhelming and hard to wrap my head around. I wanted a simple visual way to browse the hangar, restore my unlocks, and back up my saves, so I built this app.

---

## Download & First-Run Setup

1. Download **`FTLMultiverseSaveEditor-v2.1.1-win64.zip`** from the **[Releases](../../releases)** page and unzip it wherever you like.
2. Run **`FTLMultiverseSaveEditor.exe`**. No extra runtimes or installers are needed.
3. On first launch, the app will look for your FTL: Multiverse `mods` folder so it can pull ship sprites, icons, and unlock info directly from your own installed mod files (works both with and without The Renegade Collection).
   - If it doesn't detect your install automatically, click **Browse for FTL / Mods Folder...** and select either your FTL folder or its `mods` subfolder. Common locations on Windows include:
     - **Steam (default):** `C:\Program Files (x86)\Steam\steamapps\common\FTL Faster Than Light\mods`
     - **Steam (secondary drive):** `D:\SteamLibrary\steamapps\common\FTL Faster Than Light\mods`
     - **GOG Galaxy:** `C:\Program Files (x86)\GOG Galaxy\Games\FTL Advanced Edition\mods`
     - **Epic Games:** `C:\Program Files\Epic Games\FTLFasterThanLight\mods`
4. Click **Extract Assets & Launch Trainer** and you're ready to go.

> [!NOTE]
> **Windows SmartScreen / Unsigned App Note:** Because this is a free, unsigned indie tool, Windows SmartScreen may show a warning the first time you run a freshly downloaded release. Release binaries are compiled directly from this public repository using GitHub Actions (you can inspect the workflow and verify `SHA256SUMS.txt` on every release), or you can build it yourself from source with `cargo build --release`.

### Why does it ask for your `mods` folder on first launch?
No game sprites, mod archives, or in-game text are included in this repo or release download. The app reads them locally from your own copy of FTL: Multiverse once and caches them next to the `.exe`.

---

## What It Does

- **Ship List & Hangar (18 Pages):** Browse all 18 Multiverse (+ TRC) hangar pages in the familiar 5x2 layout. Toggle individual Type A, B, and C cruisers, flip victory ribbons and quest badges, jump between prerequisite ships, search or filter by unlock status, or unlock whole pages/categories at once (with confirmation prompts and Undo).
- **Questlines & Event Unlocker:** Search and filter 300+ ship unlock quests, story events, and boss encounters. Mark quests you've beaten to grant their ships, achievements, and any newly satisfied collection unlocks in one step.
- **Renegades & Judges' Boons:** Toggle all 16 achievement and boon sections (276 items total), including Renegades, Loot Transports, and all 60 Judges' Boons.
- **Career Stats & High Scores:** Edit lifetime stats, Crew Hall of Fame records, Global Top Scores, and Per-Ship High Scores, or add new high score entries.
- **Active Run Trainer (`hs_mv_continue.sav`):** Edit an ongoing run's ship name, difficulty, hull HP, scrap, fuel, missiles, drone parts, reactor power, and crew members (names, HP, skills, and mastery stars), with quick buttons like `+500 Scrap`, `Full Hull`, `Heal All Crew`, and `Max All Crew Skills`.
- **Presets, JSON Snapshots & Backups:** Includes 6 quick progression presets, JSON export/import (merge or replace), adjustable UI scaling (`80%` to `130%`), and automatic timestamped save backups.

## Screenshots

### 18-Page Hangar & Ship Inspector
![18-Page Ship Hangar and Inspector](docs/Screenshot-Hangar.png)

### Questlines & Event Completion Unlocker
![Questlines and Event Completion Rewards](docs/Screenshot-Quests.png)

### Safety Features
- Keeps up to **100 automatic backups** for both `hs_mv_prof.sav` and `hs_mv_continue.sav`, with an in-app backup browser to restore any earlier copy in one click.
- Warns you before saving if the game modified your save file on disk while the editor was open.
- Verifies every written save file before replacing your real save, and keeps a 30-step **Undo Last** history in memory before you save.

### Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `←` / `→` | Previous / Next Hangar page |
| `Ctrl + Z` | Undo last edit |
| `Ctrl + S` | Backup & Save active profile (or active run on Tab 5) |
| `Ctrl + =` / `Ctrl + -` / `Ctrl + 0` | Increase / decrease / reset UI scale (`100%`) |
| `Esc` | Close open popups |

---

## Building from Source

If you prefer to build it yourself, install [Rust](https://rustup.rs/) and run:

```powershell
cargo test
cargo build --release
```

---

## Credits & Attributions

- **FTL: Faster Than Light** by **[Subset Games](https://subsetgames.com/)**.
- **FTL: Multiverse** by the **FTL: Multiverse Development Team** and community contributors.
- **The Renegade Collection (TRC)** by the **TRC Mod Authors**.
- **FTL: Hyperspace** by the **[FTL: Hyperspace Team](https://github.com/FTL-Hyperspace/FTL-Hyperspace)**.
- Built using open-source Rust libraries including [`eframe` / `egui`](https://github.com/emilk/egui), [`image`](https://github.com/image-rs/image), [`rfd`](https://github.com/PolyMeilex/rfd), [`serde`](https://github.com/serde-rs/serde), [`indexmap`](https://github.com/indexmap-rs/indexmap), [`chrono`](https://github.com/chronotope/chrono), [`zip`](https://github.com/zip-rs/zip2), and [`regex`](https://github.com/rust-lang/regex).

---

## License & Disclaimer

- Released under the **[MIT License](LICENSE)** and provided as-is, with no guarantee of ongoing updates or support.
- This is an unofficial, non-commercial fan project and is not affiliated with or endorsed by Subset Games, the FTL: Multiverse team, the TRC authors, or the FTL: Hyperspace team.
- No copyrighted game files, mod archives, sprites, or in-game text are bundled here. You need your own copy of FTL: Faster Than Light and FTL: Multiverse installed locally.
