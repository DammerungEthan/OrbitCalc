//! The current orbit against a pinned one: differences, and rules that say why
//! they arise.

use std::f64::consts::TAU;

use crate::i18n::Lang;

use super::orbit::Solution;

/// Relative difference under which two quantities count as unchanged.
const SAME: f64 = 1e-9;

/// `current − pinned`, SI units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Comparison {
    /// Only when both orbits are closed.
    pub period: Option<f64>,
    pub specific_energy: f64,
    pub periapsis: f64,
    /// Only when both orbits are closed.
    pub apoapsis: Option<f64>,
    /// Angle between the two orbital planes, radians.
    pub plane_angle: f64,
}

pub fn compare(pinned: &Solution, current: &Solution) -> Comparison {
    let (old, new) = (pinned.shape(), current.shape());
    let [a, b] = [pinned, current].map(|s| s.elements.orientation().normal);
    let dot: f64 = (0..3).map(|i| a[i] * b[i]).sum();
    let cross = [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
    Comparison {
        period: pinned.period.zip(current.period).map(|(o, n)| n - o),
        specific_energy: current.specific_energy - pinned.specific_energy,
        periapsis: new.periapsis() - old.periapsis(),
        apoapsis: old.apoapsis().zip(new.apoapsis()).map(|(o, n)| n - o),
        // Accurate also for nearly parallel planes, unlike acos of the dot.
        plane_angle: cross.iter().map(|c| c * c).sum::<f64>().sqrt().atan2(dot),
    }
}

/// One thing that explains the difference between two orbits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Reason {
    Identical,
    /// An ellipse became a parabola or hyperbola.
    Opened {
        eccentricity: f64,
    },
    /// An open orbit became an ellipse.
    Closed {
        eccentricity: f64,
    },
    /// Both closed: `a` or `μ` changed, and with them the period.
    Period {
        axis_factor: f64,
        mu_factor: f64,
        period_factor: f64,
    },
    /// The central body changed and at least one orbit is open.
    CentralBody {
        mu_factor: f64,
    },
    /// Same periapsis, another eccentricity.
    PeriapsisHeld {
        raised: bool,
    },
    /// Same `a` and `μ`, another eccentricity.
    SameAxis {
        raised: bool,
    },
    /// J/kg.
    Energy {
        from: f64,
        to: f64,
    },
    /// `i`, `Ω` or `ω` changed, and nothing about size or shape.
    OnlyOrientation,
    /// `i`, `Ω` or `ω` changed besides size, shape or body.
    AlsoOrientation,
    /// Same size and shape, another point of it.
    Position {
        radius_factor: f64,
        speed_factor: f64,
    },
}

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= SAME * a.abs().max(b.abs())
}

fn same_angle(a: f64, b: f64) -> bool {
    let difference = (a - b).rem_euclid(TAU);
    difference.min(TAU - difference) <= SAME
}

