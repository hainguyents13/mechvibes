//! Weekly feature stats: which features an install uses, only after the user
//! pressed Share.
//!
//! The rules, in order of importance:
//! - Nothing is sent and nothing is written while [`allowed`] is false: the
//!   user has not pressed Share, said no, or switched usage stats off. The
//!   local file is deleted as soon as that is the case.
//! - A report holds only the fixed words in this file. Every value is a
//!   `&'static str`, so a pack name, a file name or a device id has no way in.
//! - One report per install per week, counted from Monday UTC. The week the
//!   user pressed Share is never reported, the next one is.
//!
//! Settings are read when the report is made. Mood always starts paused, so
//! what it really played is noted as it happens: once a minute the app looks at
//! the sounds being heard, and one heard twice in a row counts.
//!
//! Wire contract, agreed with the website's `POST /api/app/features`: one JSON
//! object with `debug` and `features`. A field that does not apply is left out.
//! Any 2xx or 4xx other than 429 ends the week; anything else is tried again
//! after an hour. A new field or value goes on the website's list and its
//! privacy page before an app that sends it is released. A new app language can
//! follow later: the website drops it until it is listed.
//!
//! Threading: the minute loop runs on its own thread, and the blocking request
//! is made without holding the lock the UI takes when the answer changes.

use crate::state::ambiance::{ get_global_ambiance_player_state_copy, AmbianceSound, AmbiancePlayerState };
use crate::state::config::{ AppConfig, FeatureStatsChoice };
use crate::state::saved_themes::{ SavedThemes, ThemeKind };
use crate::state::{ config_writer, paths };
use crate::utils::constants::{ APP_NAME, LIBRARY_BASE_URL };
use crate::utils::{ data, starter_themes, telemetry, theme_library };
use chrono::{ DateTime, Datelike, Days, NaiveDate, Utc };
use serde::{ Deserialize, Serialize };
use std::path::PathBuf;
use std::sync::{ Mutex, MutexGuard, OnceLock };
use std::time::Duration;

/// Where the app explains everything a report holds.
pub const DETAILS_URL: &str = "https://mechvibes.com/privacy#desktop-app-features";

const LOOK_EVERY: Duration = Duration::from_secs(60);
const RETRY_AFTER_MINUTES: i64 = 60;

/// What a report calls a sound the user added to Mood, whatever its name.
const CUSTOM_SOUND: &str = "custom";

/// Every Mood sound a report can name, in the order it lists them.
const MOOD_SOUNDS: [&str; 11] = [
    "rain",
    "forest",
    "ocean",
    "thunderstorm",
    "fire",
    "wind",
    "stream",
    "river",
    "cricket",
    "chatter",
    CUSTOM_SOUND,
];

fn features_url() -> String {
    format!("{}/api/app/features", LIBRARY_BASE_URL)
}

/// Whether feature stats may be recorded and sent at all.
fn allowed(config: &AppConfig) -> bool {
    config.enable_telemetry && config.feature_stats == FeatureStatsChoice::Share
}

/// The Monday, in UTC, of the week `now` is in.
fn week_of(now: DateTime<Utc>) -> NaiveDate {
    let day = now.date_naive();
    day - Days::new(u64::from(day.weekday().num_days_from_monday()))
}

// ----- The report -----

#[derive(Debug, Serialize, PartialEq)]
struct Report {
    debug: bool,
    features: Features,
}

#[derive(Debug, Serialize, PartialEq)]
struct Features {
    mood: &'static str,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    mood_sounds: Vec<&'static str>,
    mood_when_muted: &'static str,
    keyboard_pack: &'static str,
    mouse_pack: &'static str,
    starred_packs: &'static str,
    volume_boost: &'static str,
    /// Left out when the theme in use is not in the lists this app can read.
    #[serde(skip_serializing_if = "Option::is_none")]
    theme: Option<&'static str>,
    /// Only for a theme of the user's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    custom_logo: Option<&'static str>,
    /// Only for a theme of the user's own.
    #[serde(skip_serializing_if = "Option::is_none")]
    custom_background: Option<&'static str>,
    floating_dock: &'static str,
    /// Windows only, like the setting itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    on_screen_keyboard: Option<&'static str>,
    mute_on_mic: &'static str,
    output_device: &'static str,
    device_filter: &'static str,
    language: &'static str,
    auto_start: &'static str,
    start_hidden: &'static str,
}

fn on_off(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

/// What kind of pack is picked, never which one.
fn pack_kind(enabled: bool, pack: &str, default_pack: &str) -> &'static str {
    if !enabled {
        "off"
    } else if pack.is_empty() {
        "none"
    } else if pack == default_pack {
        "default"
    } else if paths::soundpacks::is_builtin_soundpack(pack) {
        "built_in"
    } else {
        "added"
    }
}

