//! Input controls.

use eframe::egui;
use orbitcalc::models::{CentralChoice, Field, SizeKind};
use orbitcalc::physics::celestial_bodies::BODIES;

use super::format::{format_number, input_text};
use crate::app::OrbitState;

/// A numeric text box. Text that is not a number sets the value to NaN, which
/// validation then reports next to the field; the typed text is kept.
fn number_box(ui: &mut egui::Ui, salt: &str, value: &mut f64) {
    let id = ui.make_persistent_id(salt);
    let focused = ui.memory(|m| m.has_focus(id));
    let stored = ui.data_mut(|d| d.get_temp::<String>(id));
    // The true anomaly changes on every frame of an animation: keep it short.
    let decimals = if salt == "true_anomaly" { 4 } else { 9 };
    let mut text = match stored {
        Some(text) if focused || value.is_nan() => text,
        _ => input_text(*value, decimals),
    };
    let edit = egui::TextEdit::singleline(&mut text)
        .id(id)
        .desired_width(110.0);
    if ui.add(edit).changed() {
        *value = text.trim().parse().unwrap_or(f64::NAN);
    }
    ui.data_mut(|d| d.insert_temp(id, text));
}

fn error_label(ui: &mut egui::Ui, message: Option<&str>) {
    if let Some(message) = message {
        ui.colored_label(ui.visuals().error_fg_color, message);
    }
}

/// A label left-aligned in a column of fixed width.
pub fn column(ui: &mut egui::Ui, width: f32, text: egui::RichText) {
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    ui.allocate_ui_with_layout(egui::vec2(width, 18.0), layout, |ui| {
        ui.set_min_width(width);
        ui.label(text);
    });
}

/// Label, numeric box and unit, followed by help and any error.
fn field(
    ui: &mut egui::Ui,
    salt: &str,
    state_error: Option<&str>,
    label: &str,
    unit: &str,
    value: &mut f64,
    help: Option<&str>,
) {
    ui.horizontal(|ui| {
        column(ui, 170.0, label.into());
        number_box(ui, salt, value);
        ui.label(unit);
    });
    if let Some(help) = help {
        ui.weak(help);
    }
    error_label(ui, state_error);
}

pub fn body_selector(ui: &mut egui::Ui, state: &mut OrbitState) {
    let lang = state.lang;
    let current = state.input.central;
    let mu = current.mu().unwrap_or(f64::NAN);
    ui.horizontal(|ui| {
        ui.label(lang.pick("Central body", "Cuerpo central"));
        egui::ComboBox::from_id_salt("central_body")
            .selected_text(lang.term(current.name()))
            .show_ui(ui, |ui| {
                for body in &BODIES {
                    ui.selectable_value(
                        &mut state.input.central,
                        CentralChoice::Body(body.id),
                        lang.term(body.name),
                    );
                }
                // Custom entries start from the current body's values.
                let is_mu = matches!(current, CentralChoice::CustomMu(_));
                let label = lang.term("Custom body (μ)");
                if ui.selectable_label(is_mu, label).clicked() && !is_mu {
                    state.input.central = CentralChoice::CustomMu(mu / 1e9);
                }
                let is_mass = matches!(current, CentralChoice::CustomMass(_));
                let label = lang.term("Custom body (mass)");
                if ui.selectable_label(is_mass, label).clicked() && !is_mass {
                    let g = orbitcalc::physics::constants::GRAVITATIONAL_CONSTANT;
                    state.input.central = CentralChoice::CustomMass(mu / g);
                }
            });
    });
    let error = state.error_for(Field::CentralBody);
    match &mut state.input.central {
        CentralChoice::Body(id) => {
            ui.weak(format!("μ = {} km³/s²", format_number(id.data().mu / 1e9)));
        }
        CentralChoice::CustomMu(value) => {
            field(ui, "mu", None, "μ", "km³/s²", value, None);
        }
        CentralChoice::CustomMass(value) => {
            let label = lang.pick("Central mass", "Masa central");
            field(ui, "central_mass", None, label, "kg", value, None);
        }
    }
    error_label(ui, error.as_deref());
}

