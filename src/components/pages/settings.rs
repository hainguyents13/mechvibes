use crate::components::customize::look_editor::{ use_look_editor, Card };
use crate::components::ui::{ Collapse, PageHeader, Toggler };
use crate::components::device_selector::AudioOutputSelector;
use crate::i18n::{ Language, use_strings };
use crate::libs::AudioContext;
use crate::libs::theme::{ use_theme, BuiltInTheme, Theme };
use crate::libs::tray_service::request_tray_update;
use crate::utils::config::use_config;
use crate::utils::constants::{ APP_NAME_DISPLAY, APP_NAME };
use crate::utils::auto_updater::{ check_for_updates_simple, UpdateInfo };
use crate::state::app::use_update_info_setter;
use crate::utils::time::format_relative_time;
use dioxus::prelude::*;
use lucide_dioxus::{ Heart, PartyPopper, Settings };
use std::sync::Arc;

/// Where the app's icon lives while its window is hidden.
const TRAY_NAME: &str = if cfg!(target_os = "macos") { "menu bar" } else { "tray" };

// The flags shown next to each language's name.
//
// SVG artwork embedded as assets, like the fonts in `components/header.rs`, and
// never emoji: Windows does not render a regional-indicator pair as a flag, so
// an emoji flag degrades to the two letters and S4 stops holding on the platform
// where most people run the app.
const US_FLAG: Asset = asset!("/assets/flags/us.svg");
const CN_FLAG: Asset = asset!("/assets/flags/cn.svg");
const ES_FLAG: Asset = asset!("/assets/flags/es.svg");

/// The flag for `language`.
fn flag_for(language: Language) -> Asset {
    match language {
        Language::En => US_FLAG,
        Language::Zh => CN_FLAG,
        Language::Es => ES_FLAG,
    }
}