/// What kind of theme is on screen, never its name.
fn theme_kind(config: &AppConfig, themes: &SavedThemes) -> Option<&'static str> {
    let Some(pointer) = config.active_theme_id.as_deref() else {
        // A look no theme holds yet is one the user made.
        return Some(if theme_library::shows_default(config) { "default" } else { "mine" });
    };
    if starter_themes::all().iter().any(|starter| starter.pointer() == pointer) {
        return Some("starter");
    }
    let theme = themes.themes().find(|theme| theme.id == pointer)?;
    Some(match theme.kind {
        ThemeKind::Mine => "mine",
        ThemeKind::Imported => "imported",
        ThemeKind::Library => "library",
    })
}

fn background_kind(config: &AppConfig) -> &'static str {
    let background = &config.background_customization;
    if !config.enable_background_customization {
        "off"
    } else if background.use_image && background.background_image.is_some() {
        "image"
    } else {
        "color"
    }
}

fn build_report(config: &AppConfig, themes: &SavedThemes, heard: &[&'static str]) -> Report {
    let defaults = AppConfig::default();
    let theme = theme_kind(config, themes);
    let own_theme = theme == Some("mine");

    Report {
        debug: cfg!(debug_assertions),
        features: Features {
            mood: if heard.is_empty() { "not_used" } else { "used" },
            mood_sounds: heard.to_vec(),
            mood_when_muted: if config.mute_mood_with_sounds { "quiets" } else { "keeps_playing" },
            keyboard_pack: pack_kind(
                config.enable_keyboard_sound,
                &config.keyboard_soundpack,
                &defaults.keyboard_soundpack
            ),
            mouse_pack: pack_kind(config.enable_mouse_sound, &config.mouse_soundpack, &defaults.mouse_soundpack),
            starred_packs: if config.pinned_soundpacks.is_empty() { "no" } else { "yes" },
            volume_boost: on_off(config.enable_volume_boost),
            theme,
            custom_logo: own_theme.then(|| on_off(config.enable_logo_customization)),
            custom_background: own_theme.then(|| background_kind(config)),
            floating_dock: on_off(config.floating_dock),
            on_screen_keyboard: cfg!(target_os = "windows").then(|| on_off(config.play_on_screen_keyboard)),
            mute_on_mic: on_off(config.mute_while_mic_in_use),
            output_device: if config.selected_audio_device.is_some() { "chosen" } else { "system" },
            device_filter: if config.enabled_keyboards.is_empty() && config.enabled_mice.is_empty() {
                "all"
            } else {
                "some"
            },
            language: config.language.map_or("system", |language| language.tag()),
            auto_start: match (config.auto_start, config.start_minimized) {
                (false, _) => "off",
                (true, false) => "window",
                (true, true) => "tray",
            },
            start_hidden: on_off(config.start_hidden),
        },
    }
}

/// The word a report uses for a Mood sound. `None` for one it has no word for.
fn mood_word(sound: &AmbianceSound) -> Option<&'static str> {
    if sound.custom {
        return Some(CUSTOM_SOUND);
    }
    MOOD_SOUNDS.into_iter().find(|word| *word == sound.id)
}

/// The Mood sounds being heard right now, in report order.
fn heard_now(player: &AmbiancePlayerState) -> Vec<&'static str> {
    let words: Vec<&str> = player.audible_sounds().filter_map(mood_word).collect();
    MOOD_SOUNDS.into_iter().filter(|word| words.contains(word)).collect()
}

// ----- What is kept between looks -----

/// `feature-stats.json`: no times, no durations, no names.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Stats {
    /// The Monday of the last week that needs no report: the one already
    /// reported, or the one the user pressed Share in.
    last_week: NaiveDate,
    /// Mood sounds heard since the last report, as [`MOOD_SOUNDS`] words.
    #[serde(default)]
    mood_sounds: Vec<String>,
}

impl Stats {
    fn starting(now: DateTime<Utc>) -> Self {
        Self { last_week: week_of(now), mood_sounds: Vec::new() }
    }

    /// The sounds heard, in report order. A word this app does not know, from
    /// an edited file, is left out.
    fn heard(&self) -> Vec<&'static str> {
        MOOD_SOUNDS.into_iter().filter(|word| self.mood_sounds.iter().any(|heard| heard == word)).collect()
    }
}

struct Recorder {
    path: PathBuf,
    /// `None` until stats are allowed, and again once they are not.
    stats: Option<Stats>,
    /// The sounds heard at the last look.
    previous: Vec<&'static str>,
    failed_at: Option<DateTime<Utc>>,
}

impl Recorder {
    fn new(path: PathBuf) -> Self {
        Self { path, stats: None, previous: Vec::new(), failed_at: None }
    }

    /// Start keeping stats when they are allowed, or drop everything when they
    /// are not. Returns whether they are allowed.
    fn follow(&mut self, config: &AppConfig, now: DateTime<Utc>) -> bool {
        if !allowed(config) {
            self.stats = None;
            self.previous.clear();
            self.failed_at = None;
            if self.path.exists() {
                if let Err(e) = std::fs::remove_file(&self.path) {
                    crate::always_eprint!("⚠️  Could not delete the feature stats file: {}", e);
                }
            }
            return false;
        }
        if self.stats.is_none() {
            // A missing or damaged file starts over in this week, and so does
            // one from the future, left by a clock that was wrong. That can
            // skip a week but never report one twice.
            let saved = data
                ::load_json_from_file::<Stats>(&self.path)
                .ok()
                .filter(|stats| stats.last_week <= week_of(now));
            let is_new = saved.is_none();
            self.stats = Some(saved.unwrap_or_else(|| Stats::starting(now)));
            if is_new {
                self.save();
            }
        }
        true
    }

