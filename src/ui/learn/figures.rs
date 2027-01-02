//! Figures that answer to a control.

use eframe::egui::{self, Align2, Stroke, Vec2};
use orbitcalc::i18n::Lang;
use orbitcalc::models::lesson::example_values;
use orbitcalc::physics::rocket::{delta_v, exhaust_speed};

use super::super::widgets::format_number;
use crate::visualization::chart::Chart;
use crate::visualization::palette::colors;

const MAX_RATIO: f64 = 20.0;

/// `Δv` against the mass ratio.
pub struct Rocket {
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
    pub fn show(&mut self, ui: &mut egui::Ui, lang: Lang) {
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
