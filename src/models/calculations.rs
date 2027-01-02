//! The list of calculations shown to the user, each with its formula and the
//! values that went into it. Values are in the stated display units.

use super::orbit::Solution;

/// A named value with its unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quantity {
    pub symbol: &'static str,
    pub value: f64,
    pub unit: &'static str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Calculation {
    pub name: &'static str,
    pub formula: &'static str,
    pub inputs: Vec<Quantity>,
    /// `None` when the quantity does not exist for this kind of orbit.
    pub result: Option<f64>,
    pub unit: &'static str,
    /// The right-hand side of the formula, with `{symbol}` where each input
    /// goes. Empty when there is nothing to substitute.
    pub template: &'static str,
}

impl Calculation {
    /// The formula with the numbers and units put in, each written by
    /// `number`. `None` when there is no result to arrive at.
    pub fn substituted(&self, number: impl Fn(f64) -> String) -> Option<String> {
        if self.template.is_empty() || self.result.is_none() {
            return None;
        }
        let mut text = self.template.to_owned();
        for input in &self.inputs {
            let space = if input.unit == "°" { "" } else { " " };
            let value = format!("{}{space}{}", number(input.value), input.unit);
            let value = value.trim_end();
            // Degrees and pure numbers need no brackets.
            let value = if input.value < 0.0 {
                format!("({value})")
            } else {
                value.to_owned()
            };
            text = text.replace(&format!("{{{}}}", input.symbol), &value);
        }
        Some(text)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CalculationGroup {
    pub title: &'static str,
    pub entries: Vec<Calculation>,
}

fn q(symbol: &'static str, value: f64, unit: &'static str) -> Quantity {
    Quantity {
        symbol,
        value,
        unit,
    }
}

fn calc(
    name: &'static str,
    formula: &'static str,
    inputs: &[Quantity],
    result: Option<f64>,
    unit: &'static str,
    template: &'static str,
) -> Calculation {
    Calculation {
        name,
        formula,
        inputs: inputs.to_vec(),
        result,
        unit,
        template,
    }
}

/// Builds all calculation groups for a solved orbit.
pub fn calculations(s: &Solution) -> Vec<CalculationGroup> {
    let shape = s.shape();
    let km = |metres: f64| metres / 1e3;

    let mu = q("μ", s.mu / 1e9, "km³/s²");
    let e = q("e", shape.eccentricity(), "");
    let p = q("p", km(shape.semi_latus_rectum()), "km");
    let nu = q("ν", s.elements.true_anomaly().to_degrees(), "°");
    let r = q("r", km(s.radius), "km");
    let a_km = shape.semi_major_axis().map(km);
    // A parabola has 1/a = 0: show a as infinite.
    let a = q("a", a_km.unwrap_or(f64::INFINITY), "km");
    let m = q("m", s.spacecraft.mass, "kg");
    let h = q("h", s.specific_angular_momentum / 1e6, "km²/s");
    let eps = q("ε", s.specific_energy / 1e6, "MJ/kg");

    let geometry = CalculationGroup {
        title: "Orbital geometry",
        entries: vec![
            if shape.eccentricity() == 1.0 {
                // A parabola has no finite a to start from.
                let rp = q("rp", km(shape.periapsis()), "km");
                calc(
                    "Semi-latus rectum",
                    "p = rp(1 + e)",
                    &[rp, e],
                    Some(p.value),
                    "km",
                    "{rp}·(1 + {e})",
                )
            } else {
                calc(
                    "Semi-latus rectum",
                    "p = a(1 − e²)",
                    &[a, e],
                    Some(p.value),
                    "km",
                    "{a}·(1 − {e}²)",
                )
            },
            calc(
                "Semi-major axis",
                "a = p / (1 − e²)",
                &[p, e],
                a_km,
                "km",
                "{p} / (1 − {e}²)",
            ),
            calc(
                "Semi-minor axis",
                "b = p / √|1 − e²|",
                &[p, e],
                shape.semi_minor_axis().map(km),
                "km",
                "{p} / √|1 − {e}²|",
            ),
            calc("Eccentricity", "e", &[], Some(e.value), "", ""),
            calc(
                "Periapsis distance",
                "rp = p / (1 + e)",
                &[p, e],
                Some(km(shape.periapsis())),
                "km",
                "{p} / (1 + {e})",
            ),
            calc(
                "Apoapsis distance",
                "ra = p / (1 − e)",
                &[p, e],
                shape.apoapsis().map(km),
                "km",
                "{p} / (1 − {e})",
            ),
            calc(
                "Radius",
                "r = p / (1 + e cos ν)",
                &[p, e, nu],
                Some(r.value),
                "km",
                "{p} / (1 + {e}·cos {ν})",
            ),
        ],
    };

    let dynamics = CalculationGroup {
        title: "Orbital dynamics",
        entries: vec![
            calc(
                "Orbital velocity (vis-viva)",
                "v² = μ(2/r − 1/a)",
                &[mu, r, a],
                Some(s.speed / 1e3),
                "km/s",
                "√({μ}·(2/{r} − 1/{a}))",
            ),
            calc(
                "Circular velocity at r",
                "vc = √(μ/r)",
                &[mu, r],
                Some(s.circular_speed / 1e3),
                "km/s",
                "√({μ} / {r})",
            ),
            calc(
                "Escape velocity at r",
                "vesc = √(2μ/r)",
                &[mu, r],
                Some(s.escape_speed / 1e3),
                "km/s",
                "√(2·{μ} / {r})",
            ),
            calc(
                "Flight path angle",
                "γ = atan2(e sin ν, 1 + e cos ν)",
                &[e, nu],
                Some(s.flight_path_angle.to_degrees()),
                "°",
                "atan2({e}·sin {ν}, 1 + {e}·cos {ν})",
            ),
            calc(
                "Specific orbital energy",
                "ε = −μ / (2a)",
                &[mu, a],
                Some(eps.value),
                "MJ/kg",
                "−{μ} / (2·{a})",
            ),
            calc(
                "Specific angular momentum",
                "h = √(μp)",
                &[mu, p],
                Some(h.value),
                "km²/s",
                "√({μ}·{p})",
            ),
            calc(
                "Total orbital energy",
                "E = mε",
                &[m, eps],
                Some(s.spacecraft.total_energy),
                "J",
                "{m}·{ε}·10^6",
            ),
            calc(
                "Orbital angular momentum",
                "L = mh",
                &[m, h],
                Some(s.spacecraft.angular_momentum),
                "kg·m²/s",
                "{m}·{h}·10^6",
            ),
        ],
    };

    let elliptic = shape.eccentricity() < 1.0;
    let n_formula = match shape.eccentricity() {
        x if x < 1.0 => "n = √(μ/a³)",
        x if x > 1.0 => "n = √(μ/|a|³)",
        _ => "n = 2√(μ/p³)",
    };
    let n_template = match shape.eccentricity() {
        x if x < 1.0 => "√({μ} / ({a})³)",
        x if x > 1.0 => "√({μ} / |{a}|³)",
        _ => "2·√({μ} / ({p})³)",
    };
    let (anomaly_template, mean_template) = match shape.eccentricity() {
        x if x < 1.0 => (
            "2·atan(√((1 − {e}) / (1 + {e}))·tan({ν}/2))",
            "E − {e}·sin E, E(e = {e}, ν = {ν})",
        ),
        x if x > 1.0 => (
            "2·atanh(√(({e} − 1) / ({e} + 1))·tan({ν}/2))",
            "{e}·sinh H − H, H(e = {e}, ν = {ν})",
        ),
        _ => ("", "D + D³/3, D = tan({ν}/2), e = {e}"),
    };
    let (anomaly_name, anomaly_formula, mean_formula) = if elliptic {
        (
            "Eccentric anomaly",
            "tan(E/2) = √((1−e)/(1+e)) tan(ν/2)",
            "M = E − e sin E",
        )
    } else if shape.eccentricity() > 1.0 {
        (
            "Hyperbolic anomaly",
            "tanh(H/2) = √((e−1)/(e+1)) tan(ν/2)",
            "M = e sinh H − H",
        )
    } else {
        (
            "Eccentric anomaly",
            "not defined for a parabola",
            "M = D + D³/3, D = tan(ν/2)",
        )
    };
    // Only an ellipse's anomalies are angles: H and the open-orbit mean
    // anomalies are dimensionless.
    let (anomaly_unit, anomaly, mean, mean_unit) = if elliptic {
        (
            "°",
            s.eccentric_anomaly.map(f64::to_degrees),
            s.mean_anomaly.to_degrees(),
            "°",
        )
    } else {
        ("", s.eccentric_anomaly, s.mean_anomaly, "")
    };
    let m_unit = if elliptic { "rad" } else { "" };
    let n = q("n", s.mean_motion, "rad/s");

    let timing = CalculationGroup {
        title: "Orbital timing",
        entries: vec![
            calc(
                "Orbital period",
                "T = 2π√(a³/μ)",
                &[a, mu],
                s.period,
                "s",
                "2π·√(({a})³ / {μ})",
            ),
            calc(
                "Mean motion",
                n_formula,
                &[mu, if shape.eccentricity() == 1.0 { p } else { a }],
                Some(n.value),
                "rad/s",
                n_template,
            ),
            calc(
                anomaly_name,
                anomaly_formula,
                &[e, nu],
                anomaly,
                anomaly_unit,
                anomaly_template,
            ),
            calc(
                "Mean anomaly",
                mean_formula,
                &[e, nu],
                Some(mean),
                mean_unit,
                mean_template,
            ),
            calc(
                "Time since periapsis",
                "t = M / n",
                &[q("M", s.mean_anomaly, m_unit), n],
                Some(s.time_since_periapsis),
                "s",
                "{M} / {n}",
            ),
        ],
    };

    vec![geometry, dynamics, timing]
}
