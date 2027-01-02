//! Downloaded tables, kept on disk so that they work without a connection.

/// The tables of one object around one date, as Horizons wrote them.
pub struct Tables {
    /// Seen from the Earth, closely spaced; or whatever was imported.
    pub near: String,
    /// Object and Earth seen from the Sun.
    pub sun: Option<(String, String)>,
}

#[cfg(not(target_arch = "wasm32"))]
mod disk {
    use std::path::PathBuf;

    use orbitcalc::models::Trajectory;

    use super::Tables;

    const NEAR: &str = ".geo.txt";

    fn folder() -> Option<PathBuf> {
        eframe::storage_dir("OrbitCalc").map(|d| d.join("lab"))
    }

    pub fn save(name: &str, tables: &Tables) -> std::io::Result<()> {
        let folder = folder().ok_or(std::io::ErrorKind::NotFound)?;
        std::fs::create_dir_all(&folder)?;
        std::fs::write(folder.join(format!("{name}{NEAR}")), &tables.near)?;
        if let Some((object, earth)) = &tables.sun {
            std::fs::write(folder.join(format!("{name}.sun.txt")), object)?;
            std::fs::write(folder.join(format!("{name}.earth.txt")), earth)?;
        }
        Ok(())
    }

    pub fn load(name: &str) -> Option<Tables> {
        let folder = folder()?;
        let read = |end: &str| std::fs::read_to_string(folder.join(format!("{name}{end}"))).ok();
        Some(Tables {
            near: read(NEAR)?,
            sun: read(".sun.txt").zip(read(".earth.txt")),
        })
    }

    /// File names and what to call them.
    pub fn list() -> Vec<(String, String)> {
        let Some(entries) = folder().and_then(|f| std::fs::read_dir(f).ok()) else {
            return Vec::new();
        };
        let mut saved: Vec<(String, String)> = entries
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let file = entry.file_name().into_string().ok()?;
                let name = file.strip_suffix(NEAR)?.to_owned();
                let table = Trajectory::parse(&load(&name)?.near).ok()?;
                let date = name.rsplit('_').next().unwrap_or_default();
                let label = format!("{} · {date}", table.target);
                Some((name, label))
            })
            .collect();
        saved.sort();
        saved
    }

    pub fn remove(name: &str) {
        if let Some(folder) = folder() {
            for end in [NEAR, ".sun.txt", ".earth.txt"] {
                // A missing file is already removed.
                let _ = std::fs::remove_file(folder.join(format!("{name}{end}")));
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub use disk::{list, load, remove, save};

#[cfg(target_arch = "wasm32")]
mod disk {
    use super::Tables;

    pub fn save(_name: &str, _tables: &Tables) -> std::io::Result<()> {
        Ok(())
    }

    pub fn load(_name: &str) -> Option<Tables> {
        None
    }

    pub fn list() -> Vec<(String, String)> {
        Vec::new()
    }

    pub fn remove(_name: &str) {}
}

#[cfg(target_arch = "wasm32")]
pub use disk::{list, load, remove, save};
