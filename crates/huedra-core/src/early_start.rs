//! HDR from a launcher's Play button, before the game's window shows, for
//! games that check HDR once while they start (Battlefield 6, Forza Horizon
//! 5) and that anti-cheat stops when they are started through
//! `huedra launch`. Nothing touches the game itself; Huedra only reads what
//! the launcher writes for this user:
//!
//! - Steam writes the id of the game it starts to
//!   `HKCU\Software\Valve\Steam\RunningAppID` within about a second of
//!   starting the game's first program (0.7 s after it, measured), and 0 a
//!   moment after the game has ended.
//! - Gaming Services, which starts the Xbox app's games, writes
//!   `StartLaunchPid` under `HKCU\Software\Microsoft\GamingServices\Package\
//!   <package>` as it starts the game's `gamelaunchhelper.exe` (within 15 ms,
//!   measured), seconds before the game's own program, and removes it about
//!   a second after the game has started.
//!
//! A game with the launcher's switch on ("When I press Play in Steam", "When
//! I press Play in the Xbox app") gets HDR on at that moment. The early start
//! lasts until the game ends. It follows the game's display once the game's
//! own window is found. When the launcher stops reporting the game before it
//! was ever seen, it ends after [`GRACE`].
//! Feature doc: `docs/features/06-launch-with-hdr.md`.

use std::time::{Duration, Instant};

use crate::engine::TriggerId;
use crate::library::{GameId, Store};

const TRIGGER_PREFIX: &str = "early-start:";

/// How long an early start outlives the launcher reporting the game when
/// the game never appeared: Steam stops reporting a game whose first
/// program hands over to another launcher (the EA app) that starts the real
/// game later, and Gaming Services stops once the game's first program runs.
pub const GRACE: Duration = Duration::from_secs(60);

/// The launcher that reports a game starting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Launcher {
    /// Steam (`RunningAppID`).
    Steam,
    /// The Xbox app, through Gaming Services (`StartLaunchPid`).
    Xbox,
}

impl Launcher {
    /// The launcher's name inside a sentence.
    pub fn name(self) -> &'static str {
        match self {
            Self::Steam => "Steam",
            Self::Xbox => "the Xbox app",
        }
    }

    /// The launcher's name at the start of a sentence.
    pub fn subject(self) -> &'static str {
        match self {
            Self::Steam => "Steam",
            Self::Xbox => "The Xbox app",
        }
    }

    /// The store whose games this launcher starts.
    pub fn store(self) -> Store {
        match self {
            Self::Steam => Store::Steam,
            Self::Xbox => Store::Xbox,
        }
    }
}

/// The trigger of a game's early start.
pub fn trigger_id(game: &GameId) -> TriggerId {
    TriggerId::new(format!("{TRIGGER_PREFIX}{}", game.as_str()))
}

/// Whether a trigger is an early start rather than a game, a video or a
/// launch.
pub fn is_early_start(id: &TriggerId) -> bool {
    id.as_str().starts_with(TRIGGER_PREFIX)
}

/// The library id of the game Steam reports running; `None` for 0 (no
/// game).
pub fn steam_game(app_id: u32) -> Option<GameId> {
    (app_id != 0).then(|| GameId::new(Store::Steam, &app_id.to_string()))
}

/// One early start in progress.
#[derive(Debug, Clone, PartialEq, Eq)]
struct EarlyStart {
    game: GameId,
    launcher: Launcher,
    /// When the launcher stopped reporting the game, while it still does
    /// not.
    stopped: Option<Instant>,
}

/// The early starts in progress and the games each launcher reports.
#[derive(Debug, Default)]
pub struct EarlyStarts {
    starts: Vec<EarlyStart>,
    steam: Vec<GameId>,
    xbox: Vec<GameId>,
}

impl EarlyStarts {
    /// Begins with the games the launchers report when Huedra starts; a
    /// game already running then gets no early start.
    pub fn new(steam: Vec<GameId>, xbox: Vec<GameId>) -> Self {
        Self {
            starts: Vec::new(),
            steam,
            xbox,
        }
    }

    fn reported(&mut self, launcher: Launcher) -> &mut Vec<GameId> {
        match launcher {
            Launcher::Steam => &mut self.steam,
            Launcher::Xbox => &mut self.xbox,
        }
    }

