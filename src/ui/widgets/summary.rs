//! Headline results and warnings.

use eframe::egui;
use orbitcalc::i18n::Lang;
use orbitcalc::physics::{ConicKind, Singularity};

use super::format::{format_duration, format_number};
use crate::app::OrbitState;

/// Notes about singular angles and trajectories that hit the body.
pub fn warnings(ui: &mut egui::Ui, state: &OrbitState) {
    let Ok(solution) = &state.solved else { return };
    let lang = state.lang;
    let warn = ui.visuals().warn_fg_color;
    if solution.hits_surface() {
        let body = lang.term(solution.body_name);
        ui.colored_label(
            warn,
            match lang {
                Lang::En => format!(
                    "Periapsis is below the surface of {body}: this trajectory would hit the body."
                ),
                Lang::Es => format!(
                    "El periapsis está bajo la superficie ({body}): la trayectoria chocaría \
                     con el cuerpo."
                ),
            },
        );
    }
    for singularity in solution.elements.singularities() {
        ui.colored_label(
            warn,
            match singularity {
                Singularity::PeriapsisUndefined => lang.pick(
                    "Circular orbit: periapsis is undefined; ω and ν share an arbitrary origin.",
                    "Órbita circular: el periapsis no está definido; ω y ν comparten un origen \
                     arbitrario.",
                ),
                Singularity::AscendingNodeUndefined => lang.pick(
                    "Equatorial orbit: the ascending node is undefined, so Ω is arbitrary.",
                    "Órbita ecuatorial: el nodo ascendente no está definido, así que Ω es \
                     arbitrario.",
                ),
            },
        );
    }
}

fn row(ui: &mut egui::Ui, name: &str, value: String, unit: &str) {
    ui.label(name);
    ui.monospace(value);
    ui.weak(unit);
    ui.end_row();
}

fn kind_name(lang: Lang, kind: ConicKind) -> &'static str {
    let (en, es) = match kind {
        ConicKind::Circular => ("Circular", "Circular"),
        ConicKind::Elliptic => ("Elliptic", "Elíptica"),
        ConicKind::Parabolic => ("Parabolic", "Parabólica"),
        ConicKind::Hyperbolic => ("Hyperbolic", "Hiperbólica"),
    };
    match lang {
        Lang::En => en,
        Lang::Es => es,
    }
}

/// The headline results of the current orbit.
pub fn summary(ui: &mut egui::Ui, state: &OrbitState) {
    let lang = state.lang;
    let solution = match &state.solved {
        Ok(solution) => solution,
        Err(error) => {
            ui.colored_label(ui.visuals().error_fg_color, error.message(lang));
            return;
        }
    };
    let shape = solution.shape();
    let optional = |v: Option<f64>| v.map_or("—".into(), |v| format_number(v / 1e3));
    let t = |en: &'static str, es: &'static str| match lang {
        Lang::En => en,
        Lang::Es => es,
    };
    egui::Grid::new("summary")
        .num_columns(3)
        .striped(true)
        .show(ui, |ui| {
            let kind = kind_name(lang, shape.kind());
            row(ui, t("Orbit type", "Tipo de órbita"), kind.into(), "");
            let periapsis = format_number(shape.periapsis() / 1e3);
            row(ui, "Periapsis", periapsis, "km");
            row(ui, "Apoapsis", optional(shape.apoapsis()), "km");
            let b = optional(shape.semi_minor_axis());
            row(ui, t("Semi-minor axis", "Semieje menor"), b, "km");
            let r = format_number(solution.radius / 1e3);
            row(ui, t("Radius", "Radio"), r, "km");
            if let Some(radius) = solution.body_radius {
                let altitude = format_number((solution.radius - radius) / 1e3);
                row(ui, t("Altitude", "Altitud"), altitude, "km");
            }
            let speed = format_number(solution.speed / 1e3);
            row(ui, t("Speed", "Velocidad"), speed, "km/s");
            let energy = format_number(solution.specific_energy / 1e6);
            row(
                ui,
                t("Specific energy", "Energía específica"),
                energy,
                "MJ/kg",
            );
        });
    ui.add_space(6.0);
    let period = solution.period.map_or_else(
        || t("none (open orbit)", "no tiene (órbita abierta)").to_owned(),
        format_duration,
    );
    ui.label(format!("{}: {period}", t("Period", "Periodo")));
    // Open orbits pass periapsis once, so the time can be negative.
    let since = solution.time_since_periapsis;
    let label = if since < 0.0 {
        t("Time to periapsis", "Tiempo hasta el periapsis")
    } else {
        t("Time since periapsis", "Tiempo desde el periapsis")
    };
    ui.label(format!("{label}: {}", format_duration(since.abs())));
}