    /// Note the sounds heard at this look and the one before.
    fn note(&mut self, heard: Vec<&'static str>) {
        let previous = std::mem::replace(&mut self.previous, heard);
        let Some(stats) = &mut self.stats else {
            return;
        };
        let known = stats.mood_sounds.len();
        for word in &self.previous {
            if previous.contains(word) && !stats.mood_sounds.iter().any(|heard| heard == word) {
                stats.mood_sounds.push(word.to_string());
            }
        }
        if stats.mood_sounds.len() != known {
            self.save();
        }
    }

    /// The Mood sounds to report when a report is due now.
    fn due(&mut self, now: DateTime<Utc>) -> Option<Vec<&'static str>> {
        let stats = self.stats.as_mut()?;
        let week = week_of(now);
        if stats.last_week > week {
            // The clock was set back.
            stats.last_week = week;
            self.save();
            return None;
        }
        // A clock set back must not stretch the wait.
        let waiting = self.failed_at.is_some_and(|failed_at| {
            (0..RETRY_AFTER_MINUTES).contains(&now.signed_duration_since(failed_at).num_minutes())
        });
        if stats.last_week == week || waiting {
            return None;
        }
        let heard = stats.heard();
        // Without a file that can be written, the next start would report this
        // week again.
        if !self.save() {
            self.failed_at = Some(now);
            return None;
        }
        Some(heard)
    }

    /// Record how sending went. Does nothing when stats were switched off
    /// while the request was out.
    fn sent(&mut self, week_is_done: bool, now: DateTime<Utc>) {
        if self.stats.is_none() {
            return;
        }
        if week_is_done {
            self.stats = Some(Stats::starting(now));
            self.failed_at = None;
            self.save();
        } else {
            self.failed_at = Some(now);
        }
    }

    fn save(&self) -> bool {
        let Some(stats) = &self.stats else {
            return false;
        };
        match data::save_json_to_file_atomically(stats, &self.path) {
            Ok(()) => true,
            Err(e) => {
                crate::always_eprint!("⚠️  Could not save the feature stats file: {}", e);
                false
            }
        }
    }
}

fn lock(recorder: &Mutex<Recorder>) -> MutexGuard<'_, Recorder> {
    recorder.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Whether an answer ends the week. The site turning a report down for good
/// (4xx) does; being told to slow down or a server error does not.
fn ends_the_week(status: u16) -> bool {
    matches!(status, 200..=299 | 400..=499) && status != 429
}

/// One look: note what Mood plays, and send the report when one is due.
///
/// `config` is read under the lock, so an answer changed in the window cannot
/// be undone by a look that started before it.
fn look(
    recorder: &Mutex<Recorder>,
    config: impl Fn() -> AppConfig,
    themes: impl FnOnce() -> SavedThemes,
    heard: Vec<&'static str>,
    now: DateTime<Utc>,
    url: &str
) {
    let (config, heard) = {
        let mut recorder = lock(recorder);
        let config = config();
        if !recorder.follow(&config, now) {
            return;
        }
        recorder.note(heard);
        match recorder.due(now) {
            Some(heard) => (config, heard),
            None => {
                return;
            }
        }
    };

    let report = build_report(&config, &themes(), &heard);
    // The app's name without its version: a report says nothing about the
    // install that is not in its body.
    let result = telemetry::send_blocking(url, &report, APP_NAME);
    match &result {
        Ok(status) => crate::debug_print!("📊 Feature stats -> HTTP {}", status),
        Err(e) => crate::debug_print!("📊 Feature stats not sent: {}", e),
    }
    lock(recorder).sent(result.is_ok_and(ends_the_week), now);
}

fn recorder() -> &'static Mutex<Recorder> {
    static RECORDER: OnceLock<Mutex<Recorder>> = OnceLock::new();
    RECORDER.get_or_init(|| Mutex::new(Recorder::new(paths::data::feature_stats_json())))
}

/// Call after the user changed their answer or the usage stats switch, so the
/// file is made or deleted right away rather than at the next look.
pub fn settings_changed() {
    let mut recorder = lock(recorder());
    recorder.follow(&config_writer::current(), Utc::now());
}

/// Start the minute loop. It idles until the user presses Share.
pub fn start() {
    std::thread::Builder
        ::new()
        .name("feature-stats".to_string())
        .spawn(|| {
            settings_changed();
            loop {
                std::thread::sleep(LOOK_EVERY);
                let heard = get_global_ambiance_player_state_copy()
                    .map(|player| heard_now(&player))
                    .unwrap_or_default();
                look(
                    recorder(),
                    config_writer::current,
                    crate::state::saved_themes::current,
                    heard,
                    Utc::now(),
                    &features_url()
                );
            }
        })
        .ok();
}

#[cfg(test)]
mod tests;
