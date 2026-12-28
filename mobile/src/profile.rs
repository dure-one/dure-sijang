use anyhow::{Context, Result};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct ProfileContext {
    pub name: String,
    pub config_dir: PathBuf,
    pub db_path: PathBuf,
}

impl ProfileContext {
    pub fn new(name: impl Into<String>) -> Result<Self> {
        let name = name.into();
        let config_dir = get_profiles_base_dir()?.join(&name);
        let db_path = config_dir.join("dure-sijang.db");
        Ok(Self {
            name,
            config_dir,
            db_path,
        })
    }
}

pub fn get_profiles_base_dir() -> Result<PathBuf> {
    let base = crate::Config::new()?.config_dir.join("profiles");
    fs::create_dir_all(&base).context("Failed to create profiles dir")?;
    Ok(base)
}

pub fn list_profiles() -> Result<Vec<String>> {
    let base = get_profiles_base_dir()?;
    let mut profiles = Vec::new();
    if base.exists() {
        for entry in fs::read_dir(&base)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                if let Some(name) = entry.file_name().to_str() {
                    profiles.push(name.to_string());
                }
            }
        }
    }
    profiles.sort();
    Ok(profiles)
}

pub fn load_profile(name: &str) -> Result<ProfileContext> {
    let ctx = ProfileContext::new(name)?;
    if !ctx.config_dir.exists() {
        anyhow::bail!("Profile '{}' does not exist", name);
    }
    Ok(ctx)
}
