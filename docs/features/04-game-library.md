# 04 — Game library

Finds installed games so that HDR can follow them without configuration.

## Scope
- Steam, Epic, GOG, Xbox, Ubisoft Connect, EA app, Rockstar, Battle.net, Riot Games, HoYoPlay, Amazon Games, itch.io, Heroic Games Launcher.
- The Xbox Game Bar's list of games, for games that no launcher lists.
- Manual addition by executable. Per-game mode, start delay and hold time.

## Notes
- Parsers (VDF, ACF, Epic manifests) contain no Windows code and are tested on Linux with sample files. Locating the files is in `huedra-win`.

## Done when
Every source lists its installed games on this PC in under 200 ms.

## Result (2026-10-31) — phase 3
Code: `crates/huedra-core/src/library/{mod,vdf,steam,epic,xbox,registry}.rs` (parsers and matching, tested on Linux), `crates/huedra-win/src/{stores,registry}.rs` (locating files and keys), `crates/huedra/src/games.rs` (`huedra games`).
- Steam: `SteamPath` (HKCU) or `InstallPath` (HKLM), `libraryfolders.vdf` (current and old format), `appmanifest_*.acf` with the "installed" state flag; Steamworks Common Redistributables are skipped.
- Epic: `%ProgramData%\Epic\EpicGamesLauncher\Data\Manifests\*.item`; incomplete installs and non-game apps (by `AppCategories`) are skipped.
- GOG, Ubisoft Connect, EA app, Rockstar: their `HKLM\SOFTWARE\WOW6432Node` keys; Ubisoft entries without a folder and Rockstar launcher keys are skipped.
- Xbox: each drive's `.GamingRoot` (header `RGBX`, count, UTF-16 folder names), then `Content\MicrosoftGame.config` for the display name and program.
- Games whose folder no longer exists are dropped. A running program matches the game with the exact program path, otherwise the deepest install folder containing it; uninstallers, crash reporters and redistributable installers never match.
- The tray scans at start and on reload; games added by hand come first and win over a store entry with the same id.

Verified on this PC: `huedra games` lists 22 games (20 Steam across two libraries, 2 Xbox) plus one added by hand, in 67 ms on the first run and 2 ms when cached by Windows; the tray recognized Dispatch (Steam) as a running game.
Not verified: Epic, GOG, EA and Rockstar (none installed here; covered by parser tests with sample data); Ubisoft entries here have no folder and are skipped as designed.

Status: done.

## Result (2026-11-03) — more sources
Code: `crates/huedra-core/src/library/{registry,amazon,itch,heroic,gamebar,mod}.rs` (parsers, tested on Linux), `crates/huedra-win/src/{stores,sqlite}.rs` (locating keys and files, SQLite queries), `crates/huedra-ui/src/app.rs` (a filter per source), `crates/huedra/src/games.rs`.
- Battle.net: uninstall entries (HKLM, both views) whose uninstaller is Battle.net's with `--uid=<product>`; the id is the product. The Battle.net app, test realms (`… Test`, `PTR`) and betas are skipped.
- Riot Games: the current user's uninstall entries `Riot Game <product>.<patchline>`; only `live` (no PBE), not the Riot Client. League of Legends counts only from its `Game` folder, so its client, open between matches, does not turn HDR on.
- HoYoPlay: `HKCU\Software\Cognosphere\HYP\1_0\<game>` and `HKCU\Software\miHoYo\HYP\1_0\<game>` (`GameInstallPath`, empty when not installed); known codes get their titles (`hk4e` Genshin Impact, `hkrpg` Honkai: Star Rail, `nap` Zenless Zone Zero, `bh3` Honkai Impact 3rd), others the folder name.
- Amazon Games: `%LocalAppData%\Amazon Games\Data\Games\Sql\GameInstallInfo.sqlite`, table `DbSet` (`Installed = 1`); the program from each folder's `fuel.json` (`Main` › `Command`).
- itch.io: `%AppData%\itch\db\butler.db`, `caves` joined with `games`, only `classification = game`; folder and program from the install's `verdict` (`basePath`, first `windows` candidate that is not a helper).
- SQLite is read through `winsqlite3.dll`, part of Windows 10 and 11, loaded from System32 only (`LOAD_LIBRARY_SEARCH_SYSTEM32`) and only when the file exists; opened read-only with a 500 ms busy timeout. No dependency and no DLL shipped.
- Heroic: `%AppData%\heroic\legendaryConfig\legendary\installed.json` (Epic), `gog_store\installed.json` with each folder's `goggame-<id>.info` (title, primary play task), `nile_config\nile\installed.json` with `fuel.json` (Amazon; title from the folder). Add-ons and non-Windows builds are skipped. Ids `heroic:epic-…`, `heroic:gog-…`, `heroic:amazon-…`.
- Game Bar: `HKCU\System\GameConfigStore\Children\*` (`MatchedExeFullPath`), last. Named after the first folder above the program that is not generic (`Binaries`, `Win64`, `Versions\version-…`, `current`, `_retail_`…); that folder is the install folder. Left out: programs that no longer exist, programs inside a game already found, launchers and runtimes (`javaw`, `LeagueClientUx`, store apps), helpers, programs under the Windows folder or a `Temp` folder, and programs with no folder of their own. A Game Bar entry for a program added by hand is dropped (`library::without_repeats`).
- Xbox app games were already read from each drive's `.GamingRoot`, which covers custom install folders.
- Epic: the manifest folder is now taken from the launcher's `AppDataPath` (`HKLM\SOFTWARE\WOW6432Node\Epic Games\EpicGamesLauncher`) when it exists, otherwise the default under `%ProgramData%`.