/// Inputs for the six elements. `explain` adds a description under each.
pub fn element_fields(ui: &mut egui::Ui, state: &mut OrbitState, explain: bool) {
    let lang = state.lang;
    let errors = [
        Field::Size,
        Field::Eccentricity,
        Field::Inclination,
        Field::Raan,
        Field::ArgumentOfPeriapsis,
        Field::TrueAnomaly,
    ]
    .map(|f| state.error_for(f));
    let help = |en: &'static str, es: &'static str| explain.then(|| lang.pick(en, es));
    let input = &mut state.input;

    let mut kind = input.size_kind;
    ui.horizontal_wrapped(|ui| {
        ui.label(lang.pick("Size given by", "Tamaño según"));
        ui.selectable_value(
            &mut kind,
            SizeKind::SemiMajorAxis,
            lang.pick("semi-major axis", "semieje mayor"),
        );
        ui.selectable_value(&mut kind, SizeKind::Periapsis, "periapsis");
    });
    input.set_size_kind(kind);

    let (label, size_help) = match input.size_kind {
        SizeKind::SemiMajorAxis => (
            lang.pick("Semi-major axis a", "Semieje mayor a"),
            help(
                "Half the long axis. Negative for hyperbolas; undefined for parabolas.",
                "Mitad del eje largo. Negativo en hipérbolas; no existe en parábolas.",
            ),
        ),
        SizeKind::Periapsis => (
            lang.pick("Periapsis distance rp", "Radio del periapsis rp"),
            help(
                "Closest distance to the centre of the body (not the altitude).",
                "Distancia mínima al centro del cuerpo (no es la altitud).",
            ),
        ),
    };
    let size = &mut input.size_km;
    field(
        ui,
        "size",
        errors[0].as_deref(),
        label,
        "km",
        size,
        size_help,
    );
    field(
        ui,
        "eccentricity",
        errors[1].as_deref(),
        lang.pick("Eccentricity e", "Excentricidad e"),
        "—",
        &mut input.eccentricity,
        help(
            "0 circle, below 1 ellipse, exactly 1 parabola, above 1 hyperbola.",
            "0 círculo, menor que 1 elipse, 1 exacto parábola, mayor que 1 hipérbola.",
        ),
    );
    field(
        ui,
        "inclination",
        errors[2].as_deref(),
        lang.pick("Inclination i", "Inclinación i"),
        "°",
        &mut input.inclination_deg,
        help(
            "Tilt of the orbital plane from the reference plane, 0° to 180°.",
            "Inclinación del plano orbital sobre el de referencia, de 0° a 180°.",
        ),
    );
    field(
        ui,
        "raan",
        errors[3].as_deref(),
        lang.pick("Ascending node Ω", "Nodo ascendente Ω"),
        "°",
        &mut input.raan_deg,
        help(
            "Longitude where the orbit crosses the reference plane going north.",
            "Longitud donde la órbita cruza el plano de referencia hacia el norte.",
        ),
    );
    field(
        ui,
        "argument_of_periapsis",
        errors[4].as_deref(),
        lang.pick("Arg. of periapsis ω", "Arg. del periapsis ω"),
        "°",
        &mut input.argument_of_periapsis_deg,
        help(
            "Argument of periapsis: angle from the ascending node to periapsis, in the orbital plane.",
            "Argumento del periapsis: ángulo del nodo ascendente al periapsis, en el plano orbital.",
        ),
    );
    field(
        ui,
        "true_anomaly",
        errors[5].as_deref(),
        lang.pick("True anomaly ν", "Anomalía verdadera ν"),
        "°",
        &mut input.true_anomaly_deg,
        help(
            "Angle from periapsis to the spacecraft, measured at the focus.",
            "Ángulo del periapsis a la nave, medido en el foco.",
        ),
    );
}

pub fn true_anomaly_slider(ui: &mut egui::Ui, state: &mut OrbitState) {
    let limit = state
        .input
        .shape()
        .ok()
        .and_then(|shape| shape.true_anomaly_limit());
    // Stop short of the asymptotes, where the radius diverges.
    let range = match limit {
        Some(limit) => {
            let max = 0.98 * limit.to_degrees();
            -max..=max
        }
        None => 0.0..=360.0,
    };
    let slider = egui::Slider::new(&mut state.input.true_anomaly_deg, range)
        .suffix("°")
        .clamping(egui::SliderClamping::Edits);
    ui.spacing_mut().slider_width = 200.0;
    ui.add(slider);
}

/// Play or pause, and how fast orbital time runs.
pub fn playback_controls(ui: &mut egui::Ui, state: &mut OrbitState) {
    let lang = state.lang;
    ui.horizontal(|ui| {
        let label = if state.playback.is_some() {
            lang.pick("Pause", "Pausar")
        } else {
            lang.pick("Play", "Reproducir")
        };
        let enabled = state.solved.is_ok();
        if ui
            .add_enabled(
                enabled,
                egui::Button::new(label).min_size([90.0, 0.0].into()),
            )
            .clicked()
        {
            state.toggle_playback();
        }
        ui.spacing_mut().slider_width = 150.0;
        let speed = egui::Slider::new(&mut state.playback_speed, 1.0..=1e7)
            .logarithmic(true)
            .custom_formatter(|x, _| format!("×{x:.0}"))
            .custom_parser(|text| text.trim_start_matches('×').trim().parse().ok());
        ui.add(speed).on_hover_text(lang.pick(
            "Orbital seconds per real second",
            "Segundos orbitales por cada segundo real",
        ));
    });
}

/// A bare numeric box, for pages that lay out their own labels.
pub fn value_field(ui: &mut egui::Ui, salt: &str, value: &mut f64) {
    number_box(ui, salt, value);
}

pub fn mass_field(ui: &mut egui::Ui, state: &mut OrbitState) {
    let error = state.error_for(Field::SpacecraftMass);
    field(
        ui,
        "spacecraft_mass",
        error.as_deref(),
        state.lang.pick("Spacecraft mass m", "Masa de la nave m"),
        "kg",
        &mut state.input.spacecraft_mass_kg,
        None,
    );
}
