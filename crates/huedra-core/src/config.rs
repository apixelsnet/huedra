//! The settings file `config.toml`: schema, defaults, limits and version
//! upgrades. Feature doc: `docs/features/10-config.md`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::autohdr::AutoHdr;
use crate::color::{self, GameProfiles};
use crate::engine::{Mode, Target, Trigger};
use crate::files;
use crate::gameinfo::WikiHdr;
use crate::library::{Game, GameId, Store};
use crate::mode::DisplayMode;
use crate::paths::NormPath;
use crate::shortcut::Shortcuts;
use crate::video::{self, Assessment, PlayerHdr, StreamingSite, VideoApp, VideoKind, VideoWindow};

/// Schema version written by this build.
pub const VERSION: u32 = 1;
/// Files larger than this are refused before parsing.
pub const MAX_BYTES: u64 = 1 << 20;
/// Upper limit for start delays.
pub const MAX_DELAY: Seconds = Seconds(120);
/// Upper limit for hold times.
pub const MAX_HOLD: Seconds = Seconds(600);
/// Upper limit for retry attempts.
pub const MAX_RETRIES: u32 = 5;

/// A whole number of seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Seconds(u32);

impl Seconds {
    /// Wraps a number of seconds.
    pub const fn new(secs: u32) -> Self {
        Self(secs)
    }

    /// The number of seconds.
    pub const fn get(self) -> u32 {
        self.0
    }

    /// As a [`Duration`].
    pub fn duration(self) -> Duration {
        Duration::from_secs(u64::from(self.0))
    }
}

/// How updates are installed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum UpdatePolicy {
    /// Install signed releases automatically.
    Install,
    /// Show what is new and install when the user chooses to.
    #[default]
    Ask,
    /// Do not check.
    Off,
}

/// What closing the settings window does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CloseAction {
    /// Close the window; Huedra keeps running in the notification area.
    #[default]
    KeepRunning,
    /// Close the window and quit Huedra.
    Quit,
}

/// What Huedra does while a game runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GameHdr {
    /// Turn HDR on while the game runs.
    EnableWhileRunning,
    /// Leave HDR as it is.
    DoNotChange,
    /// The game switches HDR itself; leave it as it is.
    GameControls,
}

impl GameHdr {
    /// Text shown to the user.
    pub fn label(self) -> &'static str {
        match self {
            Self::EnableWhileRunning => "Turn HDR on",
            Self::DoNotChange => "Leave HDR alone",
            Self::GameControls => "Let the game switch HDR",
        }
    }

    /// The state it gives, as the Games list shows it.
    pub fn state_label(self) -> &'static str {
        match self {
            Self::EnableWhileRunning => "Enabled",
            Self::DoNotChange => "Not managed",
            Self::GameControls => "Game managed",
        }
    }
}

/// Which games turn HDR on when they have no HDR setting of their own
/// (Settings › Choose the games that use HDR).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GamesHdr {
    /// Every game turns HDR on (the toggle off).
    #[default]
    All,
    /// Only the games set to Turn HDR on (the toggle on).
    Chosen,
    /// The games set to Turn HDR on, and games known to support HDR: listed
    /// with HDR or limited HDR on PCGamingWiki, or with an HDR mod (the
    /// toggle and "Include games that support HDR" on).
    ChosenAndSupported,
}

/// What a game does with HDR, and whether that is its own choice or the
/// default's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolvedHdr {
    /// What Huedra does while the game runs.
    pub hdr: GameHdr,
    /// The game has its own HDR setting.
    pub own: bool,
}

/// The whole settings file. Plain data, so its fields are public.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Schema version.
    pub version: u32,
    /// Mode at start.
    pub mode: Mode,
    /// General settings.
    pub general: General,
    /// Display settings.
    pub displays: DisplaySettings,
    /// Video players and browsers.
    pub video: VideoSettings,
    /// Per-game settings and games added by hand.
    #[serde(rename = "game", skip_serializing_if = "Vec::is_empty")]
    pub games: Vec<GameSettings>,
}

/// The General page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    /// Start in the tray when Windows starts.
    pub start_with_windows: bool,
    /// Update policy.
    pub updates: UpdatePolicy,
    /// What closing the settings window does.
    pub on_close: CloseAction,
    /// Look up games on PCGamingWiki.
    pub game_info: bool,
    /// Default start delay.
    #[serde(rename = "start_delay_secs")]
    pub start_delay: Seconds,
    /// Default hold time.
    #[serde(rename = "hold_secs")]
    pub hold: Seconds,
    /// Extra attempts when a display refuses a change.
    pub retry_attempts: u32,
    /// Write window titles to the log.
    pub log_window_titles: bool,
    /// Register the keyboard shortcuts.
    pub hotkeys: bool,
    /// The keys of each shortcut.
    #[serde(skip_serializing_if = "Shortcuts::is_default")]
    pub shortcuts: Shortcuts,
    /// A Windows notification when a switch fails (never for normal ones).
    pub notify_failures: bool,
    /// Games and video do not turn HDR on while the PC runs on battery.
    pub battery_sdr: bool,
    /// The disclaimer shown on the first start was accepted. Until then the
    /// tray does not start and HDR is never changed.
    pub disclaimer_accepted: bool,
    /// The "Huedra has a new look" notice was closed, or never applied:
    /// set on the first acceptance of the disclaimer, so only people who
    /// used Huedra before the new window see it once.
    pub new_look_seen: bool,
    /// Windows Auto HDR for games without a choice of their own. Off unless
    /// the user turns it on.
    pub auto_hdr: bool,
    /// NVIDIA RTX HDR for games without a choice of their own. Off unless
    /// the user turns it on.
    pub rtx_hdr: bool,
    /// Look up HDR mods (RenoDX and Luma) for the games.
    pub hdr_mods: bool,
    /// The HDR mods notice (online play, anti-cheat, responsibility) was
    /// accepted. Nothing is installed before that.
    pub mods_disclaimer_accepted: bool,
    /// Which games without an HDR setting of their own turn HDR on. Always
    /// written: a file without it predates the setting (see
    /// [`Config::parse`]).
    pub games_hdr: GamesHdr,
}

