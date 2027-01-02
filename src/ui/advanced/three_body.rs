//! Lagrange points and a particle in the turning frame.

use std::f64::consts::TAU;

use eframe::egui::{self, Align2, Stroke, Vec2};
use orbitcalc::i18n::Lang;
use orbitcalc::physics::BodyId;
use orbitcalc::physics::ephemeris::AU;
use orbitcalc::physics::three_body::{State, jacobi, lagrange_points, propagate};

use super::super::widgets::format_number;
use super::limits;
use crate::visualization::chart::Chart;
use crate::visualization::palette::colors;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum System {
    EarthMoon,
    SunEarth,
    SunJupiter,
}

impl System {
    /// Mass ratio, distance in metres and the two bodies.
    fn data(self) -> (f64, f64, BodyId, BodyId) {
        let (large, small, distance) = match self {
            Self::EarthMoon => (BodyId::Earth, BodyId::Moon, 384_400e3),
            Self::SunEarth => (BodyId::Sun, BodyId::Earth, 1.000_002_61 * AU),
            Self::SunJupiter => (BodyId::Sun, BodyId::Jupiter, 5.202_887 * AU),
        };
        let mut second = small.data().mu;
        // The Earth goes round the Sun together with the Moon.
        if self == Self::SunEarth {
            second += BodyId::Moon.data().mu;
        }
        (second / (large.data().mu + second), distance, large, small)
    }

    fn name(self, lang: Lang) -> String {
        let (.., large, small) = self.data();
        format!(
            "{}–{}",
            lang.term(large.data().name),
            lang.term(small.data().name)
        )
    }
}

pub struct Page {
    system: System,
    /// Which Lagrange point the particle starts by, from 0.
    near: usize,
    /// Offsets from it, thousandths of the distance.
    offset: [f64; 2],
    days: f64,
    cache: Option<(CacheKey, Vec<State>)>,
}

type CacheKey = (System, usize, [f64; 2], f64);

impl Default for Page {
    fn default() -> Self {
        Self {
            system: System::EarthMoon,
            near: 3,
            offset: [10.0, 0.0],
            days: 100.0,
            cache: None,
        }
    }
}

pub fn show(ui: &mut egui::Ui, lang: Lang, page: &mut Page) {
    limits(
        ui,
        lang.pick(
            "The two large bodies move in circles and the particle stays in their plane. \
             Nothing else pulls.",
            "Los dos cuerpos grandes se mueven en círculos y la partícula sigue en su plano. \
             Nada más atrae.",
        ),
    );
    ui.horizontal_wrapped(|ui| {
        for system in [System::EarthMoon, System::SunEarth, System::SunJupiter] {
            ui.selectable_value(&mut page.system, system, system.name(lang));
        }
    });
    let (mu, distance, large, small) = page.system.data();
    let Ok(points) = lagrange_points(mu) else {
        return;
    };
    // Seconds in which the two bodies turn one radian, √(d³/(μ1 + μ2)).
    let total = large.data().mu / (1.0 - mu);
    let unit = (distance.powi(3) / total).sqrt();
    egui::Grid::new("lagrange").striped(true).show(ui, |ui| {
        ui.strong(lang.pick("Point", "Punto"));
        ui.strong(lang.pick("From the small body (km)", "Desde el cuerpo pequeño (km)"));
        ui.end_row();
        for (index, [x, y]) in points.iter().enumerate() {
            ui.label(format!("L{}", index + 1));
            let away = (x - 1.0 + mu).hypot(*y) * distance;
            ui.monospace(format_number(away / 1e3));
            ui.end_row();
        }
    });
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        ui.label(lang.pick("Particle by", "Partícula junto a"));
        for index in 0..5 {
            ui.selectable_value(&mut page.near, index, format!("L{}", index + 1));
        }
        for (name, value) in ["Δx", "Δy"].into_iter().zip(&mut page.offset) {
            ui.label(name);
            ui.add(
                egui::DragValue::new(value)
                    .speed(0.5)
                    .range(-500.0..=500.0)
                    .suffix(" ‰"),
            );
        }
        ui.add(
            egui::DragValue::new(&mut page.days)
                .speed(1.0)
                .range(1.0..=20_000.0)
                .suffix(lang.pick(" days", " días")),
        );
    });
    let key = (page.system, page.near, page.offset, page.days);
    if page.cache.as_ref().is_none_or(|(old, _)| *old != key) {
        let [x, y] = points[page.near];
        let start = [x + page.offset[0] / 1e3, y + page.offset[1] / 1e3, 0.0, 0.0];
        // At most some hundreds of turns, to stay responsive.
        let duration = (page.days * 86_400.0 / unit).min(100.0 * TAU);
        let path = propagate(mu, start, duration).unwrap_or_default();
        page.cache = Some((key, path));
    }
    let path = page.cache.as_ref().map_or(&[][..], |(_, path)| path);
    if let (Some(first), Some(last)) = (path.first(), path.last()) {
        ui.monospace(format!(
            "{}: {} → {}",
            lang.pick("Jacobi constant", "Constante de Jacobi"),
            format_number(jacobi(mu, *first)),
            format_number(jacobi(mu, *last)),
        ));
    }
    let size = Vec2::new(ui.available_width(), ui.available_height().max(380.0));
    let chart = Chart::new(ui, size, [-1.4, 1.4], [-1.2, 1.2], true);
    chart.grid(0.5, 0.5, |v| format!("{v}"));
    let line: Vec<[f64; 2]> = path.iter().step_by(4).map(|s| [s[0], s[1]]).collect();
    chart.line(&line, Stroke::new(1.5, colors().spacecraft));
    for (position, radius, body) in [([-mu, 0.0], 10.0, large), ([1.0 - mu, 0.0], 5.0, small)] {
        chart.dot(position, radius, colors().body);
        chart.text(position, Align2::LEFT_TOP, lang.term(body.data().name));
    }
    for (index, point) in points.iter().enumerate() {
        chart.dot(*point, 3.0, colors().apsis);
        chart.text(*point, Align2::LEFT_BOTTOM, format!("L{}", index + 1));
    }
    if let Some(first) = path.first() {
        chart.dot([first[0], first[1]], 4.0, colors().velocity);
    }
    ui.label(lang.pick(
        "Frame turning with the two bodies; unit: their distance.",
        "Sistema que gira con los dos cuerpos; unidad: su distancia.",
    ));
}
