//! Figures that answer to a control.

use eframe::egui::{self, Align2, Stroke, Vec2};
use orbitcalc::i18n::Lang;
use orbitcalc::models::lesson::example_values;
use orbitcalc::physics::rocket::{
    STANDARD_GRAVITY, burn_in_steps, delta_v, exhaust_speed, vertical_delta_v,
};

use super::super::widgets::format_number;
use crate::visualization::chart::Chart;
use crate::visualization::palette::colors;

const MAX_RATIO: f64 = 20.0;

/// The figures of the lessons, each with its own controls.
#[derive(Default)]
pub struct Figures {
    rocket: Rocket,
    steps: Steps,
    gravity: Gravity,
}

impl Figures {
    pub fn show(&mut self, ui: &mut egui::Ui, lang: Lang, name: &str) {
        ui.push_id(name, |ui| match name {
            "rocket_equation" => self.rocket.show(ui, lang),
            "burn_steps" => self.steps.show(ui, lang),
            "gravity_loss" => self.gravity.show(ui, lang),
            _ => {}
        });
    }
}

/// The rocket of the worked example.
fn example(name: &str) -> f64 {
    example_values()
        .iter()
        .find(|(key, _)| *key == name)
        .map_or(0.0, |(_, value)| *value)
}

/// The burn added up in parts, against the logarithm.
struct Steps {
    parts: u32,
}

impl Default for Steps {
    fn default() -> Self {
        Self { parts: 4 }
    }
}

impl Steps {
    fn show(&mut self, ui: &mut egui::Ui, lang: Lang) {
        ui.add(
            egui::Slider::new(&mut self.parts, 1..=1000)
                .logarithmic(true)
                .text(lang.pick(
                    "Parts the propellant leaves in",
                    "Partes en que sale el propelente",
                )),
        );
        let (ve, full, empty) = (example("ve"), example("full_t"), example("empty_t"));
        let sum = burn_in_steps(ve, full, empty, self.parts);
        let added = sum.last().map_or(0.0, |last| last[1]);
        let exact = delta_v(ve, full, empty);
        ui.monospace(format!(
            "{} = {} m/s",
            lang.pick("Added up", "Sumando"),
            format_number(added)
        ));
        ui.monospace(format!(
            "{} = {} m/s",
            lang.pick("Formula", "Fórmula"),
            format_number(exact)
        ));
        ui.monospace(format!(
            "{} = {:.3} %",
            lang.pick("Difference", "Diferencia"),
            100.0 * (exact - added) / exact
        ));
        let width = ui.available_width();
        let burnt = full - empty;
        let chart = Chart::new(
            ui,
            Vec2::new(width, 240.0),
            [0.0, burnt],
            [0.0, 9_000.0],
            false,
        );
        chart.grid(10.0, 1_000.0, |v| format!("{v:.0}"));
        let curve: Vec<[f64; 2]> = (0..=180)
            .map(|k| {
                let gone = burnt * f64::from(k) / 180.0;
                [gone, delta_v(ve, full, full - gone)]
            })
            .collect();
        chart.line(&curve, Stroke::new(2.0, colors().orbit));
        // Each part gives its push at once, at the end of it.
        let mut stairs = vec![[0.0, 0.0]];
        for pair in sum.windows(2) {
            stairs.push([full - pair[1][0], pair[0][1]]);
            stairs.push([full - pair[1][0], pair[1][1]]);
        }
        chart.line(&stairs, Stroke::new(1.5, colors().spacecraft));
        chart.text(
            [0.0, 9_000.0],
            Align2::LEFT_TOP,
            lang.pick(
                "m/s against tonnes burnt",
                "m/s frente a toneladas quemadas",
            ),
        );
    }
}

/// Speed left after going straight up, against the time the burn takes.
struct Gravity {
    burn: f64,
}

impl Default for Gravity {
    fn default() -> Self {
        Self { burn: 150.0 }
    }
}

