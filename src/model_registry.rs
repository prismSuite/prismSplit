// src-tauri/src/model_registry.rs
use crate::models::ModelCatalogEntry;
use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};
use std::sync::RwLock;

#[derive(Debug)]
pub struct ModelRegistry {
    pub models_dir: RwLock<PathBuf>,
    pub catalog_path: PathBuf,
}

impl ModelRegistry {
    pub fn new(models_dir: PathBuf, catalog_path: PathBuf) -> Self {
        Self {
            models_dir: RwLock::new(models_dir),
            catalog_path,
        }
    }

    pub fn set_models_dir(&self, path: PathBuf) {
        if let Ok(mut dir) = self.models_dir.write() {
            *dir = path;
        }
    }

    pub fn load_catalog(&self) -> Result<Vec<ModelCatalogEntry>> {
        let contents = std::fs::read_to_string(&self.catalog_path).with_context(|| {
            format!(
                "Failed to read model catalog from {}",
                self.catalog_path.display()
            )
        })?;
        let mut entries: Vec<ModelCatalogEntry> = serde_json::from_str(&contents)?;

        for entry in &mut entries {
            if let Some(local_path) = &entry.local_path {
                if Path::new(local_path).is_file() {
                    entry.is_installed = true;
                }
            } else if self.is_model_installed(entry) {
                entry.is_installed = true;
            }
        }

        Ok(entries)
    }

    pub fn get_entry(&self, model_id: &str) -> Result<ModelCatalogEntry> {
        self.load_catalog()?
            .into_iter()
            .find(|entry| entry.id == model_id)
            .ok_or_else(|| anyhow::anyhow!("Model `{}` was not found in the catalog", model_id))
    }

    pub fn is_model_installed(&self, entry: &ModelCatalogEntry) -> bool {
        if let Ok(dir) = self.models_dir.read() {
            dir.join(&entry.filename).exists()
        } else {
            false
        }
    }

    pub fn installed_model_path(&self, entry: &ModelCatalogEntry) -> Result<PathBuf> {
        self.models_dir
            .read()
            .map(|dir| dir.join(&entry.filename))
            .map_err(|_| anyhow::anyhow!("Failed to lock models_dir rwlock"))
    }

    pub fn validate_downloadable(&self, entry: &ModelCatalogEntry) -> Result<()> {
        if entry.url.trim().is_empty() {
            bail!("Model `{}` does not define a download URL", entry.id);
        }

        Ok(())
    }

    pub fn save_catalog(&self, catalog: &[ModelCatalogEntry]) -> Result<()> {
        if let Some(parent) = self.catalog_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let contents = serde_json::to_string_pretty(catalog)?;
        let temp_path = self.catalog_path.with_extension("json.tmp");
        std::fs::write(&temp_path, contents).with_context(|| {
            format!(
                "Failed to write temp model catalog to {}",
                temp_path.display()
            )
        })?;
        if let Err(err) = std::fs::rename(&temp_path, &self.catalog_path) {
            let _ = std::fs::remove_file(&temp_path);
            return Err(err).with_context(|| {
                format!(
                    "Failed to finalize model catalog at {}",
                    self.catalog_path.display()
                )
            });
        }
        Ok(())
    }
}

#[allow(dead_code)]
pub fn load_catalog_from_path(path: &Path) -> Result<Vec<ModelCatalogEntry>> {
    let contents = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read catalog from {}", path.display()))?;
    load_catalog_from_str(&contents)
}

#[allow(dead_code)]
pub fn load_catalog_from_str(contents: &str) -> Result<Vec<ModelCatalogEntry>> {
    Ok(serde_json::from_str(contents)?)
}
