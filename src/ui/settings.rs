//! Settings window: language, and information about the program.

use eframe::egui;
use orbitcalc::i18n::Lang;

pub fn show(ctx: &egui::Context, lang: &mut Lang, open: &mut bool) {
    let modal = egui::Modal::new(egui::Id::unique("settings")).show(ctx, |ui| {
        ui.set_width(440.0);
        let l = *lang;
        ui.heading(l.pick("Settings", "Configuración"));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(l.pick("Language", "Idioma"));
            for option in Lang::ALL {
                ui.selectable_value(lang, option, option.name());
            }
        });
        ui.separator();
        about(ui, l);
        ui.separator();
        if ui.button(l.pick("Close", "Cerrar")).clicked() {
            *open = false;
        }
    });
    // Escape or a click outside.
    if modal.should_close() {
        *open = false;
    }
}

fn about(ui: &mut egui::Ui, lang: Lang) {
    ui.strong(lang.pick("About", "Acerca de"));
    ui.label(concat!("OrbitCalc ", env!("CARGO_PKG_VERSION")));
    ui.label(lang.pick(
        "Classical two-body (Keplerian) orbital mechanics.",
        "Mecánica orbital clásica de dos cuerpos (kepleriana).",
    ));
    let (title, file) = match lang {
        Lang::En => ("User guide: how it works and how to read it", "GUIDE.md"),
        Lang::Es => ("Guía de uso: cómo funciona y cómo interpretarlo", "GUIA.md"),
    };
    let url = format!("{}/blob/main/docs/{file}", env!("CARGO_PKG_REPOSITORY"));
    ui.hyperlink_to(title, &url).on_hover_text(url);
    ui.add_space(6.0);
    ui.strong(lang.pick("Assumptions", "Supuestos"));
    for (en, es) in [
        (
            "Two point masses; the spacecraft's mass does not affect the motion.",
            "Dos masas puntuales; la masa de la nave no afecta al movimiento.",
        ),
        (
            "No oblateness, drag, radiation pressure, third bodies or maneuvers.",
            "Sin achatamiento, arrastre, presión de radiación, terceros cuerpos ni maniobras.",
        ),
        (
            "SI units internally; km, km/s and degrees on screen.",
            "Unidades SI internas; km, km/s y grados en pantalla.",
        ),
    ] {
        ui.label(format!("• {}", lang.pick(en, es)));
    }
    ui.add_space(6.0);
    ui.label(lang.pick(
        "For education. Not for mission planning. MIT license.",
        "Con fines educativos. No sirve para planificar misiones. Licencia MIT.",
    ));
}