impl Gravity {
    fn show(&mut self, ui: &mut egui::Ui, lang: Lang) {
        const LONGEST: f64 = 600.0;
        ui.add(
            egui::Slider::new(&mut self.burn, 20.0..=LONGEST)
                .text(lang.pick("Burn time (s)", "Duración del encendido (s)")),
        );
        let (ve, full, empty) = (example("ve"), example("full_t"), example("empty_t"));
        let left = |t: f64| vertical_delta_v(ve, full, empty, STANDARD_GRAVITY, t);
        ui.monospace(format!(
            "g0·t = {} m/s",
            format_number(STANDARD_GRAVITY * self.burn)
        ));
        ui.monospace(format!("Δv = {} m/s", format_number(left(self.burn))));
        // Thrust over weight at lift-off, for a steady consumption.
        let push = ve * (full - empty) / self.burn / (full * STANDARD_GRAVITY);
        ui.monospace(format!(
            "{} = {push:.2}",
            lang.pick("Thrust / weight at lift-off", "Empuje / peso al despegar")
        ));
        if push <= 1.0 {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                lang.pick(
                    "With less thrust than weight it would not leave the ground.",
                    "Con menos empuje que peso no se movería del suelo.",
                ),
            );
        }
        let width = ui.available_width();
        let chart = Chart::new(
            ui,
            Vec2::new(width, 220.0),
            [0.0, LONGEST],
            [0.0, 9_000.0],
            false,
        );
        chart.grid(100.0, 1_000.0, |v| format!("{v:.0}"));
        chart.line(
            &[[0.0, left(0.0)], [LONGEST, left(0.0)]],
            Stroke::new(1.0, colors().reference),
        );
        chart.line(
            &[[0.0, left(0.0)], [LONGEST, left(LONGEST)]],
            Stroke::new(2.0, colors().orbit),
        );
        chart.dot([self.burn, left(self.burn)], 5.0, colors().spacecraft);
        chart.text(
            [LONGEST, 9_000.0],
            Align2::RIGHT_TOP,
            lang.pick("m/s against seconds", "m/s frente a segundos"),
        );
    }
}

/// `Δv` against the mass ratio.
struct Rocket {
    isp: f64,
    ratio: f64,
}

impl Default for Rocket {
    fn default() -> Self {
        Self {
            isp: 350.0,
            ratio: 4.0,
        }
    }
}

impl Rocket {
    fn show(&mut self, ui: &mut egui::Ui, lang: Lang) {
        ui.add(egui::Slider::new(&mut self.isp, 200.0..=460.0).text("Isp (s)"));
        ui.add(
            egui::Slider::new(&mut self.ratio, 1.0..=MAX_RATIO).text(lang.pick(
                "Mass ratio (initial/final)",
                "Razón de masas (inicial/final)",
            )),
        );
        let ve = exhaust_speed(self.isp);
        let dv = delta_v(ve, self.ratio, 1.0);
        ui.monospace(format!("Δv = {} m/s", format_number(dv)));

        let orbit = example_values()
            .iter()
            .find(|(name, _)| *name == "orbit_speed")
            .map_or(0.0, |(_, value)| *value);
        let width = ui.available_width();
        // Fixed axes, so that the curve is seen to move with Isp.
        let chart = Chart::new(
            ui,
            Vec2::new(width, 260.0),
            [1.0, MAX_RATIO],
            [0.0, 14_000.0],
            false,
        );
        chart.grid(1.0, 2_000.0, |v| format!("{v:.0}"));
        let curve: Vec<[f64; 2]> = (0..=190)
            .map(|k| {
                let ratio = 1.0 + f64::from(k) * 0.1;
                [ratio, delta_v(ve, ratio, 1.0)]
            })
            .collect();
        chart.line(
            &[[1.0, orbit], [MAX_RATIO, orbit]],
            Stroke::new(1.0, colors().reference),
        );
        chart.text(
            [MAX_RATIO, orbit],
            Align2::RIGHT_BOTTOM,
            lang.pick("speed of a 200 km orbit", "velocidad de órbita a 200 km"),
        );
        chart.line(&curve, Stroke::new(2.0, colors().orbit));
        chart.dot([self.ratio, dv], 5.0, colors().spacecraft);
    }
}
