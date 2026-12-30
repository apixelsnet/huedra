//! Game information from PCGamingWiki: request paths, response parsing, the
//! 30-day cache and setting suggestions. The requests themselves are made by
//! the settings process through `huedra-win`. Content is CC BY-NC-SA 3.0 and
//! is shown with attribution; only the fields used here are stored.
//! Feature doc: `docs/features/13-game-info.md`.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::config::GameHdr;
use crate::files;
use crate::library::{GameId, clean_name};
use crate::mods::normalize;

/// The wiki's host.
pub const HOST: &str = "www.pcgamingwiki.com";
/// How long a result is kept before it is fetched again.
pub const MAX_AGE_SECS: u64 = 30 * 24 * 60 * 60;
/// Largest response accepted.
pub const MAX_RESPONSE_BYTES: usize = 4 << 20;
const MAX_CACHE_BYTES: u64 = 4 << 20;
const MAX_NOTES_CHARS: usize = 600;

/// What the wiki says about HDR.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WikiHdr {
    /// Native HDR.
    Supported,
    /// HDR with limitations.
    Limited,
    /// No HDR.
    NotSupported,
    /// HDR through a modification.
    Hackable,
    /// The page does not say.
    #[default]
    Unknown,
}

impl WikiHdr {
    fn from_field(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "true" => Self::Supported,
            "limited" => Self::Limited,
            "false" => Self::NotSupported,
            "hackable" => Self::Hackable,
            _ => Self::Unknown,
        }
    }

    /// Short description for the Games page.
    pub fn label(self) -> &'static str {
        match self {
            Self::Supported => "Supports HDR",
            Self::Limited => "Limited HDR support",
            Self::NotSupported => "No HDR support",
            Self::Hackable => "HDR with a mod",
            Self::Unknown => "HDR support unknown",
        }
    }

    /// The setting this suggests. Suggestions are shown, never applied
    /// automatically.
    pub fn suggestion(self) -> Option<GameHdr> {
        match self {
            Self::Supported | Self::Limited => Some(GameHdr::EnableWhileRunning),
            Self::NotSupported => Some(GameHdr::DoNotChange),
            Self::Hackable | Self::Unknown => None,
        }
    }
}

/// The stored result for one game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameInfo {
    /// The game.
    pub id: GameId,
    /// Wiki page name, `None` when no page was found.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    /// HDR support.
    #[serde(default)]
    pub hdr: WikiHdr,
    /// The page's HDR notes, with wiki markup removed.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub hdr_notes: String,
    /// The page's ray tracing field.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ray_tracing: String,
    /// The page's anti-cheat field ("Easy Anti-Cheat"), markup removed.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub anticheat: String,
    /// The page says the game has online play.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub online: bool,
    /// The fields this entry was read with; older entries are fetched
    /// again (see [`SCHEMA`]).
    #[serde(default)]
    pub schema: u32,
    /// When it was fetched, in seconds since 1970.
    pub fetched: u64,
}

/// How entries are read: 2 added anti-cheat and online play, 3 matches
/// pages by Steam id and title instead of taking the first search hit.
pub const SCHEMA: u32 = 3;

/// A page the wiki's lookups do not lead to.
struct KnownPage {
    ids: &'static [&'static str],
    page: &'static str,
    /// Used while the page names no anti-cheat, so that HDR mods stay
    /// blocked.
    anticheat: &'static str,
}

const KNOWN_PAGES: &[KnownPage] = &[
    // Overwatch 2 is called Overwatch again, and the wiki keeps the retired
    // 2016 game, which had no HDR, under that title. That page names Warden;
    // the current game's page leaves the field empty.
    KnownPage {
        ids: &["battlenet:prometheus", "steam:2357570"],
        page: "Overwatch_2",
        anticheat: "Warden",
    },
];

fn known(id: &GameId) -> Option<&'static KnownPage> {
    KNOWN_PAGES.iter().find(|k| k.ids.contains(&id.as_str()))
}

