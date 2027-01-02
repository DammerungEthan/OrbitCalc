//! Where users send improvements and corrections: the issue forms of the
//! project. Nothing is sent from the application; these are links the user
//! opens, and they carry only the version and the lesson.

use eframe::egui;
use orbitcalc::i18n::Lang;

/// The address that opens a form of `.github/ISSUE_TEMPLATE`.
fn form(query: &str) -> String {
    format!("{}/issues/new?{query}", env!("CARGO_PKG_REPOSITORY"))
}

fn link(ui: &mut egui::Ui, text: &str, url: String) {
    ui.hyperlink_to(text, &url).on_hover_text(url);
}

/// The three kinds of message.
pub fn links(ui: &mut egui::Ui, lang: Lang) {
    let version = concat!("OrbitCalc+", env!("CARGO_PKG_VERSION"));
    link(
        ui,
        lang.pick("Suggest an improvement", "Proponer una mejora"),
        form(&format!("template=idea.yml&version={version}")),
    );
    link(
        ui,
        lang.pick(
            "Correct a figure, formula or text",
            "Corregir una cifra, fórmula o texto",
        ),
        form(&format!("template=correction.yml&where={version}")),
    );
    link(
        ui,
        lang.pick("Report a fault", "Avisar de un fallo"),
        form(&format!("template=bug.yml&version={version}")),
    );
    ui.weak(lang.pick(
        "They open on GitHub, which needs a free account.",
        "Se abren en GitHub, que pide una cuenta gratuita.",
    ));
}

/// At the foot of a lesson.
pub fn lesson(ui: &mut egui::Ui, lang: Lang, id: &str) {
    let place = format!("Lesson+{id},+OrbitCalc+{}", env!("CARGO_PKG_VERSION"));
    link(
        ui,
        lang.pick(
            "Something wrong or unclear in this lesson? Send a correction",
            "¿Algo mal o confuso en esta lección? Envía una corrección",
        ),
        form(&format!("template=correction.yml&where={place}")),
    );
}
