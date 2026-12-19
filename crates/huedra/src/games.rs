//! `huedra games`: lists the games Huedra found and what it does for each.
//! Feature doc: `docs/features/04-game-library.md`.

use std::time::Instant;

use huedra_core::config::Config;
use huedra_core::gameinfo::{Cache, WikiHdr};
use huedra_core::library;
use huedra_core::locations::Locations;
use huedra_win::stores;

/// Scans every store and prints the result.
pub fn run() -> anyhow::Result<()> {
    let locations = Locations::resolve()?;
    let config = Config::load(&locations.config).unwrap_or_default();
    let wiki = Cache::load(&locations.game_info);
    let started = Instant::now();
    let mut games = config.manual_games();
    games.extend(stores::scan());
    let elapsed = started.elapsed();
    let mut games = library::without_repeats(games);
    games.sort_by_key(|g| g.name.to_lowercase());
    let width = games
        .iter()
        .map(|g| g.name.chars().count())
        .max()
        .unwrap_or(0);
    for game in &games {
        let hdr = config.game_hdr(&game.id, || {
            wiki.get(&game.id).map_or(WikiHdr::Unknown, |i| i.hdr)
        });
        let choice = if hdr.own {
            hdr.hdr.label().to_owned()
        } else {
            format!("{} (default)", hdr.hdr.label())
        };
        println!(
            "{:width$}  {:14}  {:25}  {}",
            game.name,
            game.store.label(),
            choice,
            game.install_dir
        );
    }
    println!(
        "\n{} games found in {} ms.",
        games.len(),
        elapsed.as_millis()
    );
    Ok(())
}