/// The page of a game that neither its Steam id nor its title leads to.
pub fn known_page(id: &GameId) -> Option<&'static str> {
    known(id).map(|k| k.page)
}

impl GameInfo {
    /// The entry for a game the wiki has no page for.
    pub fn not_found(id: GameId, now: u64) -> Self {
        Self {
            id,
            page: None,
            hdr: WikiHdr::Unknown,
            hdr_notes: String::new(),
            ray_tracing: String::new(),
            anticheat: String::new(),
            online: false,
            schema: SCHEMA,
            fetched: now,
        }
    }

    /// The anti-cheat the page names, or `None` when it names none.
    pub fn anticheat_name(&self) -> Option<&str> {
        let name = self.anticheat.trim();
        let none = ["", "false", "none", "unknown", "n/a"];
        (!none.iter().any(|n| name.eq_ignore_ascii_case(n))).then_some(name)
    }

    /// The ray tracing field in plain words, or `None` when the page does
    /// not say (empty, "unknown" or "n/a").
    pub fn ray_tracing_label(&self) -> Option<&'static str> {
        match self.ray_tracing.trim().to_ascii_lowercase().as_str() {
            "true" => Some("Supported"),
            "limited" => Some("Limited support"),
            "false" => Some("Not supported"),
            "hackable" => Some("With a mod"),
            _ => None,
        }
    }

    /// Whether the result is older than [`MAX_AGE_SECS`].
    pub fn is_stale(&self, now: u64) -> bool {
        self.schema < SCHEMA || now.saturating_sub(self.fetched) > MAX_AGE_SECS
    }

    /// The address of the wiki page, for the "Open" link.
    pub fn page_url(&self) -> Option<String> {
        self.page
            .as_ref()
            .map(|page| format!("https://{HOST}/wiki/{page}"))
    }
}

/// `gameinfo.toml` in the local app-data folder.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cache {
    #[serde(default, rename = "game")]
    entries: Vec<GameInfo>,
}

impl Cache {
    /// Reads the cache; a missing or damaged file gives an empty cache.
    pub fn load(path: &Path) -> Self {
        files::read_limited(path, MAX_CACHE_BYTES)
            .ok()
            .flatten()
            .and_then(|text| toml::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Writes the cache atomically.
    ///
    /// # Errors
    /// I/O errors.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string(self).map_err(std::io::Error::other)?;
        files::write_atomic(path, text.as_bytes())
    }

    /// The stored result for a game.
    pub fn get(&self, id: &GameId) -> Option<&GameInfo> {
        self.entries.iter().find(|e| &e.id == id)
    }

    /// Stores or replaces a result.
    pub fn put(&mut self, info: GameInfo) {
        self.entries.retain(|e| e.id != info.id);
        self.entries.push(info);
    }
}

/// The cache as the tray reads it, for "Include games that support HDR":
/// loaded at the first question, and again only when the file changed (its
/// modified time or size). The tray never fetches; the settings window
/// writes the file.
#[derive(Debug)]
pub struct CacheReader {
    path: PathBuf,
    stamp: Option<(SystemTime, u64)>,
    loaded: bool,
    cache: Cache,
}

impl CacheReader {
    /// A reader for `gameinfo.toml` at `path`; nothing is read yet.
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            stamp: None,
            loaded: false,
            cache: Cache::default(),
        }
    }

    /// What the wiki says about a game's HDR; [`WikiHdr::Unknown`] when the
    /// game was not looked up or the file is missing or damaged.
    pub fn hdr(&mut self, id: &GameId) -> WikiHdr {
        let stamp = std::fs::metadata(&self.path)
            .ok()
            .and_then(|m| Some((m.modified().ok()?, m.len())));
        if !self.loaded || stamp != self.stamp {
            self.cache = Cache::load(&self.path);
            self.stamp = stamp;
            self.loaded = true;
        }
        self.cache.get(id).map_or(WikiHdr::Unknown, |info| info.hdr)
    }
}

/// Path that redirects to the page of a Steam game.
pub fn appid_path(app_id: u32) -> String {
    format!("/api/appid.php?appid={app_id}")
}

