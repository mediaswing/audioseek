//! The languages the window can be in. The words are in `assets/languages`,
//! one Fluent file for each language, built into the program. Everything the
//! user sees or hears is fetched from them by [`t!`]:
//!
//! ```ignore
//! t!("ready")
//! t!("folder-set", folder = dir.display().to_string())
//! ```
//!
//! What only the debug log says, the command line's output and the names given
//! to files stay in English: the names because episodes would otherwise be
//! renamed when the language changed.
//!
//! The README says how to add a language. The tests here check each file
//! against the English one, and the English one against the code.

use std::sync::LazyLock;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
use unic_langid::LanguageIdentifier;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    English,
    German,
    Spanish,
    French,
}

impl Language {
    /// In the order the Settings tab lists them.
    pub const ALL: [Language; 4] = [Language::English, Language::German, Language::Spanish, Language::French];

    /// Its IETF tag, for settings.json, plural rules and screen readers.
    pub fn code(self) -> &'static str {
        match self {
            Language::English => "en",
            Language::German => "de",
            Language::Spanish => "es",
            Language::French => "fr",
        }
    }

    /// Its name in the language itself, so its speakers can always find it.
    pub fn name(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::German => "Deutsch",
            Language::Spanish => "Español",
            Language::French => "Français",
        }
    }

    /// Its file of messages, in Fluent's format.
    pub fn words(self) -> &'static str {
        match self {
            Language::English => include_str!("../assets/languages/en.ftl"),
            Language::German => include_str!("../assets/languages/de.ftl"),
            Language::Spanish => include_str!("../assets/languages/es.ftl"),
            Language::French => include_str!("../assets/languages/fr.ftl"),
        }
    }

    /// The computer's language, or English if the app isn't in it.
    pub fn of_computer() -> Self {
        // The tests look for English words, whatever computer they run on.
        if cfg!(test) {
            return Language::English;
        }
        static FOUND: LazyLock<Language> = LazyLock::new(|| best_match(sys_locale::get_locales()));
        *FOUND
    }
}

/// The first of `locales`, the user's languages with the favourite first, that
/// the app is in. The country is ignored, so `fr-CA` finds `fr`.
fn best_match(locales: impl IntoIterator<Item = String>) -> Language {
    let language = |tag: &str| tag.split(['-', '_', '.']).next().unwrap_or_default().to_ascii_lowercase();
    locales
        .into_iter()
        .find_map(|locale| Language::ALL.into_iter().find(|l| language(l.code()) == language(&locale)))
        .unwrap_or(Language::English)
}

/// The language in use, shared by every thread.
#[cfg(not(test))]
mod current {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::Language;

    static CURRENT: AtomicUsize = AtomicUsize::new(0);

    pub fn get() -> Language {
        Language::ALL[CURRENT.load(Ordering::Relaxed)]
    }

    pub fn set(language: Language) {
        CURRENT.store(super::index(language), Ordering::Relaxed);
    }
}

/// The tests run at once, so each has a language of its own. The threads a
/// test starts are in English.
#[cfg(test)]
mod current {
    use std::cell::Cell;

    use super::Language;

    thread_local!(static CURRENT: Cell<Language> = const { Cell::new(Language::English) });

    pub fn get() -> Language {
        CURRENT.get()
    }

    pub fn set(language: Language) {
        CURRENT.set(language);
    }
}

pub fn current() -> Language {
    current::get()
}

/// Puts the app in `choice`, or in the computer's language if that is `None`.
pub fn set_language(choice: Option<Language>) {
    let language = choice.unwrap_or_else(Language::of_computer);
    if language != current() {
        log::info!("Using the language {language:?}");
    }
    current::set(language);
}

fn index(language: Language) -> usize {
    Language::ALL.iter().position(|l| *l == language).expect("every language is in Language::ALL")
}

