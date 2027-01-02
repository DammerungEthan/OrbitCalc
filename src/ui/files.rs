//! Window that exports the orbit to a file and imports it back.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use eframe::egui;
use orbitcalc::i18n::Lang;
use orbitcalc::models::{
    CodeError, FIGURE_MARK, FileError, REPORT_MARK, export_orbit, figure_svg, import_orbit,
    orbit_code, read_code, report_markdown,
};

use super::widgets::format_number;
use crate::app::OrbitState;

/// Orbit files are a few hundred bytes.
const MAX_BYTES: u64 = 64 * 1024;

#[derive(Debug, Clone, Copy)]
enum Problem {
    Orbit(FileError),
    Io(ErrorKind),
    /// Exporting would replace something that is not an orbit file.
    NotOurs,
    Code(CodeError),
    /// A report would replace a file that this program did not write.
    ReportTaken,
}

impl Problem {
    fn message(self, lang: Lang) -> String {
        let text = match self {
            Self::Orbit(error) => return error.message(lang),
            Self::Code(error) => return error.message(lang),
            Self::ReportTaken => lang.pick(
                "A file with that name exists and is not a report; nothing was written.",
                "Ya existe un archivo con ese nombre que no es un informe; no se ha escrito nada.",
            ),
            Self::Io(ErrorKind::NotFound) => lang.pick(
                "No such file or folder.",
                "No existe ese archivo o carpeta.",
            ),
            Self::Io(ErrorKind::PermissionDenied) => lang.pick(
                "Permission denied for this path.",
                "No hay permiso para usar esa ruta.",
            ),
            Self::Io(_) => lang.pick(
                "The file could not be read or written.",
                "No se pudo leer o escribir el archivo.",
            ),
            Self::NotOurs => lang.pick(
                "That file exists and is not an orbit file; it was not replaced.",
                "Ese archivo existe y no es una órbita; no se ha sustituido.",
            ),
        };
        text.to_owned()
    }
}

#[derive(Debug, Clone, Copy)]
enum Status {
    Exported,
    Imported,
    Reported,
    Failed(Problem),
}

pub struct Files {
    pub open: bool,
    path: String,
    status: Option<Status>,
    code: String,
}

impl Default for Files {
    fn default() -> Self {
        let home = home().unwrap_or_default();
        Self {
            open: false,
            path: home.join("orbit.json").display().to_string(),
            status: None,
            code: String::new(),
        }
    }
}

fn home() -> Option<PathBuf> {
    let name = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    std::env::var_os(name).map(PathBuf::from)
}

/// The typed path, with a leading `~/` expanded.
fn resolve(typed: &str) -> PathBuf {
    let typed = typed.trim();
    match (typed.strip_prefix("~/"), home()) {
        (Some(rest), Some(home)) => home.join(rest),
        _ => PathBuf::from(typed),
    }
}

fn read(path: &Path) -> Result<String, Problem> {
    let io = |error: std::io::Error| Problem::Io(error.kind());
    let metadata = std::fs::metadata(path).map_err(io)?;
    // Refuses devices and huge files before reading them.
    if !metadata.is_file() || metadata.len() > MAX_BYTES {
        return Err(Problem::Orbit(FileError::Malformed { line: 1 }));
    }
    std::fs::read_to_string(path).map_err(io)
}

fn export(path: &Path, state: &OrbitState) -> Result<(), Problem> {
    let text = export_orbit(&state.input).map_err(Problem::Orbit)?;
    if path.exists() && !read(path).is_ok_and(|old| import_orbit(&old).is_ok()) {
        return Err(Problem::NotOurs);
    }
    std::fs::write(path, text).map_err(|error| Problem::Io(error.kind()))
}

/// Writes `name.md` and `name.svg` beside the orbit path.
fn report(path: &Path, state: &OrbitState) -> Result<(), Problem> {
    let solution = state
        .solved
        .as_ref()
        .map_err(|error| Problem::Orbit(FileError::Orbit(*error)))?;
    let markdown = path.with_extension("md");
    let figure = path.with_extension("svg");
    let name = figure.file_name().unwrap_or_default().to_string_lossy();
    let text = report_markdown(&state.input, solution, state.lang, format_number, &name);
    // Both are checked before either is written.
    for (file, mark) in [(&markdown, REPORT_MARK), (&figure, FIGURE_MARK)] {
        let ours = std::fs::read_to_string(file).is_ok_and(|old| old.starts_with(mark));
        if file.exists() && !ours {
            return Err(Problem::ReportTaken);
        }
    }
    let io = |error: std::io::Error| Problem::Io(error.kind());
    std::fs::write(&figure, figure_svg(solution, state.lang)).map_err(io)?;
    std::fs::write(&markdown, text).map_err(io)
}