    /// `launcher` now reports `games` starting or running. Returns the games
    /// it has just begun to report that have no early start yet; the caller
    /// checks each game's setting and calls [`Self::started`].
    pub fn reports(&mut self, launcher: Launcher, games: Vec<GameId>, now: Instant) -> Vec<GameId> {
        let before = self.reported(launcher);
        if before.len() == games.len() && games.iter().all(|g| before.contains(g)) {
            return Vec::new();
        }
        let new: Vec<GameId> = games
            .iter()
            .filter(|g| !before.contains(g))
            .cloned()
            .collect();
        for start in self.starts.iter_mut().filter(|s| s.launcher == launcher) {
            if games.contains(&start.game) {
                start.stopped = None;
            } else {
                start.stopped.get_or_insert(now);
            }
        }
        *self.reported(launcher) = games;
        new.into_iter().filter(|g| !self.is_starting(g)).collect()
    }

    /// Records an early start the caller turned on.
    pub fn started(&mut self, launcher: Launcher, game: GameId) {
        if !self.is_starting(&game) {
            self.starts.push(EarlyStart {
                game,
                launcher,
                stopped: None,
            });
        }
    }

    /// Whether `game` has an early start in progress.
    pub fn is_starting(&self, game: &GameId) -> bool {
        self.starts.iter().any(|s| &s.game == game)
    }

    /// The game ended: its early start ends with it. Returns whether it had
    /// one.
    pub fn game_ended(&mut self, game: &GameId) -> bool {
        let before = self.starts.len();
        self.starts.retain(|s| &s.game != game);
        self.starts.len() != before
    }

    /// Ends the early starts whose game the launcher stopped reporting at
    /// least [`GRACE`] ago and that `game_runs` says never appeared. A game
    /// that runs keeps its early start until [`Self::game_ended`]. Returns
    /// the games whose early start ended, with their launcher.
    pub fn expire(
        &mut self,
        now: Instant,
        game_runs: impl Fn(&GameId) -> bool,
    ) -> Vec<(GameId, Launcher)> {
        let mut ended = Vec::new();
        self.starts.retain(|s| {
            let due = s
                .stopped
                .is_some_and(|at| now.saturating_duration_since(at) >= GRACE);
            let end = due && !game_runs(&s.game);
            if end {
                ended.push((s.game.clone(), s.launcher));
            }
            !end
        });
        ended
    }