impl Default for General {
    fn default() -> Self {
        Self {
            start_with_windows: true,
            updates: UpdatePolicy::Ask,
            on_close: CloseAction::KeepRunning,
            game_info: true,
            start_delay: Seconds(0),
            hold: Seconds(10),
            retry_attempts: 2,
            log_window_titles: false,
            hotkeys: true,
            shortcuts: Shortcuts::default(),
            notify_failures: true,
            battery_sdr: false,
            disclaimer_accepted: false,
            new_look_seen: false,
            auto_hdr: false,
            rtx_hdr: false,
            hdr_mods: true,
            mods_disclaimer_accepted: false,
            games_hdr: GamesHdr::All,
        }
    }
}

/// The Displays page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DisplaySettings {
    /// Device paths of HDR displays the user excluded. Every other HDR
    /// display is managed, including ones connected later.
    pub unmanaged: Vec<String>,
    /// A game or video turns HDR on only for the display its window is
    /// on. Off: every managed display switches together.
    pub content_only: bool,
    /// The displays Always HDR mode and the shortcut turn on.
    pub manual: ManualDisplays,
}

/// The displays Always HDR mode and the "Turn HDR on or off" shortcut turn
/// on, which have no window to follow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ManualDisplays {
    /// The main display (the Windows primary display), so a second
    /// monitor stays in SDR.
    #[default]
    Main,
    /// Every managed display.
    All,
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self {
            unmanaged: Vec::new(),
            content_only: true,
            manual: ManualDisplays::Main,
        }
    }
}

/// The Video players page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct VideoSettings {
    /// Words in a player's title that mark HDR video.
    pub keywords: Vec<String>,
    /// Video in a window does not change the display.
    pub full_screen_only: bool,
    /// With NVIDIA RTX Video HDR on, full-screen SDR video with sound turns
    /// HDR on too, so the driver can convert it.
    pub sdr_with_rtx: bool,
    /// Streaming sites where full-screen video counts as HDR (the browser
    /// extension marks it); none unless chosen.
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    pub sites: BTreeSet<StreamingSite>,
    /// Overrides the default hold time for video.
    #[serde(rename = "hold_secs", skip_serializing_if = "Option::is_none")]
    pub hold: Option<Seconds>,
    /// Per-program choices; programs not listed use
    /// [`PlayerHdr::WhenHdrPlays`].
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub apps: BTreeMap<VideoApp, PlayerHdr>,
}

impl Default for VideoSettings {
    fn default() -> Self {
        Self {
            keywords: default_keywords(),
            full_screen_only: true,
            sdr_with_rtx: true,
            sites: BTreeSet::new(),
            hold: None,
            apps: BTreeMap::new(),
        }
    }
}

/// The words that mark HDR video in a player's title unless changed.
pub fn default_keywords() -> Vec<String> {
    ["HDR", "HDR10", "Dolby Vision", "DoVi", "BT.2020"]
        .map(String::from)
        .to_vec()
}

impl VideoSettings {
    /// The choice for one program.
    pub fn mode(&self, app: VideoApp) -> PlayerHdr {
        self.apps.get(&app).copied().unwrap_or_default()
    }

    /// Sets the choice for one program; the default is not written.
    pub fn set_mode(&mut self, app: VideoApp, mode: PlayerHdr) {
        if mode == PlayerHdr::default() {
            self.apps.remove(&app);
        } else {
            self.apps.insert(app, mode);
        }
    }

    /// Sets the keywords from one line separated by commas; an empty line
    /// restores the default words.
    pub fn set_keywords_text(&mut self, text: &str) {
        let keywords = video::parse_keywords(text);
        self.keywords = if keywords.is_empty() {
            default_keywords()
        } else {
            keywords
        };
    }

    /// Turns the rule for one streaming site on or off.
    pub fn set_site(&mut self, site: StreamingSite, on: bool) {
        if on {
            self.sites.insert(site);
        } else {
            self.sites.remove(&site);
        }
    }

    /// Decides for one program from its windows; `rtx_on` is whether
    /// NVIDIA RTX Video HDR is turned on.
    pub fn assess(&self, app: VideoApp, rtx_on: bool, windows: &[VideoWindow]) -> Assessment {
        video::assess(
            app,
            self.mode(app),
            &self.keywords,
            &self.sites,
            self.full_screen_only,
            self.sdr_with_rtx && rtx_on,
            windows,
        )
    }
}

/// Settings for one game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameSettings {
    /// The game.
    pub id: GameId,
    /// Name, for games added by hand.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Program, for games added by hand.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exe: Option<String>,
    /// What to do while it runs; unset follows [`General::games_hdr`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hdr: Option<GameHdr>,
    /// Overrides the default start delay.
    #[serde(
        default,
        rename = "start_delay_secs",
        skip_serializing_if = "Option::is_none"
    )]
    pub start_delay: Option<Seconds>,
    /// Overrides the default hold time.
    #[serde(default, rename = "hold_secs", skip_serializing_if = "Option::is_none")]
    pub hold: Option<Seconds>,
    /// Start through `huedra launch` (shown in the Games page).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub launch_with_hdr: bool,
    /// Turn HDR on as soon as Steam reports the game running, before its
    /// window shows (Steam games only; see `early_start`). Unset means on;
    /// only a game switched off writes `false`. See [`Config::early_start`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steam_start: Option<bool>,
    /// Turn HDR on as soon as the Xbox app starts the game, before its
    /// window shows (Xbox games only; see `early_start`). Unset means on;
    /// only a game switched off writes `false`. See [`Config::early_start`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub xbox_start: Option<bool>,
    /// Windows Auto HDR for the game's programs; unset follows
    /// [`General::auto_hdr`].
    #[serde(default, skip_serializing_if = "is_windows_auto_hdr")]
    pub auto_hdr: AutoHdr,
    /// NVIDIA RTX HDR for the game's programs; unset follows
    /// [`General::rtx_hdr`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rtx_hdr: Option<bool>,
    /// The game's programs Huedra saw running, which get its Auto HDR and
    /// RTX HDR settings (full paths).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub programs: Vec<String>,
    /// The name of the HDR mod Huedra installed for the game, while it is
    /// installed. Auto HDR and RTX HDR stay off for the game meanwhile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hdr_mod: Option<String>,
    /// An HDR mod found in the game's folders that Huedra did not install
    /// (put there by hand), as the settings window last saw it. Auto HDR and
    /// RTX HDR stay off for the game as well; Huedra never touches its files.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub found_mod: Option<String>,
    /// The resolution and refresh rate of the display the game is on while
    /// it runs; `None` keeps the one set in Windows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_mode: Option<DisplayMode>,
    /// Color profile (file name of an installed ICC profile) used in SDR
    /// on the game's display while it runs; unset leaves Windows' choice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sdr_profile: Option<String>,
    /// Color profile used in HDR on the game's display while it runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hdr_profile: Option<String>,
}