/// Export, import and report through files. Returns `true` when an orbit was
/// imported.
fn on_disk(ui: &mut egui::Ui, state: &mut OrbitState, files: &mut Files) -> bool {
    let lang = state.lang;
    let mut imported = false;
    ui.label(lang.pick("Path", "Ruta"));
    let edit = egui::TextEdit::singleline(&mut files.path).desired_width(f32::INFINITY);
    if ui.add(edit).changed() {
        files.status = None;
    }
    ui.horizontal(|ui| {
        if ui.button(lang.pick("Export", "Exportar")).clicked() {
            files.status = Some(match export(&resolve(&files.path), state) {
                Ok(()) => Status::Exported,
                Err(problem) => Status::Failed(problem),
            });
        }
        if ui.button(lang.pick("Import", "Importar")).clicked() {
            let result = read(&resolve(&files.path))
                .and_then(|text| import_orbit(&text).map_err(Problem::Orbit));
            files.status = Some(match result {
                Ok(input) => {
                    state.input = input;
                    state.playback = None;
                    imported = true;
                    Status::Imported
                }
                Err(problem) => Status::Failed(problem),
            });
        }
        let label = lang.pick("Export report", "Exportar informe");
        let hint = lang.pick(
            "A Markdown report and an SVG figure, with the same name",
            "Un informe en Markdown y una figura SVG, con el mismo nombre",
        );
        if ui.button(label).on_hover_text(hint).clicked() {
            files.status = Some(match report(&resolve(&files.path), state) {
                Ok(()) => Status::Reported,
                Err(problem) => Status::Failed(problem),
            });
        }
        if ui.button(lang.pick("Close", "Cerrar")).clicked() {
            files.open = false;
        }
    });
    imported
}

/// Returns `true` when an orbit was imported.
pub fn show(ctx: &egui::Context, state: &mut OrbitState, files: &mut Files) -> bool {
    if !files.open {
        return false;
    }
    let lang = state.lang;
    let mut imported = false;
    let modal = egui::Modal::new(egui::Id::unique("orbit_files")).show(ctx, |ui| {
        ui.set_width(440.0);
        ui.heading(lang.pick("Share and export", "Compartir y exportar"));
        ui.add_space(6.0);
        if cfg!(target_arch = "wasm32") {
            ui.label(lang.pick(
                "The address of this page holds the orbit: copy it to share it.",
                "La dirección de esta página contiene la órbita: cópiala para compartirla.",
            ));
            if ui.button(lang.pick("Close", "Cerrar")).clicked() {
                files.open = false;
            }
        } else {
            imported |= on_disk(ui, state, files);
        }
        ui.separator();
        ui.label(lang.pick("Orbit code", "Código de órbita"));
        if let Ok(code) = orbit_code(&state.input) {
            ui.monospace(&code);
            if ui.button(lang.pick("Copy", "Copiar")).clicked() {
                ui.ctx().copy_text(code);
            }
        }
        ui.horizontal(|ui| {
            let hint = lang.pick("Paste a code here", "Pega aquí un código");
            let edit = egui::TextEdit::singleline(&mut files.code)
                .hint_text(hint)
                .desired_width(320.0);
            ui.add(edit);
            if ui.button(lang.pick("Load", "Cargar")).clicked() {
                files.status = Some(match read_code(&files.code) {
                    Ok(input) => {
                        state.input = input;
                        state.playback = None;
                        imported = true;
                        Status::Imported
                    }
                    Err(error) => Status::Failed(Problem::Code(error)),
                });
            }
        });
        match files.status {
            Some(Status::Exported) => {
                ui.label(lang.pick("Orbit exported.", "Órbita exportada."));
            }
            Some(Status::Imported) => {
                ui.label(lang.pick("Orbit imported.", "Órbita importada."));
            }
            Some(Status::Reported) => {
                ui.label(lang.pick("Report written.", "Informe escrito."));
            }
            Some(Status::Failed(problem)) => {
                ui.colored_label(ui.visuals().error_fg_color, problem.message(lang));
            }
            None => {}
        }
    });
    if modal.should_close() {
        files.open = false;
    }
    imported
}