/// The rules that apply, most important first.
pub fn explain(pinned: &Solution, current: &Solution) -> Vec<Reason> {
    let (old, new) = (pinned.shape(), current.shape());
    let (e0, e1) = (old.eccentricity(), new.eccentricity());
    let (before, after) = (pinned.elements, current.elements);
    let body_changed = !same(pinned.mu, current.mu);
    let shape_changed = !same(e0, e1) || !same(old.semi_latus_rectum(), new.semi_latus_rectum());
    let turned = !same_angle(before.inclination(), after.inclination())
        || !same_angle(before.raan(), after.raan())
        || !same_angle(
            before.argument_of_periapsis(),
            after.argument_of_periapsis(),
        );
    let moved = !same_angle(before.true_anomaly(), after.true_anomaly());

    let mut reasons = Vec::new();
    if (e0 < 1.0) != (e1 < 1.0) {
        reasons.push(if e1 < 1.0 {
            Reason::Closed { eccentricity: e1 }
        } else {
            Reason::Opened { eccentricity: e1 }
        });
    }
    let both_closed = e0 < 1.0 && e1 < 1.0;
    let axes = old.semi_major_axis().zip(new.semi_major_axis());
    let axis_changed = axes.is_some_and(|(a, b)| !same(a, b));
    if !same(e0, e1) && same(old.periapsis(), new.periapsis()) {
        reasons.push(Reason::PeriapsisHeld { raised: e1 > e0 });
    }
    if let (true, Some((a0, a1))) = (both_closed, axes) {
        if axis_changed || body_changed {
            let axis_factor = if axis_changed { a1 / a0 } else { 1.0 };
            let mu_factor = if body_changed {
                current.mu / pinned.mu
            } else {
                1.0
            };
            reasons.push(Reason::Period {
                axis_factor,
                mu_factor,
                period_factor: axis_factor.powf(1.5) / mu_factor.sqrt(),
            });
        } else if !same(e0, e1) {
            reasons.push(Reason::SameAxis { raised: e1 > e0 });
        }
    } else if body_changed {
        reasons.push(Reason::CentralBody {
            mu_factor: current.mu / pinned.mu,
        });
    }
    if !same(pinned.specific_energy, current.specific_energy) {
        reasons.push(Reason::Energy {
            from: pinned.specific_energy,
            to: current.specific_energy,
        });
    }
    let same_orbit = !shape_changed && !body_changed;
    if turned {
        reasons.push(if same_orbit {
            Reason::OnlyOrientation
        } else {
            Reason::AlsoOrientation
        });
    }
    if same_orbit && moved {
        reasons.push(Reason::Position {
            radius_factor: current.radius / pinned.radius,
            speed_factor: current.speed / pinned.speed,
        });
    }
    if reasons.is_empty() {
        reasons.push(Reason::Identical);
    }
    reasons
}

/// A factor with the precision a sentence needs.
fn factor(x: f64) -> String {
    if (0.01..1000.0).contains(&x) {
        format!("{x:.2}")
    } else {
        format!("{x:.2e}")
    }
}

