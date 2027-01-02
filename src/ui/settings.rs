//! Settings window: language, and information about the program.

use eframe::egui;
use orbitcalc::i18n::Lang;

use crate::app::Appearance;

pub fn show(ctx: &egui::Context, lang: &mut Lang, appearance: &mut Appearance, open: &mut bool) {
    let modal = egui::Modal::new(egui::Id::unique("settings")).show(ctx, |ui| {
        ui.set_width(480.0);
        let l = *lang;
        ui.heading(l.pick("Settings", "Configuración"));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(l.pick("Language", "Idioma"));
            for option in Lang::ALL {
                ui.selectable_value(lang, option, option.name());
            }
        });
        look(ui, l, appearance);
        ui.separator();
        keys(ui, l);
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

fn look(ui: &mut egui::Ui, lang: Lang, appearance: &mut Appearance) {
    ui.horizontal(|ui| {
        ui.label(lang.pick("Theme", "Tema"));
        ui.selectable_value(&mut appearance.light, false, lang.pick("Dark", "Oscuro"));
        ui.selectable_value(&mut appearance.light, true, lang.pick("Light", "Claro"));
    });
    ui.checkbox(
        &mut appearance.safe_colors,
        lang.pick("Colour-blind safe colours", "Colores aptos para daltonismo"),
    );
    let now = ui.ctx().zoom_factor();
    ui.horizontal(|ui| {
        ui.label(lang.pick("Size", "Tamaño"));
        for scale in [0.9, 1.0, 1.25, 1.5] {
            let name = format!("{:.0} %", scale * 100.0);
            if ui
                .selectable_label((now - scale).abs() < 0.01, name)
                .clicked()
            {
                appearance.scale = scale;
            }
        }
    });
}

fn keys(ui: &mut egui::Ui, lang: Lang) {
    ui.strong(lang.pick("Keyboard", "Teclado"));
    for line in [
        lang.pick(
            "Tab / Shift+Tab: next or previous control. Enter or Space: press it.",
            "Tab / Mayús+Tab: control siguiente o anterior. Intro o Espacio: pulsarlo.",
        ),
        lang.pick(
            "Ctrl+Page Up / Page Down: change page.",
            "Ctrl+Re Pág / Av Pág: cambiar de página.",
        ),
        lang.pick(
            "With no control focused, on the simulator: W A S D move or turn the view, \
             + and − zoom, 0 fits, P plays, comma and period move the spacecraft.",
            "Sin ningún control seleccionado, en el simulador: W A S D mueven o giran la \
             vista, + y − acercan o alejan, 0 encuadra, P reproduce, coma y punto mueven \
             la nave.",
        ),
        lang.pick(
            "Ctrl and + or − also change the size.",
            "Ctrl y + o − también cambian el tamaño.",
        ),
    ] {
        ui.label(format!("• {line}"));
    }
}

fn about(ui: &mut egui::Ui, lang: Lang) {
    ui.strong(lang.pick("About", "Acerca de"));
    ui.label(concat!("OrbitCalc ", env!("CARGO_PKG_VERSION")));
    ui.label("© 2027 OrbitCalc contributors");
    ui.label(lang.pick(
        "Classical two-body (Keplerian) orbital mechanics.",
        "Mecánica orbital clásica de dos cuerpos (kepleriana).",
    ));
    let title = lang.pick(
        "User guide: how it works and how to read it",
        "Guía de uso: cómo funciona y cómo interpretarlo",
    );
    let file = lang.pick("GUIDE.md", "GUIA.md");
    let url = format!("{}/blob/main/docs/{file}", env!("CARGO_PKG_REPOSITORY"));
    ui.hyperlink_to(title, &url).on_hover_text(url);
    ui.add_space(6.0);
    ui.strong(lang.pick("Assumptions", "Supuestos"));
    for line in [
        lang.pick(
            "Two point masses; the spacecraft's mass does not affect the motion.",
            "Dos masas puntuales; la masa de la nave no afecta al movimiento.",
        ),
        lang.pick(
            "Oblateness, drag and third bodies only where a page says so.",
            "Achatamiento, rozamiento y terceros cuerpos solo donde una página lo diga.",
        ),
        lang.pick(
            "SI units internally; km, km/s and degrees on screen.",
            "Unidades SI internas; km, km/s y grados en pantalla.",
        ),
    ] {
        ui.label(format!("• {line}"));
    }
    ui.add_space(6.0);
    ui.label(lang.pick(
        "For education. Not for mission planning. Apache 2.0 license.",
        "Con fines educativos. No sirve para planificar misiones. Licencia Apache 2.0.",
    ));
    ui.label(lang.pick(
        "Developed with AI assistance. Not affiliated with, sponsored or endorsed by \
         NASA, JPL, Caltech or the authors of the works it cites.",
        "Desarrollado con ayuda de IA. Sin afiliación, patrocinio ni respaldo de NASA, \
         JPL, Caltech ni de los autores de las obras que cita.",
    ));
    licenses(ui, lang);
    ui.add_space(6.0);
    ui.strong(lang.pick("Improvements and corrections", "Mejoras y correcciones"));
    super::feedback::links(ui, lang);
}

/// The notices that must travel with every copy of the program, so that a lone
/// executable carries them.
fn licenses(ui: &mut egui::Ui, lang: Lang) {
    const TEXTS: [&str; 3] = [
        include_str!("../../NOTICE"),
        include_str!("../../LICENSE"),
        include_str!("../../THIRD_PARTY_LICENSES.txt"),
    ];
    let title = lang.pick("Licences", "Licencias");
    ui.collapsing(title, |ui| {
        let lines: Vec<&str> = TEXTS.iter().flat_map(|text| text.lines()).collect();
        let height = ui.text_style_height(&egui::TextStyle::Small);
        egui::ScrollArea::both().max_height(140.0).show_rows(
            ui,
            height,
            lines.len(),
            |ui, shown| {
                for line in &lines[shown] {
                    let text = egui::RichText::new(*line).small().monospace();
                    ui.add(egui::Label::new(text).extend());
                }
            },
        );
    });
}
