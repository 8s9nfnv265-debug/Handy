//! Casual style: rewrites a transcript the way the user types in chat apps.
//!
//! The rules only change surface form (casing, punctuation, apostrophes and a
//! short list of whole-word swaps). They never add, drop or reorder words, so
//! the result always says exactly what was dictated.
//!
//! Which style applies is decided when recording starts:
//! - `StyleMode::CasualEverywhere`: always casual.
//! - `StyleMode::Auto`: casual only when the frontmost app is in the user's
//!   casual app list (Discord and Telegram by default), formal elsewhere.

use crate::settings::{self, StyleApp, StyleMode};
use log::{debug, warn};
use once_cell::sync::Lazy;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

/// Event sent to every window whenever the style the next dictation would use
/// changes. Payload: `true` for casual, `false` for formal.
pub const STYLE_CHANGED_EVENT: &str = "casual-style-changed";

/// Phrase swaps applied after lowercasing and apostrophe removal. Each entry
/// is (words as spoken, replacement). Longer phrases are tried first.
const SWAPS: &[(&[&str], &str)] = &[(&["let", "me", "know"], "lmk"), (&["you"], "u")];

/// Characters stripped from the start of a word.
const LEADING_PUNCT: &[char] = &[
    '(', '[', '{', '"', '\'', '\u{201C}', '\u{2018}', '\u{00AB}', '*', '_',
];

/// Characters stripped from the end of a word. A comma among them is kept.
const TRAILING_PUNCT: &[char] = &[
    '.', ',', '!', '?', ';', ':', ')', ']', '}', '"', '\'', '\u{201D}', '\u{2019}', '\u{00BB}',
    '\u{2026}', '*', '_',
];

const APOSTROPHES: &[char] = &['\'', '\u{2019}', '\u{2018}', '`', '\u{02BC}'];

#[derive(Debug, Clone)]
struct Word {
    text: String,
    comma: bool,
    protected: bool,
}

/// A link, email, number, time or decimal: left exactly as transcribed
/// (apart from trailing sentence punctuation).
fn is_protected(core: &str) -> bool {
    if core.contains("://") || core.to_ascii_lowercase().starts_with("www.") {
        return true;
    }
    if core.contains('@') && core.contains('.') {
        return true;
    }
    if core.chars().any(|c| c.is_ascii_digit()) {
        return true;
    }
    looks_like_domain(core)
}

/// `github.com`, `docs.rs`, `my-site.co.uk`: dot-separated parts ending in a
/// top-level domain of 2+ letters.
fn looks_like_domain(core: &str) -> bool {
    let parts: Vec<&str> = core.split('.').collect();
    if parts.len() < 2 {
        return false;
    }
    let valid_part =
        |p: &str| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    let tld = parts[parts.len() - 1];
    parts.iter().all(|p| valid_part(p))
        && tld.len() >= 2
        && tld.chars().all(|c| c.is_ascii_alphabetic())
}

fn tokenize(text: &str) -> Vec<Word> {
    let mut words = Vec::new();
    for raw in text.split_whitespace() {
        let without_leading = raw.trim_start_matches(LEADING_PUNCT);
        let core = without_leading.trim_end_matches(TRAILING_PUNCT);
        let trailing = &without_leading[core.len()..];
        let comma = trailing.contains(',');

        if core.is_empty() {
            // A lone dash or punctuation mark. Carry a comma onto the
            // previous word so the clause break isn't lost.
            if comma {
                if let Some(prev) = words.last_mut() {
                    let prev: &mut Word = prev;
                    prev.comma = true;
                }
            }
            continue;
        }

        if is_protected(core) {
            words.push(Word {
                text: core.to_string(),
                comma,
                protected: true,
            });
            continue;
        }

        let cleaned: String = core
            .chars()
            .filter(|c| !APOSTROPHES.contains(c))
            .flat_map(|c| c.to_lowercase())
            .filter(|c| c.is_alphanumeric() || matches!(c, '-' | '/' | '&' | ','))
            .collect();
        let cleaned = cleaned.trim_matches(|c| c == '-' || c == '/').to_string();

        if cleaned.is_empty() {
            if comma {
                if let Some(prev) = words.last_mut() {
                    let prev: &mut Word = prev;
                    prev.comma = true;
                }
            }
            continue;
        }

        words.push(Word {
            text: cleaned,
            comma,
            protected: false,
        });
    }
    words
}

