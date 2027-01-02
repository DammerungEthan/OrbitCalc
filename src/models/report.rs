//! A report of one orbit: a Markdown text with its data and formulas, and an
//! SVG figure drawn from the exact equations.

use std::fmt::Write;

use super::{OrbitInput, SizeKind, Solution, calculations, orbit_code};
use crate::i18n::Lang;

/// First line of the files written here, to know them again.
pub const REPORT_MARK: &str = "<!-- orbitcalc report -->";
pub const FIGURE_MARK: &str = "<!-- orbitcalc figure -->";

/// Side of the square figure, and the margin kept free in it.
const SIDE: f64 = 800.0;
const MARGIN: f64 = 60.0;

/// `figure` is the file name of the SVG, next to the report.
pub fn report_markdown(
    input: &OrbitInput,
    solution: &Solution,
    lang: Lang,
    number: impl Fn(f64) -> String,
    figure: &str,
) -> String {
    let t = |en: &'static str, es: &'static str| lang.pick(en, es);
    let mut text = format!(
        "{REPORT_MARK}\n# {}\n\n",
        t("Orbit report", "Informe de órbita")
    );
    let _ = writeln!(
        text,
        "![{}](<{figure}>)\n",
        t("Orbit in its plane", "Órbita en su plano")
    );
    let _ = writeln!(text, "## {}\n", t("Data", "Datos"));
    let size = match input.size_kind {
        SizeKind::SemiMajorAxis => t("Semi-major axis a", "Semieje mayor a"),
        SizeKind::Periapsis => t("Periapsis distance", "Distancia al periapsis"),
    };
    let rows = [
        (
            t("Central body", "Cuerpo central"),
            lang.term(solution.body_name).to_owned(),
        ),
        ("μ", format!("{} km³/s²", number(solution.mu / 1e9))),
        (size, format!("{} km", number(input.size_km))),
        ("e", number(input.eccentricity)),
        ("i", format!("{}°", number(input.inclination_deg))),
        ("Ω", format!("{}°", number(input.raan_deg))),
        ("ω", format!("{}°", number(input.argument_of_periapsis_deg))),
        ("ν", format!("{}°", number(input.true_anomaly_deg))),
        (
            t("Spacecraft mass", "Masa de la nave"),
            format!("{} kg", number(input.spacecraft_mass_kg)),
        ),
    ];
    let _ = writeln!(text, "| | |\n|---|---|");
    for (name, value) in rows {
        let _ = writeln!(text, "| {name} | {value} |");
    }
    if let Ok(code) = orbit_code(input) {
        let _ = writeln!(text, "\n{}: `{code}`", t("Orbit code", "Código de órbita"));
    }
    if solution.hits_surface() {
        let _ = writeln!(
            text,
            "\n**{}**",
            t(
                "This trajectory hits the body.",
                "La trayectoria choca con el cuerpo."
            )
        );
    }
    for group in calculations(solution) {
        let _ = writeln!(text, "\n## {}\n", lang.term(group.title));
        for c in &group.entries {
            let Some(result) = c.result else { continue };
            let _ = writeln!(text, "### {}\n", lang.term(c.name));
            let _ = writeln!(text, "    {}", lang.term(c.formula));
            if let Some(line) = c.substituted(&number) {
                let _ = writeln!(text, "    = {line}");
            }
            let line = format!("    = {} {}", number(result), c.unit);
            let _ = writeln!(text, "{}\n", line.trim_end());
        }
    }
    let _ = writeln!(
        text,
        "---\n\n{}",
        t(
            "Two-body model: no oblateness, drag or third bodies.",
            "Modelo de dos cuerpos: sin achatamiento, rozamiento ni terceros cuerpos."
        )
    );
    text
}

/// The conic in its plane, periapsis to the right, with the central body, the
/// apsides and the spacecraft. Same scale on both axes.
pub fn figure_svg(solution: &Solution, lang: Lang) -> String {
    let shape = solution.shape();
    let limit = shape.parameter_at_radius((5.0 * shape.periapsis()).max(1.3 * solution.radius));
    let points: Vec<[f64; 2]> = (0..=720)
        .map(|k| shape.point_at_parameter(limit * (f64::from(k) / 360.0 - 1.0)))
        .collect();
    let body = solution.body_radius.unwrap_or(0.0);
    let (mut min, mut max) = ([-body, -body], [body, body]);
    for point in &points {
        for axis in 0..2 {
            min[axis] = min[axis].min(point[axis]);
            max[axis] = max[axis].max(point[axis]);
        }
    }
    let scale = (SIDE - 2.0 * MARGIN) / (max[0] - min[0]).max(max[1] - min[1]);
    let at = |[x, y]: [f64; 2]| {
        [
            SIDE / 2.0 + (x - 0.5 * (min[0] + max[0])) * scale,
            SIDE / 2.0 - (y - 0.5 * (min[1] + max[1])) * scale,
        ]
    };

    let mut svg = format!(
        "{FIGURE_MARK}\n<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{SIDE}\" \
         height=\"{SIDE}\" viewBox=\"0 0 {SIDE} {SIDE}\" font-family=\"sans-serif\" \
         font-size=\"14\">\n<rect width=\"100%\" height=\"100%\" fill=\"white\"/>\n"
    );
    let [fx, fy] = at([0.0, 0.0]);
    let _ = writeln!(
        svg,
        "<circle cx=\"{fx:.2}\" cy=\"{fy:.2}\" r=\"{:.2}\" fill=\"#7a93b8\"/>",
        (body * scale).max(4.0)
    );
    let path: Vec<String> = points
        .iter()
        .map(|p| {
            let [x, y] = at(*p);
            format!("{x:.2},{y:.2}")
        })
        .collect();
    let _ = writeln!(
        svg,
        "<polyline fill=\"none\" stroke=\"#1565c0\" stroke-width=\"2\" points=\"{}\"/>",
        path.join(" ")
    );
    let mut mark = |point: [f64; 2], color: &str, name: &str| {
        let [x, y] = at(point);
        // Towards the middle, so that the text stays inside.
        let (anchor, dx) = if x > SIDE / 2.0 {
            ("end", -8.0)
        } else {
            ("start", 8.0)
        };
        let _ = writeln!(
            svg,
            "<circle cx=\"{x:.2}\" cy=\"{y:.2}\" r=\"5\" fill=\"{color}\"/>\n\
             <text x=\"{:.2}\" y=\"{:.2}\" text-anchor=\"{anchor}\" fill=\"black\">{name}</text>",
            x + dx,
            y - 8.0
        );
    };
    mark([shape.periapsis(), 0.0], "#2e7d32", "Periapsis");
    if let Some(apoapsis) = shape.apoapsis() {
        mark([-apoapsis, 0.0], "#2e7d32", "Apoapsis");
    }
    if let Ok(position) = shape.position_perifocal(solution.elements.true_anomaly()) {
        mark(position, "#e65100", lang.pick("Spacecraft", "Nave"));
    }
    let _ = writeln!(
        svg,
        "<text x=\"{fx:.2}\" y=\"{:.2}\" text-anchor=\"middle\" fill=\"black\">{}</text>\n</svg>",
        fy + 20.0,
        lang.term(solution.body_name)
    );
    svg
}
