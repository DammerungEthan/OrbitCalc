//! Exercises with data drawn from a seed: the same seed always gives the same
//! exercise and key, in either language.

use std::f64::consts::PI;

use crate::i18n::Lang;
use crate::physics::BodyId;
use crate::physics::transfers::hohmann;

#[derive(Debug, Clone, PartialEq)]
pub struct Exercise {
    pub question: String,
    pub answer: f64,
    pub unit: &'static str,
    /// The worked solution, one line each.
    pub key: Vec<String>,
}

impl Exercise {
    /// Within half a percent, which allows for rounding along the way.
    pub fn accepts(&self, answer: f64) -> bool {
        (answer - self.answer).abs() <= 0.005 * self.answer.abs()
    }
}

/// SplitMix64: small, and fixed forever, so seeds keep their exercises.
pub(super) struct Random(pub(super) u64);

impl Random {
    pub(super) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// One of `low, low + step, …, low + (count − 1)·step`.
    pub(super) fn pick(&mut self, low: u32, step: u32, count: u32) -> f64 {
        let index = (self.next() % u64::from(count)) as u32;
        f64::from(low + step * index)
    }
}

pub fn exercise(seed: u64, lang: Lang) -> Exercise {
    let mut random = Random(seed);
    let earth = BodyId::Earth.data();
    // km and km³/s².
    let mu = earth.mu / 1e9;
    let radius = earth.radius / 1e3;
    let given = lang.fill(
        "Earth: μ = {mu} km³/s², radius {radius} km.",
        "Tierra: μ = {mu} km³/s², radio {radius} km.",
        &[
            ("mu", &format!("{mu:.4}")),
            ("radius", &format!("{radius:.4}")),
        ],
    );
    match random.next() % 4 {
        0 => {
            let altitude = random.pick(300, 50, 35);
            let r = radius + altitude;
            let minutes = 2.0 * PI * (r * r * r / mu).sqrt() / 60.0;
            Exercise {
                question: lang.fill(
                    "A satellite is in a circular orbit {altitude} km above the Earth. \
                         What is its period, in minutes? {given}",
                    "Un satélite sigue una órbita circular a {altitude} km sobre la Tierra. \
                         ¿Cuál es su periodo, en minutos? {given}",
                    &[("altitude", &altitude.to_string()), ("given", &given)],
                ),
                answer: minutes,
                unit: "min",
                key: vec![
                    format!("r = {radius:.4} + {altitude} = {r:.4} km"),
                    format!("T = 2π√(r³/μ) = {:.3} s", minutes * 60.0),
                    format!("T = {minutes:.3} min"),
                ],
            }
        }
        1 => {
            let low = random.pick(200, 100, 19);
            let high = low + random.pick(1000, 500, 40);
            let (rp, ra) = (radius + low, radius + high);
            let a = 0.5 * (rp + ra);
            let speed = (mu * (2.0 / rp - 1.0 / a)).sqrt();
            Exercise {
                question: lang.fill(
                    "An orbit has its perigee {low} km and its apogee {high} km above the \
                         Earth. What is the speed at perigee, in km/s? {given}",
                    "Una órbita tiene el perigeo a {low} km y el apogeo a {high} km sobre la \
                         Tierra. ¿Cuál es la velocidad en el perigeo, en km/s? {given}",
                    &[
                        ("low", &low.to_string()),
                        ("high", &high.to_string()),
                        ("given", &given),
                    ],
                ),
                answer: speed,
                unit: "km/s",
                key: vec![
                    format!("rp = {rp:.4} km, ra = {ra:.4} km"),
                    format!("a = (rp + ra)/2 = {a:.4} km"),
                    format!("v = √(μ(2/rp − 1/a)) = {speed:.4} km/s"),
                ],
            }
        }
        2 => {
            let a = random.pick(8000, 500, 60);
            // Low enough that the perigee stays above the surface.
            let highest = ((1.0 - (radius + 200.0) / a) * 100.0).floor() as u32;
            let e = random.pick(5, 1, highest.saturating_sub(4).max(1)) / 100.0;
            let apogee = a * (1.0 + e) - radius;
            Exercise {
                question: lang.fill(
                    "An Earth orbit has a = {a} km and e = {e}. What is the altitude of its \
                         apogee, in km? {given}",
                    "Una órbita terrestre tiene a = {a} km y e = {e}. ¿Cuál es la altitud de \
                         su apogeo, en km? {given}",
                    &[
                        ("a", &a.to_string()),
                        ("e", &e.to_string()),
                        ("given", &given),
                    ],
                ),
                answer: apogee,
                unit: "km",
                key: vec![
                    format!("ra = a(1 + e) = {:.4} km", a * (1.0 + e)),
                    format!("h = ra − {radius:.4} = {apogee:.4} km"),
                ],
            }
        }
        _ => {
            let low = random.pick(200, 100, 9);
            let high = random.pick(5000, 1000, 31);
            let (r1, r2) = (radius + low, radius + high);
            // Positive radii: the transfer always exists.
            let transfer = hohmann(mu * 1e9, r1 * 1e3, r2 * 1e3).expect("positive radii");
            let total = transfer.total() / 1e3;
            Exercise {
                question: lang.fill(
"What total Δv, in km/s, does a Hohmann transfer need from a circular \
                         orbit {low} km above the Earth to one at {high} km? {given}",
"¿Qué Δv total, en km/s, necesita una transferencia de Hohmann desde una \
                         órbita circular a {low} km sobre la Tierra hasta otra a {high} km? {given}",
&[("low", &low.to_string()), ("high", &high.to_string()), ("given", &given)],
),
                answer: total,
                unit: "km/s",
                key: vec![
                    format!("r1 = {r1:.4} km, r2 = {r2:.4} km"),
                    format!(
                        "Δv1 = √(μ/r1)(√(2r2/(r1 + r2)) − 1) = {:.4} km/s",
                        transfer.burns[0] / 1e3
                    ),
                    format!(
                        "Δv2 = √(μ/r2)(1 − √(2r1/(r1 + r2))) = {:.4} km/s",
                        transfer.burns[1] / 1e3
                    ),
                    format!("Δv = {total:.4} km/s"),
                ],
            }
        }
    }
}