/// Path that returns a page's source as JSON.
pub fn wikitext_path(page: &str) -> String {
    format!(
        "/w/api.php?action=parse&page={}&prop=wikitext&redirects=1&format=json&formatversion=2",
        encode(page)
    )
}

/// Path that returns the source of the page with a game's title.
pub fn title_path(name: &str) -> String {
    wikitext_path(&clean_name(name))
}

/// Path that searches for a game's name and returns the source of the first
/// ten pages, for [`parse_candidates`].
pub fn candidates_path(name: &str) -> String {
    format!(
        "/w/api.php?action=query&generator=search&gsrsearch={}&gsrnamespace=0&gsrlimit=10&redirects=1&prop=revisions&rvprop=content&rvslots=main&format=json&formatversion=2",
        encode(&clean_name(name))
    )
}

/// The page name in a wiki address such as `https://host/wiki/Cyberpunk_2077`,
/// percent-decoded.
pub fn page_from_url(url: &str) -> Option<String> {
    let page = url.split("/wiki/").nth(1)?;
    let page = page.split(['?', '#']).next()?;
    let page = decode(page);
    (!page.is_empty() && !page.starts_with("Special:")).then_some(page)
}

/// The page of a game: its title and source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    title: String,
    source: String,
}

impl Page {
    /// `None` for a page that is not about a game (a list, or a page that
    /// only names others).
    fn new(title: String, source: String) -> Option<Self> {
        source
            .to_ascii_lowercase()
            .contains("{{infobox game")
            .then_some(Self { title, source })
    }

    /// The `|key = value` lines, keys in lowercase.
    fn fields(&self) -> impl Iterator<Item = (String, &str)> {
        self.source.lines().filter_map(|line| {
            let (key, value) = line.trim().strip_prefix('|')?.split_once('=')?;
            Some((key.trim().to_ascii_lowercase(), value))
        })
    }

    /// The Steam ids the page lists: the game's own, and those of its other
    /// editions and add-ons.
    fn steam_ids(&self) -> Vec<u32> {
        self.fields()
            .filter(|(key, _)| matches!(key.as_str(), "steam appid" | "steam appid side"))
            .flat_map(|(_, value)| value.split(|c: char| !c.is_ascii_digit()))
            .filter_map(|id| id.parse().ok())
            .collect()
    }

    /// Whether the page can be about this game: false for a Steam game when
    /// the page lists only other Steam ids.
    pub fn may_be(&self, id: &GameId) -> bool {
        id.steam_app_id().is_none_or(|app_id| {
            let listed = self.steam_ids();
            listed.is_empty() || listed.contains(&app_id)
        })
    }

    /// Whether the title is the game's name, with or without a suffix such
    /// as "(2017)" that tells pages of the same name apart.
    fn is_titled(&self, name: &str) -> bool {
        let name = normalize(name);
        let base = self
            .title
            .strip_suffix(')')
            .and_then(|t| t.rsplit_once(" ("))
            .map_or(self.title.as_str(), |(base, _)| base);
        !name.is_empty() && (normalize(&self.title) == name || normalize(base) == name)
    }

    /// The year the game first came out, from
    /// `{{Infobox game/row/date|Windows|May 5, 2017}}`; 0 when the page
    /// does not say.
    fn released(&self) -> u16 {
        self.source
            .lines()
            .filter_map(|line| {
                let line = line.trim();
                let row = line.get(..23)?;
                row.eq_ignore_ascii_case("{{infobox game/row/date")
                    .then(|| line.split('|').nth(2))?
            })
            .filter_map(|date| {
                date.split(['}', '<'])
                    .next()?
                    .split(|c: char| !c.is_ascii_digit())
                    .find(|part| part.len() == 4)?
                    .parse()
                    .ok()
            })
            .min()
            .unwrap_or(0)
    }