impl GameSettings {
    /// Settings with every value at its default.
    pub fn new(id: GameId) -> Self {
        Self {
            id,
            name: String::new(),
            exe: None,
            hdr: None,
            start_delay: None,
            hold: None,
            launch_with_hdr: false,
            steam_start: None,
            xbox_start: None,
            auto_hdr: AutoHdr::Windows,
            rtx_hdr: None,
            programs: Vec::new(),
            hdr_mod: None,
            found_mod: None,
            display_mode: None,
            sdr_profile: None,
            hdr_profile: None,
        }
    }

    /// The color profiles the game asks for.
    pub fn profiles(&self) -> GameProfiles {
        GameProfiles {
            sdr: self.sdr_profile.clone(),
            hdr: self.hdr_profile.clone(),
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: VERSION,
            mode: Mode::Automatic,
            general: General::default(),
            displays: DisplaySettings::default(),
            video: VideoSettings::default(),
            games: Vec::new(),
        }
    }
}

/// The settings file could not be used.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    /// Reading or writing failed.
    #[error("could not access the settings file: {0}")]
    Io(#[from] std::io::Error),
    /// The text is not valid TOML or does not fit the schema.
    #[error("the settings file is not valid: {0}")]
    Invalid(String),
    /// Written by a newer version of Huedra.
    #[error("the settings file was written by a newer version of Huedra (schema {0})")]
    Newer(u32),
}

impl Config {
    /// Parses settings text, upgrading older schemas and bringing values into
    /// range.
    ///
    /// # Errors
    /// [`ConfigError`] for oversized, invalid or newer files.
    pub fn parse(text: &str) -> Result<Self, ConfigError> {
        // Notepad and Windows PowerShell 5.1 may start the file with a BOM.
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        if text.len() as u64 > MAX_BYTES {
            return Err(ConfigError::Invalid("larger than 1 MB".into()));
        }
        let table: toml::Table = text
            .parse()
            .map_err(|e: toml::de::Error| ConfigError::Invalid(e.message().to_owned()))?;
        let version = table
            .get("version")
            .and_then(toml::Value::as_integer)
            .unwrap_or(i64::from(VERSION));
        if version > i64::from(VERSION) {
            return Err(ConfigError::Newer(
                u32::try_from(version).unwrap_or(u32::MAX),
            ));
        }
        // Version 1 is the first schema; upgrades from later versions go here.
        // Within version 1: files from before `games_hdr` wrote "Turn HDR on"
        // for every game Huedra recorded, as the only default there was, so
        // those values follow the default now. Older versions read a missing
        // `hdr` as "Turn HDR on", so going back keeps working.
        let before_games_hdr = !table
            .get("general")
            .and_then(toml::Value::as_table)
            .is_some_and(|g| g.contains_key("games_hdr"));
        let mut config: Self = table
            .try_into()
            .map_err(|e: toml::de::Error| ConfigError::Invalid(e.message().to_owned()))?;
        if before_games_hdr {
            for game in &mut config.games {
                if game.hdr == Some(GameHdr::EnableWhileRunning) {
                    game.hdr = None;
                }
            }
        }
        config.version = VERSION;
        config.clamp();
        Ok(config)
    }

    /// The settings as TOML text.
    ///
    /// # Errors
    /// [`ConfigError::Invalid`] if serialization fails (it should not).
    pub fn to_toml(&self) -> Result<String, ConfigError> {
        toml::to_string_pretty(self).map_err(|e| ConfigError::Invalid(e.to_string()))
    }

