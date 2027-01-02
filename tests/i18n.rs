//! Every text of the program has its Portuguese entry. The texts are found in
//! the sources: they are the pairs `("English", "Spanish"` of string literals
//! and the names listed for `Lang::term`.

use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use orbitcalc::i18n::{Lang, PT};

/// The string literal that starts `text`, unescaped, and what follows it.
fn literal(text: &str) -> Option<(String, &str)> {
    let mut chars = text.strip_prefix('"')?.char_indices();
    let mut value = String::new();
    while let Some((at, c)) = chars.next() {
        match c {
            '"' => return Some((value, &text[at + 2..])),
            '\\' => match chars.next()?.1 {
                'n' => value.push('\n'),
                // A line continuation swallows the indentation that follows.
                '\n' => {
                    let rest = chars.as_str().trim_start();
                    let skipped = chars.as_str().len() - rest.len();
                    for _ in 0..skipped {
                        chars.next();
                    }
                }
                other => value.push(other),
            },
            other => value.push(other),
        }
    }
    None
}

fn pairs(source: &str, found: &mut BTreeSet<String>) {
    let code: String = source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .map(|line| format!("{line}\n"))
        .collect();
    for (at, _) in code.match_indices('(') {
        let Some((english, rest)) = literal(code[at + 1..].trim_start()) else {
            continue;
        };
        let Some(rest) = rest.trim_start().strip_prefix(',') else {
            continue;
        };
        if literal(rest.trim_start()).is_some() {
            found.insert(english);
        }
    }
}

/// The names on the left of the arms of the Spanish table.
fn terms(source: &str, found: &mut BTreeSet<String>) {
    let table = &source[source.find("fn spanish(").expect("the table")..];
    for line in table.lines() {
        if let Some((name, rest)) = literal(line.trim_start())
            && rest.starts_with(" =>")
        {
            found.insert(name);
        }
    }
}

fn walk(folder: &Path, found: &mut BTreeSet<String>) {
    for entry in std::fs::read_dir(folder).expect("sources") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            // The catalogs themselves.
            if !path.ends_with("i18n") {
                walk(&path, found);
            }
        } else if path.extension().is_some_and(|e| e == "rs") {
            let source = std::fs::read_to_string(&path).expect("source");
            if path.ends_with("i18n.rs") {
                terms(&source, found);
            } else {
                pairs(&source, found);
            }
        }
    }
}

/// The `{name}` placeholders of a text.
fn placeholders(text: &str) -> BTreeSet<&str> {
    text.split('{')
        .skip(1)
        .filter_map(|part| part.split_once('}').map(|(name, _)| name))
        .collect()
}

#[test]
fn every_text_has_a_portuguese_entry_with_the_same_placeholders() {
    let mut texts = BTreeSet::new();
    walk(
        Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src")),
        &mut texts,
    );
    assert!(texts.len() > 350, "the search found only {}", texts.len());
    let catalog: HashMap<&str, &str> = PT.iter().copied().collect();
    assert_eq!(catalog.len(), PT.len(), "an entry is repeated");
    let missing: Vec<&String> = texts
        .iter()
        .filter(|text| !catalog.contains_key(text.as_str()))
        .collect();
    assert!(missing.is_empty(), "without Portuguese: {missing:#?}");
    for (english, portuguese) in PT {
        assert_eq!(placeholders(english), placeholders(portuguese), "{english}");
    }
}

#[test]
fn portuguese_is_chosen_from_the_locale_and_used() {
    assert_eq!(Lang::from_locale("pt_BR.UTF-8"), Some(Lang::Pt));
    assert_eq!(Lang::Pt.pick("Settings", "Configuración"), "Configurações");
    assert_eq!(Lang::Pt.term("Earth"), "Terra");
}