/// Every language's messages, in the order of [`Language::ALL`].
static BUNDLES: LazyLock<Vec<FluentBundle<FluentResource>>> =
    LazyLock::new(|| Language::ALL.into_iter().map(bundle).collect());

fn bundle(language: Language) -> FluentBundle<FluentResource> {
    let id: LanguageIdentifier = language.code().parse().expect("every language's code is a valid tag");
    let mut bundle = FluentBundle::new_concurrent(vec![id]);
    // Fluent would put invisible marks around everything filled in, for text
    // that mixes directions. The window can't lay that out, and a path copied
    // from a message would have the marks in it.
    bundle.set_use_isolating(false);
    // The tests check that no file has mistakes. If one did, the rest of its
    // messages would still work.
    let resource = FluentResource::try_new(language.words().to_owned()).unwrap_or_else(|(resource, errors)| {
        log::error!("Mistakes in the words for {language:?}: {errors:?}");
        resource
    });
    if let Err(errors) = bundle.add_resource(resource) {
        log::error!("Mistakes in the words for {language:?}: {errors:?}");
    }
    bundle
}

/// The message `id` in the current language, for [`t!`]. One missing from that
/// language is given in English.
pub fn text(id: &str, values: &[(&'static str, FluentValue<'_>)]) -> String {
    let args: FluentArgs = values.iter().cloned().collect();
    [current(), Language::English].into_iter().find_map(|language| format(language, id, &args)).unwrap_or_else(|| {
        log::error!("There is no message {id}");
        id.to_owned()
    })
}

fn format(language: Language, id: &str, args: &FluentArgs) -> Option<String> {
    let bundle = &BUNDLES[index(language)];
    let pattern = bundle.get_message(id)?.value()?;
    let mut errors = Vec::new();
    let text = bundle.format_pattern(pattern, Some(args), &mut errors).into_owned();
    if !errors.is_empty() {
        log::error!("Mistakes in the message {id} for {language:?}: {errors:?}");
        debug_assert!(errors.is_empty(), "{id} for {language:?}: {errors:?}");
    }
    Some(text)
}

/// `yes` or `no`, for a message to choose its words by.
pub fn yes_no(value: bool) -> &'static str {
    if value { "yes" } else { "no" }
}

