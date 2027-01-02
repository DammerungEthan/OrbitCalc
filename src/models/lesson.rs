//! Lessons: text files in `content/<language>/`, read into blocks. Figures in
//! them are written as `@{name}` and computed here, never typed by hand.
//!
//! ```text
//! title: ...
//! reviewed: no
//! ---
//! ## Heading
//! A paragraph, with $inline$ formulas.
//! - a list item
//! $$ a display formula $$
//! ::derivation Title
//! ... ::end
//! ::figure name
//! ::open tool
//! ::question choice | number generator
//! prompt
//! - a wrong option
//! + the right one
//! > why
//! ::end
//! ```

use crate::i18n::Lang;
use crate::physics::BodyId;
use crate::physics::rocket::{
    STANDARD_GRAVITY, delta_v, exhaust_speed, propellant, single_stage_limit, vertical_delta_v,
};
use crate::physics::transfers::hohmann;

use super::exercise::Random;

#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Heading(String),
    Text(String),
    Item(String),
    Formula(String),
    Derivation {
        title: String,
        blocks: Vec<Block>,
    },
    Figure(String),
    /// A button to a page of the program, to apply what was read.
    Open(String),
    Question(Question),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Question {
    pub kind: QuestionKind,
    pub prompt: String,
    pub explanation: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum QuestionKind {
    Choice {
        options: Vec<String>,
        right: usize,
    },
    /// A calculation with data from a seed.
    Number {
        generator: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Lesson {
    pub title: String,
    /// A person has checked the reasoning, not only the figures.
    pub reviewed: bool,
    pub blocks: Vec<Block>,
}

/// The line, counted from 1, that could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LessonError {
    pub line: usize,
    pub what: &'static str,
}

/// A lesson that ships with the program.
pub struct Entry {
    pub id: &'static str,
    /// Module it belongs to, from 0.
    pub module: usize,
    en: &'static str,
    es: &'static str,
}

pub const LESSONS: [Entry; 1] = [Entry {
    id: "m06l01",
    module: 6,
    en: include_str!("../../content/en/m06/l01.md"),
    es: include_str!("../../content/es/m06/l01.md"),
}];

impl Entry {
    /// Whether the lesson is written in `lang`; if not, [`Entry::read`] gives
    /// the English one.
    pub fn is_written_in(lang: Lang) -> bool {
        matches!(lang, Lang::En | Lang::Es)
    }

    pub fn read(&self, lang: Lang) -> Result<Lesson, LessonError> {
        parse(if lang == Lang::Es { self.es } else { self.en })
    }
}

pub fn parse(source: &str) -> Result<Lesson, LessonError> {
    let mut lines = source.lines().enumerate().map(|(k, line)| (k + 1, line));
    let (mut title, mut reviewed) = (None, None);
    for (line, text) in lines.by_ref() {
        let fail = |what| LessonError { line, what };
        if text == "---" {
            break;
        }
        match text.split_once(": ") {
            Some(("title", value)) => title = Some(value.to_owned()),
            Some(("reviewed", value)) => {
                reviewed = match value {
                    "yes" => Some(true),
                    "no" => Some(false),
                    _ => return Err(fail("reviewed is yes or no")),
                }
            }
            _ => return Err(fail("unknown header")),
        }
    }
    let (Some(title), Some(reviewed)) = (title, reviewed) else {
        return Err(LessonError {
            line: 1,
            what: "title or reviewed missing",
        });
    };
    let blocks = blocks(&mut lines, false)?;
    Ok(Lesson {
        title,
        reviewed,
        blocks,
    })
}

fn blocks<'a>(
    lines: &mut impl Iterator<Item = (usize, &'a str)>,
    nested: bool,
) -> Result<Vec<Block>, LessonError> {
    let mut found = Vec::new();
    let mut paragraph = String::new();
    let mut last = 0;
    while let Some((line, text)) = lines.next() {
        last = line;
        let text = text.trim();
        let fail = |what| LessonError { line, what };
        let special = if text.is_empty() {
            Some(None)
        } else if let Some(heading) = text.strip_prefix("## ") {
            Some(Some(Block::Heading(heading.to_owned())))
        } else if let Some(item) = text.strip_prefix("- ") {
            Some(Some(Block::Item(item.to_owned())))
        } else if let Some(formula) = text.strip_prefix("$$") {
            let formula = formula
                .strip_suffix("$$")
                .ok_or_else(|| fail("a formula goes on one line"))?;
            Some(Some(Block::Formula(formula.trim().to_owned())))
        } else if let Some(title) = text.strip_prefix("::derivation ") {
            let inner = blocks(lines, true)?;
            Some(Some(Block::Derivation {
                title: title.to_owned(),
                blocks: inner,
            }))
        } else if let Some(tool) = text.strip_prefix("::open ") {
            if tool != "maneuvers" {
                return Err(fail("unknown tool"));
            }
            Some(Some(Block::Open(tool.to_owned())))
        } else if let Some(name) = text.strip_prefix("::figure ") {
            Some(Some(Block::Figure(name.to_owned())))
        } else if let Some(kind) = text.strip_prefix("::question ") {
            Some(Some(Block::Question(question(lines, kind, line)?)))
        } else if text == "::end" {
            if !nested {
                return Err(fail("nothing to end"));
            }
            if !paragraph.is_empty() {
                found.push(Block::Text(paragraph));
            }
            return Ok(found);
        } else if text.starts_with("::") {
            return Err(fail("unknown block"));
        } else {
            None
        };
        match special {
            None => {
                if !paragraph.is_empty() {
                    paragraph.push(' ');
                }
                paragraph.push_str(text);
            }
            Some(block) => {
                if !paragraph.is_empty() {
                    found.push(Block::Text(std::mem::take(&mut paragraph)));
                }
                found.extend(block);
            }
        }
    }
    if nested {
        return Err(LessonError {
            line: last,
            what: "::end missing",
        });
    }
    if !paragraph.is_empty() {
        found.push(Block::Text(paragraph));
    }
    Ok(found)
}

fn question<'a>(
    lines: &mut impl Iterator<Item = (usize, &'a str)>,
    kind: &str,
    start: usize,
) -> Result<Question, LessonError> {
    let fail = |line, what| LessonError { line, what };
    let (mut prompt, mut explanation) = (Vec::new(), Vec::new());
    let (mut options, mut right) = (Vec::new(), None);
    for (line, text) in lines.by_ref() {
        let text = text.trim();
        if text == "::end" {
            let kind = match kind.split_once(' ') {
                None if kind == "choice" => QuestionKind::Choice {
                    right: right.ok_or_else(|| fail(line, "no right option"))?,
                    options,
                },
                Some(("number", generator)) => QuestionKind::Number {
                    generator: generator.to_owned(),
                },
                _ => return Err(fail(start, "unknown kind of question")),
            };
            return Ok(Question {
                kind,
                prompt: prompt.join(" "),
                explanation: explanation.join(" "),
            });
        }
        if let Some(option) = text.strip_prefix("- ") {
            options.push(option.to_owned());
        } else if let Some(option) = text.strip_prefix("+ ") {
            if right.replace(options.len()).is_some() {
                return Err(fail(line, "two right options"));
            }
            options.push(option.to_owned());
        } else if let Some(why) = text.strip_prefix("> ") {
            explanation.push(why.to_owned());
        } else if !text.is_empty() {
            prompt.push(text.to_owned());
        }
    }
    Err(fail(start, "::end missing"))
}

/// Replaces each `@{name}` with its value, written by `format`. An unknown name
/// is left as it is, for the tests to find.
pub fn fill(text: &str, values: &[(&str, f64)], format: impl Fn(f64) -> String) -> String {
    values.iter().fold(text.to_owned(), |text, (name, value)| {
        text.replace(&format!("@{{{name}}}"), &format(*value))
    })
}

/// The figures of the worked examples.
pub fn example_values() -> Vec<(&'static str, f64)> {
    let earth = BodyId::Earth.data();
    let (isp, full, empty, burn) = (350.0, 100_000.0, 10_000.0, 150.0);
    let ve = exhaust_speed(isp);
    let dv = delta_v(ve, full, empty);
    let vertical = vertical_delta_v(ve, full, empty, STANDARD_GRAVITY, burn);
    let structure = 0.08;
    let altitude = 200e3;
    vec![
        ("isp", isp),
        ("g0", STANDARD_GRAVITY),
        ("ve", ve),
        ("full_t", full / 1e3),
        ("empty_t", empty / 1e3),
        ("ratio", full / empty),
        ("dv", dv),
        ("burn", burn),
        ("gravity_loss", dv - vertical),
        ("dv_vertical", vertical),
        ("structure_percent", structure * 100.0),
        ("single_limit", single_stage_limit(ve, structure)),
        ("orbit_altitude_km", altitude / 1e3),
        ("orbit_speed", (earth.mu / (earth.radius + altitude)).sqrt()),
    ]
}

/// A numerical question with its data.
#[derive(Debug, Clone, PartialEq)]
pub struct Numbers {
    /// The values the prompt asks for.
    pub values: Vec<(&'static str, f64)>,
    pub answer: f64,
    pub unit: &'static str,
}

impl Numbers {
    /// Within half a percent, which allows for rounding along the way.
    pub fn accepts(&self, answer: f64) -> bool {
        (answer - self.answer).abs() <= 0.005 * self.answer.abs()
    }
}

/// The data of a `::question number` block for a seed.
pub fn numbers(generator: &str, seed: u64) -> Option<Numbers> {
    let mut random = Random(seed);
    let isp = random.pick(280, 5, 25);
    let ve = exhaust_speed(isp);
    match generator {
        "delta_v" => {
            let empty = random.pick(4, 1, 12);
            let full = empty * random.pick(3, 1, 7);
            Some(Numbers {
                values: vec![("isp", isp), ("full_t", full), ("empty_t", empty)],
                answer: delta_v(ve, full, empty),
                unit: "m/s",
            })
        }
        "propellant" => {
            let empty = random.pick(2, 1, 15);
            let dv = random.pick(2_000, 250, 21);
            Some(Numbers {
                values: vec![("isp", isp), ("empty_t", empty), ("dv", dv)],
                answer: propellant(ve, empty, dv),
                unit: "t",
            })
        }
        "transfer" => {
            let from = random.pick(6_600, 100, 15);
            let to = random.pick(20_000, 1_000, 23);
            let empty = random.pick(2, 1, 15);
            let transfer = hohmann(BodyId::Earth.data().mu, from * 1e3, to * 1e3).ok()?;
            Some(Numbers {
                values: vec![
                    ("isp", isp),
                    ("empty_t", empty),
                    ("from_km", from),
                    ("to_km", to),
                ],
                answer: propellant(ve, empty, transfer.total()),
                unit: "t",
            })
        }
        _ => None,
    }
}
