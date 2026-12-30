# Changelog

Changes that matter to people using Huedra (not the project's own build and workflow changes). Versions follow `MAJOR.MINOR.PATCH`; the updater installs only versions newer than the running one.

## 1.4.1 — 2026-12-30

### Fixed
- **Overwatch** no longer shows **No HDR** ([#62](https://github.com/apixelsnet/huedra/issues/62)). PCGamingWiki keeps the retired 2016 game under that name, and Huedra took its page; it now reads the page of the current game, which supports HDR.
- Game information no longer comes from another game with a similar name: Counter-Strike 2 was read as Counter-Strike Online 2, and League of Legends as Song of Nunu, so their anti-cheat was missed too. Huedra now picks the page that lists the game's Steam ID, or that has the game's title (the newest game, when several share it). A Steam game that PCGamingWiki has no page for says so instead of showing another game's details. Saved results are looked up again the next time the settings window opens.

## 1.4.0 — 2026-12-20

### Added
- **Peak brightness in the game**: a game's details on the **Games** page, under **Display**, give the number to enter in the game's own peak brightness setting: the most your display shows, as Windows reports it in HDR (the number games read).
- **Get the Windows HDR Calibration app**: on the **Displays** page, an HDR display without an HDR color profile links to Microsoft's free calibration app, which tells Windows and games how bright the display really gets.
- **HDR mod updates**: once a day Huedra checks whether a mod it installed has a newer version. The game's **HDR mod** section then shows **Update available** and **Update**, which swaps the old version for the new one and keeps the mod's settings.
- **Back up and restore settings** under **Settings › Advanced**: save every setting, with each game's own, to a file, and load it again, for example on a new PC.
- **When I press Play in the Xbox app**: like the Steam switch, HDR turns on as soon as the Xbox app starts a game, a few seconds before the game's own program, for games that check HDR only while they start (reported for Forza Horizon 5). On by default for every Xbox app game set to **Turn HDR on**; switch it off in the game's details under **Turn HDR on before the game starts**.
- **Choose the games that use HDR** in **Settings**, for large libraries and for keeping a wide-gamut display in SDR ([#57](https://github.com/apixelsnet/huedra/issues/57)). Off by default, so every game still turns HDR on. Turned on, only the games you set to **Turn HDR on** switch HDR, from the next time each game starts; **Include games that support HDR** under it adds every game PCGamingWiki lists with HDR, and games with an HDR mod, from the game information Huedra has already saved. A game's own setting always wins; **Default (…)** in its details goes back to following the toggle. With the toggle on, **Apply all** under **Suggestions** opts in every game listed with HDR at once.
- **HDR enabled** and **Use the default for all** on the **Games** page: one view lists exactly the games that will turn HDR on, and the other makes every game with its own HDR setting follow the default again.
- **Emulators**: RetroArch, Dolphin, PCSX2, RPCS3, PPSSPP, DuckStation, Cemu, Xenia Canary, Ryujinx, shadPS4 and xemu are listed on the **Games** page under **Emulators**, so they get HDR settings of their own.

### Changed
- The **Games** page has a plainer look: the filters are tabs (**All**, **Supports HDR**, **HDR enabled**, **Own setting**, **Suggestions**, **HDR mods**) with a store menu beside them, so a view and a store can be combined; on a narrow window a **Show** menu takes the tabs' place. The list's **HDR behavior** column says what each game does (**Enabled**, **Not managed** or **Game managed**), in bold when it is the game's own setting, and **HDR support** is an icon with its name; an info button shows what the icons mean. The rounded labels and the violet marks are gone, and the Status card and History use the same HDR icon.
- Files from earlier versions keep working: games saved as **Turn HDR on** only because it was the default now follow the default (which still turns HDR on), and going back to an earlier version keeps working too.
- Turning on Windows Auto HDR or NVIDIA RTX HDR for a game, or installing an HDR mod for it, also sets the game to **Turn HDR on** when it would not turn HDR on, since they show HDR only while Windows is in HDR. **When I press Play in Steam** and **When I press Play in the Xbox app** are grayed out for games that don't turn HDR on.
- `huedra games` shows what each game does with HDR, marked "(default)" when it follows the default.
- The settings window reads the displays' peak brightness only when the displays change, instead of every second.
- The log says how long Windows took to report a game coming to the front, beside how long Huedra took to ask for the switch.
- HDR mod downloads must end where Huedra expects them: on GitHub, a GitHub Pages site, reshade.me, or the RenoDX project's site. A download that a redirect sends anywhere else is refused before anything is unpacked.
- Less text in the window: what a setting does now shows when you rest the pointer on it, on every page, in the game details and on each mode of the Status page. Every setting has an icon. The line under a setting's name only shows what you need at once, such as when updates were last checked or why a switch is unavailable. Screen readers still read every explanation.
- HDR turns on sooner the first time a game runs: Huedra now asks for the switch before it writes the game's Auto HDR and RTX HDR values, which took about 170 ms with an NVIDIA driver.

## 1.3.1 — 2026-11-18

### Changed
- On Windows 11 22H2 and later the desktop's tint now shows through the cards, setting rows, buttons and text boxes as well, with Windows' own see-through colors, so the window looks like Windows' Settings. The Status card has a banner of glowing waves across its top: gray in SDR, in color while HDR is on, and on a display in HDR mode drawn in real HDR, brighter and more colorful than the rest of the window. The card keeps the same shape in SDR and HDR, and its color chart reacts when you point at it or click it.

## 1.3.0 — 2026-11-16

### Added
- **HDR mods**: games with a [RenoDX](https://github.com/clshortfuse/renodx) or [Luma](https://github.com/Filoppi/Luma-Framework) HDR mod are marked **Mod available** in the cover grid and listed by the new **HDR mods** filter. A game's **HDR mod** section installs the mod with **Install**: Huedra downloads it (and ReShade, for RenoDX) and puts it next to the game's program, which it finds in the game's folder, so the game usually doesn't have to run first. A dialog lists every change before anything is copied. **Remove** deletes the files Huedra added and puts back the ones it replaced. Mods listed only on a page get a link to it. `huedra uninstall` removes every mod Huedra installed.
- Before the first mod install, a notice explains the risks. Huedra won't install a mod in a game that PCGamingWiki lists with anti-cheat, and warns about games with online play.
- RenoDX and Luma mods installed by hand are recognized, and Auto HDR and RTX HDR stay off for those games too. **Remove** takes them out as well, after listing every file: the add-on, Luma's folder, and ReShade with its settings and shaders unless other add-ons use it. A copy of everything removed is kept in Huedra's folder.
- **NVIDIA RTX HDR per game**: a switch in a game's details, and a default for every game under **Settings › Auto HDR, RTX HDR and HDR mods**. Huedra sets it in the game's NVIDIA driver profile, or in a profile of its own named "*game* (Huedra)". Unavailable without an NVIDIA graphics card.
- **Settings › Auto HDR, RTX HDR and HDR mods**: defaults for Windows Auto HDR and NVIDIA RTX HDR, and **Look for HDR mods** (on by default).

### Changed
- **Windows Auto HDR is a switch** instead of a list, and it is **off unless you turn it on**, for every game. Games set to **As set in Windows** follow the new default, so Huedra turns Auto HDR off for their programs. It records what each program had before, and `huedra uninstall` puts it back.
- Auto HDR and RTX HDR are off and locked for games with an HDR mod.
- A game with an HDR mod gets no PCGamingWiki suggestion, since PCGamingWiki describes the game without the mod.
- The window follows Windows 11's own look more closely: neutral colors with Windows' blue for the main action and switches, setting rows in a game's details grouped under **HDR**, **HDR mod**, **Display**, **Turn HDR on before the game starts** and **About**, and Windows' message bars.

### Fixed
- Long text in a game's details and in message bars no longer runs past its border when the window is narrow.

## 1.2.1 — 2026-11-14

### Added
- **Choose your keyboard shortcuts** under **Settings › Keyboard shortcuts**: type the keys for turning HDR on or off, changing the mode and pausing, for example `Ctrl+Alt+H`, or leave a box empty to turn that shortcut off. The section says when another program already uses the keys.
- **Auto HDR per game**: a game's page under **Games** chooses whether Windows Auto HDR turns the game's SDR picture into HDR (**On**, **Off**, or **As set in Windows**). Huedra sets it for the game's program (a store game's from the first time Huedra sees it run), and it applies from the game's next start. The program's other graphics settings in Windows stay as they are.
- **Keep HDR off on battery power** under **Settings**, for laptops: while the PC runs on battery, games and video don't turn HDR on, and HDR Huedra turned on goes off. Off by default; Always HDR still applies.
- **SDR content brightness** on the **Displays** page: while a display is in HDR, set how bright the desktop and SDR apps look (80 to 480 nits), as in Windows Settings. `huedra hdr brightness [nits]` does the same from the command line.
- **Resolution and refresh rate per game** on a game's page: while the game runs, the display it's on uses the mode you choose, set after HDR has turned on. When HDR leaves too little bandwidth for the refresh rate, the fastest one the display offers then is used. Windows' own mode comes back when the game closes. A game that sets its own refresh rate in full screen keeps its own.
- **Pause for as long as you need**: the tray menu's **Pause automatic switching** offers 15 minutes, 30 minutes, 1 hour, 2 hours or 4 hours.
- **Color profiles** on a game's page under **Games**: an ICC profile for SDR and one for HDR. While the game runs, the display it's on uses them; the earlier profiles come back when it closes, when Huedra quits, or on the next start after a crash. The HDR list offers only profiles Windows applies in HDR, such as the ones the Windows HDR Calibration app makes.

### Changed
- Huedra stays responsive while a display switches: the menu, the quick panel, the shortcuts and `huedra` commands answer at once instead of waiting for Windows, which takes about a second per display and several seconds when a display refuses. Several displays now switch together instead of one after another. The log says how long each switch took.

### Fixed
- Huedra starts when Windows can't list the displays, as happened on a test PC while its monitor was in standby. Before, it stopped at once; now it waits for the displays, and HDR or display modes it left changed are still put back once they are listed.

## 1.2.0 — 2026-11-07

### Added
- **Status** is a dashboard: **Now running** names the game or player that holds HDR, with a link to its settings; **Displays** shows each display's state and whether Huedra controls it; **Pause** sits in the **Mode** card with the shortcuts as key labels; **Recent changes** are grouped by day, with the latest five shown first.
- **Games** says more: an **HDR support** column from PCGamingWiki, the setting reads **Default** unless a game has its own, a violet marker where PCGamingWiki suggests another setting, and filters for **Supports HDR**, **Own setting** and **Suggestions**. A notice offers to review the suggestions or apply them all at once. A **cover grid** can replace the list (the buttons beside **Find new games**), with the portrait art Steam keeps on your PC for Steam games.
- A quick panel opens from the tray icon with a left click: the state, the mode, a switch per display, Pause and **Never use HDR for** the game running, without opening the window. Long names slide into view when pointed at. The right button keeps the menu.
- After updating, a one-time notice on **Status** says Huedra has a new look: a click on the tray icon opens the quick panel, and Settings is at the foot of the menu. **Show setup** opens the setup screens with your current settings. Closing it hides it for good.
- A short setup after the disclaimer on the first start: which displays Huedra controls, the games it found and whether to look up their HDR support on PCGamingWiki, and the mode. **Skip setup** keeps the defaults.
- A Windows notification when HDR didn't switch on a display after Huedra's retries (never for normal switches). **Settings › Notify me when HDR doesn't switch** turns it off.
- On Windows 11 22H2 and later the window takes the Mica tint of the desktop behind the navigation pane and the pages, as Windows' own apps do.
- One kind of notice for everything the window has to tell: Huedra not running, a switch that failed, and a new version (**See what's new**).

### Changed
- **Always SDR** turns HDR off on every display Huedra controls when you choose it or when Huedra starts in it, also where HDR was turned on outside Huedra. HDR you switch on in Windows afterward stays on.
- **General** is now **Settings**, pinned at the foot of the navigation pane, as in Windows 11's own apps. `huedra settings settings` opens it; `huedra settings general` still works. Timing, keyboard shortcuts, the advanced settings and About fold into sections that sum up their values.
- **Managed** is now the switch **Let Huedra control HDR**, and each display says **Controlled by Huedra**, **Not controlled by Huedra** or **No HDR support**.
- Pages stop at 1000 pixels wide, so on a maximized window the switches stay close to their labels.

### Fixed
- A game added by hand counted every program in its folder, so a game added from System32, Downloads or the desktop could turn HDR on when another program from there ran (for example when Windows Settings opened). It now counts only its own program.

## 1.1.2 — 2026-11-04

### Changed
- **Turn HDR on when I press Play in Steam** is on by default for every Steam game set to **Turn HDR on**. Switch it off on a game's page to have HDR wait for the game's window again. With **Switch only the display with the game or video** on, the main display turns on first and HDR moves to the game's display once its window shows.
- Simpler wording throughout the window, the tray menu and Huedra's messages. Settings keep their place and their values; some have new names: a game's **Enable while running**, **Do not change** and **Game controls HDR** are now **Turn HDR on**, **Leave HDR alone** and **Let the game switch HDR**; **Delay before enabling HDR** is **Wait before turning HDR on**; **Scan again** is **Find new games**; **Turn HDR on when Steam starts the game** is **Turn HDR on when I press Play in Steam**; **Only the display showing the content** is **Switch only the display with the game or video**; **SDR video with RTX Video HDR** is **Regular video with RTX Video HDR**; **Words that mark HDR video** is **HDR words in file names**; **Record window titles in the log** is **Write tab and file names to the log**; **"Start with HDR" in the menu of programs** is **Add "Start with HDR" to the right-click menu**. The state reads **HDR on** or **HDR off** instead of SDR.

## 1.1.1 — 2026-11-04

### Added
- **Turn HDR on when Steam starts the game**, a switch on a Steam game's page under **Start with HDR**. HDR turns on as soon as Steam reports the game running, about a second after you choose **Play** and before the game's window shows, so games that check HDR only while they start (Battlefield 6 grayed out its HDR settings) see it on. Huedra only reads which game Steam reports as running and never touches the game, so it suits games with anti-cheat that refuse to start through the Steam launch option.

## 1.1.0 — 2026-11-03

### Added
- More games are found automatically: the libraries of **Battle.net**, **Riot Games** (VALORANT, League of Legends, Teamfight Tactics…), **HoYoPlay** (Genshin Impact, Honkai: Star Rail, Zenless Zone Zero…), **Amazon Games**, the **itch.io** app and **Heroic Games Launcher** (its Epic, GOG and Amazon games). The Games page has a filter for each. Riot's PBE and Battle.net's test realms and betas are left out, and for League of Legends only the game counts, not its client.
- Games that no launcher lists but that the Xbox Game Bar recognized while they ran (a standalone install, for example) appear under **Game Bar**, named after their folder. A program inside a game already listed is not added again.
- The Huedra browser extension is on the Chrome Web Store. **Get the extension** on the **Video players** page, under Browsers, opens its store page, for Chrome, Edge, Brave, Opera and Vivaldi. The setup guide now installs it from the store; Firefox still loads it from the release's extension zip.

### Changed
- Huedra's text uses US English spelling (color, gray, license).

## 1.0.2 — 2026-11-02

### Fixed
- Closing Huedra closes all of it. When the tray process ends for any reason (Exit in the tray menu, `huedra exit`, an update, or a crash), the Huedra window closes too instead of staying open with "Huedra is not running". A window opened while Huedra was not running still stays, so **Start Huedra** can be pressed.
- Only one Huedra window opens. Clicking the tray icon again while the window was still opening (right after signing in, for example) could open a second one, and Exit closed only one of them.
- Exit no longer closes a File Explorer window that is open on a folder named Huedra, and Open Huedra no longer brings such a window to the front instead of opening Huedra's.

## 1.0.1 — 2026-11-02

### Fixed
- `huedra exit` and `huedra uninstall` close the Huedra window too, as Exit in the tray menu does. Before, a window that was open stayed open with no Huedra running behind it.

### Changed
- Support for the project moved from Ko-fi to Buy Me a Coffee: **Buy me a coffee** under General › About and **Support Huedra on Buy Me a Coffee...** in the tray menu open https://buymeacoffee.com/pixelsthecoder.

## 1.0.0 — 2026-11-02

The first stable release. Every feature was tested end to end before it.

### Changed
- Huedra is no longer a beta: the disclaimer and the README no longer call it beta software, and the release is not marked Pre-release.

### Fixed
- `huedra launch` with a program that cannot be started (a wrong path, for example) no longer turns HDR on and off again; it reports the problem and exits with code 2, and HDR stays as it was.
- Setting a display to not managed under Displays while Huedra has HDR on there returns it to SDR. Before, it stayed in HDR until it was turned off by hand.
- General › Start with Windows shows whether this copy of Huedra starts with Windows. A second or portable copy showed the other copy's entry as its own, and turning the switch off there removed it.
- Screen readers name the HDR setting and the two times on a game's page under Games.

## 0.1.4 — 2026-11-02

### Fixed
- Check for updates and Download and install work when Huedra was started from Explorer. Before, both stopped at once with "The check did not succeed" and wrote nothing to the log. To get this version on 0.1.1 to 0.1.3, choose Install automatically under General › Updates, or run `huedra update` in a terminal.

## 0.1.3 — 2026-11-02

### Changed
- An update replaces the program and leaves no copy of the old version: `huedra.previous.exe` is deleted when the new version starts, and `huedra update --rollback` is gone. Settings are kept, as before.

## 0.1.2 — 2026-11-02

### Fixed
- Check for updates says that it is checking, and then what it found, under the buttons in General › About.
- Exit in the tray menu closes the Huedra window too.

## 0.1.1 — 2026-11-01

### Added
- A disclaimer on first start. Huedra does not run, and never changes HDR, until it is accepted; it can be read again under General › About.
- Check for updates and Install buttons under General › About.
- Links to star the project on GitHub and to support it on Ko-fi, under General › About. The tray menu has **Support Huedra on Ko-fi...** too.
- A user guide: `docs/USER-GUIDE.md`.
- The download includes `THIRD-PARTY-LICENSES.md`, the licenses of the libraries built into Huedra.
- General › Closing this window: keep Huedra running in the notification area (the default) or quit Huedra when the window is closed.
- Problem reports: after a crash, the next start offers to copy the details (versions, the crash and the last log lines, without your user name) to the clipboard. **Report a problem...** in the tray menu does the same at any time. Huedra sends nothing itself.
- The Status page shows a color chart of the BT.2020 and sRGB gamuts that fades into color when HDR turns on and back to gray when it turns off. The navigation pane shows the current state and its reason.
- An **Update available** dialog: when a new version is found it shows what is new, with a link to the full changelog, and installs it with **Download and install**. It never opens while a game or video is using HDR. The list of changes is signed like the update itself.
- Displays › Always HDR on the main display only, on by default: Always HDR mode and the Win+Alt+H shortcut turn HDR on only for the main display (the Windows primary display), so a second monitor stays in SDR. Turn it off to switch every managed display.

### Changed
- Starting Huedra opens its window, and starting it again while it runs brings the window to the front. At sign-in, Start with Windows still starts it in the notification area only (`huedra --background`).
- Updates now ask before installing by default, with the update dialog; Install automatically is still available under General › Updates.
- "Hold time" is now called "Keep HDR on after it ends", with a description of what it does, and the history says how long HDR stayed on.
- New icon: the visible color gamut with the BT.2020 triangle, in color while HDR is on and as a gray outline in SDR. Used for the program, the tray, the settings window and the browser extension. The settings window draws it as a vector image, sharp at any display scale, and shows it in the title bar.

## 0.1.0 — 2026-11-01

First release.

### HDR switching
- Turns HDR on for games and HDR video and back off afterwards, per display: only the display showing the content switches.
- Tray with Automatic, Always HDR and Always SDR modes, pause, keyboard shortcuts and a per-user command channel; the tray menu opens at once.
- `huedra` command line: switch HDR on a display, status, launch, update, uninstall. Retries and a recovery record if a switch fails part way.

### Games
- Reads the game libraries of Steam, Epic, GOG, Xbox, Ubisoft Connect, EA app and Rockstar, with PCGamingWiki information and game icons.
- Launch with HDR: `huedra launch`, a Steam launch option, desktop shortcuts and a "Start with HDR" menu entry.

### Video
- HDR video in local players (mpv, MPC-HC and others) by window title.
- Browser extension for YouTube (and an optional rule for streaming sites in full screen); see `extras/browser/CHANGELOG.md`.
- Aware of RTX Video HDR for SDR video in full screen.

### Settings and updates
- Settings window with Status, Games, Video players, Displays and General pages, usable with the keyboard alone; every control has a name for screen readers.
- Signed updates: a daily check (Install automatically, Ask before installing, or Off), `huedra update`, `--check`, `--from <folder>` and `--rollback`. A release is verified with minisign and SHA-256 before anything is replaced, and the previous version is kept.
- Starts with Windows (set up on first start); `huedra uninstall` removes every registry entry Huedra wrote.
- Timing lines in the log: start-up, game library scan, settings window and switch requests.

### About this release
- Beta: releases before 1.0.0 are pre-releases for testing.
- Licensed under the Apache License 2.0.
