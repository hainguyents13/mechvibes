use super::*;
use crate::i18n::Language;
use crate::state::config::CustomMoodSound;
use crate::utils::theme_library::new_mine;
use crate::utils::theme_share::Look;
use std::collections::{ BTreeMap, BTreeSet };
use std::io::{ Read, Write };
use std::net::TcpListener;
use std::sync::Arc;

/// The fields and values the website accepts, and reports it counts. A copy of
/// `src/lib/appFeatures.sample.json` in the website's repository: add to that
/// file and the privacy page first, then copy it here unchanged. The website
/// drops what it does not know.
const SAMPLE: &str = include_str!("app-features.sample.json");

fn sample() -> serde_json::Value {
    serde_json::from_str(SAMPLE).unwrap()
}

fn accepted() -> BTreeMap<String, Vec<String>> {
    serde_json::from_value(sample()["features"].clone()).unwrap()
}

/// The features of the sample report with this name. The Windows-only field is
/// added or taken out to match the system the test runs on.
fn sample_report(name: &str) -> serde_json::Value {
    let sample = sample();
    let report = sample["reports"].as_array().unwrap().iter().find(|report| report["name"] == name).unwrap();
    let mut features = report["body"]["features"].clone();
    let fields = features.as_object_mut().unwrap();
    if cfg!(target_os = "windows") {
        fields.entry("on_screen_keyboard").or_insert("off".into());
    } else {
        fields.remove("on_screen_keyboard");
    }
    features
}

fn at(text: &str) -> DateTime<Utc> {
    text.parse().unwrap()
}

/// A local stand-in for the website: answers every request with `status` and
/// keeps what it was sent, one entry per connection.
fn website(status: u16) -> (String, Arc<Mutex<Vec<String>>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/api/app/features", listener.local_addr().unwrap());
    let requests = Arc::new(Mutex::new(Vec::new()));
    let seen = requests.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            let mut request = Vec::new();
            let mut chunk = [0u8; 4096];
            while !is_complete(&request) {
                match stream.read(&mut chunk) {
                    Ok(read) if read > 0 => request.extend_from_slice(&chunk[..read]),
                    _ => {
                        break;
                    }
                }
            }
            seen.lock().unwrap().push(String::from_utf8_lossy(&request).into_owned());
            let _ = write!(stream, "HTTP/1.1 {} X\r\ncontent-length: 0\r\nconnection: close\r\n\r\n", status);
        }
    });
    (url, requests)
}

fn is_complete(request: &[u8]) -> bool {
    let text = String::from_utf8_lossy(request);
    let Some((head, body)) = text.split_once("\r\n\r\n") else {
        return false;
    };
    let length = head
        .lines()
        .find_map(|line| line.to_lowercase().strip_prefix("content-length:").map(|n| n.trim().parse::<usize>().unwrap()))
        .unwrap_or(0);
    body.len() >= length
}

fn body(request: &str) -> serde_json::Value {
    serde_json::from_str(request.split_once("\r\n\r\n").unwrap().1).unwrap()
}

/// One install: its settings, its stats file and the website it reports to.
struct Install {
    config: AppConfig,
    recorder: Mutex<Recorder>,
    dir: PathBuf,
    url: String,
    requests: Arc<Mutex<Vec<String>>>,
}

impl Install {
    fn new(feature_stats: FeatureStatsChoice, status: u16) -> Self {
        let dir = std::env::temp_dir().join(format!("mechvibes-feature-stats-{}", uuid::Uuid::new_v4()));
        let (url, requests) = website(status);
        Self {
            config: AppConfig { feature_stats, ..AppConfig::default() },
            recorder: Mutex::new(Recorder::new(dir.join("feature-stats.json"))),
            dir,
            url,
            requests,
        }
    }

    fn file(&self) -> PathBuf {
        self.dir.join("feature-stats.json")
    }