    /// Loads the file; a missing file gives the defaults.
    ///
    /// # Errors
    /// See [`Self::parse`].
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        match files::read_limited(path, MAX_BYTES)? {
            Some(text) => Self::parse(&text),
            None => Ok(Self::default()),
        }
    }

    /// Saves the file atomically.
    ///
    /// # Errors
    /// I/O errors.
    pub fn save(&self, path: &Path) -> Result<(), ConfigError> {
        files::write_atomic(path, self.to_toml()?.as_bytes())?;
        Ok(())
    }

    fn clamp(&mut self) {
        let g = &mut self.general;
        g.start_delay = g.start_delay.min(MAX_DELAY);
        g.hold = g.hold.min(MAX_HOLD);
        g.retry_attempts = g.retry_attempts.min(MAX_RETRIES);
        self.video.hold = self.video.hold.map(|h| h.min(MAX_HOLD));
        for game in &mut self.games {
            game.start_delay = game.start_delay.map(|d| d.min(MAX_DELAY));
            game.hold = game.hold.map(|h| h.min(MAX_HOLD));
            // Only plain file names reach Windows, never a path.
            for profile in [&mut game.sdr_profile, &mut game.hdr_profile] {
                if profile
                    .as_deref()
                    .is_some_and(|p| !color::is_profile_name(p))
                {
                    *profile = None;
                }
            }
        }
    }

    /// The color profiles a game asks for while it runs, or `None` when it
    /// asks for none.
    pub fn color_profiles(&self, id: &GameId) -> Option<GameProfiles> {
        self.game(id)
            .map(GameSettings::profiles)
            .filter(|p| !p.is_empty())
    }

    /// Settings for a game, if any were saved.
    pub fn game(&self, id: &GameId) -> Option<&GameSettings> {
        self.games.iter().find(|g| &g.id == id)
    }

    /// Settings for a game, created with defaults when missing.
    pub fn game_mut(&mut self, id: &GameId) -> &mut GameSettings {
        if let Some(i) = self.games.iter().position(|g| &g.id == id) {
            &mut self.games[i]
        } else {
            self.games.push(GameSettings::new(id.clone()));
            let last = self.games.len() - 1;
            &mut self.games[last]
        }
    }

    /// Games the user added by hand, as library entries.
    pub fn manual_games(&self) -> Vec<Game> {
        self.games
            .iter()
            .filter_map(|s| {
                let exe = s.exe.clone()?;
                let folder = NormPath::new(&exe)
                    .parent()
                    .map(|_| parent_as_written(&exe))
                    .unwrap_or_default();
                let name = if s.name.is_empty() {
                    crate::paths::display_name(&exe).to_owned()
                } else {
                    s.name.clone()
                };
                Some(Game {
                    id: s.id.clone(),
                    name,
                    store: Store::Manual,
                    install_dir: folder,
                    exe: Some(exe),
                })
            })
            .collect()
    }

    /// The games setting in effect: "Include games that support HDR" needs
    /// game information, so without it only the chosen games turn HDR on.
    pub fn games_hdr(&self) -> GamesHdr {
        match self.general.games_hdr {
            GamesHdr::ChosenAndSupported if !self.general.game_info => GamesHdr::Chosen,
            other => other,
        }
    }

    /// The HDR setting a game chose itself, if any.
    pub fn own_hdr(&self, id: &GameId) -> Option<GameHdr> {
        self.game(id).and_then(|s| s.hdr)
    }

    /// What a game does with HDR: its own choice, or else what the games
    /// setting gives it. `wiki` gives what PCGamingWiki says about the game
    /// ([`WikiHdr::Unknown`] when not looked up); it is called only when the
    /// answer depends on it.
    pub fn game_hdr(&self, id: &GameId, wiki: impl FnOnce() -> WikiHdr) -> ResolvedHdr {
        match self.own_hdr(id) {
            Some(hdr) => ResolvedHdr { hdr, own: true },
            None => ResolvedHdr {
                hdr: self.default_hdr(id, wiki),
                own: false,
            },
        }
    }

    /// What the games setting gives a game that has no HDR setting of its
    /// own. `wiki` as in [`Self::game_hdr`].
    pub fn default_hdr(&self, id: &GameId, wiki: impl FnOnce() -> WikiHdr) -> GameHdr {
        let on = match self.games_hdr() {
            GamesHdr::All => true,
            GamesHdr::Chosen => false,
            GamesHdr::ChosenAndSupported => {
                self.has_mod(id) || matches!(wiki(), WikiHdr::Supported | WikiHdr::Limited)
            }
        };
        if on {
            GameHdr::EnableWhileRunning
        } else {
            GameHdr::DoNotChange
        }
    }

    /// Sets a game's own HDR setting; `None` makes it follow the default.
    /// A choice equal to the default is still stored, so a later change of
    /// the default does not move it.
    pub fn set_game_hdr(&mut self, id: &GameId, hdr: Option<GameHdr>) {
        if hdr.is_none() && self.game(id).is_none() {
            return;
        }
        self.game_mut(id).hdr = hdr;
    }

    /// Makes a game turn HDR on when it would not, by its own setting.
    /// Returns whether its setting changed.
    pub fn ensure_hdr_on(&mut self, id: &GameId, wiki: impl FnOnce() -> WikiHdr) -> bool {
        if self.game_hdr(id, wiki).hdr == GameHdr::EnableWhileRunning {
            return false;
        }
        self.game_mut(id).hdr = Some(GameHdr::EnableWhileRunning);
        true
    }

    /// Makes the given games follow the default ("Use the default for
    /// all"). Returns how many changed.
    pub fn reset_game_hdr<'a>(&mut self, ids: impl IntoIterator<Item = &'a GameId>) -> usize {
        let mut changed = 0;
        for id in ids {
            if let Some(settings) = self.games.iter_mut().find(|g| &g.id == id)
                && settings.hdr.take().is_some()
            {
                changed += 1;
            }
        }
        changed
    }

    /// The trigger a running game produces, or `None` when Huedra should
    /// leave HDR alone for it. `wiki` as in [`Self::game_hdr`].
    pub fn trigger_for(&self, game: &Game, wiki: impl FnOnce() -> WikiHdr) -> Option<Trigger> {
        if self.game_hdr(&game.id, wiki).hdr != GameHdr::EnableWhileRunning {
            return None;
        }
        let settings = self.game(&game.id);
        Some(Trigger {
            label: game.name.clone(),
            delay: settings
                .and_then(|s| s.start_delay)
                .unwrap_or(self.general.start_delay)
                .duration(),
            hold: settings
                .and_then(|s| s.hold)
                .unwrap_or(self.general.hold)
                .duration(),
            target: Target::All,
        })
    }

    /// Whether HDR turns on when the game's launcher starts it ("When I
    /// press Play in Steam", "When I press Play in the Xbox app"): on unless
    /// the game was switched off; always off for other stores.
    pub fn early_start(&self, game: &Game) -> bool {
        let settings = self.game(&game.id);
        let switch = match game.store {
            Store::Steam => settings.and_then(|s| s.steam_start),
            Store::Xbox => settings.and_then(|s| s.xbox_start),
            _ => return false,
        };
        switch.unwrap_or(true)
    }

    /// Switches [`Self::early_start`] for a game. On is the default and is
    /// not written; games of other stores are left as they are.
    pub fn set_early_start(&mut self, game: &Game, on: bool) {
        let value = (!on).then_some(false);
        match game.store {
            Store::Steam => self.game_mut(&game.id).steam_start = value,
            Store::Xbox => self.game_mut(&game.id).xbox_start = value,
            _ => {}
        }
    }

    /// The trigger that turns HDR on when the game's launcher starts it, for
    /// a game that turns HDR on with [`Self::early_start`] on: no delay
    /// (its window is not there yet), the game's hold time.
    pub fn early_start_trigger(
        &self,
        game: &Game,
        wiki: impl FnOnce() -> WikiHdr,
    ) -> Option<Trigger> {
        if !self.early_start(game) {
            return None;
        }
        self.trigger_for(game, wiki).map(|trigger| Trigger {
            delay: Duration::ZERO,
            ..trigger
        })
    }

    /// The trigger of video in a program.
    pub fn video_trigger(&self, app: VideoApp, kind: VideoKind) -> Trigger {
        Trigger {
            label: video::trigger_label(app, kind),
            delay: self.general.start_delay.duration(),
            hold: self.video.hold.unwrap_or(self.general.hold).duration(),
            target: Target::All,
        }
    }

    /// The HDR mod installed for a game, if any.
    pub fn hdr_mod(&self, id: &GameId) -> Option<&str> {
        self.game(id).and_then(|s| s.hdr_mod.as_deref())
    }

    /// Whether a game has an HDR mod, installed by Huedra or by hand.
    pub fn has_mod(&self, id: &GameId) -> bool {
        self.game(id)
            .is_some_and(|s| s.hdr_mod.is_some() || s.found_mod.is_some())
    }

    /// Whether Windows Auto HDR is on for a game: its own choice or the
    /// default, and always off while an HDR mod is installed.
    pub fn auto_hdr_on(&self, id: &GameId) -> bool {
        !self.has_mod(id)
            && self
                .game(id)
                .map(|s| s.auto_hdr)
                .unwrap_or_default()
                .is_on(self.general.auto_hdr)
    }

    /// Whether NVIDIA RTX HDR is on for a game: its own choice or the
    /// default, and always off while an HDR mod is installed.
    pub fn rtx_hdr_on(&self, id: &GameId) -> bool {
        !self.has_mod(id)
            && self
                .game(id)
                .and_then(|s| s.rtx_hdr)
                .unwrap_or(self.general.rtx_hdr)
    }

    /// Sets a game's RTX HDR switch, following the default when the choice
    /// is what the default gives.
    pub fn set_rtx_hdr(&mut self, id: &GameId, on: bool) {
        let default = self.general.rtx_hdr;
        self.game_mut(id).rtx_hdr = (on != default).then_some(on);
    }

    /// Sets a game's Auto HDR switch, following the default when the choice
    /// is what the default gives.
    pub fn set_auto_hdr(&mut self, id: &GameId, on: bool) {
        let default = self.general.auto_hdr;
        self.game_mut(id).auto_hdr = AutoHdr::choose(on, default);
    }

    /// Whether an HDR-capable display is managed.
    pub fn is_managed(&self, device_path: &str) -> bool {
        !self
            .displays
            .unmanaged
            .iter()
            .any(|d| d.eq_ignore_ascii_case(device_path))
    }

    /// Number of attempts per switch (first try plus retries).
    pub fn attempts(&self) -> u32 {
        1 + self.general.retry_attempts
    }
}

