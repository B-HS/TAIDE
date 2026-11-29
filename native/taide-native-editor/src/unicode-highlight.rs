use std::borrow::Cow;
use std::collections::{BTreeSet, HashMap};
use std::ops::Range;

use ropey::Rope;

use crate::editing::rope_line_content_range;
use crate::unicode_data::{AMBIGUOUS_CHARACTERS, INVISIBLE_CHARACTERS};

pub const MAX_RESULT_LENGTH: usize = 1000;
const COMMON_LOCALE: &str = "_common";
const DEFAULT_LOCALE: &str = "_default";
const PRIVATE_LOCALE_PREFIX: char = '_';
const EDITOR_LANGUAGE_LOCALE: &str = "en";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub non_basic_ascii: bool,
    pub ambiguous_characters: bool,
    pub invisible_characters: bool,
    pub include_comments: bool,
    pub include_strings: bool,
    pub allowed_code_points: BTreeSet<u32>,
    pub allowed_locales: Vec<String>,
}

impl Options {
    /// The options a standalone editor resolves from its defaults: the workspace is always trusted,
    /// so non basic ASCII and comments are off, and `_os`/`_vscode` become the OS locale and `en`.
    pub fn standalone(os_locale: &str) -> Self {
        Self {
            non_basic_ascii: false,
            ambiguous_characters: true,
            invisible_characters: true,
            include_comments: false,
            include_strings: true,
            allowed_code_points: BTreeSet::new(),
            allowed_locales: vec![os_locale.to_owned(), EDITOR_LANGUAGE_LOCALE.to_owned()],
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.non_basic_ascii || self.ambiguous_characters || self.invisible_characters
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
    Ambiguous {
        confusable_with: char,
        not_ambiguous_in_locales: Vec<&'static str>,
    },
    Invisible,
    NonBasicAscii,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Highlights {
    pub ranges: Vec<Range<usize>>,
    pub has_more: bool,
    pub ambiguous_count: usize,
    pub invisible_count: usize,
    pub non_basic_ascii_count: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Simple {
    None,
    NonBasicAscii,
    Invisible,
    Ambiguous,
}

pub struct Highlighter {
    options: Options,
    ambiguous: HashMap<u32, u32>,
}

fn table(locale: &str) -> Option<&'static [(u32, u32)]> {
    AMBIGUOUS_CHARACTERS
        .iter()
        .find(|(key, _)| *key == locale)
        .map(|(_, pairs)| *pairs)
}

fn ambiguous_map<'a>(locales: impl IntoIterator<Item = &'a str>) -> HashMap<u32, u32> {
    let mut filtered = locales
        .into_iter()
        .filter(|locale| !locale.starts_with(PRIVATE_LOCALE_PREFIX) && table(locale).is_some())
        .collect::<Vec<_>>();
    if filtered.is_empty() {
        filtered.push(DEFAULT_LOCALE);
    }
    let mut specific: Option<HashMap<u32, u32>> = None;
    for locale in filtered {
        let map = table(locale)
            .unwrap_or_default()
            .iter()
            .copied()
            .collect::<HashMap<_, _>>();
        specific = Some(match specific {
            None => map,
            Some(previous) => previous
                .into_iter()
                .filter(|(code_point, _)| map.contains_key(code_point))
                .collect(),
        });
    }
    let mut merged = table(COMMON_LOCALE)
        .unwrap_or_default()
        .iter()
        .copied()
        .collect::<HashMap<_, _>>();
    merged.extend(specific.unwrap_or_default());
    merged
}

pub fn is_invisible(code_point: u32) -> bool {
    INVISIBLE_CHARACTERS.binary_search(&code_point).is_ok()
}

fn is_allowed_invisible(character: char) -> bool {
    matches!(character, ' ' | '\n' | '\t')
}

fn is_basic_ascii(character: char) -> bool {
    matches!(character, '\t' | '\n' | '\r' | '\u{20}'..='\u{7e}')
}

/// The locale keys of the confusable tables (`AmbiguousCharacters.getLocales`).
pub fn ambiguous_locales() -> impl Iterator<Item = &'static str> {
    AMBIGUOUS_CHARACTERS
        .iter()
        .map(|(locale, _)| *locale)
        .filter(|locale| !locale.starts_with(PRIVATE_LOCALE_PREFIX))
}

/// Whether the text has any character outside tab, line breaks and printable ASCII, the model
/// check that skips the whole computation (`mightContainNonBasicASCII`).
pub fn might_contain_non_basic_ascii(rope: &Rope) -> bool {
    rope.chunks()
        .any(|chunk| chunk.chars().any(|character| !is_basic_ascii(character)))
}

impl Highlighter {
    pub fn new(options: Options) -> Self {
        let ambiguous = ambiguous_map(options.allowed_locales.iter().map(String::as_str));
        Self { options, ambiguous }
    }

