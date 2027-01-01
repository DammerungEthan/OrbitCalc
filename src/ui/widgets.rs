//! Input controls and number formatting shared by the pages.

use eframe::egui;
use orbitcalc::models::{CentralChoice, Field, SizeKind};
use orbitcalc::physics::Singularity;
use orbitcalc::physics::celestial_bodies::BODIES;

use crate::app::OrbitState;

/// About seven significant digits, in scientific notation when very large or
/// very small.
pub fn format_number(x: f64) -> String {
    if x == 0.0 {
        "0".into()
    } else if x.is_infinite() {
        if x > 0.0 { "∞" } else { "−∞" }.into()
    } else if x.abs() >= 1e9 || x.abs() < 1e-3 {
        format!("{x:.6e}")
    } else {
        let decimals = (6.0 - x.abs().log10().floor()).clamp(0.0, 9.0) as usize;
        format!("{x:.decimals$}")
    }
}

/// `1 d 02 h 03 min 04 s` style duration.
pub fn format_duration(seconds: f64) -> String {
    let sign = if seconds < 0.0 { "−" } else { "" };
    let s = seconds.abs();
    if s < 60.0 {
        return format!("{sign}{s:.3} s");
    }
    if s >= 86_400.0 * 1e4 {
        return format!("{sign}{:.4e} d", s / 86_400.0);
    }
    let total = s.round() as u64;
    let (d, h, m, s) = (
        total / 86_400,
        total / 3600 % 24,
        total / 60 % 60,
        total % 60,
    );
    if d > 0 {
        format!("{sign}{d} d {h:02} h {m:02} min {s:02} s")
    } else {
        format!("{sign}{h} h {m:02} min {s:02} s")
    }
}

