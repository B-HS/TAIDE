use std::borrow::Cow;
use std::ops::Range;

use ropey::Rope;

use crate::editing::rope_line_content_range;

const FORCE_TERMINATION_CHARACTERS: &str =
    " \t<>'\"、。｡､，．：；‘〈「『〔（［｛｢｣｝］）〕』」〉’｀～…|";
const CANNOT_END_WITH_CHARACTERS: &str = ".,;:";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub bytes: Range<usize>,
    pub url: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Invalid,
    Start,
    H,
    Ht,
    Htt,
    Http,
    F,
    Fi,
    Fil,
    BeforeColon,
    AfterColon,
    AlmostThere,
    End,
    Accept,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    None,
    ForceTermination,
    CannotEndIn,
}

fn next_state(state: State, unit: u16) -> State {
    let Some(character) = char::from_u32(u32::from(unit)) else {
        return State::Invalid;
    };
    match (state, character.to_ascii_lowercase()) {
        (State::Start, 'h') => State::H,
        (State::Start, 'f') => State::F,
        (State::H, 't') => State::Ht,
        (State::Ht, 't') => State::Htt,
        (State::Htt, 'p') => State::Http,
        (State::Http, 's') => State::BeforeColon,
        (State::Http, ':') => State::AfterColon,
        (State::F, 'i') => State::Fi,
        (State::Fi, 'l') => State::Fil,
        (State::Fil, 'e') => State::BeforeColon,
        (State::BeforeColon, ':') => State::AfterColon,
        (State::AfterColon, '/') => State::AlmostThere,
        (State::AlmostThere, '/') => State::End,
        _ => State::Invalid,
    }
}

fn class(unit: u16) -> Class {
    let Some(character) = char::from_u32(u32::from(unit)) else {
        return Class::None;
    };
    if FORCE_TERMINATION_CHARACTERS.contains(character) {
        Class::ForceTermination
    } else if CANNOT_END_WITH_CHARACTERS.contains(character) {
        Class::CannotEndIn
    } else {
        Class::None
    }
}

fn is_enclosing_pair(before: u16, last: u16) -> bool {
    matches!((before, last), (0x28, 0x29) | (0x5b, 0x5d) | (0x7b, 0x7d))
}

struct Line<'a> {
    text: &'a str,
    units: Vec<u16>,
    bytes: Vec<usize>,
    start: usize,
}

impl Line<'_> {
    fn link(&self, begin: usize, end: usize) -> Link {
        let mut last = end - 1;
        while class(self.units[last]) == Class::CannotEndIn {
            last -= 1;
            if last <= begin {
                break;
            }
        }
        if begin > 0 && is_enclosing_pair(self.units[begin - 1], self.units[last]) {
            last -= 1;
        }
        let bytes = self.bytes[begin]..self.bytes[last + 1];
        Link {
            url: self.text[bytes.clone()].to_owned(),
            bytes: self.start + bytes.start..self.start + bytes.end,
        }
    }
}

fn quote(unit: u16) -> bool {
    matches!(unit, 0x27 | 0x22 | 0x60)
}

fn accept_class(
    unit: u16,
    begin_unit: u16,
    has_open_parens: &mut bool,
    has_open_square_bracket: &mut bool,
    in_square_brackets: &mut bool,
    has_open_curly_bracket: &mut bool,
) -> Class {
    let class_unless = |is_open: bool| {
        if is_open {
            Class::None
        } else {
            Class::ForceTermination
        }
    };
    match unit {
        0x28 => {
            *has_open_parens = true;
            Class::None
        }
        0x29 => class_unless(*has_open_parens),
        0x5b => {
            *in_square_brackets = true;
            *has_open_square_bracket = true;
            Class::None
        }
        0x5d => {
            *in_square_brackets = false;
            class_unless(*has_open_square_bracket)
        }
        0x7b => {
            *has_open_curly_bracket = true;
            Class::None
        }
        0x7d => class_unless(*has_open_curly_bracket),
        0x27 | 0x22 | 0x60 if begin_unit == unit => Class::ForceTermination,
        0x27 | 0x22 | 0x60 => class_unless(quote(begin_unit)),
        0x2a => {
            if begin_unit == 0x2a {
                Class::ForceTermination
            } else {
                Class::None
            }
        }
        0x20 => class_unless(*in_square_brackets),
        _ => class(unit),
    }
}

fn line_links(line: &Line<'_>, links: &mut Vec<Link>) {
    let mut begin = 0;
    let mut begin_unit = 0;
    let mut state = State::Start;
    let mut has_open_parens = false;
    let mut has_open_square_bracket = false;
    let mut in_square_brackets = false;
    let mut has_open_curly_bracket = false;
    for (index, unit) in line.units.iter().copied().enumerate() {
        let mut reset = false;
        match state {
            State::Accept => {
                if accept_class(
                    unit,
                    begin_unit,
                    &mut has_open_parens,
                    &mut has_open_square_bracket,
                    &mut in_square_brackets,
                    &mut has_open_curly_bracket,
                ) == Class::ForceTermination
                {
                    links.push(line.link(begin, index));
                    reset = true;
                }
            }
            State::End => {
                let unit_class = if unit == 0x5b {
                    has_open_square_bracket = true;
                    Class::None
                } else {
                    class(unit)
                };
                if unit_class == Class::ForceTermination {
                    reset = true;
                } else {
                    state = State::Accept;
                }
            }
            _ => {
                state = next_state(state, unit);
                reset = state == State::Invalid;
            }
        }
        if reset {
            state = State::Start;
            has_open_parens = false;
            has_open_square_bracket = false;
            has_open_curly_bracket = false;
            begin = index + 1;
            begin_unit = unit;
        }
    }
    if state == State::Accept {
        links.push(line.link(begin, line.units.len()));
    }
}

/// Detects `http://`, `https://` and `file://` links line by line (`LinkComputer.computeLinks`),
/// with byte ranges into the rope.
pub fn compute(rope: &Rope) -> Vec<Link> {
    let mut links = Vec::new();
    for line in 0..rope.len_lines() {
        let bytes = rope_line_content_range(rope, line);
        let text: Cow<'_, str> = rope.byte_slice(bytes.clone()).into();
        let mut units = Vec::with_capacity(text.len());
        let mut offsets = Vec::with_capacity(text.len() + 1);
        for (offset, character) in text.char_indices() {
            let mut buffer = [0; 2];
            for unit in character.encode_utf16(&mut buffer) {
                units.push(*unit);
                offsets.push(offset);
            }
        }
        offsets.push(text.len());
        line_links(
            &Line {
                text: &text,
                units,
                bytes: offsets,
                start: bytes.start,
            },
            &mut links,
        );
    }
    links
}