    /// What the page says about a game.
    pub fn info(&self, id: GameId, now: u64) -> GameInfo {
        let mut info = GameInfo {
            page: Some(self.title.replace(' ', "_")),
            ..GameInfo::not_found(id, now)
        };
        for (key, value) in self.fields() {
            match key.as_str() {
                "hdr" if info.hdr == WikiHdr::Unknown => info.hdr = WikiHdr::from_field(value),
                "hdr notes" if info.hdr_notes.is_empty() => info.hdr_notes = clean_markup(value),
                "ray tracing" if info.ray_tracing.is_empty() => {
                    info.ray_tracing = clean_markup(value);
                }
                "anticheat" if info.anticheat.is_empty() => info.anticheat = clean_markup(value),
                "online play" => {
                    info.online |= matches!(
                        value.trim().to_ascii_lowercase().as_str(),
                        "true" | "limited"
                    );
                }
                _ => {}
            }
        }
        if info.anticheat.is_empty()
            && let Some(known) = known(&info.id)
        {
            info.anticheat = known.anticheat.to_owned();
        }
        info
    }
}

/// The page in a [`wikitext_path`] or [`title_path`] response; `None` when
/// there is no such page, or it is not about a game.
pub fn parse_page(json: &str) -> Option<Page> {
    #[derive(Deserialize)]
    struct Response {
        parse: Parse,
    }
    #[derive(Deserialize)]
    struct Parse {
        title: String,
        wikitext: String,
    }
    let response: Response = serde_json::from_str(json).ok()?;
    Page::new(response.parse.title, response.parse.wikitext)
}

/// The games in a [`candidates_path`] response, best hit first.
pub fn parse_candidates(json: &str) -> Vec<Page> {
    #[derive(Deserialize)]
    struct Response {
        query: Query,
    }
    #[derive(Deserialize)]
    struct Query {
        pages: Vec<Hit>,
    }
    #[derive(Deserialize)]
    struct Hit {
        title: String,
        index: Option<u32>,
        #[serde(default)]
        revisions: Vec<Revision>,
    }
    #[derive(Deserialize)]
    struct Revision {
        slots: Slots,
    }
    #[derive(Deserialize)]
    struct Slots {
        main: Slot,
    }
    #[derive(Deserialize)]
    struct Slot {
        content: String,
    }
    // Without a hit there is no `query` at all.
    let Ok(response) = serde_json::from_str::<Response>(json) else {
        return Vec::new();
    };
    let mut hits = response.query.pages;
    hits.sort_by_key(|hit| hit.index.unwrap_or(u32::MAX));
    hits.into_iter()
        .filter_map(|hit| {
            let revision = hit.revisions.into_iter().next()?;
            Page::new(hit.title, revision.slots.main.content)
        })
        .collect()
}

/// The page that is about the game: the one listing its Steam id, otherwise
/// one with its title that does not belong to another Steam game. Of several
/// games with that title, the newest: a remake replaces the original in the
/// stores, and the search's order changes from one request to the next.
pub fn best_match<'a>(pages: &'a [Page], id: &GameId, name: &str) -> Option<&'a Page> {
    id.steam_app_id()
        .and_then(|app_id| pages.iter().find(|p| p.steam_ids().contains(&app_id)))
        .or_else(|| {
            pages
                .iter()
                .filter(|p| p.is_titled(name) && p.may_be(id))
                .max_by_key(|p| p.released())
        })
}