Verified on this PC: `huedra games` (build of this change) lists 30 games in 93 ms: the 22 from before, VALORANT, League of Legends (its `Game` folder) and Teamfight Tactics from Riot (the League PBE and the Riot Client left out), Genshin Impact and Zenless Zone Zero from HoYoPlay (Honkai: Star Rail, listed but not installed, left out), and Roblox, osu!lazer (`osulazer`) and mGBA from the Game Bar. Steam, Riot and Xbox games that the Game Bar also lists were not repeated. The Battle.net app's own entry was left out (no Battle.net games installed). Defender found no threats in the exe.
Epic: with Undying installed through the Epic Games Launcher, `huedra games` lists it as an Epic game (`C:\Program Files\Epic Games\Undying`, program `Undying.exe` from its manifest); 31 games in 14 ms.
Verified by the owner on this PC (2026-11-03): tested the build of this change and reported that it works.
Not verified: Battle.net games, Amazon Games, itch.io and Heroic (not installed here; covered by parser tests with sample data in the documented formats); the SQLite reader against a real database.

## Result (2026-11-07) — games added by hand match only their program
Code: `Library::find` and `is_windows_folder` in `crates/huedra-core/src/library/mod.rs`; tests `finds_by_folder_and_exe`, `windows_programs_never_match_by_folder`.
- Owner's report: Character Map (a test game added by hand from `C:\Windows\System32`) showed as running and turned HDR on when Windows Settings was opened, though Character Map never ran. A game added by hand counted every program in its folder, so a Windows helper started by Settings from System32 was taken for it. The same would happen for a game added from Downloads or the desktop.
- Now a game added by hand matches only its own program. Store games still match any program in their install folder (those folders are theirs alone), but nothing inside the Windows folder matches by folder. A launcher that starts another program is still followed by the tracker.

Verified: unit tests (the program itself still matches; another program beside it, a Windows helper and the Windows folder do not); CI green.
Not verified: on this PC with Windows Settings opened against the test copy's Character Map entry.

## Result (2026-11-14) — Auto HDR per game
Code: `crates/huedra-core/src/autohdr.rs`, `gpu_preferences` and `set_gpu_preferences` in `crates/huedra-win/src/registry.rs`, `note_program`, `sync_auto_hdr` and `set_auto_hdr` in `crates/huedra/src/app.rs`, the Auto HDR dropdown on a game's page in `crates/huedra-ui/ui/pages.slint`.
- A game's page has **Auto HDR**: As set in Windows (default), On, Off (`auto_hdr` in the game's `[[game]]` entry). Windows keeps the per-program choice in `HKCU\Software\Microsoft\DirectX\UserGpuPreferences`, a string value named after the program's full path holding `Name=value;` pairs. The values were taken from Windows Settings › System › Display › Graphics on this PC (build 26300) by turning a program's Auto HDR switch on and off: `AutoHDREnable=4147` for on, `AutoHDREnable=48` for off. The global switch writes `AutoHDREnable=1` or `0` into `DirectXUserGlobalSettings`, which Huedra never touches. The per-program switch shows in Windows Settings only while HDR is on.
- Huedra changes only the `AutoHDREnable` pair and keeps the program's other pairs (`AppStatus`, `SwapEffectUpgradeEnable`…) in place; a value with nothing else left is deleted.
- Which programs: a game added by hand gets it at once on its program. Store games name only a folder, so the tray sets it on each of the game's programs it sees running (it applies from the next start, since Windows reads it when the game starts) and remembers them in `programs`. Choosing As set in Windows takes Huedra's pair off those programs and forgets them; a value set in Windows Settings for a program Huedra never touched stays as it is.

