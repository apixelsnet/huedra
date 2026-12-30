//! Looks games up on PCGamingWiki on a background thread, at most one
//! request per second, and stores results for 30 days.
//! Feature doc: `docs/features/13-game-info.md`.

use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use huedra_core::gameinfo::{self, Cache, GameInfo, Page};
use huedra_core::library::GameId;
use huedra_win::http::{self, HttpError};

/// Minimum time between two requests.
const PACE: Duration = Duration::from_secs(1);

/// A game to look up.
pub struct Lookup {
    pub id: GameId,
    pub name: String,
}

/// Seconds since 1970, for cache ages.
pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Starts the worker. `deliver` receives each new result; it runs on the
/// worker thread and must hand the result to the window itself.
pub fn spawn(items: Vec<Lookup>, cache_path: PathBuf, deliver: impl Fn(GameInfo) + Send + 'static) {
    let _ = thread::Builder::new()
        .name("huedra-lookups".into())
        .spawn(move || {
            let mut cache = Cache::load(&cache_path);
            let mut pacer = Pacer(None);
            for item in items {
                let now = now_secs();
                if cache.get(&item.id).is_some_and(|info| !info.is_stale(now)) {
                    continue;
                }
                let Ok(info) = lookup(&item, now, &mut pacer) else {
                    // Network trouble: try again next time, keep going quietly.
                    continue;
                };
                cache.put(info.clone());
                let _ = cache.save(&cache_path);
                deliver(info);
            }
        });
}

struct Pacer(Option<Instant>);

impl Pacer {
    fn wait(&mut self) {
        if let Some(last) = self.0 {
            let since = last.elapsed();
            if since < PACE {
                thread::sleep(PACE - since);
            }
        }
        self.0 = Some(Instant::now());
    }
}

fn user_agent() -> String {
    format!(
        "Huedra/{} (Windows HDR switching; looks up HDR support per game)",
        huedra_core::VERSION
    )
}

fn get(path: &str, pacer: &mut Pacer) -> Result<http::Response, HttpError> {
    pacer.wait();
    http::get(
        gameinfo::HOST,
        path,
        &user_agent(),
        gameinfo::MAX_RESPONSE_BYTES,
    )
}

/// The body of a successful response, read with `parse`.
fn read<T>(response: &http::Response, parse: impl Fn(&str) -> T) -> Option<T> {
    (response.status == 200).then(|| parse(&String::from_utf8_lossy(&response.body)))
}

/// One game: finds its page, then reads the page's HDR fields.
fn lookup(item: &Lookup, now: u64, pacer: &mut Pacer) -> Result<GameInfo, HttpError> {
    let mut address = gameinfo::known_page(&item.id).map(str::to_owned);
    if address.is_none()
        && let Some(app_id) = item.id.steam_app_id()
    {
        let response = get(&gameinfo::appid_path(app_id), pacer)?;
        if response.status == 200 {
            address = gameinfo::page_from_url(&response.final_url);
        }
    }
    let page = match address {
        Some(address) => {
            let response = get(&gameinfo::wikitext_path(&address), pacer)?;
            read(&response, gameinfo::parse_page).flatten()
        }
        None => find_by_name(item, pacer)?,
    };
    Ok(page.map_or_else(
        || GameInfo::not_found(item.id.clone(), now),
        |page| page.info(item.id.clone(), now),
    ))
}

/// Finds a game's page by name, for other stores and for Steam games whose
/// id the wiki's lookup does not know: among the first search hits, then the
/// page with exactly the game's title. The first hit is the last resort, and
/// never for a Steam game, whose page would list its id.
fn find_by_name(item: &Lookup, pacer: &mut Pacer) -> Result<Option<Page>, HttpError> {
    let response = get(&gameinfo::candidates_path(&item.name), pacer)?;
    let pages = read(&response, gameinfo::parse_candidates).unwrap_or_default();
    if let Some(page) = gameinfo::best_match(&pages, &item.id, &item.name) {
        return Ok(Some(page.clone()));
    }
    let response = get(&gameinfo::title_path(&item.name), pacer)?;
    let titled = read(&response, gameinfo::parse_page)
        .flatten()
        .filter(|page| page.may_be(&item.id));
    let first = pages
        .into_iter()
        .next()
        .filter(|_| item.id.steam_app_id().is_none());
    Ok(titled.or(first))
}
