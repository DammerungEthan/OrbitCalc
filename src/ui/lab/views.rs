//! The three views of a loaded trajectory.

use std::f64::consts::TAU;

use eframe::egui::{self, Align2, Stroke, Vec2};
use orbitcalc::i18n::Lang;
use orbitcalc::models::{Center, Trajectory, length};
use orbitcalc::physics::BodyId;
use orbitcalc::physics::ephemeris::AU;
use orbitcalc::physics::time::{Calendar, tdb_to_utc};

use super::super::widgets::{format_duration, format_number};
use super::Loaded;
use super::search::LUNAR_DISTANCE;
use crate::visualization::chart::Chart;
use crate::visualization::palette::colors;

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    length(std::array::from_fn(|i| a[i] - b[i]))
}

/// The track of a table seen from the north of the ecliptic, in `unit`.
fn track(path: &Trajectory, unit: f64) -> Vec<[f64; 2]> {
    path.samples()
        .iter()
        .map(|s| [s.state.position[0] / unit, s.state.position[1] / unit])
        .collect()
}

/// A length that holds every point, with some margin.
fn reach(tracks: &[&[[f64; 2]]], least: f64) -> f64 {
    tracks
        .iter()
        .flat_map(|t| t.iter())
        .map(|[x, y]| x.hypot(*y))
        .fold(least, f64::max)
        * 1.08
}