Verified on this PC (portable test copy, a copy of Notepad added by hand as "Auto HDR test"): with `auto_hdr = "on"` the tray's start wrote `AutoHDREnable=4147;` and remembered the program; on the game's page Down chose Off (`AutoHDREnable=48;`), Up twice chose As set in Windows (value deleted, `programs` emptied); the log named the game and the program. Unit tests cover keeping the other pairs.
Not verified: a store game's program being picked up while it runs (the same `set_auto_hdr`, reached from `note_program`); that Windows then applies Auto HDR in a DirectX 11 or 12 game (no SDR game was started).

## Result (2026-11-14) — Auto HDR tried with a real game
- With `auto_hdr = "on"` for Hollow Knight (Steam, DirectX 11), the tray wrote `AutoHDREnable=4147;AppStatus=4;` at start, and choosing As set in Windows afterwards put back exactly `AppStatus=4;`. The game ran with HDR on its display.
- Whether Windows then applied Auto HDR to it is still open. No Auto HDR notice appeared, and the Game Bar Display widget shows only Windows' global Auto HDR switch, which is off on this PC, not the per-game state. The objective check (Microsoft's Auto HDR split-screen debug value under HKLM) was not run, at the owner's choice. If per-game On needs the global switch, the game page should say so.

## Result (2026-11-14) — Auto HDR picked up from a store game
Verified on this PC: Hollow Knight (Steam) set to Auto HDR On with no program remembered yet, started through `steam://rungameid`. When its program came to the front the tray wrote `AutoHDREnable=4147;AppStatus=4;` and saved the program in `programs` ("Auto HDR for Hollow Knight (hollow_knight.exe): on."). Choosing As set in Windows afterwards restored `AppStatus=4;` and emptied `programs`.

## Result (2026-11-16) — Auto HDR and RTX HDR off by default, RTX HDR per game
Code: `crates/huedra-core/src/{autohdr,graphics,config}.rs`, `crates/huedra-win/src/nvapi.rs`, `note_program`, `sync_graphics` and `sync_rtx_hdr` in `crates/huedra/src/app.rs`, `restore_graphics` in `crates/huedra/src/launch.rs`, the two switches in a game's details and in Settings (`pages.slint`).
- Auto HDR is a switch, per game and as a default under **Settings › Auto HDR, RTX HDR and HDR mods** (`[general] auto_hdr`, default `false`). A game's `auto_hdr` keeps the 1.2 names: `windows` (now "follow the default"), `on`, `off`. A 1.2.1 game on "As set in Windows" therefore follows the default and gets Off. The tray writes the wanted value for every program it knows (`programs` of each game, plus a hand-added game's own program), not only for games with their own choice.
- NVIDIA RTX HDR per game, the same way (`[general] rtx_hdr`, a game's `rtx_hdr = true|false` only when it differs). It is the driver setting `0x00DD48FB` (0 off, 1 on) in the program's DRS profile, reached through `nvapi64.dll` loaded at run time (`nvapi_QueryInterface`), so non-NVIDIA PCs only see the switch disabled ("Needs an NVIDIA graphics card and driver."). Drivers from R610 on refuse that setting through the documented `NvAPI_DRS_SetSetting`/`GetSetting` (-160, setting not found); Huedra uses the newer interface ids `0x8A2CF5F5`/`0xEA99498D` when the driver has them. A program that is in no driver profile gets a profile of Huedra's own, "<game> (Huedra)", so it never takes a game's own name.
- Before Huedra first changes a program it records the old value in `graphics.toml` (local folder). `huedra uninstall` puts back each Auto HDR value, deletes Huedra's own NVIDIA profiles and restores the others, then deletes the file.
- A game with an HDR mod (installed by Huedra or found, see 16) keeps both off; the switches are locked.
- The tray caches what it applied for RTX HDR (`rtx_applied`) so the driver database is written only on a change.

Verified on this PC (NVIDIA driver 616.92, portable test copies and stand-in programs): default off wrote `AutoHDREnable=48;` and recorded the old values; per-game and default switches on and off; RTX HDR on and off read back from the driver's profile database; a game with a mod forced both off; `huedra uninstall` restored the Auto HDR values and deleted the "(Huedra)" profiles.
Not verified: AMD or Intel graphics (the switch is disabled there by design); whether the driver applies RTX HDR in a running game (the NVIDIA app overlay was not checked).

## Result (2026-11-24) — emulators
Code: `crates/huedra-core/src/library/emulators.rs` (the list, uninstall entries, `dedupe`; tests `uninstall_entries_name_the_emulator_and_folder`, `other_programs_are_not_emulators`, `games_have_stable_ids`, `dedupe_keeps_one_and_skips_store_copies`, `keys_are_unique_and_lowercase`), `Store::Emulator` in `library/mod.rs`, `emulator_games` in `crates/huedra-win/src/stores.rs`, the store chip and `has_wiki_page` in `crates/huedra-ui/src/app.rs`.
- RetroArch, Dolphin, PCSX2, RPCS3, PPSSPP, DuckStation, Cemu, Xenia Canary, Ryujinx, shadPS4 and xemu, as `emulator:<key>` under **Emulators**. Found from uninstall entries whose `DisplayName` is the emulator's name, alone or followed by a version (`InstallLocation`, else the uninstaller's folder); from Scoop (`%SCOOP%` or `%USERPROFILE%\scoop`, `apps\<key>\current`); and from the installers' folders (`C:\RetroArch-Win64`, `Program Files\<name>`). Each only where one of its programs exists.
- A Scoop emulator's folder is `apps\<key>`, which holds every version beside `current`, so the program counts as it whichever path it runs from.
- One entry per emulator; one in the folder of a game another store lists (RetroArch from Steam) is left out.
- Like games added by hand, emulators get no PCGamingWiki lookup, and unlike them no HDR mod either: their name says nothing about the game they run.