#[component]
pub fn SettingsPage() -> Element {
    // Use shared config hook
    let (config, update_config) = use_config();
    // The language section is the only translated part of this page so far.
    // `use_strings` reads the config signal, so choosing a language re-renders
    // the page with the new copy.
    let strings = use_strings();
    let look_editor = use_look_editor();

    // Mute/volume changes must reach the audio engine thread, which caches
    // these flags in its own state - a config write alone does not move them.
    let audio_ctx = use_context::<Arc<AudioContext>>();

    // Use computed signals that always reflect current config state
    let enable_volume_boost = use_memo(move || config().enable_volume_boost);
    let auto_start = use_memo(move || config().auto_start);
    let start_minimized = use_memo(move || config().start_minimized);
    let start_hidden = use_memo(move || config().start_hidden);
    let floating_dock = use_memo(move || config().floating_dock);
    let play_on_screen_keyboard = use_memo(move || config().play_on_screen_keyboard);
    let mute_while_mic_in_use = use_memo(move || config().mute_while_mic_in_use);
    let mute_mood_with_sounds = use_memo(move || config().mute_mood_with_sounds);
    let enable_telemetry = use_memo(move || config().enable_telemetry);
    let auto_update_config = use_memo(move || config().auto_update.clone());

    // Update states
    let mut update_info = use_signal(|| None::<UpdateInfo>);
    let mut is_checking_updates = use_signal(|| false);
    let mut check_error = use_signal(|| None::<String>);
    let update_info_setter = use_update_info_setter();

    // Load saved update info on component mount
    use_effect(move || {
        if let Some(saved_update) = crate::utils::auto_updater::get_saved_update_info() {
            update_info.set(Some(saved_update));
        }
    });

    // Get current version for display
    let current_version = crate::utils::constants::APP_VERSION;

    // Theme state - use theme context (initialized in Layout component)
    let mut theme = use_theme();
    rsx! {
      div { class: "", // Page header
        PageHeader {
          title: "Settings".to_string(),
          subtitle: format!("Config your {} experience.", APP_NAME_DISPLAY),
          icon: Some(rsx! {
            Settings { class: "w-8 h-8 mx-auto" }
          }),
        }

        // Settings sections
        div { class: "space-y-4",
          // General Settings Section
          Collapse {
            title: "General".to_string(),
            group_name: "setting-accordion".to_string(),
            default_open: true,
            content_class: "collapse-content text-sm",
            children: rsx! {
              div { class: "{crate::utils::spacing::SECTION_SPACING_LG}",
                // Language. First row of General on purpose: it is the setting
                // that changes every label on the page, so it should be the one
                // you find without opening anything else.
                div { class: "space-y-2",
                  div { class: "text-sm font-medium text-base-content",
                    "{strings.settings.language_section_title}"
                  }
                  div { class: "bg-base-100 px-4 py-3 rounded-box space-y-2",
                    // "System" is not a fourth language: it stores `None`, which
                    // means "follow the OS" (see `i18n::resolve`). It gets no
                    // flag (S6), only an invisible separator of the flag's
                    // width, so its label starts on the same x as the other
                    // three.
                    label { class: "flex items-center gap-3 rounded-lg hover:bg-base-200 cursor-pointer",
                      input {
                        r#type: "radio",
                        name: "app-language",
                        class: "radio radio-xs radio-primary",
                        checked: config().language.is_none(),
                        onchange: {
                            let update_config = update_config.clone();
                            move |_| {
                                update_config(Box::new(|config| { config.language = None; }));
                                // The tray menu lives outside the Dioxus tree, so
                                // it is re-labelled once per choice here instead
                                // of on every render.
                                request_tray_update();
                            }
                        },
                      }
                      // The invisible separator: same width as a flag.
                      div { class: "w-5" }
                      span { class: "text-xs font-medium", "{strings.settings.language_system}" }
                    }
                    for language in Language::ALL {
                      label {
                        key: "{language.tag()}",
                        class: "flex items-center gap-3 rounded-lg hover:bg-base-200 cursor-pointer",
                        input {
                          r#type: "radio",
                          name: "app-language",
                          class: "radio radio-xs radio-primary",
                          checked: config().language == Some(language),
                          onchange: {
                              let update_config = update_config.clone();
                              move |_| {
                                  update_config(
                                      Box::new(move |config| { config.language = Some(language); }),
                                  );
                                  request_tray_update();
                              }
                          },
                        }
                        img {
                          src: flag_for(language),
                          class: "w-5 h-auto",
                          alt: "{language.native_label()}",
                        }
                        // A language's name is never translated: someone who
                        // reads only Chinese has to find their own language in
                        // the list, and "Chinese" written in English does not
                        // help them. `Language::native_label` is the source.
                        span { class: "text-xs font-medium", "{language.native_label()}" }
                      }
                    }
                  }
                }
                // "Enable all sounds" lives on the Home page now, next to the
                // volume sliders it affects.
                // Volume Boost
                Toggler {
                  title: "Volume boost (200% max)".to_string(),
                  description: Some(
                      "Allow volume sliders to go up to 200%. May cause audio distortion at high levels."
                          .to_string(),
                  ),
                  checked: enable_volume_boost(),
                  on_change: {
                      let update_config = update_config.clone();
                      move |new_value: bool| {
                          update_config(
                              Box::new(move |config| {
                                  config.enable_volume_boost = new_value;
                                  if !new_value {
                                      if config.volume > 1.0 {
                                          config.volume = 1.0;
                                      }
                                      if config.mouse_volume > 1.0 {
                                          config.mouse_volume = 1.0;
                                      }
                                  }
                              }),
                          );
                      }
                  },
                }
                // Mute while the microphone is in use
                Toggler {
                  title: "Mute while the microphone is in use".to_string(),
                  description: Some(
                      format!(
                          "{} goes quiet during calls and recordings, and comes back when your microphone is free.",
                          APP_NAME,
                      ),
                  ),
                  checked: mute_while_mic_in_use(),
                  on_change: {
                      let update_config = update_config.clone();
                      move |new_value: bool| {
                          update_config(
                              Box::new(move |config| {
                                  config.mute_while_mic_in_use = new_value;
                              }),
                          );
                      }
                  },
                }
                // Mute Mood along with the app
                Toggler {
                  title: "Mute Mood with your keyboard and mouse".to_string(),
                  description: Some(
                      "When you mute Mechvibes from the tray, with Ctrl+Alt+M or during a call, the Mood sounds go quiet too."
                          .to_string(),
                  ),
                  checked: mute_mood_with_sounds(),
                  on_change: {
                      let update_config = update_config.clone();
                      move |new_value: bool| {
                          update_config(
                              Box::new(move |config| {
                                  config.mute_mood_with_sounds = new_value;
                              }),
                          );
                          crate::state::ambiance::set_mood_follows_mute(new_value);
                      }
                  },
                }
                // Auto Start
                Toggler {
                  title: "Start at login".to_string(),
                  description: Some(format!("Automatically start {} when you log in", APP_NAME)),
                  checked: auto_start(),
                  on_change: {
                      let update_config = update_config.clone();
                      move |new_value: bool| {
                          update_config(
                              Box::new(move |config| {
                                  config.auto_start = new_value;
                              }),
                          );
                          // Persist the preference to disk now, before the login item is
                          // touched.
                          crate::state::config_writer::flush_to_disk();
                          spawn(async move {
                              match crate::utils::auto_startup::set_auto_startup(new_value) {
                                  Ok(_) => {
                                      let status = if new_value { "enabled" } else { "disabled" };
                                      crate::always_print!("✅ Auto startup {}", status);
                                  }
                                  Err(e) => {
                                      crate::always_eprint!("❌ Failed to set auto startup: {}", e);
                                      // macOS: registration can fail (not running from an
                                      // app bundle, or the user must approve it under Login
                                      // Items). Don't leave the toggle on for a login item
                                      // that does not exist.
                                      #[cfg(target_os = "macos")]
                                      if new_value {
                                          crate::state::config_writer::apply(|config| {
                                              config.auto_start = false;
                                          });
                                          crate::state::config_writer::flush_to_disk();
                                      }
                                  }
                              }
                          });
                      }
                  },
                }
                // Start Minimized (only show when auto start is enabled, and
                // not when every start is hidden anyway)
                if auto_start() && !start_hidden() {
                  Toggler {
                    title: "Start minimized to tray".to_string(),
                    description: Some("When starting at login, open minimized to the system tray".to_string()),
                    checked: start_minimized(),
                    on_change: {
                        let update_config = update_config.clone();
                        move |new_value: bool| {
                            update_config(
                                Box::new(move |config| {
                                    config.start_minimized = new_value;
                                }),
                            );
                            crate::state::config_writer::flush_to_disk();
                            spawn(async move {
                                if crate::state::config_writer::current().auto_start {
                                    match crate::utils::auto_startup::set_auto_startup(true) {
                                        Ok(_) => {
                                            let status = if new_value {
                                                "with minimized flag"
                                            } else {
                                                "without minimized flag"
                                            };
                                            crate::always_print!("✅ Auto startup updated {}", status);
                                        }
                                        Err(e) => {
                                            crate::always_eprint!("❌ Failed to update auto startup: {}", e);
                                        }
                                    }
                                }
                            });
                        }
                    },
                  }
                }
                // Start Hidden: every start, not only at login
                Toggler {
                  title: format!("Start hidden in the {}", TRAY_NAME),
                  description: Some(
                      format!(
                          "Every time {} starts, it plays sounds in the background with its window hidden. Click the {} icon or open {} again to show it.",
                          APP_NAME,
                          TRAY_NAME,
                          APP_NAME,
                      ),
                  ),
                  checked: start_hidden(),
                  on_change: {
                      let update_config = update_config.clone();
                      move |new_value: bool| {
                          update_config(
                              Box::new(move |config| {
                                  config.start_hidden = new_value;
                              }),
                          );
                      }
                  },
                }
                // Floating dock: the bottom bar as a pill
                Toggler {
                  title: "Floating dock".to_string(),
                  description: Some(
                      "Show the bottom bar as a floating pill instead of a full-width bar."
                          .to_string(),
                  ),
                  checked: floating_dock(),
                  on_change: {
                      let update_config = update_config.clone();
                      move |new_value: bool| {
                          update_config(
                              Box::new(move |config| {
                                  config.floating_dock = new_value;
                              }),
                          );
                      }
                  },
                }
              }
            },
          }
          // Devices Section
          Collapse {
            title: "Devices".to_string(),
            group_name: "setting-accordion".to_string(),
            content_class: "collapse-content text-sm",
            children: rsx! {
              div { class: "space-y-2",
                // Audio Output Device
                AudioOutputSelector {}
                // Keys sent by software: on-screen keyboards, macro tools
                if cfg!(target_os = "windows") {
                  Toggler {
                    title: "Play on-screen keyboards".to_string(),
                    description: Some(
                        "Also play keys typed on an on-screen keyboard or sent by apps like AutoHotkey. Leave it off if you type with Telex or another input method that corrects words as you type."
                            .to_string(),
                    ),
                    checked: play_on_screen_keyboard(),
                    on_change: {
                        let update_config = update_config.clone();
                        move |new_value: bool| {
                            update_config(
                                Box::new(move |config| {
                                    config.play_on_screen_keyboard = new_value;
                                }),
                            );
                            #[cfg(target_os = "windows")]
                            crate::libs::input_worker_host::notify_config_changed();
                        }
                    },
                  }
                }
                // Device Information
                div { class: "text-xs mt-2 text-base-content/70",
                  "Device changes apply immediately — no restart needed. If audio ever stops working (e.g. after unplugging a device), restarting the app can help."
                }
              }
            },
          }
          // Auto-Update Section
          Collapse {
            title: "Updates".to_string(),
            group_name: "setting-accordion".to_string(),
            content_class: "collapse-content text-sm",
            children: rsx! {
              div { class: "space-y-4",
                p { class: "text-sm text-base-content/70",
                  if crate::utils::update_installer::silent_update_supported() {
                    "Update checking runs every 24 hours. Nothing is downloaded until you choose to install."
                  } else {
                    "Update checking runs every 24 hours in the background. Updates are installed manually from the releases page."
                  }
                }
                div { class: "flex items-center gap-3",
                  button {
                    class: "btn btn-soft btn-sm",
                    disabled: is_checking_updates(),
                    onclick: move |_| {
                        crate::always_print!("Manual update check requested");
                        is_checking_updates.set(true);
                        check_error.set(None);
                        let mut update_info = update_info.clone();
                        let mut is_checking_updates = is_checking_updates.clone();
                        let mut check_error = check_error.clone();
                        let update_info_setter = update_info_setter.clone();
                        spawn(async move {
                            match check_for_updates_simple().await {
                                Ok(info) => {
                                    update_info.set(Some(info.clone()));
                                    // Only this check's own fields are written.
                                    // The network round trip above gave the
                                    // user time to change anything else, and a
                                    // mutation cannot carry a config across it.
                                    let available = info.update_available.then(|| (
                                        info.latest_version.clone(),
                                        info.download_url.clone(),
                                    ));
                                    let checked_at = std::time::SystemTime::now()
                                        .duration_since(std::time::SystemTime::UNIX_EPOCH)
                                        .unwrap_or_default()
                                        .as_secs();
                                    crate::state::config_writer::apply(move |config| {
                                        config.auto_update.last_check = Some(checked_at);
                                        match available {
                                            Some((version, download_url)) => {
                                                config.auto_update.available_version = Some(version);
                                                config.auto_update.available_download_url =
                                                    download_url;
                                            }
                                            None => {
                                                config.auto_update.available_version = None;
                                                config.auto_update.available_download_url = None;
                                            }
                                        }
                                    });
                                    if info.update_available {
                                        update_info_setter.call(Some(info));
                                    } else {
                                        update_info_setter.call(None);
                                    }
                                    check_error.set(None);
                                }
                                Err(e) => {
                                    check_error.set(Some(format!("Failed to check for updates: {}", e)));
                                    update_info.set(None);
                                    update_info_setter.call(None);
                                }
                            }
                            is_checking_updates.set(false);
                        });
                    },
                    if is_checking_updates() {
                      span { class: "loading loading-spinner loading-xs mr-1" }
                    }
                    if is_checking_updates() {
                      "Checking..."
                    } else {
                      "Check for Updates"
                    }
                  } // Display last check time
                  if let Some(last_check) = auto_update_config().last_check {
                    div { class: "text-xs text-base-content/60",
                      "Last checked: {format_relative_time(last_check)}"
                    }
                  } else {
                    div { class: "text-xs text-base-content/60", "Never checked" }
                  }
                }
                // Display update status
                if let Some(error) = check_error() {
                  div { class: "alert alert-error text-sm", "❌ {error}" }
                } else if let Some(info) = update_info() {
                  if info.update_available {
                    // Not a DaisyUI `alert` on purpose: its grid layout packs
                    // the icon, text, button and link into one flow and lets
                    // the link wrap around the button. A plain box with
                    // explicit rows keeps the spacing predictable.
                    div { class: "rounded-box border border-success/30 bg-success/10 p-4 space-y-3 text-sm",
                      div { class: "flex items-center gap-2 font-medium text-success",
                        PartyPopper { class: "w-5 h-5 shrink-0" }
                        span { "Update available: v{info.latest_version}" }
                      }
                      // Stacked on purpose: the settings column is ~400px and
                      // the install button alone nearly fills it, so anything
                      // placed beside the button is permanently cramped.
                      div { class: "space-y-2",
                        // Owns the whole download -> verify -> restart
                        // sequence, including its own error states.
                        crate::components::update_button::UpdateInstallButton {
                          info: info.clone(),
                        }
                        if let Some(release_url) = &info.release_notes {
                          div {
                            a {
                              href: "{release_url}",
                              target: "_blank",
                              class: "link link-hover text-xs text-base-content/70",
                              "View release notes"
                            }
                          }
                        }
                      }
                    }
                  } else {
                    div { class: "alert alert-success alert-soft ",
                      "You're running the latest version (v{info.current_version})"
                    }
                  }
                } else {
                  // A saved update from a previous session. Read through
                  // get_saved_update_info(), never straight off the config:
                  // it drops any entry that is not actually newer than the
                  // running build. Reading the raw field here is what once
                  // made an upgraded app advertise an update to itself.
                  if let Some(saved) = crate::utils::auto_updater::get_saved_update_info() {
                    // Same structure as the fresh-check card above, so the
                    // two states are visually identical.
                    div { class: "rounded-box border border-success/30 bg-success/10 p-4 space-y-3 text-sm",
                      div { class: "flex items-center gap-2 font-medium text-success",
                        PartyPopper { class: "w-5 h-5 shrink-0" }
                        span { "Update available: v{saved.latest_version}" }
                      }
                      div { class: "space-y-2",
                        crate::components::update_button::UpdateInstallButton {
                          info: saved.clone(),
                        }
                        div {
                          a {
                            href: "https://github.com/hainguyents13/mechvibes/releases/tag/v{saved.latest_version}",
                            target: "_blank",
                            class: "link link-hover text-xs text-base-content/70",
                            "View release notes"
                          }
                        }
                      }
                      p { class: "text-xs text-base-content/60",
                        "Current version: v{current_version}"
                      }
                    }
                  }
                }
              }
            },
          }
          // Privacy Section
          Collapse {
            title: "Privacy".to_string(),
            group_name: "setting-accordion".to_string(),
            content_class: "collapse-content text-sm",
            children: rsx! {
              div { class: "{crate::utils::spacing::SECTION_SPACING_LG}",
                Toggler {
                  title: "Share anonymous usage stats".to_string(),
                  description: Some(
                      "Sends one anonymous ping when the app starts, containing only your OS and app version. Never your keystrokes or any personal data."
                          .to_string(),
                  ),
                  checked: enable_telemetry(),
                  on_change: {
                      let update_config = update_config.clone();
                      move |new_value: bool| {
                          update_config(
                              Box::new(move |config| {
                                  config.enable_telemetry = new_value;
                              }),
                          );
                      }
                  },
                }
              }
            },
          }
          // App info Section
          Collapse {
            title: "App info".to_string(),
            group_name: "setting-accordion".to_string(),
            content_class: "collapse-content text-sm",
            children: rsx! {
              crate::components::app_info::AppInfoDisplay {}
            },
          }
          // Debug Section
          //
          // `lazy_children` is required, not cosmetic: this Collapse is a CSS
          // accordion, so without it the viewer's poll loop would be mounted
          // and running for every user whether or not they ever open Debug.
          Collapse {
            title: "Debug".to_string(),
            group_name: "setting-accordion".to_string(),
            content_class: "collapse-content text-sm",
            lazy_children: true,
            children: rsx! {
              crate::components::debug_log_viewer::DebugLogViewer {}
            },
          }
          // Danger Zone Section
          Collapse {
            title: "Danger zone".to_string(),
            group_name: "setting-accordion".to_string(),
            title_class: "collapse-title font-semibold text-error",
            variant: "border border-base-300 bg-base-200",
            content_class: "collapse-content text-sm",
            children: rsx! {
              p { class: "mb-4 text-base-content/70",
                "Reset all settings to their default values. This action cannot be undone."
              }
              div { class: " justify-start",
                button {
                  class: "btn btn-error btn-soft btn-sm",
                  onclick: {
                      let update_config = update_config.clone();
                      let audio_ctx = audio_ctx.clone();
                      let look_editor = look_editor.clone();
                      move |_| {
                          // The Default theme, as its card puts it on: the look
                          // on screen is saved as a theme first, and the logo
                          // and background settings wait for later.
                          if look_editor.apply_card(&Card::Default).is_ok() {
                              theme.set(Theme::BuiltIn(BuiltInTheme::System));
                          }
                          // Push the audio-affecting defaults through the
                          // engine as well, otherwise a reset would restore
                          // the config but leave the running engine muted /
                          // at the old volume until the next restart.
                          audio_ctx.set_sound_enabled(true);
                          audio_ctx.set_volume(1.0);
                          update_config(
                              Box::new(|config| {
                                  config.volume = 1.0;
                                  config.enable_sound = true;
                                  config.enable_volume_boost = false;
                                  config.auto_start = false;
                              }),
                          );
                          request_tray_update();
                      }
                  },
                  "Reset to Defaults"
                }
              }
            },
          }
          // Footer: app name, version and credits
          div { class: "text-center space-y-2 mt-8 pb-4",
            div { class: "text-sm text-base-content/70 font-bold",
              "{APP_NAME_DISPLAY} (v{current_version})"
            }
            div { class: "text-xs leading-relaxed text-base-content/50",
              span { "Made with " }
              Heart { class: "inline w-3.5 h-3.5 -mt-1 text-primary/70 fill-primary/30" }
              span { " by " }
              a {
                href: "https://github.com/hainguyents13/mechvibes",
                target: "_blank",
                class: "link ",
                "hainguyents13"
              }
              br {}
              " and "
              a {
                href: "https://github.com/hainguyents13/mechvibes/graphs/contributors?all=1",
                target: "_blank",
                class: "link ",
                "these awesome people"
              }
            }
          }
        }
      }
    }
}