/// A round step that gives a handful of grid lines.
fn step(range: f64) -> f64 {
    let raw = range.abs().max(1e-9) / 5.0;
    let power = 10f64.powf(raw.log10().floor());
    [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .map(|m| m * power)
        .find(|s| *s >= raw)
        .unwrap_or(power)
}

fn axis(value: f64) -> String {
    format!("{}", (value * 1e6).round() / 1e6)
}

fn plane(ui: &mut egui::Ui, reach: f64) -> Chart {
    let size = Vec2::new(ui.available_width(), ui.available_height().max(300.0));
    let chart = Chart::new(ui, size, [-reach, reach], [-reach, reach], true);
    chart.grid(step(2.0 * reach), step(2.0 * reach), axis);
    chart
}

fn rows(ui: &mut egui::Ui, id: &str, rows: &[(&str, String)]) {
    egui::Grid::new(id).striped(true).show(ui, |ui| {
        for (name, value) in rows {
            ui.label(*name);
            ui.monospace(value);
            ui.end_row();
        }
    });
}

/// The object as seen from the body the table is centred on, at a TDB instant.
pub fn follow(ui: &mut egui::Ui, lang: Lang, loaded: &Loaded, at: f64) {
    let path = &loaded.near;
    let geocentric = path.center == Center::Earth;
    let Some(state) = path.state_at(at) else {
        return;
    };
    let closest = loaded.closest;
    let away = length(state.position);
    let mut list = vec![
        (
            if geocentric {
                lang.pick(
                    "Distance from the Earth's centre",
                    "Distancia al centro de la Tierra",
                )
            } else {
                lang.pick("Distance from the Sun", "Distancia al Sol")
            },
            if geocentric {
                format!(
                    "{} km  ({} LD)",
                    format_number(away / 1e3),
                    format_number(away / LUNAR_DISTANCE)
                )
            } else {
                format!("{} au", format_number(away / AU))
            },
        ),
        (
            lang.pick("Relative speed", "Velocidad relativa"),
            format!("{} km/s", format_number(length(state.velocity) / 1e3)),
        ),
    ];
    let wait = (closest.julian_day - at) * 86_400.0;
    list.push((
        if wait >= 0.0 {
            lang.pick("Closest point in", "Punto más cercano en")
        } else {
            lang.pick("Closest point was", "El punto más cercano fue hace")
        },
        format_duration(wait.abs()),
    ));
    list.push((
        lang.pick("Closest point (UTC)", "Punto más cercano (UTC)"),
        format!(
            "{} · {} km",
            Calendar::from_julian_day(tdb_to_utc(closest.julian_day)),
            format_number(closest.distance / 1e3)
        ),
    ));
    rows(ui, "following", &list);
    if closest.at_edge {
        ui.weak(lang.pick(
            "The least distance is at an end of the table: the real closest point may lie \
             outside it.",
            "La distancia mínima está en un extremo de la tabla: el punto más cercano real \
             puede quedar fuera.",
        ));
    }
    // Thousands of km round the Earth, au round the Sun.
    let unit = if geocentric { 1e6 } else { AU };
    let line = track(path, unit);
    let least = if geocentric {
        LUNAR_DISTANCE / unit
    } else {
        1.0
    };
    ui.weak(if geocentric {
        lang.pick(
            "Published path seen from the north of the ecliptic, thousands of km. The circle \
             is the Moon's distance.",
            "Trayectoria publicada vista desde el norte de la eclíptica, en miles de km. El \
             círculo es la distancia de la Luna.",
        )
    } else {
        lang.pick(
            "Published path seen from the north of the ecliptic, au.",
            "Trayectoria publicada vista desde el norte de la eclíptica, en ua.",
        )
    });
    // The window follows the object and the Earth, not the whole table.
    let here = [state.position[0] / unit, state.position[1] / unit];
    let near = closest.distance / unit;
    let view = (here[0].hypot(here[1]).max(near) * 1.5).max(least * 1.15);
    let chart = plane(ui, view);
    if geocentric {
        let circle: Vec<[f64; 2]> = (0..=180)
            .map(|k| {
                let u = TAU * f64::from(k) / 180.0;
                [least * u.cos(), least * u.sin()]
            })
            .collect();
        chart.line(&circle, Stroke::new(1.0, colors().reference));
    }
    chart.line(&line, Stroke::new(2.0, colors().orbit));
    let centre = path.center.body();
    let to_scale =
        (chart.at([centre.data().radius / unit, 0.0]).x - chart.at([0.0, 0.0]).x).max(5.0);
    chart.dot([0.0, 0.0], to_scale, colors().body);
    chart.text([0.0, 0.0], Align2::LEFT_TOP, lang.term(centre.data().name));
    if let Some(s) = path.state_at(closest.julian_day) {
        let p = [s.position[0] / unit, s.position[1] / unit];
        chart.dot(p, 3.0, colors().apsis);
    }
    chart.dot(here, 5.0, colors().spacecraft);
    chart.text(here, Align2::LEFT_BOTTOM, &path.target);
}

/// The published path against the two-body orbit through its state at `start`.
pub fn compare(ui: &mut egui::Ui, lang: Lang, loaded: &Loaded, start: &mut f64, at: f64) {
    let path = &loaded.near;
    let (first, last) = path.span();
    ui.horizontal_wrapped(|ui| {
        ui.label(lang.pick("Predict from", "Predecir desde"));
        let slider = egui::Slider::new(start, first..=last).show_value(false);
        ui.add(slider);
        ui.monospace(format!(
            "{} UTC",
            Calendar::from_julian_day(tdb_to_utc(*start))
        ));
        if ui
            .button(lang.pick("The shown instant", "El instante mostrado"))
            .clicked()
        {
            *start = at;
        }
    });
    let conic = match path.conic_from(*start) {
        Ok(conic) => conic,
        Err(error) => {
            ui.colored_label(ui.visuals().error_fg_color, error.to_string());
            return;
        }
    };
    let geocentric = path.center == Center::Earth;
    let unit = if geocentric { 1e6 } else { AU };
    let mut predicted = Vec::new();
    let mut error = Vec::new();
    for sample in path.samples() {
        let Ok(p) = conic.position_at(sample.julian_day) else {
            continue;
        };
        predicted.push([p[0] / unit, p[1] / unit]);
        let days = sample.julian_day - *start;
        error.push([days, distance(p, sample.state.position) / 1e3]);
    }
    let now = path
        .state_at(at)
        .zip(conic.position_at(at).ok())
        .map(|(s, p)| distance(p, s.position) / 1e3);
    if let Some(km) = now {
        ui.strong(format!(
            "{}: {} km",
            lang.pick(
                "Error at the shown instant",
                "Error en el instante mostrado"
            ),
            format_number(km)
        ));
    }
    ui.weak(lang.pick(
        "The prediction counts only the pull of the body at the centre; the published path \
         counts everything. Below: distance between them (km) against days from the start.",
        "La predicción solo cuenta la atracción del cuerpo central; la trayectoria publicada \
         lo cuenta todo. Abajo: distancia entre ambas (km) frente a días desde el inicio.",
    ));
    let (low, high) = (first - *start, last - *start);
    let top = error.iter().map(|e| e[1]).fold(1e-3, f64::max) * 1.08;
    let size = Vec2::new(ui.available_width(), 180.0);
    let chart = Chart::new(ui, size, [low, high], [0.0, top], false);
    chart.grid(step(high - low), step(top), axis);
    chart.line(&error, Stroke::new(2.0, colors().velocity));
    if let Some(km) = now {
        chart.dot([at - *start, km], 4.0, colors().spacecraft);
    }
    let published = track(path, unit);
    ui.horizontal(|ui| {
        ui.colored_label(colors().orbit, lang.pick("Published", "Publicada"));
        ui.colored_label(colors().ghost, lang.pick("Predicted", "Predicha"));
    });
    let least = if geocentric { 0.05 } else { 1.0 };
    let from_here = path
        .state_at(*start)
        .map_or(least, |s| length(s.position) / unit);
    let view = reach(&[], from_here.max(loaded.closest.distance / unit) * 2.0);
    let chart = plane(ui, view);
    chart.line(&published, Stroke::new(2.0, colors().orbit));
    chart.line(&predicted, Stroke::new(1.5, colors().ghost));
    chart.dot([0.0, 0.0], 5.0, colors().body);
    if let Some(s) = path.state_at(*start) {
        let p = [s.position[0] / unit, s.position[1] / unit];
        chart.dot(p, 4.0, colors().apsis);
        chart.text(p, Align2::LEFT_BOTTOM, lang.pick("start", "inicio"));
    }
}

/// Sun, Earth and object together.
pub fn around_the_sun(ui: &mut egui::Ui, lang: Lang, loaded: &Loaded, at: f64) {
    let sun = loaded
        .sun
        .as_ref()
        .map(|(o, e)| (o, Some(e)))
        .or_else(|| (loaded.near.center == Center::Sun).then_some((&loaded.near, None)));
    let Some((object, earth)) = sun else {
        ui.label(lang.pick(
            "This table is seen from the Earth only. Download the object to see it round the \
             Sun.",
            "Esta tabla solo está vista desde la Tierra. Descarga el objeto para verlo \
             alrededor del Sol.",
        ));
        return;
    };
    let here = object.state_at(at);
    let home = earth.and_then(|e| e.state_at(at));
    let mut list = Vec::new();
    if let Some(s) = here {
        list.push((
            lang.pick("Object to Sun", "Objeto al Sol"),
            format!("{} au", format_number(length(s.position) / AU)),
        ));
    }
    if let Some(s) = home {
        list.push((
            lang.pick("Earth to Sun", "Tierra al Sol"),
            format!("{} au", format_number(length(s.position) / AU)),
        ));
    }
    if let (Some(a), Some(b)) = (here, home) {
        list.push((
            lang.pick("Object to Earth", "Objeto a la Tierra"),
            format!(
                "{} au",
                format_number(distance(a.position, b.position) / AU)
            ),
        ));
    }
    rows(ui, "heliocentric", &list);
    ui.weak(lang.pick(
        "Published paths seen from the north of the ecliptic, au.",
        "Trayectorias publicadas vistas desde el norte de la eclíptica, en ua.",
    ));
    let object_line = track(object, AU);
    let earth_line = earth.map_or_else(Vec::new, |e| track(e, AU));
    let chart = plane(ui, reach(&[&object_line, &earth_line], 1.0));
    chart.line(&earth_line, Stroke::new(1.5, colors().reference));
    chart.line(&object_line, Stroke::new(2.0, colors().orbit));
    chart.dot([0.0, 0.0], 8.0, colors().spacecraft);
    chart.text(
        [0.0, 0.0],
        Align2::LEFT_TOP,
        lang.term(BodyId::Sun.data().name),
    );
    if let Some(s) = home {
        let p = [s.position[0] / AU, s.position[1] / AU];
        chart.dot(p, 5.0, colors().body);
        chart.text(p, Align2::LEFT_TOP, lang.term(BodyId::Earth.data().name));
    }
    if let Some(s) = here {
        let p = [s.position[0] / AU, s.position[1] / AU];
        chart.dot(p, 5.0, colors().apsis);
        chart.text(p, Align2::LEFT_BOTTOM, &object.target);
    }
}