    pub fn options(&self) -> &Options {
        &self.options
    }

    fn is_candidate(&self, character: char) -> bool {
        let code_point = u32::from(character);
        if self.options.non_basic_ascii {
            return !is_basic_ascii(character);
        }
        if self.options.allowed_code_points.contains(&code_point) {
            return false;
        }
        (self.options.invisible_characters
            && !is_allowed_invisible(character)
            && is_invisible(code_point))
            || (self.options.ambiguous_characters && self.ambiguous.contains_key(&code_point))
    }

    fn simple_reason(&self, character: char, word: Option<&str>) -> Simple {
        let code_point = u32::from(character);
        if self.options.allowed_code_points.contains(&code_point) {
            return Simple::None;
        }
        if self.options.non_basic_ascii {
            return Simple::NonBasicAscii;
        }
        let word = word.unwrap_or_default();
        let has_basic_ascii = word.chars().any(is_basic_ascii);
        let has_plain_non_basic_ascii = word.chars().any(|other| {
            let other_code_point = u32::from(other);
            !is_basic_ascii(other)
                && !self.ambiguous.contains_key(&other_code_point)
                && !is_invisible(other_code_point)
        });
        if !has_basic_ascii && has_plain_non_basic_ascii {
            return Simple::None;
        }
        if self.options.invisible_characters
            && !is_allowed_invisible(character)
            && is_invisible(code_point)
        {
            return Simple::Invisible;
        }
        if self.options.ambiguous_characters && self.ambiguous.contains_key(&code_point) {
            return Simple::Ambiguous;
        }
        Simple::None
    }

    /// Finds the highlighted characters line by line (`computeUnicodeHighlights`). `word_at` returns
    /// the word around a byte of one line content, like Monaco's `getWordAtText` with the default
    /// word pattern; a word that ends where the character starts does not count.
    pub fn compute(
        &self,
        rope: &Rope,
        word_at: &dyn Fn(&str, usize) -> Option<Range<usize>>,
    ) -> Highlights {
        let mut highlights = Highlights::default();
        for line in 0..rope.len_lines() {
            let bytes = rope_line_content_range(rope, line);
            let text: Cow<'_, str> = rope.byte_slice(bytes.clone()).into();
            for (offset, character) in text.char_indices() {
                if !self.is_candidate(character) {
                    continue;
                }
                let word = word_at(&text, offset)
                    .filter(|word| word.end > offset)
                    .map(|word| &text[word]);
                let reason = self.simple_reason(character, word);
                match reason {
                    Simple::None => continue,
                    Simple::Ambiguous => highlights.ambiguous_count += 1,
                    Simple::Invisible => highlights.invisible_count += 1,
                    Simple::NonBasicAscii => highlights.non_basic_ascii_count += 1,
                }
                if highlights.ranges.len() >= MAX_RESULT_LENGTH {
                    highlights.has_more = true;
                    return highlights;
                }
                let start = bytes.start + offset;
                highlights.ranges.push(start..start + character.len_utf8());
            }
        }
        highlights
    }

    /// Why one character is highlighted, for the hover (`computeUnicodeHighlightReason`).
    pub fn reason(&self, character: char) -> Option<Reason> {
        match self.simple_reason(character, None) {
            Simple::None => None,
            Simple::Invisible => Some(Reason::Invisible),
            Simple::NonBasicAscii => Some(Reason::NonBasicAscii),
            Simple::Ambiguous => {
                let code_point = u32::from(character);
                let confusable_with = char::from_u32(*self.ambiguous.get(&code_point)?)?;
                let not_ambiguous_in_locales = ambiguous_locales()
                    .filter(|locale| {
                        !ambiguous_map(
                            self.options
                                .allowed_locales
                                .iter()
                                .map(String::as_str)
                                .chain(std::iter::once(*locale)),
                        )
                        .contains_key(&code_point)
                    })
                    .collect();
                Some(Reason::Ambiguous {
                    confusable_with,
                    not_ambiguous_in_locales,
                })
            }
        }
    }
}
