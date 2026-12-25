//! Asks once whether to send weekly feature stats, and lets the user change
//! the answer later. Nothing is recorded or sent before a yes
//! (`utils::feature_stats`).

use crate::state::config::FeatureStatsChoice;
use crate::utils::config::use_config;
use crate::utils::feature_stats::{ self, DETAILS_URL };
use dioxus::prelude::*;

/// Returns what saves the user's answer.
fn use_answer() -> impl Fn(FeatureStatsChoice) + Clone {
    let (_, update_config) = use_config();
    move |answer: FeatureStatsChoice| {
        update_config(Box::new(move |config| {
            config.feature_stats = answer;
        }));
        feature_stats::settings_changed();
    }
}

/// The question at the top of Home. It stays until one of the two buttons is
/// pressed, and is never shown to someone who switched usage stats off.
#[component]
pub fn FeatureStatsCard() -> Element {
    let (config, _) = use_config();
    let answer = use_answer();
    let strings = crate::i18n::use_strings();
    let ask = use_memo(move || {
        let config = config.read();
        config.enable_telemetry && config.feature_stats == FeatureStatsChoice::Unanswered
    });
    if !ask() {
        return rsx! {};
    }

    rsx! {
      div { class: "rounded-box border border-base-300 bg-base-200 p-4 mt-4 space-y-3 text-sm",
        div { class: "font-semibold text-base-content", "{strings.home.feature_stats_title}" }
        p { class: "text-base-content/70", "{strings.home.feature_stats_body}" }
        div {
          a {
            href: DETAILS_URL,
            target: "_blank",
            class: "link text-xs text-base-content/70",
            "{strings.common.see_everything_it_sends}"
          }
        }
        // Two equal buttons: neither answer is made to look like the right one.
        div { class: "flex justify-end gap-2",
          for (label, choice) in [
              (strings.home.feature_stats_no_thanks, FeatureStatsChoice::NoThanks),
              (strings.home.feature_stats_share, FeatureStatsChoice::Share),
          ] {
            button {
              class: "btn btn-soft btn-sm",
              style: "min-width: 8rem;",
              onclick: {
                  let answer = answer.clone();
                  move |_| answer(choice)
              },
              "{label}"
            }
          }
        }
      }
    }
}

/// The answer in Settings > Privacy, with a button to change it. Hidden while
/// usage stats are off, since nothing is sent then whatever the answer is.
#[component]
pub fn FeatureStatsStatus() -> Element {
    let (config, _) = use_config();
    let answer = use_answer();
    let strings = crate::i18n::use_strings();
    let shown = use_memo(move || config.read().enable_telemetry);
    let sharing = use_memo(move || config.read().feature_stats == FeatureStatsChoice::Share);
    if !shown() {
        return rsx! {};
    }

    let (status, action, choice) = if sharing() {
        (strings.settings.feature_stats_on, strings.settings.feature_stats_turn_off, FeatureStatsChoice::NoThanks)
    } else {
        (strings.settings.feature_stats_off, strings.settings.feature_stats_turn_on, FeatureStatsChoice::Share)
    };
    rsx! {
      div { class: "flex flex-wrap items-center gap-3 text-xs text-base-content/70",
        span { "{status}" }
        button { class: "btn btn-soft btn-xs", onclick: move |_| answer(choice), "{action}" }
        a {
          href: DETAILS_URL,
          target: "_blank",
          class: "link",
          "{strings.common.see_everything_it_sends}"
        }
      }
    }
}
