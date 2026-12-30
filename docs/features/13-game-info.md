# 13 — Game information

HDR support and notes for each game, from PCGamingWiki.

## Scope
- Steam: `GET /api/appid.php?appid=N` (redirects to the page; by name when the wiki does not know the id), then `GET /w/api.php?action=parse&page=PAGE&prop=wikitext&format=json&formatversion=2`; read `|hdr`, `|hdr notes`, `|ray tracing`.
- Other stores: match by title through the wiki search. A game whose title leads to another game's page gets an entry in `KNOWN_PAGES`.
- Suggestions: `true` or `limited` gives "Enable while running"; `false` gives "Do not change"; `hackable` shows notes only. Never applied automatically.
- Enabled by default; can be turned off in Settings (General). The first-start notice and the README say what is sent.

## Notes
- The wiki Cargo query API refuses anonymous use (checked 2026-10-31).
- Runs only in the settings process. At most one request per second, a User-Agent naming Huedra, results cached 30 days in `gameinfo.toml` in the local app-data folder.
- Content is CC BY-NC-SA 3.0: shown with attribution and a link, only the fields used are stored, never redistributed.

## Done when
Every installed Steam game on this PC gets a result or a clear "not found", within the rate limit.

## Result (2026-10-31) — phase 3
Code: `crates/huedra-core/src/gameinfo.rs` (paths, parsing, markup cleaning, cache, suggestions), `crates/huedra-win/src/http.rs` (WinHTTP), `crates/huedra-ui/src/lookups.rs` (worker).
- Steam games: `/api/appid.php?appid=N`, following the redirect and reading the final address; others, or a Steam game without a page: `action=query&list=search` by title. Then `action=parse&prop=wikitext&redirects=1`, reading `|hdr`, `|hdr notes` and `|ray tracing`.
- Notes are cleaned of links (internal and external), templates (except `{{term|...}}`), references, emphasis and tags, and cut at 600 characters.
- One request per second at most, on a background thread of the settings process only; User-Agent `Huedra/<version> (...)`; responses over 4 MB are refused. Results, including "not found", are kept 30 days in `gameinfo.toml`; network failures are not stored and are retried next time.
- Suggestions: supported or limited gives "Enable while running", not supported gives "Do not change"; shown as a button, never applied automatically. Games added by hand are not looked up.

Verified on this PC: all 22 store games were looked up; 16 pages were found (for example Resident Evil 4 (2023): limited, with notes; Hades II: no HDR), 6 games show "Not found on PCGamingWiki".
Not verified: behavior behind a proxy; that the wiki's rate limits are never reached with very large libraries.


## Result (2026-10-31) — end-to-end pass
- The ray tracing field is shown in words and left out when the wiki does not say (`GameInfo::ray_tracing_label`, unit test `ray_tracing_in_plain_words`); the cache keeps the raw value.

Verified on this PC: Deadlock shows "Ray tracing: Not supported"; Cuphead (field unknown) shows no ray tracing line.