Verified: unit tests in CI; on this PC `huedra games` with `SCOOP` pointing at a stand-in Scoop folder (`apps\retroarch\current\retroarch.exe`, `apps\pcsx2\current\pcsx2-qt.exe`) listed RetroArch and PCSX2 under Emulators with their `apps\<key>` folders, and none without it (no emulator is installed here).
Not verified: a real emulator, installed by its installer or by Scoop, running and turning HDR on; RetroArch from Steam next to a standalone copy.

## Result (2026-12-19) — choose the games that use HDR (#57)
Code: `crates/huedra-ui/src/app.rs` (`resolved`, `views`, `passes`, `stores_with_games`, `show_games`, `detail_of`, `needs_hdr`, `on_reset_own_settings`, `wiki_suggestion`), `crates/huedra-ui/ui/pages.slint` (`ViewTabs`, `HdrSupport`, `HdrLegend`, `CoverChip`, the list's **HDR support** and **HDR behavior** columns), `crates/huedra-ui/ui/app.slint` (the reset dialog), `crates/huedra/src/games.rs`, `crates/huedra/src/app.rs`.
- **Settings › Choose the games that use HDR** (and **Include games that support HDR**) decides what games without their own setting do; see 10 for the order.
- The Games page: tabs **All**, **Supports HDR**, **HDR enabled**, **Own setting**, **Suggestions**, **HDR mods** with counts, and a store menu (**All stores**, then each store with games, "Name (n)"); counts follow the store. **Own setting** offers **Use the default for all** behind a confirmation. The list shows **HDR support** (icon and name) and **HDR behavior** (**Enabled**, **Not managed**, **Game managed**; semibold when the game's own).
- A game's details start the drop-down with **Default (…)**, naming what the default gives the game. Suggestions are shown where they differ from what the game does now; with Auto HDR or RTX HDR on, **Leave HDR alone** is never suggested.
- Turning Auto HDR or RTX HDR on for a game, or installing an HDR mod, sets the game to Turn HDR on when it would not, with a note under the setting. **Never use HDR for** in the tray writes Leave HDR alone.
- `huedra games` prints each game's resolved choice with "(default)" when it follows the default.

Verified on this PC: the sample build on a hidden desktop, dark and light (tabs, counts, store menu with keyboard, legend, cover grid chips, **Default (Leave HDR alone)**, choosing Turn HDR on and Default again and the file after each, **Use it**, **Apply all 7** in chosen mode, **Use the default for all** with its dialog (Tab stays on its two buttons, Escape cancels), Auto HDR on → Turn HDR on with the note, the Steam switch grayed out for a game that leaves HDR alone). The tray with a portable copy and a stand-in program: `all` → HDR wanted, `chosen` → not, own Turn HDR on under `chosen` → wanted, own Leave HDR alone and Let the game switch HDR under `all` → not. The settings window of that copy on the owner's 30 games. Build green on the build server (fmt, clippy for Linux, Windows and the sample build, cargo deny, 215 core tests, docs, release 12,795,392 bytes), Defender scan clean.
2026-12-20, the final build: the same matrix again, plus `chosen-and-supported` with PCGamingWiki's HDR → wanted, without it or with **Game information and icons** off → not; then real switches on an HDR display (the LG; the main display again refused with error 31 and dropped off the desktop, also under 1.3.1, so not this change): `all` → HDR on in 732 ms and off 10 s after the game's follow window, `chosen` → stays SDR, own Turn HDR on under `chosen` → on in 1,034 ms and off 10 s after the game ended; `toggle`, `mode hdr`/`sdr`, `pause`/`resume`; and the settings window writing `games_hdr` (`all`, `chosen`, `chosen-and-supported`) from its two switches.
Not verified: installing a real HDR mod (the sample cannot install, and the owner's games were not modded); **Never use HDR for** from the tray menu.
