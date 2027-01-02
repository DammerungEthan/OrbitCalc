//! Every lesson can be read and drawn, says the same in both languages, and
//! its figures agree with values computed apart from the library.

use std::mem::discriminant;

use orbitcalc::i18n::Lang;
use orbitcalc::models::formula;
use orbitcalc::models::lesson::{
    Block, Entry, LESSONS, QuestionKind, example_values, fill, numbers,
};
use orbitcalc::physics::rocket::{delta_v, exhaust_speed, propellant};

/// Calls `visit` on every block, derivations included.
fn walk(blocks: &[Block], visit: &mut impl FnMut(&Block)) {
    for block in blocks {
        visit(block);
        if let Block::Derivation { blocks, .. } = block {
            walk(blocks, visit);
        }
    }
}

/// The texts of a block and its formulas, inline ones included.
fn texts(block: &Block) -> (Vec<String>, Vec<String>) {
    let mut texts = Vec::new();
    let mut formulas = Vec::new();
    match block {
        Block::Heading(text) | Block::Text(text) | Block::Item(text) => texts.push(text.clone()),
        Block::Formula(source) => formulas.push(source.clone()),
        Block::Derivation { title, .. } => texts.push(title.clone()),
        Block::Figure(_) | Block::Open(_) => {}
        Block::Question(q) => {
            texts.push(q.prompt.clone());
            texts.push(q.explanation.clone());
            if let QuestionKind::Choice { options, .. } = &q.kind {
                texts.extend(options.clone());
            }
        }
    }
    for text in &texts {
        assert!(text.matches('$').count() % 2 == 0, "unpaired $: {text}");
        formulas.extend(text.split('$').skip(1).step_by(2).map(str::to_owned));
    }
    (texts, formulas)
}

#[test]
fn every_lesson_reads_and_its_formulas_and_values_exist() {
    let values = example_values();
    for entry in &LESSONS {
        for lang in [Lang::En, Lang::Es] {
            let lesson = entry.read(lang).unwrap();
            walk(&lesson.blocks, &mut |block| {
                let (texts, formulas) = texts(block);
                let data = match block {
                    Block::Question(q) => match &q.kind {
                        QuestionKind::Number { generator } => numbers(generator, 1).unwrap().values,
                        QuestionKind::Choice { .. } => values.clone(),
                    },
                    _ => values.clone(),
                };
                for text in texts.iter().chain(&formulas) {
                    let filled = fill(text, &data, |v| format!("{v:.0}"));
                    assert!(!filled.contains("@{"), "{}: {filled}", entry.id);
                }
                for source in formulas {
                    let filled = fill(&source, &data, |v| format!("{v:.0}"));
                    formula::parse(&filled).unwrap_or_else(|e| panic!("{filled}: {e:?}"));
                }
            });
        }
    }
}

#[test]
fn both_languages_have_the_same_shape() {
    for entry in &LESSONS {
        let shape = |lang| {
            let mut found = Vec::new();
            walk(&entry.read(lang).unwrap().blocks, &mut |block| {
                let detail = match block {
                    Block::Formula(source) => source.clone(),
                    Block::Figure(name) => name.clone(),
                    Block::Question(q) => match &q.kind {
                        QuestionKind::Choice { options, right } => {
                            format!("{} {right}", options.len())
                        }
                        QuestionKind::Number { generator } => generator.clone(),
                    },
                    _ => String::new(),
                };
                found.push((discriminant(block), detail));
            });
            found
        };
        assert_eq!(shape(Lang::En), shape(Lang::Es), "{}", entry.id);
    }
    assert!(!Entry::is_written_in(Lang::Pt));
}

/// Reference: `ln` and square roots evaluated in a separate script, with
/// `g0 = 9.80665`, `μ = 398600.435507 km³/s²` and `R = 6378.1366 km`.
#[test]
fn example_figures_match_an_outside_calculation() {
    let values = example_values();
    let of = |name| values.iter().find(|(n, _)| *n == name).unwrap().1;
    for (name, expected) in [
        ("ve", 3_432.327_5),
        ("dv", 7_903.226_1),
        ("dv_vertical", 6_432.228_6),
        ("single_limit", 8_669.127_9),
        ("orbit_speed", 7_784.261_9),
    ] {
        assert!((of(name) - expected).abs() < 1e-3, "{name}: {}", of(name));
    }
    // 300 s·g0·ln 2, and back.
    let ve = exhaust_speed(300.0);
    assert!((delta_v(ve, 2.0, 1.0) - 2_039.235_5).abs() < 1e-3);
    assert!((propellant(ve, 1.0, 2_039.235_5) - 1.0).abs() < 1e-6);
}

#[test]
fn numeric_questions_repeat_by_seed_and_check_the_answer() {
    for generator in ["delta_v", "propellant"] {
        for seed in 0..50 {
            let q = numbers(generator, seed).unwrap();
            assert_eq!(numbers(generator, seed).unwrap(), q);
            assert!(q.answer > 0.0 && q.answer.is_finite());
            assert!(q.accepts(q.answer * 1.004) && !q.accepts(q.answer * 1.006));
        }
    }
    assert!(numbers("unknown", 1).is_none());
}

#[test]
fn the_transfer_exercise_matches_a_separate_working() {
    let mu = 3.986_004_355_07e14;
    for seed in 0..200 {
        let data = numbers("transfer", seed).unwrap();
        let value = |name: &str| data.values.iter().find(|(n, _)| *n == name).unwrap().1;
        let (r1, r2) = (value("from_km") * 1e3, value("to_km") * 1e3);
        // Vis-viva on the ellipse between both circles.
        let a = (r1 + r2) / 2.0;
        let on = |r: f64| (mu * (2.0 / r - 1.0 / a)).sqrt();
        let total = (on(r1) - (mu / r1).sqrt()).abs() + ((mu / r2).sqrt() - on(r2)).abs();
        let want = value("empty_t") * ((total / (value("isp") * 9.806_65)).exp() - 1.0);
        assert!((data.answer / want - 1.0).abs() < 1e-6, "seed {seed}");
        assert!(data.accepts(want));
    }
}
