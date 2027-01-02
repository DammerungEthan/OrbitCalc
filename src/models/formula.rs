//! A small subset of LaTeX, enough for the lessons, as a tree to draw.

#[derive(Debug, Clone, PartialEq)]
pub enum Math {
    Row(Vec<Math>),
    /// Variables are italic; numbers, names and signs are not.
    Symbol {
        text: String,
        italic: bool,
    },
    /// A relation or binary operator, set apart by some space.
    Operator(String),
    Space,
    Fraction(Box<Math>, Box<Math>),
    Root(Box<Math>),
    Scripts {
        base: Box<Math>,
        sub: Option<Box<Math>>,
        sup: Option<Box<Math>>,
    },
    Accent(Accent, Box<Math>),
    /// An integral or sum sign; its limits come as scripts of it.
    Big(char),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accent {
    Vector,
    Dot,
    Hat,
}

/// What could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormulaError(pub String);

fn symbol(text: impl Into<String>, italic: bool) -> Math {
    Math::Symbol {
        text: text.into(),
        italic,
    }
}

pub fn parse(source: &str) -> Result<Math, FormulaError> {
    let mut chars: Vec<char> = source.chars().collect();
    chars.reverse();
    let row = row(&mut chars, false)?;
    Ok(row)
}

/// Reads until the end, or the closing brace if `group`. `rest` is reversed.
fn row(rest: &mut Vec<char>, group: bool) -> Result<Math, FormulaError> {
    let mut items: Vec<Math> = Vec::new();
    loop {
        let Some(c) = rest.pop() else {
            if group {
                return Err(FormulaError("missing }".into()));
            }
            return Ok(Math::Row(items));
        };
        match c {
            '}' if group => return Ok(Math::Row(items)),
            '}' => return Err(FormulaError("unexpected }".into())),
            ' ' => {}
            '^' | '_' => {
                let script = Box::new(argument(rest)?);
                let last = items
                    .pop()
                    .ok_or_else(|| FormulaError(format!("nothing before {c}")))?;
                let (base, mut sub, mut sup) = match last {
                    Math::Scripts { base, sub, sup } => (base, sub, sup),
                    other => (Box::new(other), None, None),
                };
                let slot = if c == '^' { &mut sup } else { &mut sub };
                if slot.replace(script).is_some() {
                    return Err(FormulaError(format!("two {c} on one symbol")));
                }
                items.push(Math::Scripts { base, sub, sup });
            }
            _ => {
                rest.push(c);
                let mut item = argument(rest)?;
                // A sign with nothing to its left is not spaced apart.
                let leading = matches!(items.last(), None | Some(Math::Operator(_)));
                if let Math::Operator(sign) = &item
                    && leading
                    && (sign == "−" || sign == "±")
                {
                    item = symbol(sign.clone(), false);
                }
                items.push(item);
            }
        }
    }
}

/// One thing: a group, a command, a number or a character.
fn argument(rest: &mut Vec<char>) -> Result<Math, FormulaError> {
    while rest.last() == Some(&' ') {
        rest.pop();
    }
    let c = rest
        .pop()
        .ok_or_else(|| FormulaError("something is missing at the end".into()))?;
    Ok(match c {
        '{' => row(rest, true)?,
        '\\' => command(rest)?,
        '0'..='9' => {
            let mut number = c.to_string();
            while let Some(&next) = rest.last()
                && (next.is_ascii_digit() || next == '.')
            {
                number.push(next);
                rest.pop();
            }
            symbol(number, false)
        }
        '=' | '+' | '<' | '>' => Math::Operator(c.into()),
        '-' => Math::Operator("−".into()),
        '}' | '^' | '_' => return Err(FormulaError(format!("unexpected {c}"))),
        letter => symbol(letter, letter.is_alphabetic()),
    })
}

/// The letters of `{...}`, as they are.
fn literal(rest: &mut Vec<char>) -> Result<String, FormulaError> {
    if rest.pop() != Some('{') {
        return Err(FormulaError("expected {".into()));
    }
    let mut text = String::new();
    while let Some(c) = rest.pop() {
        if c == '}' {
            return Ok(text);
        }
        text.push(c);
    }
    Err(FormulaError("missing }".into()))
}

fn command(rest: &mut Vec<char>) -> Result<Math, FormulaError> {
    let mut name = String::new();
    while let Some(&c) = rest.last()
        && c.is_ascii_alphabetic()
    {
        name.push(c);
        rest.pop();
    }
    let greek = match name.as_str() {
        "alpha" => "α",
        "beta" => "β",
        "gamma" => "γ",
        "Delta" => "Δ",
        "varepsilon" | "epsilon" => "ε",
        "theta" => "θ",
        "lambda" => "λ",
        "mu" => "μ",
        "nu" => "ν",
        "pi" => "π",
        "rho" => "ρ",
        "sigma" => "σ",
        "tau" => "τ",
        "phi" => "φ",
        "omega" => "ω",
        "Omega" => "Ω",
        "infty" => "∞",
        "partial" => "∂",
        _ => "",
    };
    if !greek.is_empty() {
        return Ok(symbol(greek, false));
    }
    let operator = match name.as_str() {
        "cdot" => "·",
        "times" => "×",
        "approx" => "≈",
        "le" => "≤",
        "ge" => "≥",
        "pm" => "±",
        _ => "",
    };
    if !operator.is_empty() {
        return Ok(Math::Operator(operator.into()));
    }
    Ok(match name.as_str() {
        "frac" => {
            let top = argument(rest)?;
            Math::Fraction(Box::new(top), Box::new(argument(rest)?))
        }
        "sqrt" => Math::Root(Box::new(argument(rest)?)),
        "vec" => Math::Accent(Accent::Vector, Box::new(argument(rest)?)),
        "dot" => Math::Accent(Accent::Dot, Box::new(argument(rest)?)),
        "hat" => Math::Accent(Accent::Hat, Box::new(argument(rest)?)),
        "int" => Math::Big('∫'),
        "sum" => Math::Big('∑'),
        "ln" | "sin" | "cos" | "tan" | "exp" | "max" | "min" => symbol(name, false),
        "text" => symbol(literal(rest)?, false),
        "quad" => Math::Space,
        _ => return Err(FormulaError(format!("unknown command \\{name}"))),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_fractions_and_scripts() {
        let Math::Row(items) = parse(r"v_e^2 = \frac{\mu}{r}").unwrap() else {
            panic!("a row");
        };
        assert_eq!(items.len(), 3);
        assert!(matches!(
            &items[0],
            Math::Scripts {
                sub: Some(_),
                sup: Some(_),
                ..
            }
        ));
        assert!(matches!(items[2], Math::Fraction(..)));
    }

    #[test]
    fn a_leading_minus_is_a_sign_not_an_operator() {
        let Math::Row(items) = parse("x = -y - 1").unwrap() else {
            panic!("a row");
        };
        assert!(matches!(items[2], Math::Symbol { .. }));
        assert!(matches!(items[4], Math::Operator(_)));
    }

    #[test]
    fn rejects_what_it_cannot_draw() {
        for bad in [r"\frac{1}", "a}", "{a", "_x", r"\matrix", "x^2^3"] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
}