/// The message named, in the current language, as a `String`. Each `name = value`
/// fills in that `{ $name }`, with a number or some text.
macro_rules! t {
    ($id:literal $(, $name:ident = $value:expr)* $(,)?) => {
        $crate::i18n::text($id, &[$((stringify!($name), ::fluent_bundle::FluentValue::from($value))),*])
    };
}
pub(crate) use t;

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::Path;

    use super::*;

    type Names = BTreeSet<String>;

    /// The word at the start of `text`, of letters, digits, `-` and `_`.
    fn word(text: &str) -> String {
        text.chars().take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_')).collect()
    }

    /// Each message in a language's file, and the names it fills in.
    fn messages(language: Language) -> BTreeMap<String, Names> {
        let mut found: BTreeMap<String, Names> = BTreeMap::new();
        let mut id = String::new();
        for line in language.words().lines().filter(|l| !l.starts_with('#')) {
            if line.starts_with(|c: char| c.is_ascii_alphabetic()) {
                id = word(line);
                assert!(found.insert(id.clone(), Names::new()).is_none(), "{language:?} has {id} twice");
            }
            for name in line.split('$').skip(1) {
                found.get_mut(&id).unwrap().insert(word(name));
            }
        }
        found
    }

    /// Each `t!` in the code: the message, and the names it is given.
    fn used(dir: &Path, found: &mut Vec<(String, Names)>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                used(&path, found);
            } else if path.file_name().unwrap() != "i18n.rs" {
                let code = std::fs::read_to_string(&path).unwrap();
                for (start, _) in code.match_indices("t!(") {
                    // Not the end of another macro's name, such as assert!.
                    if code[..start].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                        continue;
                    }
                    let call = code[start + 3..].trim_start().strip_prefix('"').expect("t! starts with a message");
                    let id = word(call);
                    let mut names = Names::new();
                    let mut depth = 0;
                    let mut rest = &call[id.len() + 1..];
                    while let Some(c) = rest.chars().next() {
                        match c {
                            '(' | '[' | '{' => depth += 1,
                            ')' if depth == 0 => break,
                            ')' | ']' | '}' => depth -= 1,
                            ',' if depth == 0 => {
                                let name = word(rest[1..].trim_start());
                                if !name.is_empty() {
                                    names.insert(name);
                                }
                            }
                            _ => {}
                        }
                        rest = &rest[c.len_utf8()..];
                    }
                    found.push((id, names));
                }
            }
        }
    }

    #[test]
    fn the_code_and_the_english_file_agree() {
        let english = messages(Language::English);
        let mut calls = Vec::new();
        used(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut calls);
        for (id, names) in &calls {
            assert_eq!(english.get(id), Some(names), "en.ftl and the code differ on {id}");
        }
        let used: BTreeSet<&String> = calls.iter().map(|(id, _)| id).collect();
        let unused: Vec<_> = english.keys().filter(|id| !used.contains(id)).collect();
        assert!(unused.is_empty(), "never used: {unused:?}");
    }

    #[test]
    fn every_language_has_every_message() {
        let english = messages(Language::English);
        for language in Language::ALL {
            let translated = messages(language);
            for (id, names) in &english {
                assert_eq!(translated.get(id), Some(names), "{language:?} differs from English on {id}");
            }
            let extra: Vec<_> = translated.keys().filter(|id| !english.contains_key(*id)).collect();
            assert!(extra.is_empty(), "{language:?} has messages English doesn't: {extra:?}");
        }
    }

    #[test]
    fn every_message_can_be_put_together() {
        for language in Language::ALL {
            if let Err((_, errors)) = FluentResource::try_new(language.words().to_owned()) {
                panic!("{language:?}: {errors:?}");
            }
            for (id, names) in messages(language) {
                let numbers = [0, 1, 2, 3, 5, 11, 21, 100].map(FluentValue::from);
                for value in numbers.into_iter().chain(["yes", "no"].map(FluentValue::from)) {
                    let args = names.iter().map(|name| (name.clone(), value.clone())).collect();
                    let text = format(language, &id, &args).unwrap_or_else(|| panic!("{language:?} has no {id}"));
                    assert!(!text.trim().is_empty(), "{language:?} has nothing for {id}");
                }
            }
        }
    }

    #[test]
    fn finds_the_computers_language() {
        let best = |locales: &[&str]| best_match(locales.iter().map(|l| (*l).to_owned()));
        assert_eq!(best(&["fr-CA", "en-GB"]), Language::French);
        assert_eq!(best(&["fr_FR.UTF-8"]), Language::French);
        assert_eq!(best(&["cy-GB", "fr"]), Language::French, "the next choice, when the first isn't there");
        assert_eq!(best(&["de-AT"]), Language::German);
        assert_eq!(best(&["es-419"]), Language::Spanish);
        assert_eq!(best(&["fry"]), Language::English, "Frisian isn't French");
        assert_eq!(best(&[]), Language::English);
    }

    #[test]
    fn plurals_follow_each_languages_own_rules() {
        let count = |n: usize| t!("playback-count", episodes = n, podcast = "Show");
        assert_eq!([count(0), count(1)], ["No episodes of Show downloaded.", "1 episode of Show downloaded."]);
        // French has the singular for none as well.
        let reading = |n: usize| t!("estimate-feeds", feeds = n);
        assert!(reading(0).starts_with("0 feeds "));
        set_language(Some(Language::French));
        assert!(reading(0).starts_with("0 flux n’a pas "), "{}", reading(0));
        assert!(reading(2).starts_with("2 flux n’ont pas "), "{}", reading(2));
    }
}
