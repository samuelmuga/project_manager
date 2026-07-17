use std::fs;
use std::io::{self, Write};
use os_info::Type;

#[derive(Debug, Clone)]
pub struct Env {
    pub os_type: String,
    pub project_root_dir: String,
    pub architecture: String,
}

impl Env {
    pub fn detect() -> io::Result<Self> {
        let info = os_info::get();
        let os_type = match info.os_type() {
            Type::Linux => "Linux".to_string(),
            Type::Windows => "Windows".to_string(),
            Type::Macos => "macOS".to_string(),
            Type::Unknown => "Unknown".to_string(),
            other => other.to_string(),
        };
        let architecture = std::env::consts::ARCH.to_string();
        let project_root_dir = std::env::current_dir()?.to_string_lossy().to_string();
        Ok(Env {
            os_type,
            project_root_dir,
            architecture,
        })
    }
}

pub fn write_file(path: &str, content: &str) -> io::Result<fs::File> {
    let mut file = fs::File::create(path)?;
    file.write_all(content.as_bytes())?;
    Ok(file)
}
