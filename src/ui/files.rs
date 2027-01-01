//! Window that exports the orbit to a file and imports it back.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use eframe::egui;
use orbitcalc::i18n::Lang;
use orbitcalc::models::{FileError, export_orbit, import_orbit};

use crate::app::OrbitState;

/// Orbit files are a few hundred bytes.
const MAX_BYTES: u64 = 64 * 1024;

#[derive(Debug, Clone, Copy)]
enum Problem {
    Orbit(FileError),
    Io(ErrorKind),
    /// Exporting would replace something that is not an orbit file.
    NotOurs,
}

impl Problem {
    fn message(self, lang: Lang) -> String {
        let text = match self {
            Self::Orbit(error) => return error.message(lang),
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
    Failed(Problem),
}

pub struct Files {
    pub open: bool,
    path: String,
    status: Option<Status>,
}

impl Default for Files {
    fn default() -> Self {
        let home = home().unwrap_or_default();
        Self {
            open: false,
            path: home.join("orbit.json").display().to_string(),
            status: None,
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

/// Returns `true` when an orbit was imported.
pub fn show(ctx: &egui::Context, state: &mut OrbitState, files: &mut Files) -> bool {
    if !files.open {
        return false;
    }
    let lang = state.lang;
    let mut imported = false;
    let modal = egui::Modal::new(egui::Id::unique("orbit_files")).show(ctx, |ui| {
        ui.set_width(440.0);
        ui.heading(lang.pick("Orbit file", "Archivo de órbita"));
        ui.add_space(6.0);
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
            if ui.button(lang.pick("Close", "Cerrar")).clicked() {
                files.open = false;
            }
        });
        match files.status {
            Some(Status::Exported) => {
                ui.label(lang.pick("Orbit exported.", "Órbita exportada."));
            }
            Some(Status::Imported) => {
                ui.label(lang.pick("Orbit imported.", "Órbita importada."));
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