/// Removes the wiki markup that appears in notes: links, templates,
/// references, emphasis and HTML tags.
pub fn clean_markup(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if let Some(after) = rest.strip_prefix("[[") {
            let end = after.find("]]").unwrap_or(after.len());
            let inner = &after[..end];
            out.push_str(inner.rsplit('|').next().unwrap_or(inner));
            rest = after.get(end + 2..).unwrap_or("");
        } else if rest.starts_with("[http") {
            // [https://example.org Label] keeps its label.
            let end = rest.find(']').unwrap_or(rest.len());
            let inner = &rest[1..end];
            out.push_str(inner.split_once(' ').map_or(inner, |(_, label)| label));
            rest = rest.get(end + 1..).unwrap_or("");
        } else if let Some(after) = rest.strip_prefix("{{") {
            let end = after.find("}}").unwrap_or(after.len());
            let inner = &after[..end];
            // {{term|text}} keeps its text; other templates are dropped.
            if let Some(term) = inner.strip_prefix("term|") {
                out.push_str(term);
            }
            rest = after.get(end + 2..).unwrap_or("");
        } else if rest.starts_with("<ref") {
            let end = rest
                .find("</ref>")
                .map(|i| i + 6)
                .or_else(|| rest.find("/>").map(|i| i + 2))
                .unwrap_or(rest.len());
            rest = &rest[end..];
        } else if c == '<' {
            let end = rest.find('>').map_or(rest.len(), |i| i + 1);
            rest = &rest[end..];
        } else if rest.starts_with("''") {
            rest = rest.trim_start_matches('\'');
        } else {
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    let cleaned = out.split_whitespace().collect::<Vec<_>>().join(" ");
    cleaned.chars().take(MAX_NOTES_CHARS).collect()
}

/// Percent-encodes everything except unreserved characters.
pub fn encode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes
            .get(i + 1..i + 3)
            .and_then(|h| std::str::from_utf8(h).ok())
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        match (bytes[i], hex) {
            (b'%', Some(value)) => {
                out.push(value);
                i += 3;
            }
            (byte, _) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ray_tracing_in_plain_words() {
        let mut info = GameInfo {
            ray_tracing: "false".into(),
            ..GameInfo::not_found(GameId::from_raw("steam:1"), 0)
        };
        assert_eq!(info.ray_tracing_label(), Some("Not supported"), "false");
        info.ray_tracing = "True".into();
        assert_eq!(info.ray_tracing_label(), Some("Supported"), "true");
        info.ray_tracing = "unknown".into();
        assert_eq!(info.ray_tracing_label(), None, "unknown is left out");
    }

    #[test]
    fn reads_the_video_fields() {
        let json = serde_json::json!({
            "parse": {
                "title": "Cyberpunk 2077",
                "wikitext": "{{Infobox game\n}}\n{{Video\n|hdr                        = true\n|hdr notes                  = Has options for [[Glossary:HDR|scRGB]] or ''PQ'' HDR10.<ref>{{Refcheck|user=X}}</ref>\n|ray tracing                = true\n}}"
            }
        })
        .to_string();
        let info = parse_page(&json)
            .expect("page")
            .info(GameId::from_raw("steam:1091500"), 7);
        assert_eq!(info.hdr, WikiHdr::Supported, "hdr");
        assert_eq!(
            info.hdr_notes, "Has options for scRGB or PQ HDR10.",
            "notes cleaned"
        );
        assert_eq!(
            info.page.as_deref(),
            Some("Cyberpunk_2077"),
            "title from response"
        );
        assert_eq!(
            info.hdr.suggestion(),
            Some(GameHdr::EnableWhileRunning),
            "suggestion"
        );
        assert_eq!(
            info.page_url().as_deref(),
            Some("https://www.pcgamingwiki.com/wiki/Cyberpunk_2077"),
            "link"
        );
    }

    #[test]
    fn reads_anticheat_and_online_play() {
        let json = serde_json::json!({
            "parse": {
                "title": "Elden Ring",
                "wikitext": "{{Infobox game\n}}\n{{Network/Multiplayer\n|online play                = true\n}}\n{{Middleware\n|anticheat         = Easy Anti-Cheat\n|anticheat notes   = \n}}"
            }
        })
        .to_string();
        let info = parse_page(&json)
            .expect("page")
            .info(GameId::from_raw("steam:1245620"), 7);
        assert_eq!(info.anticheat_name(), Some("Easy Anti-Cheat"), "named");
        assert!(info.online, "online play");
        assert!(!info.is_stale(7), "current fields");
        let none = GameInfo {
            anticheat: "unknown".into(),
            ..info
        };
        assert_eq!(none.anticheat_name(), None, "unknown is none");
    }

    #[test]
    fn external_links_keep_their_label() {
        assert_eq!(
            clean_markup("[https://www.nexusmods.com/x RenoDX] fixes it."),
            "RenoDX fixes it.",
            "label kept"
        );
        assert_eq!(clean_markup("[https://a.b]"), "https://a.b", "bare link");
    }

    #[test]
    fn suggestions() {
        assert_eq!(
            WikiHdr::NotSupported.suggestion(),
            Some(GameHdr::DoNotChange),
            "no HDR"
        );
        assert_eq!(WikiHdr::Hackable.suggestion(), None, "notes only");
        assert_eq!(
            WikiHdr::from_field(" Limited "),
            WikiHdr::Limited,
            "case and space"
        );
    }

    #[test]
    fn urls_and_search() {
        assert_eq!(
            page_from_url("https://www.pcgamingwiki.com/wiki/Baldur%27s_Gate_3"),
            Some("Baldur's_Gate_3".into()),
            "decoded"
        );
        assert_eq!(
            page_from_url("https://www.pcgamingwiki.com/wiki/Special:Search"),
            None,
            "no page"
        );
        assert!(
            wikitext_path("Baldur's_Gate_3").contains("page=Baldur%27s_Gate_3"),
            "encoded"
        );
        assert!(
            title_path("Overwatch®").contains("page=Overwatch&"),
            "title without trademark signs"
        );
        assert!(
            candidates_path("Hades® II").contains("gsrsearch=Hades%20II&"),
            "search without trademark signs"
        );
    }

    /// A game's page listing one Steam id, or none.
    fn page(title: &str, steam: &str) -> Page {
        Page::new(
            title.into(),
            format!("{{{{Infobox game\n|steam appid = {steam}\n|steam appid side = \n}}}}"),
        )
        .expect("game page")
    }

    fn matched<'a>(pages: &'a [Page], id: &str, name: &str) -> Option<&'a str> {
        best_match(pages, &GameId::from_raw(id), name).map(|p| p.title.as_str())
    }

    #[test]
    fn steam_games_match_by_id() {
        let pages = [
            page("Counter-Strike Online 2", ""),
            page("Counter-Strike 2", "730"),
        ];
        assert_eq!(
            matched(&pages, "steam:730", "Counter-Strike 2"),
            Some("Counter-Strike 2"),
            "not the first hit"
        );
        let old = [page("Call of Duty", "2620")];
        assert_eq!(
            matched(&old, "steam:1938090", "Call of Duty"),
            None,
            "same title, another Steam game"
        );
        let blank = [page("Some Game", "")];
        assert_eq!(
            matched(&blank, "steam:1", "Some Game™"),
            Some("Some Game"),
            "the page lists no id"
        );
        let side = Page::new(
            "Game".into(),
            "{{Infobox game\n|steam appid = 10\n|steam appid side = 20,30\n}}".into(),
        )
        .expect("game page");
        assert!(side.may_be(&GameId::from_raw("steam:30")), "other edition");
        assert!(!side.may_be(&GameId::from_raw("steam:3")), "whole ids only");
    }

    #[test]
    fn other_games_match_by_title() {
        let league = [
            page("Song of Nunu: A League of Legends Story", "1"),
            page("League of Legends", "20590"),
        ];
        assert_eq!(
            matched(&league, "riot:league_of_legends", "League of Legends"),
            Some("League of Legends"),
            "not the first hit"
        );
        let dated = |title: &str, dates: &str| {
            Page::new(title.into(), format!("{{{{Infobox game\n{dates}\n}}}}")).expect("game page")
        };
        let new = dated(
            "Prey (2017)",
            "{{Infobox game/row/date|Windows|May 5, 2017}}",
        );
        let old = dated(
            "Prey",
            "{{Infobox game/row/date|Windows|July 11, 2006<ref>2024</ref>}}\n{{Infobox game/row/date|Linux|2018}}",
        );
        assert_eq!((new.released(), old.released()), (2017, 2006), "first year");
        assert_eq!(dated("X", "").released(), 0, "no date");
        for pages in [[new.clone(), old.clone()], [old, new]] {
            assert_eq!(
                matched(&pages, "epic:prey", "Prey"),
                Some("Prey (2017)"),
                "the newest of one name, in any order"
            );
        }
        assert_eq!(
            matched(&league, "epic:x", "Legends"),
            None,
            "part of a title is no match"
        );
    }

    #[test]
    fn reads_search_candidates() {
        let hit = |title: &str, index: u32, source: &str| {
            serde_json::json!({
                "title": title,
                "index": index,
                "revisions": [{ "slots": { "main": { "content": source } } }]
            })
        };
        let json = serde_json::json!({ "query": { "pages": [
            hit("Second", 2, "{{Infobox game\n}}"),
            hit("List of games", 3, "A list."),
            hit("First", 1, "{{Infobox game\n}}"),
            { "title": "No source", "index": 4 },
        ] } })
        .to_string();
        let titles: Vec<_> = parse_candidates(&json)
            .into_iter()
            .map(|p| p.title)
            .collect();
        assert_eq!(titles, ["First", "Second"], "games only, in search order");
        assert_eq!(parse_candidates(r#"{"batchcomplete":true}"#), [], "no hit");
        assert_eq!(
            parse_page(r#"{"error":{"code":"missingtitle"}}"#),
            None,
            "no such page"
        );
    }

    #[test]
    fn overwatch_is_the_current_game() {
        for id in ["battlenet:prometheus", "steam:2357570"] {
            let id = GameId::from_raw(id);
            assert_eq!(known_page(&id), Some("Overwatch_2"), "{id}");
            let info = page("Overwatch 2", "2357570").info(id, 7);
            assert_eq!(
                info.anticheat_name(),
                Some("Warden"),
                "mods stay blocked while the page names no anti-cheat"
            );
        }
        assert_eq!(known_page(&GameId::from_raw("steam:730")), None, "others");
    }

    #[test]
    fn cache_round_trip_and_age() {
        let dir = std::env::temp_dir().join(format!("huedra-gameinfo-{}", std::process::id()));
        let path = dir.join("gameinfo.toml");
        let mut cache = Cache::default();
        let info = GameInfo::not_found(GameId::from_raw("steam:1"), 100);
        assert!(
            GameInfo {
                schema: 1,
                ..info.clone()
            }
            .is_stale(100),
            "older fields: fetched again"
        );
        cache.put(info.clone());
        cache.put(info.clone());
        cache.save(&path).expect("save");
        let loaded = Cache::load(&path);
        assert_eq!(loaded.get(&info.id), Some(&info), "round trip, one entry");
        assert!(!info.is_stale(100 + MAX_AGE_SECS), "fresh at the limit");
        assert!(info.is_stale(101 + MAX_AGE_SECS), "stale after");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn reader_follows_the_file() {
        let dir = std::env::temp_dir().join(format!("huedra-gamereader-{}", std::process::id()));
        let path = dir.join("gameinfo.toml");
        let id = GameId::from_raw("steam:1");
        let mut reader = CacheReader::new(path.clone());
        assert_eq!(reader.hdr(&id), WikiHdr::Unknown, "no file");
        let mut cache = Cache::default();
        cache.put(GameInfo {
            hdr: WikiHdr::Supported,
            page: Some("Game".into()),
            ..GameInfo::not_found(id.clone(), 1)
        });
        cache.save(&path).expect("save");
        assert_eq!(reader.hdr(&id), WikiHdr::Supported, "file written later");
        cache.put(GameInfo {
            hdr: WikiHdr::NotSupported,
            page: Some("Game_(2026_video_game)".into()),
            ..GameInfo::not_found(id.clone(), 2)
        });
        cache.save(&path).expect("save");
        assert_eq!(reader.hdr(&id), WikiHdr::NotSupported, "file changed");
        std::fs::write(&path, "not toml [").expect("write");
        assert_eq!(reader.hdr(&id), WikiHdr::Unknown, "damaged file");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