    fn look(&self, now: &str, heard: &[&'static str]) {
        look(&self.recorder, || self.config.clone(), SavedThemes::default, heard.to_vec(), at(now), &self.url);
    }

    fn restart(&mut self) {
        self.recorder = Mutex::new(Recorder::new(self.file()));
    }

    fn sent(&self) -> usize {
        self.requests.lock().unwrap().len()
    }

    fn last_features(&self) -> serde_json::Value {
        body(self.requests.lock().unwrap().last().unwrap())["features"].clone()
    }
}

impl Drop for Install {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

// 2027-01-04, 11 and 18 are Mondays.

#[test]
fn nothing_is_sent_or_written_without_a_yes_and_the_switch_on() {
    use FeatureStatsChoice::{ NoThanks, Share, Unanswered };
    for (choice, switch) in [(Unanswered, true), (NoThanks, true), (Share, false), (Unanswered, false)] {
        let mut install = Install::new(choice, 204);
        install.config.enable_telemetry = switch;
        for now in ["2027-01-04T10:00:00Z", "2027-01-04T10:01:00Z", "2027-01-11T10:00:00Z", "2027-01-18T10:00:00Z"] {
            install.look(now, &["rain"]);
        }
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(install.sent(), 0, "{:?} with the switch {} must not connect", choice, switch);
        assert!(!install.dir.exists(), "{:?} with the switch {} must not write", choice, switch);
    }
}

#[test]
fn share_reports_from_the_next_week_and_once_a_week() {
    let mut install = Install::new(FeatureStatsChoice::Share, 204);
    install.look("2027-01-06T10:00:00Z", &[]);
    install.look("2027-01-10T23:59:00Z", &[]);
    assert_eq!(install.sent(), 0, "the week of the yes is not reported");

    install.look("2027-01-11T00:00:00Z", &[]);
    assert_eq!(install.sent(), 1);

    for now in ["2027-01-11T00:01:00Z", "2027-01-13T09:00:00Z", "2027-01-17T23:59:00Z"] {
        install.restart();
        install.look(now, &[]);
    }
    assert_eq!(install.sent(), 1, "opening the app again must not report again");

    install.look("2027-01-18T00:00:00Z", &[]);
    assert_eq!(install.sent(), 2);
}

#[test]
fn saying_no_deletes_the_file_and_a_new_yes_waits_for_the_next_week() {
    for by_switch in [true, false] {
        let mut install = Install::new(FeatureStatsChoice::Share, 204);
        install.look("2027-01-05T10:00:00Z", &["rain"]);
        install.look("2027-01-05T10:01:00Z", &["rain"]);
        assert!(std::fs::read_to_string(install.file()).unwrap().contains("rain"));

        let yes = install.config.clone();
        if by_switch {
            install.config.enable_telemetry = false;
        } else {
            install.config.feature_stats = FeatureStatsChoice::NoThanks;
        }
        lock(&install.recorder).follow(&install.config, at("2027-01-05T10:01:30Z"));
        assert!(!install.file().exists());

        install.config = yes;
        install.look("2027-01-12T10:00:00Z", &[]);
        assert_eq!(install.sent(), 0);
        install.look("2027-01-18T10:00:00Z", &[]);
        assert_eq!(install.sent(), 1);
        assert_eq!(install.last_features()["mood"], "not_used", "what was heard before the no is gone");
    }
}

#[test]
fn a_no_while_a_report_is_out_leaves_nothing_behind() {
    let install = Install::new(FeatureStatsChoice::Share, 204);
    install.look("2027-01-05T10:00:00Z", &[]);
    let mut recorder = lock(&install.recorder);
    assert!(recorder.due(at("2027-01-12T10:00:00Z")).is_some());
    recorder.follow(&AppConfig::default(), at("2027-01-12T10:00:01Z"));
    recorder.sent(true, at("2027-01-12T10:00:02Z"));
    assert!(!install.file().exists());
}

#[test]
fn a_failed_report_is_tried_again_after_an_hour() {
    for status in [429, 500, 503] {
        let install = Install::new(FeatureStatsChoice::Share, status);
        install.look("2027-01-05T10:00:00Z", &[]);
        install.look("2027-01-12T10:00:00Z", &[]);
        install.look("2027-01-12T10:59:00Z", &[]);
        assert_eq!(install.sent(), 1, "{} must wait an hour", status);
        install.look("2027-01-12T11:00:00Z", &[]);
        assert_eq!(install.sent(), 2, "{} must be tried again", status);
    }
}

#[test]
fn an_answer_the_site_will_not_change_ends_the_week() {
    for status in [200, 204, 400, 404] {
        let install = Install::new(FeatureStatsChoice::Share, status);
        install.look("2027-01-05T10:00:00Z", &[]);
        install.look("2027-01-12T10:00:00Z", &[]);
        install.look("2027-01-14T10:00:00Z", &[]);
        assert_eq!(install.sent(), 1, "{} must end the week", status);
    }
}

#[test]
fn being_offline_keeps_what_was_heard_for_the_next_try() {
    let mut install = Install::new(FeatureStatsChoice::Share, 204);
    install.look("2027-01-05T10:00:00Z", &["fire"]);
    install.look("2027-01-05T10:01:00Z", &["fire"]);

    // A port nothing listens on.
    let website = std::mem::replace(&mut install.url, {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        format!("http://{}/", listener.local_addr().unwrap())
    });
    install.look("2027-01-12T10:00:00Z", &[]);
    install.url = website;
    assert_eq!(install.sent(), 0);

    install.look("2027-01-12T11:00:00Z", &[]);
    assert_eq!(install.last_features()["mood_sounds"], serde_json::json!(["fire"]));
}

#[test]
fn a_damaged_or_future_file_starts_over_without_reporting() {
    for saved in ["not json", "{}", r#"{"last_week":"2031-01-06","mood_sounds":[]}"#] {
        let install = Install::new(FeatureStatsChoice::Share, 204);
        std::fs::create_dir_all(&install.dir).unwrap();
        std::fs::write(install.file(), saved).unwrap();
        install.look("2027-01-12T10:00:00Z", &[]);
        assert_eq!(install.sent(), 0, "{}", saved);
        install.look("2027-01-18T10:00:00Z", &[]);
        assert_eq!(install.sent(), 1, "{}", saved);
    }
}

#[test]
fn a_mood_sound_counts_once_heard_at_two_looks_in_a_row() {
    let install = Install::new(FeatureStatsChoice::Share, 204);
    install.look("2027-01-05T10:00:00Z", &["rain", "wind"]);
    install.look("2027-01-05T10:01:00Z", &["rain"]);
    install.look("2027-01-05T10:02:00Z", &["custom"]);
    install.look("2027-01-05T10:03:00Z", &["wind", "custom"]);
    install.look("2027-01-11T10:00:00Z", &[]);
    let features = install.last_features();
    assert_eq!(features["mood"], "used");
    assert_eq!(features["mood_sounds"], serde_json::json!(["rain", "custom"]));

    install.look("2027-01-18T10:00:00Z", &[]);
    let features = install.last_features();
    assert_eq!(features["mood"], "not_used", "a sent report clears what was heard");
    assert!(features.get("mood_sounds").is_none());
}

#[test]
fn only_what_mood_really_plays_is_heard() {
    let lofi = CustomMoodSound {
        id: "custom-0123456789abcdef0123456789abcdef".to_string(),
        name: "Secret mixtape".to_string(),
        file_name: "sound-0123456789abcdef0123456789abcdef.mp3".to_string(),
    };
    let mut player = AmbiancePlayerState::new();
    player.sounds.push(AmbianceSound::from_custom(&lofi));
    player.active_sounds.insert(lofi.id.clone(), 0.5);
    player.active_sounds.insert("rain".to_string(), 0.5);
    player.active_sounds.insert("fire".to_string(), 0.0);
    assert!(heard_now(&player).is_empty(), "switched on but paused");

    player.is_playing = true;
    assert_eq!(heard_now(&player), ["rain", "custom"]);

    player.is_muted = true;
    assert!(heard_now(&player).is_empty(), "Mood muted");
    player.is_muted = false;
    player.silenced = true;
    assert!(heard_now(&player).is_empty(), "the whole app muted");
    player.silenced = false;
    player.global_volume = 0.0;
    assert!(heard_now(&player).is_empty(), "turned all the way down");
}

#[test]
fn every_built_in_mood_sound_has_a_word() {
    let words: BTreeSet<_> = AmbiancePlayerState::get_builtin_sounds().iter().map(|sound| mood_word(sound)).collect();
    let expected: BTreeSet<_> = MOOD_SOUNDS.into_iter().filter(|word| *word != CUSTOM_SOUND).map(Some).collect();
    assert_eq!(words, expected, "add a new sound to MOOD_SOUNDS and to the website's list");
}

/// Settings full of names and IDs, all of them away from their default.
fn personal_config() -> AppConfig {
    let mut config = AppConfig {
        feature_stats: FeatureStatsChoice::Share,
        keyboard_soundpack: "keyboard/zz-my-pack".to_string(),
        mouse_soundpack: "mouse/wooden".to_string(),
        pinned_soundpacks: vec!["keyboard/zz-starred".to_string()],
        soundpacks_seen: vec!["keyboard/zz-seen".to_string()],
        selected_audio_device: Some("output_name:zz-headphones".to_string()),
        enabled_keyboards: vec!["zz-keyboard-serial".to_string()],
        enabled_mice: vec!["zz-mouse-serial".to_string()],
        custom_css: "zz-css".to_string(),
        active_theme_id: None,
        enable_logo_customization: true,
        enable_background_customization: true,
        ambiance_custom_sounds: vec![CustomMoodSound {
            id: "custom-zz".to_string(),
            name: "zz-sound".to_string(),
            file_name: "zz-file.mp3".to_string(),
        }],
        enable_volume_boost: true,
        floating_dock: true,
        play_on_screen_keyboard: true,
        mute_while_mic_in_use: true,
        mute_mood_with_sounds: false,
        auto_start: true,
        start_minimized: true,
        start_hidden: true,
        language: Some(Language::Tr),
        ..AppConfig::default()
    };
    config.ambiance_active_sounds.insert("custom-zz".to_string(), 0.5);
    config.background_customization.use_image = true;
    config.background_customization.background_image = Some("zz-photo.png".to_string());
    config
}

#[test]
fn a_report_holds_only_accepted_words_and_no_name_or_id() {
    let mut install = Install::new(FeatureStatsChoice::Share, 204);
    install.config = personal_config();
    install.look("2027-01-05T10:00:00Z", &MOOD_SOUNDS);
    install.look("2027-01-05T10:01:00Z", &MOOD_SOUNDS);
    assert!(!std::fs::read_to_string(install.file()).unwrap().contains("zz"));
    install.look("2027-01-12T10:00:00Z", &[]);

    let request = install.requests.lock().unwrap()[0].clone();
    for name in ["zz", "wooden"] {
        assert!(!request.contains(name), "{}", request);
    }
    assert!(!request.contains(crate::utils::constants::APP_VERSION), "not even in a header: {}", request);

    let body = body(&request);
    let top: Vec<_> = body.as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(top, ["debug", "features"]);
    assert_eq!(body["debug"], cfg!(debug_assertions));

    assert_eq!(body["features"], sample_report("every feature in use, on Windows"));
    assert!(request.len() < sample()["maxBytes"].as_u64().unwrap() as usize);
}

#[test]
fn every_mood_sound_is_one_the_website_accepts() {
    assert_eq!(accepted()["mood_sounds"], MOOD_SOUNDS);
}

#[test]
fn an_untouched_install_leaves_out_what_does_not_apply() {
    let report = build_report(&AppConfig::default(), &SavedThemes::default(), &[]);
    assert_eq!(
        serde_json::to_value(&report.features).unwrap(),
        sample_report("nothing changed, not on Windows, so features that do not apply are left out")
    );
}

#[test]
fn a_pack_is_reported_by_kind() {
    let kind = |enabled, pack| pack_kind(enabled, pack, "keyboard/eg-oreo");
    assert_eq!(kind(false, "keyboard/eg-oreo"), "off");
    assert_eq!(kind(true, ""), "none");
    assert_eq!(kind(true, "keyboard/eg-oreo"), "default");
    assert_eq!(kind(true, "keyboard/eg-crystal-purple"), "built_in");
    assert_eq!(kind(true, "keyboard/something-else"), "added");
}

#[test]
fn a_theme_is_reported_by_kind() {
    let mut themes = SavedThemes::default();
    let mut ids = Vec::new();
    for kind in [ThemeKind::Mine, ThemeKind::Imported, ThemeKind::Library] {
        let mut theme = new_mine("zz".to_string(), Look::default(), at("2027-01-05T10:00:00Z")).unwrap();
        theme.kind = kind;
        ids.push(theme.id.clone());
        themes.insert(theme);
    }
    let kind = |pointer: &str| {
        let config = AppConfig { active_theme_id: Some(pointer.to_string()), ..AppConfig::default() };
        build_report(&config, &themes, &[]).features
    };
    assert_eq!(kind(&ids[0]).theme, Some("mine"));
    assert_eq!(kind(&ids[0]).custom_logo, Some("off"));
    assert_eq!(kind(&ids[0]).custom_background, Some("off"));
    assert_eq!(kind(&ids[1]).theme, Some("imported"));
    assert_eq!(kind(&ids[1]).custom_logo, None);
    assert_eq!(kind(&ids[2]).theme, Some("library"));
    assert_eq!(kind("starter:retro-beige").theme, Some("starter"));
    assert_eq!(kind("gone").theme, None, "a theme this app cannot read is left out, not guessed");
}

#[test]
fn every_app_language_is_one_the_website_accepts() {
    let accepted = accepted();
    for language in Language::ALL {
        assert!(
            accepted["language"].iter().any(|tag| tag == language.tag()),
            "add `{}` to the website's list for `language`, then copy its sample here",
            language.tag()
        );
    }
}

#[test]
fn reports_go_to_the_website() {
    let endpoint = sample()["endpoint"].as_str().unwrap().to_string();
    assert_eq!(features_url(), format!("https://mechvibes.com{}", endpoint));
}