/// Text of a value in an input box: up to nine decimals, no trailing zeros.
fn input_text(value: f64) -> String {
    let text = format!("{value:.9}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    // Keep tiny non-zero values from reading as zero.
    if value != 0.0 && (value.abs() < 1e-6 || value.abs() >= 1e15) {
        format!("{value:e}")
    } else {
        text.into()
    }
}

/// A numeric text box. Text that is not a number sets the value to NaN, which
/// validation then reports next to the field; the typed text is kept.
fn number_box(ui: &mut egui::Ui, salt: &str, value: &mut f64) {
    let id = ui.make_persistent_id(salt);
    let focused = ui.memory(|m| m.has_focus(id));
    let stored = ui.data_mut(|d| d.get_temp::<String>(id));
    let mut text = match stored {
        Some(text) if focused || value.is_nan() => text,
        _ => input_text(*value),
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
    state_error: Option<&str>,
    label: &str,
    unit: &str,
    value: &mut f64,
    help: Option<&str>,
) {
    ui.horizontal(|ui| {
        column(ui, 170.0, label.into());
        number_box(ui, label, value);
        ui.label(unit);
    });
    if let Some(help) = help {
        ui.weak(help);
    }
    error_label(ui, state_error);
}

pub fn body_selector(ui: &mut egui::Ui, state: &mut OrbitState) {
    let current = state.input.central;
    let mu = current.mu().unwrap_or(f64::NAN);
    ui.horizontal(|ui| {
        ui.label("Central body");
        egui::ComboBox::from_id_salt("central_body")
            .selected_text(current.name())
            .show_ui(ui, |ui| {
                for body in &BODIES {
                    ui.selectable_value(
                        &mut state.input.central,
                        CentralChoice::Body(body.id),
                        body.name,
                    );
                }
                // Custom entries start from the current body's values.
                let is_mu = matches!(current, CentralChoice::CustomMu(_));
                if ui.selectable_label(is_mu, "Custom body (μ)").clicked() && !is_mu {
                    state.input.central = CentralChoice::CustomMu(mu / 1e9);
                }
                let is_mass = matches!(current, CentralChoice::CustomMass(_));
                if ui.selectable_label(is_mass, "Custom body (mass)").clicked() && !is_mass {
                    let g = orbitcalc::physics::constants::GRAVITATIONAL_CONSTANT;
                    state.input.central = CentralChoice::CustomMass(mu / g);
                }
            });
    });
    let error = state.error_for(Field::CentralBody).map(str::to_owned);
    match &mut state.input.central {
        CentralChoice::Body(id) => {
            ui.weak(format!("μ = {} km³/s²", format_number(id.data().mu / 1e9)));
        }
        CentralChoice::CustomMu(value) => field(ui, None, "μ", "km³/s²", value, None),
        CentralChoice::CustomMass(value) => field(ui, None, "Central mass", "kg", value, None),
    }
    error_label(ui, error.as_deref());
}

/// Inputs for the six elements. `explain` adds a description under each.
pub fn element_fields(ui: &mut egui::Ui, state: &mut OrbitState, explain: bool) {
    let error = |f: Field| state.error_for(f).map(str::to_owned);
    let errors = [
        Field::Size,
        Field::Eccentricity,
        Field::Inclination,
        Field::Raan,
        Field::ArgumentOfPeriapsis,
        Field::TrueAnomaly,
    ]
    .map(error);
    let help = |text: &'static str| explain.then_some(text);
    let input = &mut state.input;

    let mut kind = input.size_kind;
    ui.horizontal(|ui| {
        ui.label("Size given by");
        ui.selectable_value(&mut kind, SizeKind::SemiMajorAxis, "semi-major axis");
        ui.selectable_value(&mut kind, SizeKind::Periapsis, "periapsis");
    });
    input.set_size_kind(kind);

    let (label, size_help) = match input.size_kind {
        SizeKind::SemiMajorAxis => (
            "Semi-major axis a",
            "Half the long axis. Negative for hyperbolas; undefined for parabolas.",
        ),
        SizeKind::Periapsis => (
            "Periapsis distance rp",
            "Closest distance to the centre of the body (not the altitude).",
        ),
    };
    field(
        ui,
        errors[0].as_deref(),
        label,
        "km",
        &mut input.size_km,
        help(size_help),
    );
    field(
        ui,
        errors[1].as_deref(),
        "Eccentricity e",
        "—",
        &mut input.eccentricity,
        help("0 circle, below 1 ellipse, exactly 1 parabola, above 1 hyperbola."),
    );
    field(
        ui,
        errors[2].as_deref(),
        "Inclination i",
        "°",
        &mut input.inclination_deg,
        help("Tilt of the orbital plane from the reference plane, 0° to 180°."),
    );
    field(
        ui,
        errors[3].as_deref(),
        "Ascending node Ω",
        "°",
        &mut input.raan_deg,
        help("Longitude where the orbit crosses the reference plane going north."),
    );
    field(
        ui,
        errors[4].as_deref(),
        "Argument of periapsis ω",
        "°",
        &mut input.argument_of_periapsis_deg,
        help("Angle in the orbital plane from the ascending node to periapsis."),
    );
    field(
        ui,
        errors[5].as_deref(),
        "True anomaly ν",
        "°",
        &mut input.true_anomaly_deg,
        help("Angle from periapsis to the spacecraft, measured at the focus."),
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

pub fn mass_field(ui: &mut egui::Ui, state: &mut OrbitState) {
    let error = state.error_for(Field::SpacecraftMass).map(str::to_owned);
    field(
        ui,
        error.as_deref(),
        "Spacecraft mass m",
        "kg",
        &mut state.input.spacecraft_mass_kg,
        None,
    );
}

/// Notes about singular angles and trajectories that hit the body.
pub fn warnings(ui: &mut egui::Ui, state: &OrbitState) {
    let Ok(solution) = &state.solved else { return };
    let warn = ui.visuals().warn_fg_color;
    if solution.hits_surface() {
        ui.colored_label(
            warn,
            format!(
                "Periapsis is below the surface of {}: this trajectory would hit the body.",
                solution.body_name
            ),
        );
    }
    for singularity in solution.elements.singularities() {
        ui.colored_label(
            warn,
            match singularity {
                Singularity::PeriapsisUndefined => {
                    "Circular orbit: periapsis is undefined; ω and ν share an arbitrary origin."
                }
                Singularity::AscendingNodeUndefined => {
                    "Equatorial orbit: the ascending node is undefined, so Ω is arbitrary."
                }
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

/// The headline results of the current orbit.
pub fn summary(ui: &mut egui::Ui, state: &OrbitState) {
    let solution = match &state.solved {
        Ok(solution) => solution,
        Err(error) => {
            ui.colored_label(ui.visuals().error_fg_color, &error.message);
            return;
        }
    };
    let shape = solution.shape();
    let optional = |v: Option<f64>| v.map_or("—".into(), |v| format_number(v / 1e3));
    egui::Grid::new("summary")
        .num_columns(3)
        .striped(true)
        .show(ui, |ui| {
            row(ui, "Orbit type", format!("{:?}", shape.kind()), "");
            row(
                ui,
                "Periapsis",
                format_number(shape.periapsis() / 1e3),
                "km",
            );
            row(ui, "Apoapsis", optional(shape.apoapsis()), "km");
            row(
                ui,
                "Semi-minor axis",
                optional(shape.semi_minor_axis()),
                "km",
            );
            row(ui, "Radius", format_number(solution.radius / 1e3), "km");
            if let Some(radius) = solution.body_radius {
                let altitude = (solution.radius - radius) / 1e3;
                row(ui, "Altitude", format_number(altitude), "km");
            }
            row(ui, "Speed", format_number(solution.speed / 1e3), "km/s");
            let energy = format_number(solution.specific_energy / 1e6);
            row(ui, "Specific energy", energy, "MJ/kg");
        });
    ui.add_space(6.0);
    match solution.period {
        Some(period) => ui.label(format!("Period: {}", format_duration(period))),
        None => ui.label("Period: none (open orbit)"),
    };
    // Open orbits pass periapsis once, so the time can be negative.
    let since = solution.time_since_periapsis;
    let label = if since < 0.0 {
        "Time to periapsis"
    } else {
        "Time since periapsis"
    };
    ui.label(format!("{label}: {}", format_duration(since.abs())));
}
