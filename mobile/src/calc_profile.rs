use anyhow::Result;
use std::fmt;
use std::fs;

use crate::profile::ProfileContext;

#[derive(Debug)]
pub enum ProfileError {
    NotFound(String),
    AlreadyExists(String),
    InvalidName(String),
}

impl fmt::Display for ProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(name) => write!(f, "Profile '{}' not found", name),
            Self::AlreadyExists(name) => write!(f, "Profile '{}' already exists", name),
            Self::InvalidName(msg) => write!(f, "Invalid profile name: {}", msg),
        }
    }
}

impl std::error::Error for ProfileError {}

pub struct ProfileManager;

impl ProfileManager {
    pub fn validate_name(name: &str) -> Result<(), ProfileError> {
        if name.is_empty() {
            return Err(ProfileError::InvalidName("name cannot be empty".to_string()));
        }
        if name.len() > 64 {
            return Err(ProfileError::InvalidName(format!(
                "name too long ({} chars, max 64)",
                name.len()
            )));
        }
        for ch in name.chars() {
            if !ch.is_ascii_alphanumeric() && ch != '-' && ch != '_' {
                return Err(ProfileError::InvalidName(format!(
                    "invalid character '{}' (only a-z, A-Z, 0-9, -, _ allowed)",
                    ch
                )));
            }
        }
        Ok(())
    }

    pub fn profile_exists(name: &str) -> Result<bool> {
        let ctx = ProfileContext::new(name)?;
        Ok(ctx.config_dir.exists())
    }

    pub fn create_profile(name: &str) -> Result<ProfileContext> {
        Self::validate_name(name)?;
        if Self::profile_exists(name)? {
            return Err(ProfileError::AlreadyExists(name.to_string()).into());
        }
        let ctx = ProfileContext::new(name)?;
        fs::create_dir_all(&ctx.config_dir)
            .map_err(|e| anyhow::anyhow!("Failed to create profile dir: {}", e))?;
        log::info!("Created profile '{}'", name);
        Ok(ctx)
    }

    pub fn delete_profile(name: &str) -> Result<()> {
        let ctx = ProfileContext::new(name)?;
        if !ctx.config_dir.exists() {
            return Err(ProfileError::NotFound(name.to_string()).into());
        }
        fs::remove_dir_all(&ctx.config_dir)
            .map_err(|e| anyhow::anyhow!("Failed to delete profile dir: {}", e))?;
        log::info!("Deleted profile '{}'", name);
        Ok(())
    }
}