fn is_windows_auto_hdr(choice: &AutoHdr) -> bool {
    *choice == AutoHdr::Windows
}

/// The folder part of a path, keeping its original case.
fn parent_as_written(path: &str) -> String {
    path.rfind(['\\', '/'])
        .map(|i| path[..i].to_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unknown() -> WikiHdr {
        WikiHdr::Unknown
    }

    fn steam_game(app: &str) -> Game {
        Game {
            id: GameId::new(Store::Steam, app),
            name: format!("Game {app}"),
            store: Store::Steam,
            install_dir: format!(r"D:\Steam\common\{app}"),
            exe: None,
        }
    }

    #[test]
    fn own_choice_wins_over_the_default() {
        let game = steam_game("1");
        let mut config = Config::default();
        assert_eq!(
            config.general.games_hdr,
            GamesHdr::All,
            "default: all games"
        );
        let follows = config.game_hdr(&game.id, unknown);
        assert_eq!(
            (follows.hdr, follows.own),
            (GameHdr::EnableWhileRunning, false),
            "follows: on"
        );
        config.general.games_hdr = GamesHdr::Chosen;
        assert!(
            config.trigger_for(&game, unknown).is_none(),
            "follows: left alone"
        );
        config.set_game_hdr(&game.id, Some(GameHdr::EnableWhileRunning));
        assert!(
            config.trigger_for(&game, unknown).is_some(),
            "own choice wins"
        );
        config.general.games_hdr = GamesHdr::All;
        config.set_game_hdr(&game.id, Some(GameHdr::DoNotChange));
        assert!(
            config.trigger_for(&game, unknown).is_none(),
            "own choice wins"
        );
        config.set_game_hdr(&game.id, Some(GameHdr::EnableWhileRunning));
        config.general.games_hdr = GamesHdr::Chosen;
        assert!(
            config.game_hdr(&game.id, unknown).own,
            "a choice equal to the old default stays the game's own"
        );
        config.set_game_hdr(&game.id, None);
        assert!(!config.game_hdr(&game.id, unknown).own, "follows again");
        let other = GameId::from_raw("steam:2");
        config.set_game_hdr(&other, None);
        assert!(config.game(&other).is_none(), "following writes no entry");
    }

    #[test]
    fn each_games_setting_against_each_support() {
        let wiki = [
            (WikiHdr::Supported, true),
            (WikiHdr::Limited, true),
            (WikiHdr::NotSupported, false),
            (WikiHdr::Hackable, false),
            (WikiHdr::Unknown, false),
        ];
        let id = GameId::from_raw("steam:1");
        let mut config = Config::default();
        for (support, _) in wiki {
            config.general.games_hdr = GamesHdr::All;
            assert_eq!(
                config.game_hdr(&id, || support).hdr,
                GameHdr::EnableWhileRunning,
                "all: {support:?}"
            );
            config.general.games_hdr = GamesHdr::Chosen;
            assert_eq!(
                config.game_hdr(&id, || support).hdr,
                GameHdr::DoNotChange,
                "chosen: {support:?}"
            );
        }
        config.general.games_hdr = GamesHdr::ChosenAndSupported;
        for (support, on) in wiki {
            assert_eq!(
                config.game_hdr(&id, || support).hdr == GameHdr::EnableWhileRunning,
                on,
                "chosen and supported: {support:?}"
            );
        }
        config.game_mut(&id).found_mod = Some("Luma".into());
        assert_eq!(
            config.game_hdr(&id, unknown).hdr,
            GameHdr::EnableWhileRunning,
            "a mod found in the folder counts"
        );
        config.game_mut(&id).found_mod = None;
        config.game_mut(&id).hdr_mod = Some("RenoDX".into());
        assert_eq!(
            config.game_hdr(&id, unknown).hdr,
            GameHdr::EnableWhileRunning,
            "a mod installed by Huedra counts"
        );
        config.game_mut(&id).hdr_mod = None;
        config.general.game_info = false;
        assert_eq!(
            config.games_hdr(),
            GamesHdr::Chosen,
            "needs game information"
        );
        assert_eq!(
            config.game_hdr(&id, || WikiHdr::Supported).hdr,
            GameHdr::DoNotChange,
            "without game information only chosen games"
        );
        let mut asked = false;
        config.general.games_hdr = GamesHdr::Chosen;
        let _ = config.game_hdr(&id, || {
            asked = true;
            WikiHdr::Supported
        });
        assert!(!asked, "game information read only when needed");
    }

    #[test]
    fn early_start_follows_the_games_setting() {
        let game = steam_game("2807960");
        let mut config = Config::default();
        config.general.games_hdr = GamesHdr::Chosen;
        assert!(
            config.early_start_trigger(&game, unknown).is_none(),
            "a following game: nothing at Play"
        );
        config.general.games_hdr = GamesHdr::ChosenAndSupported;
        assert!(
            config
                .early_start_trigger(&game, || WikiHdr::NotSupported)
                .is_none(),
            "not supported: nothing at Play"
        );
        assert!(
            config
                .early_start_trigger(&game, || WikiHdr::Supported)
                .is_some(),
            "supported: on at Play"
        );
    }

    #[test]
    fn files_from_before_the_games_setting_follow_it() {
        let old = r#"
            [general]
            hold_secs = 10
            [[game]]
            id = "steam:1"
            hdr = "enable-while-running"
            [[game]]
            id = "steam:2"
            hdr = "do-not-change"
            [[game]]
            id = "steam:3"
            hdr = "game-controls"
        "#;
        let config = Config::parse(old).expect("parse");
        let own = |n: &str| config.own_hdr(&GameId::from_raw(n));
        assert_eq!(own("steam:1"), None, "Turn HDR on follows the default");
        assert_eq!(own("steam:2"), Some(GameHdr::DoNotChange), "kept");
        assert_eq!(own("steam:3"), Some(GameHdr::GameControls), "kept");
        assert_eq!(
            config.general.games_hdr,
            GamesHdr::All,
            "behavior unchanged"
        );
        let mut new = config.clone();
        new.set_game_hdr(
            &GameId::from_raw("steam:1"),
            Some(GameHdr::EnableWhileRunning),
        );
        let text = new.to_toml().expect("serialize");
        assert!(
            text.contains("games_hdr = \"all\""),
            "always written: {text}"
        );
        let again = Config::parse(&text).expect("again");
        assert_eq!(
            again.own_hdr(&GameId::from_raw("steam:1")),
            Some(GameHdr::EnableWhileRunning),
            "a new file keeps an explicit Turn HDR on"
        );
        assert_eq!(again, new, "round trip");
        let text = config.to_toml().expect("serialize");
        let hdr_lines = text
            .lines()
            .filter(|l| l.trim_start().starts_with("hdr = "))
            .count();
        assert_eq!(hdr_lines, 2, "followers write no hdr: {text}");
        assert!(
            matches!(
                Config::parse("[general]\ngames_hdr = \"some\"\n"),
                Err(ConfigError::Invalid(_))
            ),
            "unknown value"
        );
        let both = Config::parse("[general]\ngames_hdr = \"chosen-and-supported\"\n").ok();
        assert_eq!(
            both.map(|c| c.general.games_hdr),
            Some(GamesHdr::ChosenAndSupported),
            "read"
        );
    }

    #[test]
    fn reset_and_ensure() {
        let mut config = Config::default();
        config.general.games_hdr = GamesHdr::Chosen;
        let a = GameId::from_raw("steam:1");
        let b = GameId::from_raw("steam:2");
        config.set_game_hdr(&a, Some(GameHdr::DoNotChange));
        config.set_game_hdr(&b, Some(GameHdr::GameControls));
        let c = GameId::from_raw("steam:3");
        config.game_mut(&c).hold = Some(Seconds(3));
        assert_eq!(config.reset_game_hdr([&a, &b, &c]), 2, "two reset");
        assert!(config.games.iter().all(|g| g.hdr.is_none()), "none left");
        assert_eq!(
            config.default_hdr(&a, unknown),
            GameHdr::DoNotChange,
            "default"
        );
        assert!(config.ensure_hdr_on(&a, unknown), "set to Turn HDR on");
        assert_eq!(config.own_hdr(&a), Some(GameHdr::EnableWhileRunning), "own");
        assert!(!config.ensure_hdr_on(&a, unknown), "already on");
        config.general.games_hdr = GamesHdr::All;
        assert!(
            !config.ensure_hdr_on(&b, unknown),
            "on by default: unchanged"
        );
        assert_eq!(config.own_hdr(&b), None, "still follows");
    }

    #[test]
    fn a_thousand_games() {
        let mut config = Config::default();
        config.general.games_hdr = GamesHdr::Chosen;
        for n in 0..1000 {
            let settings = config.game_mut(&GameId::new(Store::Steam, &n.to_string()));
            settings.programs = vec![format!(r"D:\Steam\steamapps\common\Game {n}\Game{n}.exe")];
            if n % 10 == 0 {
                settings.hdr = Some(GameHdr::EnableWhileRunning);
            }
        }
        let text = config.to_toml().expect("serialize");
        assert!((text.len() as u64) < MAX_BYTES / 4, "{} bytes", text.len());
        let read = Config::parse(&text).expect("parse");
        assert_eq!(read, config, "round trip");
        let on = (0..1000)
            .filter(|n| {
                read.trigger_for(&steam_game(&n.to_string()), unknown)
                    .is_some()
            })
            .count();
        assert_eq!(on, 100, "only the chosen games");
    }

    #[test]
    fn defaults_round_trip() {
        let config = Config::default();
        let text = config.to_toml().expect("serialize");
        assert_eq!(Config::parse(&text).expect("parse"), config, "round trip");
        assert_eq!(Config::parse("").expect("empty"), config, "empty file");
        assert_eq!(config.general.hold, Seconds(10), "default hold");
        assert!(config.general.game_info, "game info on by default");
        assert_eq!(config.general.updates, UpdatePolicy::Ask, "updates");
        assert_eq!(
            config.general.on_close,
            CloseAction::KeepRunning,
            "closing the window keeps Huedra running"
        );
        assert_eq!(config.attempts(), 3, "one try plus two retries");
    }

    #[test]
    fn close_action() {
        let config = Config::parse("[general]\non_close = \"quit\"\n").expect("parse");
        assert_eq!(config.general.on_close, CloseAction::Quit, "quit");
        let text = config.to_toml().expect("serialize");
        assert!(text.contains("on_close = \"quit\""), "written as {text}");
    }

    #[test]
    fn new_look_is_unseen_in_older_files() {
        let older = Config::parse("[general]\ndisclaimer_accepted = true").expect("parse");
        assert!(older.general.disclaimer_accepted, "accepted before");
        assert!(!older.general.new_look_seen, "notice not seen yet");
        let mut seen = older;
        seen.general.new_look_seen = true;
        let text = seen.to_toml().expect("serialize");
        assert!(text.contains("new_look_seen = true"), "written as {text}");
    }

    #[test]
    fn reads_and_clamps() {
        let text = r#"
            version = 1
            mode = "always-hdr"
            unknown_key = "ignored"
            [general]
            hold_secs = 99999
            [[game]]
            id = "steam:1091500"
            hdr = "do-not-change"
            [[game]]
            id = "manual:tool"
            name = "Tool"
            exe = 'C:\Games\Tool\Tool.exe'
            hold_secs = 5
        "#;
        let config = Config::parse(text).expect("parse");
        assert_eq!(config.mode, Mode::AlwaysHdr, "mode");
        assert_eq!(config.general.hold, MAX_HOLD, "clamped");
        let manual = config.manual_games();
        assert_eq!(manual.len(), 1, "one manual game");
        assert_eq!(manual[0].install_dir, r"C:\Games\Tool", "folder");
        let trigger = config
            .trigger_for(&manual[0], unknown)
            .expect("enabled by default");
        assert_eq!(trigger.hold, Duration::from_secs(5), "own hold time");
        let steam = Game {
            id: GameId::from_raw("steam:1091500"),
            name: "Cyberpunk 2077".into(),
            store: Store::Steam,
            install_dir: r"D:\x".into(),
            exe: None,
        };
        assert!(
            config.trigger_for(&steam, unknown).is_none(),
            "do not change"
        );
    }

    #[test]
    fn video_settings() {
        let text = r#"
            [video]
            full_screen_only = false
            hold_secs = 4
            [video.apps]
            mpv-net = "while-open"
            chrome = "never"
        "#;
        let config = Config::parse(text).expect("parse");
        assert_eq!(
            config.video.mode(VideoApp::MpvNet),
            PlayerHdr::WhileOpen,
            "listed"
        );
        assert_eq!(
            config.video.mode(VideoApp::Chrome),
            PlayerHdr::Never,
            "browser"
        );
        assert_eq!(
            config.video.mode(VideoApp::Vlc),
            PlayerHdr::WhenHdrPlays,
            "default"
        );
        assert_eq!(config.video.keywords.len(), 5, "default keywords kept");
        let trigger = config.video_trigger(VideoApp::Mpv, VideoKind::Hdr);
        assert_eq!(trigger.label, "HDR video in mpv", "label");
        assert_eq!(trigger.hold, Duration::from_secs(4), "video hold");
        let text = config.to_toml().expect("serialize");
        assert!(
            text.contains("mpv-net = \"while-open\""),
            "keys written: {text}"
        );
        assert_eq!(Config::parse(&text).expect("again"), config, "round trip");
        assert!(
            Config::default().video.full_screen_only,
            "full screen by default"
        );
        assert!(config.video.sdr_with_rtx, "SDR video with RTX by default");
        let off = Config::parse("[video]\nsdr_with_rtx = false").expect("parse");
        assert!(!off.video.sdr_with_rtx, "turned off");
        assert!(config.video.sites.is_empty(), "no sites by default");
        let mut sites =
            Config::parse("[video]\nsites = [\"hbo-max\", \"netflix\"]").expect("parse");
        assert_eq!(
            sites.video.sites,
            BTreeSet::from([StreamingSite::Netflix, StreamingSite::HboMax]),
            "sites read"
        );
        sites.video.set_site(StreamingSite::HboMax, false);
        let text = sites.to_toml().expect("serialize");
        assert!(text.contains("sites = [\"netflix\"]"), "written: {text}");
        assert_eq!(Config::parse(&text).expect("again"), sites, "round trip");
    }

    #[test]
    fn video_edits() {
        let mut video = VideoSettings::default();
        video.set_mode(VideoApp::Vlc, PlayerHdr::Never);
        assert_eq!(video.mode(VideoApp::Vlc), PlayerHdr::Never, "set");
        video.set_mode(VideoApp::Vlc, PlayerHdr::WhenHdrPlays);
        assert!(video.apps.is_empty(), "default not written");
        video.set_keywords_text("HLG, PQ");
        assert_eq!(video.keywords, ["HLG", "PQ"].map(String::from), "typed");
        video.set_keywords_text("  ");
        assert_eq!(video.keywords, default_keywords(), "empty restores");
    }

    #[test]
    fn accepts_byte_order_mark() {
        let config = Config::parse("\u{feff}mode = \"always-sdr\"").expect("parse");
        assert_eq!(config.mode, Mode::AlwaysSdr, "BOM ignored");
    }

    #[test]
    fn rejects_bad_files() {
        assert!(
            matches!(Config::parse("version = 99"), Err(ConfigError::Newer(99))),
            "newer"
        );
        assert!(
            matches!(Config::parse("mode = 3"), Err(ConfigError::Invalid(_))),
            "wrong type"
        );
        let huge = "#".repeat(2 << 20);
        assert!(
            matches!(Config::parse(&huge), Err(ConfigError::Invalid(_))),
            "size"
        );
    }

    #[test]
    fn game_mut_inserts_once() {
        let mut config = Config::default();
        let id = GameId::from_raw("steam:1");
        config.game_mut(&id).hdr = Some(GameHdr::DoNotChange);
        config.game_mut(&id).hold = Some(Seconds(3));
        assert_eq!(config.games.len(), 1, "one entry");
        assert!(config.is_managed("x"), "managed by default");
        config.displays.unmanaged.push("X".into());
        assert!(!config.is_managed("x"), "excluded");
    }

    #[test]
    fn early_start_trigger() {
        let game = |store: Store, id: &str| Game {
            id: GameId::new(store, id),
            name: "Battlefield 6".into(),
            store,
            install_dir: r"D:\Steam\common\Battlefield 6".into(),
            exe: None,
        };
        let steam = game(Store::Steam, "2807960");
        let mut config = Config::default();
        assert!(
            config.early_start_trigger(&steam, unknown).is_some(),
            "on by default, with no entry for the game"
        );
        let settings = config.game_mut(&steam.id);
        settings.start_delay = Some(Seconds(8));
        settings.hold = Some(Seconds(4));
        let trigger = config.early_start_trigger(&steam, unknown);
        assert_eq!(
            trigger.as_ref().map(|t| (t.delay, t.hold)),
            Some((Duration::ZERO, Duration::from_secs(4))),
            "no delay, the game's hold"
        );
        let text = toml::to_string(&config).unwrap_or_default();
        assert!(
            text.contains("steam:2807960") && !text.contains("steam_start"),
            "the default is not written"
        );
        config.set_early_start(&steam, false);
        assert!(
            config.early_start_trigger(&steam, unknown).is_none(),
            "switched off"
        );
        let text = toml::to_string(&config).unwrap_or_default();
        assert!(text.contains("steam_start = false"), "off is written");
        config.set_early_start(&steam, true);
        assert!(config.early_start(&steam), "back on");
        let text = toml::to_string(&config).unwrap_or_default();
        assert!(!text.contains("steam_start"), "on is not written");
        config.game_mut(&steam.id).hdr = Some(GameHdr::GameControls);
        assert!(
            config.early_start_trigger(&steam, unknown).is_none(),
            "only for Turn HDR on"
        );
        let epic = game(Store::Epic, "Fn");
        assert!(!config.early_start(&epic), "not for other stores");
        assert!(
            config.early_start_trigger(&epic, unknown).is_none(),
            "no trigger"
        );
        config.set_early_start(&epic, false);
        assert!(config.game(&epic.id).is_none(), "other stores not written");
        let old = Config::parse("[[game]]\nid = \"steam:1\"\nsteam_start = true\n").ok();
        assert!(
            old.is_some_and(|c| c.early_start(&game(Store::Steam, "1"))),
            "1.1.1 files still read"
        );
    }

    #[test]
    fn xbox_start_trigger() {
        let forza = Game {
            id: GameId::new(Store::Xbox, "Forza Horizon 5"),
            name: "Forza Horizon 5".into(),
            store: Store::Xbox,
            install_dir: r"E:\XboxGames\Forza Horizon 5\Content".into(),
            exe: None,
        };
        let mut config = Config::default();
        assert!(
            config.early_start_trigger(&forza, unknown).is_some(),
            "on by default"
        );
        config.set_early_start(&forza, false);
        assert!(
            config.early_start_trigger(&forza, unknown).is_none(),
            "switched off"
        );
        let text = toml::to_string(&config).unwrap_or_default();
        assert!(
            text.contains("xbox_start = false") && !text.contains("steam_start"),
            "its own key"
        );
        let read = Config::parse(&text).ok();
        assert!(
            read.is_some_and(|c| !c.early_start(&forza)),
            "read back off"
        );
    }

    #[test]
    fn color_profiles() {
        let text = r#"
            [[game]]
            id = "steam:1"
            sdr_profile = "sRGB Color Space Profile.icm"
            hdr_profile = "HDR Calibrated Profile.icc"
            [[game]]
            id = "steam:2"
            hdr_profile = '..\..\Windows\evil.icc'
            [[game]]
            id = "steam:3"
        "#;
        let config = Config::parse(text).expect("parse");
        let profiles = config.color_profiles(&GameId::from_raw("steam:1"));
        assert_eq!(
            profiles,
            Some(GameProfiles {
                sdr: Some("sRGB Color Space Profile.icm".into()),
                hdr: Some("HDR Calibrated Profile.icc".into()),
            }),
            "both read"
        );
        assert_eq!(
            config.color_profiles(&GameId::from_raw("steam:2")),
            None,
            "a path is dropped"
        );
        assert_eq!(
            config.color_profiles(&GameId::from_raw("steam:3")),
            None,
            "none asked for"
        );
        let text = config.to_toml().expect("serialize");
        assert!(
            text.contains("hdr_profile = \"HDR Calibrated Profile.icc\""),
            "written: {text}"
        );
        assert_eq!(text.matches("_profile").count(), 2, "unset not written");
        assert_eq!(Config::parse(&text).expect("again"), config, "round trip");
    }

    #[test]
    fn auto_hdr_and_rtx_hdr_are_off_unless_chosen() {
        let id = GameId::from_raw("steam:1");
        let mut config = Config::default();
        assert!(!config.auto_hdr_on(&id), "Auto HDR off by default");
        assert!(!config.rtx_hdr_on(&id), "RTX HDR off by default");
        assert!(config.general.hdr_mods, "mod lookups on by default");
        config.set_auto_hdr(&id, true);
        config.set_rtx_hdr(&id, true);
        assert!(
            config.auto_hdr_on(&id) && config.rtx_hdr_on(&id),
            "turned on"
        );
        config.game_mut(&id).hdr_mod = Some("RenoDX".into());
        assert!(
            !config.auto_hdr_on(&id) && !config.rtx_hdr_on(&id),
            "off while a mod is installed"
        );
        config.game_mut(&id).hdr_mod = None;
        config.game_mut(&id).found_mod = Some("Luma".into());
        assert!(
            !config.auto_hdr_on(&id) && !config.rtx_hdr_on(&id),
            "off while a mod installed by hand is there"
        );
        config.game_mut(&id).found_mod = None;
        config.general.auto_hdr = true;
        config.set_auto_hdr(&id, true);
        assert_eq!(
            config.game(&id).map(|s| s.auto_hdr),
            Some(AutoHdr::Windows),
            "same as the default: follows it"
        );
        let text = config.to_toml().expect("serialize");
        assert!(text.contains("rtx_hdr = true"), "written: {text}");
        assert_eq!(Config::parse(&text).expect("again"), config, "round trip");
        let older = Config::parse("[[game]]\nid = \"steam:2\"\nauto_hdr = \"windows\"\n")
            .expect("1.2.1 file");
        assert!(
            !older.auto_hdr_on(&GameId::from_raw("steam:2")),
            "\"as set in Windows\" now follows the default, off"
        );
    }

    #[test]
    fn content_only_by_default() {
        assert!(Config::default().displays.content_only, "default on");
        let config = Config::parse("[displays]\nunmanaged = []\n").ok();
        assert!(
            config.is_some_and(|c| c.displays.content_only),
            "missing key keeps the default"
        );
        let config = Config::parse("[displays]\ncontent_only = false\n").ok();
        assert!(
            config.is_some_and(|c| !c.displays.content_only),
            "turned off"
        );
    }

    #[test]
    fn manual_displays_default_to_the_main_one() {
        assert_eq!(
            Config::default().displays.manual,
            ManualDisplays::Main,
            "default"
        );
        let config = Config::parse("[displays]\nmanual = \"all\"\n").ok();
        assert_eq!(
            config.map(|c| c.displays.manual),
            Some(ManualDisplays::All),
            "every display"
        );
    }
}