impl Reason {
    /// The sentence shown to the user.
    pub fn message(&self, lang: Lang) -> String {
        let text = |en: &'static str, es: &'static str| lang.pick(en, es).to_owned();
        match *self {
            Self::Identical => text(
                "Nothing differs from the pinned orbit.",
                "No hay ninguna diferencia con la órbita fijada.",
            ),
            Self::Opened { eccentricity } => {
                let e = factor(eccentricity);
                match lang {
                    Lang::En => format!(
                        "e is now {e}, not below 1: the orbit is open. The spacecraft does not \
                         come back, so there is no period."
                    ),
                    Lang::Es => format!(
                        "e ahora vale {e} y no es menor que 1: la órbita es abierta. La nave no \
                         vuelve, así que no hay periodo."
                    ),
                }
            }
            Self::Closed { eccentricity } => {
                let e = factor(eccentricity);
                match lang {
                    Lang::En => format!(
                        "e is now {e}, below 1: the spacecraft is bound and repeats the orbit \
                         every period."
                    ),
                    Lang::Es => format!(
                        "e ahora vale {e}, menor que 1: la nave queda ligada y repite la órbita \
                         en cada periodo."
                    ),
                }
            }
            Self::Period {
                axis_factor,
                mu_factor,
                period_factor,
            } => {
                let (a, mu, t) = (
                    factor(axis_factor),
                    factor(mu_factor),
                    factor(period_factor),
                );
                let formula = match (axis_factor != 1.0, mu_factor != 1.0) {
                    (true, true) => format!("{a}^1.5 / {mu}^0.5"),
                    (true, false) => format!("{a}^1.5"),
                    _ => format!("1 / {mu}^0.5"),
                };
                let cause = match (axis_factor != 1.0, mu_factor != 1.0, lang) {
                    (true, true, Lang::En) => format!("a is ×{a} and μ is ×{mu}"),
                    (true, true, Lang::Es) => format!("a es ×{a} y μ es ×{mu}"),
                    (true, false, Lang::En) => format!("a is ×{a}"),
                    (true, false, Lang::Es) => format!("a es ×{a}"),
                    (false, _, Lang::En) => format!("μ is ×{mu}"),
                    (false, _, Lang::Es) => format!("μ es ×{mu}"),
                };
                match lang {
                    Lang::En => {
                        format!("{cause}, so the period is ×{formula} = ×{t} (T = 2π√(a³/μ)).")
                    }
                    Lang::Es => {
                        format!("{cause}, así que el periodo es ×{formula} = ×{t} (T = 2π√(a³/μ)).")
                    }
                }
            }
            Self::CentralBody { mu_factor } => {
                let (mu, v) = (factor(mu_factor), factor(mu_factor.sqrt()));
                match lang {
                    Lang::En => format!(
                        "μ is ×{mu}: on an orbit of the same size and shape, every speed is ×{v}."
                    ),
                    Lang::Es => format!(
                        "μ es ×{mu}: en una órbita del mismo tamaño y forma, todas las \
                         velocidades son ×{v}."
                    ),
                }
            }
            Self::PeriapsisHeld { raised: true } => text(
                "The periapsis stayed put and e grew, so the orbit stretches on the far side.",
                "El periapsis no se movió y e creció, así que la órbita se estira por el lado \
                 opuesto.",
            ),
            Self::PeriapsisHeld { raised: false } => text(
                "The periapsis stayed put and e fell, so the far side of the orbit draws in.",
                "El periapsis no se movió y e bajó, así que el lado opuesto de la órbita se \
                 acerca.",
            ),
            Self::SameAxis { raised: true } => text(
                "a is the same, so period and energy are too. A larger e lowers the periapsis \
                 a(1−e) and raises the apoapsis a(1+e).",
                "a no cambia, así que el periodo y la energía tampoco. Al crecer e, el periapsis \
                 a(1−e) baja y el apoapsis a(1+e) sube.",
            ),
            Self::SameAxis { raised: false } => text(
                "a is the same, so period and energy are too. A smaller e raises the periapsis \
                 a(1−e) and lowers the apoapsis a(1+e).",
                "a no cambia, así que el periodo y la energía tampoco. Al bajar e, el periapsis \
                 a(1−e) sube y el apoapsis a(1+e) baja.",
            ),
            Self::Energy { from, to } => {
                let (x, y) = (factor_signed(from / 1e6), factor_signed(to / 1e6));
                match (to > from, lang) {
                    (true, Lang::En) => format!(
                        "The specific energy rose from {x} to {y} MJ/kg: the orbit is less \
                         tightly bound."
                    ),
                    (true, Lang::Es) => format!(
                        "La energía específica subió de {x} a {y} MJ/kg: la órbita está menos \
                         ligada al cuerpo."
                    ),
                    (false, Lang::En) => format!(
                        "The specific energy fell from {x} to {y} MJ/kg: the orbit is more \
                         tightly bound."
                    ),
                    (false, Lang::Es) => format!(
                        "La energía específica bajó de {x} a {y} MJ/kg: la órbita está más \
                         ligada al cuerpo."
                    ),
                }
            }
            Self::OnlyOrientation => text(
                "Only the orientation changed (i, Ω, ω): size, shape, period and energy are the \
                 same.",
                "Solo cambió la orientación (i, Ω, ω): el tamaño, la forma, el periodo y la \
                 energía son los mismos.",
            ),
            Self::AlsoOrientation => text(
                "The orientation (i, Ω, ω) changed too; that affects neither period nor energy.",
                "También cambió la orientación (i, Ω, ω), que no afecta al periodo ni a la \
                 energía.",
            ),
            Self::Position {
                radius_factor,
                speed_factor,
            } => {
                let (r, v) = (factor(radius_factor), factor(speed_factor));
                match lang {
                    Lang::En => format!(
                        "Another point of the same orbit: r is ×{r} and the speed ×{v}. Closer \
                         means faster."
                    ),
                    Lang::Es => format!(
                        "Otro punto de la misma órbita: r es ×{r} y la velocidad ×{v}. Más \
                         cerca, más rápido."
                    ),
                }
            }
        }
    }
}

/// [`factor`] for values that can be negative or zero.
fn factor_signed(x: f64) -> String {
    let sign = if x < 0.0 { "−" } else { "" };
    if x == 0.0 {
        "0".into()
    } else {
        format!("{sign}{}", factor(x.abs()))
    }
}