## Result (2026-10-31) — game icons
Code: `crates/huedra-core/src/icons.rs` (Discord list parsing and matching, the index, Steam's cached icon, finding a game's program), `crates/huedra-core/src/library/xbox.rs` (`logo_files`), `crates/huedra-win/src/shell.rs` (`program_icon`), `crates/huedra-win/src/stores.rs` (`steam_root`), `crates/huedra-ui/src/icons.rs` (worker).
- Each game gets an icon, from the first source that has one: Discord's public list of games (`discord.com/api/v9/applications/detectable`, no account; matched by Steam id, then program path, then exact name; icon from `cdn.discordapp.com` at 64 px), only while online lookups are on; the icon Steam keeps in `appcache\librarycache`; an Xbox game's package logo named in `MicrosoftGame.config`; the icon inside the game's program (Discord's program names as hints, else the largest program whose name matches the game, else the largest; searched level by level, five levels, 20 000 entries at most). PCGamingWiki only has box art, so it is not used for icons.
- The list (about 13 MB) is fetched once per window at most, and only when a game has no current icon. It reveals nothing about the games installed; each icon download names one game's Discord id to Discord's image server.
- Icons are kept as 64 px PNG files in `icons\` (local app-data), named by a hash of the game id, with `icons\index.toml` recording the source; they are looked for again after 30 days, or when online lookups are turned on. Downloads are paced 200 ms apart, at most 256 KB each; images are decoded in Rust (`png`, `zune-jpeg`) with size limits, never by the renderer from the network.
- The General switch is now "Game information and icons"; when it is off, icons come from Steam and the games' own files.

Verified on this PC: online with an empty cache, all 23 games had icons after 7.1 s (20 from Discord, 1 from Steam, 2 from the games' own files); offline with an empty cache, all 23 (20 from Steam's cache, 3 from the games' files, among them Minecraft's package logos and Deadlock's program); a second opening showed every icon within 0.9 s from the cache; 9.9 MB private memory with icons.
Not verified: Epic, GOG, EA, Ubisoft and Rockstar games (none installed here; they use Discord by name, then their program).

Status: done.

## Result (2026-11-16) — anti-cheat and online play
Code: `crates/huedra-core/src/gameinfo.rs` (`anticheat`, `online`, `SCHEMA`, `anticheat_name`).
- Two more infobox fields are kept: `anticheat` (the named system, empty when the wiki lists none) and `online play`. They decide whether an HDR mod may be installed and whether its dialog warns about online play (16).
- Cache entries carry `schema`; entries from before version 2 count as stale and are looked up again, so existing caches gain the fields without waiting 30 days.

Verified on this PC: Zenless Zone Zero read as HoYoKProtect and its mod was blocked. Unit tests `reads_anticheat_and_online_play` and the staleness test cover the parsing and an older schema.

## Result (2026-12-19) — the tray reads the cache (#57)
Code: `crates/huedra-core/src/gameinfo.rs` (`CacheReader`, test `reader_follows_the_file`), `crates/huedra/src/app.rs` (`wiki` field, `start_game`, `on_launcher_reports`).
- For **Include games that support HDR**, the tray reads `gameinfo.toml`, the file the settings window writes, only when a game without its own setting starts, and again only when the file's modified time or size changed. It sends nothing and never writes the file. A missing or damaged file counts as Unknown, so the game leaves HDR alone.
- The settings window marks a game **HDR**, **Limited HDR**, **HDR mod** (installed, found, or PCGamingWiki `hackable`), **No HDR** or **Not recorded** (**Looking up** while it is looked up).

Verified on this PC (portable copy, a stand-in program added by hand with a crafted cache entry, the status reason showing whether HDR was wanted, the stand-in in front each time): `supported` and `limited` turned HDR on, `hackable` and `not-supported` did not, and with `game_info = false` it did not. With the tray running, changing the entry from `not-supported` to `supported`, and back, changed the next start each time.
Not verified: a real game PCGamingWiki lists with HDR (the stand-in replaces it).

## Result (2026-12-30) — the right page for each game (#62)
Code: `crates/huedra-core/src/gameinfo.rs` (`Page`, `best_match`, `parse_candidates`, `KNOWN_PAGES`, `SCHEMA` 3), `crates/huedra-ui/src/lookups.rs` (`lookup`, `find_by_name`). Replaces the search described under phase 3.
- Before, the first search hit was taken unchecked: Overwatch read the retired 2016 game (no HDR), Counter-Strike 2 read Counter-Strike Online 2, and League of Legends read Song of Nunu, so VAC and Riot Vanguard were missed. Steam games were affected too, since `/api/appid.php` does not know every id its pages list (730 and 2357570, for example).
- By name: one request (`generator=search`, ten pages with their source), then the page listing the game's Steam id; otherwise the page with the game's title, with or without a suffix such as "(2017)", unless it lists only other Steam ids. Of several such pages the newest game wins, because the search's order changes between requests. Without one, the page with exactly that title is requested. The first hit remains the last resort for other stores only; a Steam game is "not found" instead.
- Names are sent without ™, ® and ©, with which the search finds nothing. Pages without an infobox (disambiguation pages, most lists) are never used.
- `KNOWN_PAGES`: Overwatch (`battlenet:prometheus`, `steam:2357570`) reads `Overwatch_2`. That page names no anti-cheat, so Warden, from the 2016 game's page, is used while the field is empty and HDR mods stay blocked.
- Schema 3 makes every saved entry stale, so wrong matches are replaced the next time the settings window opens.

Verified on this PC (portable copy, settings window on a hidden desktop, starting from the cache 1.4.0 had saved): all 31 installed games were read again; League of Legends changed to its own page with Riot Vanguard, no other saved result changed. Overwatch, through a temporary Battle.net uninstall entry, read `Overwatch_2`: HDR supported, Warden. Live search responses run through `best_match` in the build container: Counter-Strike 2 gave its own page with VAC, Call of Duty on Steam gave Warzone 2.0 by id, and Dead Space, Prey and Resident Evil 4 gave the 2023, 2017 and 2023 games.
Not verified: an installed copy of Overwatch, from Battle.net or Steam, or of Counter-Strike 2.
Known: Call of Duty from Battle.net still reads the 2003 game, whose title it has; it needs a `KNOWN_PAGES` entry once its product id is confirmed. An older game that shares its title with a remake gets the remake's page outside Steam.
