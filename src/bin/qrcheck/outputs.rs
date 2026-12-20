use super::{ext, report, Report};
use std::{
    fs::{self, File},
    io::{ErrorKind, Write},
    mem,
    path::PathBuf,
};

/// Report files reserved before scanning. Anything still reserved on drop
/// (reservation or write failure) is removed; only files created here are touched.
#[derive(Default)]
pub(super) struct Outputs {
    reserved: Vec<(PathBuf, File)>,
}

pub(super) fn prepare(paths: &[PathBuf]) -> Result<Outputs, String> {
    let mut outputs = Outputs::default();
    for path in paths {
        let bad = |why: &str| format!("{}: {why}", path.display());
        if !matches!(ext(path).as_str(), "html" | "json") {
            return Err(format!(
                "Choose a new .html or .json file for {}",
                path.display()
            ));
        }
        // create_new also catches duplicates and aliases (symlinks, `./x`, case-insensitive paths).
        match File::create_new(path) {
            Ok(file) => outputs.reserved.push((path.clone(), file)),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                return Err(format!(
                    "Choose a new .html or .json file for {} (already exists or repeated)",
                    path.display()
                ))
            }
            Err(e) => return Err(bad(&e.to_string())),
        }
    }
    Ok(outputs)
}

impl Outputs {
    pub(super) fn write(mut self, report: &Report) -> Result<(), String> {
        let mut html = None;
        let mut json = None;
        for (path, file) in &mut self.reserved {
            let data = if ext(path) == "html" {
                html.get_or_insert_with(|| report::html(report))
            } else {
                json.get_or_insert_with(|| {
                    serde_json::to_string_pretty(report).expect("serializable report")
                })
            };
            file.write_all(data.as_bytes())
                .and_then(|_| file.flush())
                .map_err(|e| format!("{}: {e}", path.display()))?;
        }
        // Success: keep everything.
        self.reserved.clear();
        Ok(())
    }
}

impl Drop for Outputs {
    fn drop(&mut self) {
        for (path, file) in mem::take(&mut self.reserved) {
            drop(file);
            let _ = fs::remove_file(path);
        }
    }
}
