use std::path::PathBuf;

use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct Pasta {
    pub name: String,
    pub content: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    pub pastas: Vec<Pasta>,
    #[serde(skip)]
    pub path: PathBuf,
}
impl Config {
    pub fn with_path(mut self, path: PathBuf) -> Self {
        self.path = path;
        self
    }
    pub fn push(&mut self, pasta: Pasta) {
        self.pastas.pop_if(|p| p.name == pasta.name);
        self.pastas.push(pasta);
    }
    pub fn save_to_file(&self) -> Result<()> {
        let toml_string = toml::to_string_pretty(self)?;
        std::fs::write(&self.path, toml_string)?;
        Ok(())
    }
}