    /// When [`Self::expire`] should run next: the earliest grace end among
    /// starts that their launcher stopped reporting.
    pub fn next_deadline(&self) -> Option<Instant> {
        self.starts
            .iter()
            .filter_map(|s| s.stopped.map(|at| at + GRACE))
            .min()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bf6() -> GameId {
        GameId::new(Store::Steam, "2807960")
    }

    fn cyberpunk() -> GameId {
        GameId::new(Store::Steam, "1091500")
    }

    fn forza() -> GameId {
        GameId::new(Store::Xbox, "Forza Horizon 5")
    }

    #[test]
    fn ids() {
        let id = trigger_id(&bf6());
        assert_eq!(id.as_str(), "early-start:steam:2807960", "key");
        assert!(is_early_start(&id), "recognized");
        assert!(!is_early_start(&TriggerId::new("steam:2807960")), "a game");
        assert!(!is_early_start(&TriggerId::new("launch:42")), "a launch");
        assert_eq!(steam_game(2_807_960), Some(bf6()), "library id");
        assert_eq!(steam_game(0), None, "no game");
        assert_eq!(Launcher::Xbox.store(), Store::Xbox, "store");
        assert_eq!(Launcher::Xbox.subject(), "The Xbox app", "sentence start");
    }

    #[test]
    fn play_starts_once() {
        let now = Instant::now();
        let mut starts = EarlyStarts::default();
        assert_eq!(
            starts.reports(Launcher::Steam, vec![bf6()], now),
            [bf6()],
            "play"
        );
        starts.started(Launcher::Steam, bf6());
        assert!(starts.is_starting(&bf6()), "in progress");
        assert!(
            starts.reports(Launcher::Steam, vec![bf6()], now).is_empty(),
            "same value again"
        );
        assert!(
            starts.reports(Launcher::Steam, Vec::new(), now).is_empty(),
            "stopped"
        );
        assert!(
            starts.reports(Launcher::Steam, vec![bf6()], now).is_empty(),
            "reported again while in progress"
        );
    }

    #[test]
    fn running_at_start_is_left_alone() {
        let mut starts = EarlyStarts::new(vec![bf6()], vec![forza()]);
        let now = Instant::now();
        assert!(starts.reports(Launcher::Steam, vec![bf6()], now).is_empty());
        assert!(
            starts
                .reports(Launcher::Xbox, vec![forza()], now)
                .is_empty()
        );
    }

    #[test]
    fn a_game_that_never_appears_ends_after_the_grace() {
        let t0 = Instant::now();
        let mut starts = EarlyStarts::default();
        starts.reports(Launcher::Steam, vec![bf6()], t0);
        starts.started(Launcher::Steam, bf6());
        assert_eq!(
            starts.next_deadline(),
            None,
            "no deadline while Steam reports it"
        );
        let t1 = t0 + Duration::from_secs(2);
        starts.reports(Launcher::Steam, Vec::new(), t1);
        assert_eq!(starts.next_deadline(), Some(t1 + GRACE), "deadline");
        assert!(
            starts
                .expire(t1 + GRACE - Duration::from_secs(1), |_| false)
                .is_empty(),
            "too early"
        );
        assert_eq!(
            starts.expire(t1 + GRACE, |_| false),
            [(bf6(), Launcher::Steam)],
            "ended"
        );
        assert!(!starts.is_starting(&bf6()), "gone");
    }

    #[test]
    fn a_running_game_keeps_its_start_until_it_ends() {
        let t0 = Instant::now();
        let mut starts = EarlyStarts::default();
        starts.reports(Launcher::Xbox, vec![forza()], t0);
        starts.started(Launcher::Xbox, forza());
        starts.reports(Launcher::Xbox, Vec::new(), t0);
        assert!(starts.expire(t0 + GRACE, |_| true).is_empty(), "game runs");
        assert!(starts.is_starting(&forza()), "kept");
        assert!(starts.game_ended(&forza()), "ends with the game");
        assert!(!starts.game_ended(&forza()), "only once");
    }

    #[test]
    fn reporting_again_cancels_the_grace() {
        let t0 = Instant::now();
        let mut starts = EarlyStarts::default();
        starts.reports(Launcher::Steam, vec![bf6()], t0);
        starts.started(Launcher::Steam, bf6());
        starts.reports(Launcher::Steam, Vec::new(), t0);
        starts.reports(Launcher::Steam, vec![bf6()], t0);
        assert_eq!(starts.next_deadline(), None, "grace canceled");
        assert!(starts.expire(t0 + GRACE, |_| false).is_empty(), "kept");
    }

    #[test]
    fn another_game_starts_the_grace_of_the_first() {
        let t0 = Instant::now();
        let mut starts = EarlyStarts::default();
        starts.reports(Launcher::Steam, vec![bf6()], t0);
        starts.started(Launcher::Steam, bf6());
        assert_eq!(
            starts.reports(Launcher::Steam, vec![cyberpunk()], t0),
            [cyberpunk()],
            "second"
        );
        starts.started(Launcher::Steam, cyberpunk());
        assert_eq!(starts.next_deadline(), Some(t0 + GRACE), "first stopped");
        assert!(starts.is_starting(&bf6()) && starts.is_starting(&cyberpunk()));
    }

    #[test]
    fn launchers_are_independent() {
        let t0 = Instant::now();
        let mut starts = EarlyStarts::default();
        starts.reports(Launcher::Xbox, vec![forza()], t0);
        starts.started(Launcher::Xbox, forza());
        starts.reports(Launcher::Steam, vec![bf6()], t0);
        starts.started(Launcher::Steam, bf6());
        starts.reports(Launcher::Steam, Vec::new(), t0);
        assert_eq!(
            starts.expire(t0 + GRACE, |_| false),
            [(bf6(), Launcher::Steam)],
            "only the Steam game stopped"
        );
        assert!(
            starts.is_starting(&forza()),
            "the Xbox game keeps its start"
        );
    }

    #[test]
    fn several_xbox_games_at_once() {
        let t0 = Instant::now();
        let other = GameId::new(Store::Xbox, "Minecraft Launcher");
        let mut starts = EarlyStarts::default();
        assert_eq!(
            starts.reports(Launcher::Xbox, vec![forza()], t0),
            [forza()],
            "first"
        );
        starts.started(Launcher::Xbox, forza());
        assert_eq!(
            starts.reports(Launcher::Xbox, vec![other.clone(), forza()], t0),
            [other],
            "only the new one, whatever the order"
        );
        assert_eq!(starts.next_deadline(), None, "both still reported");
    }
}