fn apply_swaps(words: Vec<Word>) -> Vec<Word> {
    let mut out: Vec<Word> = Vec::with_capacity(words.len());
    let mut i = 0;
    'outer: while i < words.len() {
        for (phrase, replacement) in SWAPS {
            let n = phrase.len();
            if i + n > words.len() {
                continue;
            }
            let window = &words[i..i + n];
            // A comma inside the phrase means it isn't one phrase.
            let interrupted = window[..n - 1].iter().any(|w| w.comma);
            let matches = window
                .iter()
                .zip(phrase.iter())
                .all(|(w, p)| !w.protected && w.text == *p);
            if matches && !interrupted {
                out.push(Word {
                    text: (*replacement).to_string(),
                    comma: window[n - 1].comma,
                    protected: false,
                });
                i += n;
                continue 'outer;
            }
        }
        out.push(words[i].clone());
        i += 1;
    }
    out
}

/// Rewrites `text` in the user's casual style: lowercase, commas as the only
/// punctuation, no apostrophes, and the swaps in [`SWAPS`].
pub fn to_casual(text: &str) -> String {
    let words = apply_swaps(tokenize(text));
    let last = words.len().saturating_sub(1);
    words
        .iter()
        .enumerate()
        .map(|(i, w)| {
            if w.comma && i != last {
                format!("{},", w.text)
            } else {
                w.text.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Default casual apps: Discord and both Telegram clients.
pub fn default_casual_apps() -> Vec<StyleApp> {
    vec![
        StyleApp {
            bundle_id: "com.hnc.Discord".to_string(),
            name: "Discord".to_string(),
        },
        StyleApp {
            bundle_id: "ru.keepcoder.Telegram".to_string(),
            name: "Telegram".to_string(),
        },
        StyleApp {
            bundle_id: "org.telegram.desktop".to_string(),
            name: "Telegram Desktop".to_string(),
        },
    ]
}

/// Whether a dictation into the app with `bundle_id` should be casual.
pub fn is_casual(mode: StyleMode, apps: &[StyleApp], bundle_id: Option<&str>) -> bool {
    match mode {
        StyleMode::CasualEverywhere => true,
        StyleMode::Auto => bundle_id.is_some_and(|id| {
            apps.iter()
                .any(|app| app.bundle_id.eq_ignore_ascii_case(id))
        }),
    }
}

// ---------------------------------------------------------------------------
// Runtime state
// ---------------------------------------------------------------------------

/// Mode and app list, cached so the app watcher doesn't read the settings
/// store several times a second.
static CONFIG: Lazy<Mutex<(StyleMode, Vec<StyleApp>)>> =
    Lazy::new(|| Mutex::new((StyleMode::Auto, default_casual_apps())));

/// The style the next dictation would use right now.
static CURRENT_CASUAL: AtomicBool = AtomicBool::new(false);

/// The style captured when the current recording started.
static RECORDING_CASUAL: AtomicBool = AtomicBool::new(false);

fn config() -> (StyleMode, Vec<StyleApp>) {
    CONFIG
        .lock()
        .map(|c| c.clone())
        .unwrap_or_else(|e| e.into_inner().clone())
}

fn reload_config(app: &AppHandle) {
    let s = settings::get_settings(app);
    if let Ok(mut c) = CONFIG.lock() {
        *c = (s.style_mode, s.casual_apps);
    }
}

/// Recomputes the current style and tells the windows if it changed (or
/// always, with `force`).
fn refresh(app: &AppHandle, force: bool) {
    let (mode, apps) = config();
    let front = frontmost_app().map(|a| a.bundle_id);
    let casual = is_casual(mode, &apps, front.as_deref());
    let previous = CURRENT_CASUAL.swap(casual, Ordering::SeqCst);
    if force || previous != casual {
        debug!(
            "Dictation style is now {} (front app: {:?})",
            if casual { "casual" } else { "formal" },
            front
        );
        let _ = app.emit(STYLE_CHANGED_EVENT, casual);
    }
}

/// Loads the style settings and starts watching the frontmost app so the pill
/// always shows the style the next dictation will use.
pub fn init(app: &AppHandle) {
    reload_config(app);
    refresh(app, true);
    let handle = app.clone();
    let spawned = std::thread::Builder::new()
        .name("style-watcher".into())
        .spawn(move || loop {
            std::thread::sleep(Duration::from_millis(400));
            refresh(&handle, false);
        });
    if let Err(e) = spawned {
        warn!("Failed to start the style watcher: {e}");
    }
}

/// Captures the style for a recording that is starting now.
pub fn capture_for_recording(app: &AppHandle) {
    refresh(app, false);
    RECORDING_CASUAL.store(CURRENT_CASUAL.load(Ordering::SeqCst), Ordering::SeqCst);
}

/// The style captured when the current recording started.
pub fn recording_is_casual() -> bool {
    RECORDING_CASUAL.load(Ordering::SeqCst)
}

/// Flips between Auto and Casual everywhere (the toggle shortcut).
pub fn toggle_mode(app: &AppHandle) {
    let mut s = settings::get_settings(app);
    s.style_mode = match s.style_mode {
        StyleMode::Auto => StyleMode::CasualEverywhere,
        StyleMode::CasualEverywhere => StyleMode::Auto,
    };
    debug!("Style mode toggled to {:?}", s.style_mode);
    settings::write_settings(app, s);
    reload_config(app);
    refresh(app, true);
    // Lets an open settings window refresh its Style page.
    let _ = app.emit(
        "settings-changed",
        serde_json::json!({ "setting": "style_mode" }),
    );
}

// ---------------------------------------------------------------------------
// Frontmost / running apps
// ---------------------------------------------------------------------------

#[cfg(target_os = "macos")]
pub fn frontmost_app() -> Option<StyleApp> {
    use objc2_app_kit::NSWorkspace;
    let workspace = NSWorkspace::sharedWorkspace();
    let running = workspace.frontmostApplication()?;
    let bundle_id = running.bundleIdentifier()?.to_string();
    let name = running
        .localizedName()
        .map(|n| n.to_string())
        .unwrap_or_else(|| bundle_id.clone());
    Some(StyleApp { bundle_id, name })
}

#[cfg(not(target_os = "macos"))]
pub fn frontmost_app() -> Option<StyleApp> {
    None
}

#[cfg(target_os = "macos")]
fn running_apps() -> Vec<StyleApp> {
    use objc2_app_kit::{NSApplicationActivationPolicy, NSWorkspace};
    let workspace = NSWorkspace::sharedWorkspace();
    let mut apps: Vec<StyleApp> = workspace
        .runningApplications()
        .iter()
        .filter(|app| app.activationPolicy() == NSApplicationActivationPolicy::Regular)
        .filter_map(|app| {
            let bundle_id = app.bundleIdentifier()?.to_string();
            let name = app
                .localizedName()
                .map(|n| n.to_string())
                .unwrap_or_else(|| bundle_id.clone());
            Some(StyleApp { bundle_id, name })
        })
        .collect();
    apps.sort_by_key(|a| a.name.to_lowercase());
    apps.dedup_by(|a, b| a.bundle_id == b.bundle_id);
    apps
}

#[cfg(not(target_os = "macos"))]
fn running_apps() -> Vec<StyleApp> {
    Vec::new()
}

// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

/// Whether the next dictation would be casual.
#[tauri::command]
#[specta::specta]
pub fn get_casual_style_active() -> bool {
    CURRENT_CASUAL.load(Ordering::SeqCst)
}

#[tauri::command]
#[specta::specta]
pub fn set_style_mode(app: AppHandle, mode: StyleMode) -> Result<(), String> {
    let mut s = settings::get_settings(&app);
    s.style_mode = mode;
    settings::write_settings(&app, s);
    reload_config(&app);
    refresh(&app, true);
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn set_casual_apps(app: AppHandle, apps: Vec<StyleApp>) -> Result<(), String> {
    let mut s = settings::get_settings(&app);
    s.casual_apps = apps;
    settings::write_settings(&app, s);
    reload_config(&app);
    refresh(&app, true);
    Ok(())
}

/// Apps that are open right now, for the "add app" picker (macOS only).
#[tauri::command]
#[specta::specta]
pub fn list_running_apps() -> Vec<StyleApp> {
    running_apps()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apps() -> Vec<StyleApp> {
        default_casual_apps()
    }

    #[test]
    fn matches_the_users_own_examples() {
        assert_eq!(
            to_casual("Do you have access to my GitHub?"),
            "do u have access to my github"
        );
        assert_eq!(to_casual("I'm on Mac."), "im on mac");
        assert_eq!(
            to_casual("It will dictate like this, which is my normal speech."),
            "it will dictate like this, which is my normal speech"
        );
        assert_eq!(to_casual("Let me know what you know."), "lmk what u know");
    }

    #[test]
    fn keeps_commas_only() {
        assert_eq!(
            to_casual("Wait, I said be patient. First, is there a way?"),
            "wait, i said be patient first, is there a way"
        );
        assert_eq!(
            to_casual("Okay! Send it; then call me."),
            "okay send it then call me"
        );
    }

    #[test]
    fn drops_trailing_comma() {
        assert_eq!(to_casual("Yeah,"), "yeah");
    }

    #[test]
    fn removes_apostrophes_including_curly_ones() {
        assert_eq!(to_casual("Don't worry, I’m fine."), "dont worry, im fine");
        assert_eq!(to_casual("You're right."), "youre right");
    }

    #[test]
    fn only_swaps_whole_words() {
        assert_eq!(to_casual("Your youth."), "your youth");
        assert_eq!(to_casual("You, me and you."), "u, me and u");
    }

    #[test]
    fn phrase_swap_is_not_split_by_a_comma() {
        assert_eq!(to_casual("Let me, know."), "let me, know");
    }

    #[test]
    fn leaves_links_numbers_and_emails_alone() {
        assert_eq!(
            to_casual("Go to GitHub.com at 5:30."),
            "go to GitHub.com at 5:30"
        );
        assert_eq!(
            to_casual("Email Bob@Example.com, thanks."),
            "email Bob@Example.com, thanks"
        );
        assert_eq!(to_casual("It's 3.5 times faster!"), "its 3.5 times faster");
        assert_eq!(to_casual("That costs $25, right?"), "that costs $25, right");
        assert_eq!(
            to_casual("See https://example.com/A?b=1."),
            "see https://example.com/A?b=1"
        );
        assert_eq!(to_casual("It's 10%."), "its 10%");
    }

    #[test]
    fn keeps_hyphenated_words_and_drops_lone_dashes() {
        assert_eq!(to_casual("A re-conf — today."), "a re-conf today");
    }

    #[test]
    fn never_adds_or_drops_words() {
        let input = "So, I think you should come over. Don't you? Let me know.";
        let out = to_casual(input);
        assert_eq!(out, "so, i think u should come over dont u lmk");
    }

    #[test]
    fn empty_and_punctuation_only_input() {
        assert_eq!(to_casual(""), "");
        assert_eq!(to_casual("   "), "");
        assert_eq!(to_casual("..."), "");
    }

    #[test]
    fn auto_mode_follows_the_app_list() {
        assert!(is_casual(StyleMode::Auto, &apps(), Some("com.hnc.Discord")));
        assert!(is_casual(
            StyleMode::Auto,
            &apps(),
            Some("ru.keepcoder.Telegram")
        ));
        assert!(!is_casual(
            StyleMode::Auto,
            &apps(),
            Some("com.apple.Safari")
        ));
        assert!(!is_casual(StyleMode::Auto, &apps(), None));
    }

    #[test]
    fn casual_everywhere_ignores_the_app() {
        assert!(is_casual(
            StyleMode::CasualEverywhere,
            &apps(),
            Some("com.apple.mail")
        ));
        assert!(is_casual(StyleMode::CasualEverywhere, &apps(), None));
    }
}
