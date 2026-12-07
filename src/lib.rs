//! SigmaOS package-builder — package building and bundling.
//!
//! Manages package build configurations, build environments, package
//! formats (deb, rpm, pkg.tar.zst), and build history with JSON persistence.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PackageError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Recipe not found: {0}")]
    RecipeNotFound(String),
}

/// Package format.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum PackageFormat {
    Deb,
    Rpm,
    Arch,
    Tar,
    Zip,
}

/// Build environment.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildEnv {
    /// Environment ID.
    pub id: String,
    /// Environment name.
    pub name: String,
    /// Base image (e.g., chroot, container).
    pub base_image: String,
    /// Environment path.
    pub path: PathBuf,
    /// Enabled.
    pub enabled: bool,
}

/// Package recipe.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recipe {
    /// Recipe ID.
    pub id: String,
    /// Recipe name.
    pub name: String,
    /// Version.
    pub version: String,
    /// Package format.
    pub format: PackageFormat,
    /// Source URL.
    pub source_url: String,
    /// Build script path.
    pub build_script: PathBuf,
    /// Output directory.
    pub output_dir: PathBuf,
    /// Build environment ID.
    pub build_env_id: String,
}

/// Build history entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildEntry {
    /// Entry ID.
    pub id: String,
    /// Recipe ID.
    pub recipe_id: String,
    /// Started at.
    pub started_at: DateTime<Utc>,
    /// Completed at.
    pub completed_at: Option<DateTime<Utc>>,
    /// Success.
    pub success: bool,
    /// Output path.
    pub output_path: Option<PathBuf>,
    /// Error message.
    pub error: Option<String>,
}

/// Package builder state.
pub struct PackageBuilder {
    /// Recipes.
    pub recipes: HashMap<String, Recipe>,
    /// Build environments.
    pub build_envs: HashMap<String, BuildEnv>,
    /// Build history.
    pub history: Vec<BuildEntry>,
    /// State file path.
    pub state_path: PathBuf,
}

impl PackageBuilder {
    pub fn new(state_path: PathBuf) -> Result<Self, PackageError> {
        let mut recipes = HashMap::new();
        let mut build_envs = HashMap::new();
        let mut history = Vec::new();

        if state_path.exists() {
            #[derive(Deserialize)]
            struct Persist {
                recipes: Vec<Recipe>,
                build_envs: Vec<BuildEnv>,
                history: Vec<BuildEntry>,
            }
            let content = fs::read_to_string(&state_path)?;
            if let Ok(p) = serde_json::from_str::<Persist>(&content) {
                for r in p.recipes {
                    recipes.insert(r.id.clone(), r);
                }
                for e in p.build_envs {
                    build_envs.insert(e.id.clone(), e);
                }
                history = p.history;
            }
        }

        Ok(Self {
            recipes,
            build_envs,
            history,
            state_path,
        })
    }

    pub fn save(&self) -> Result<(), PackageError> {
        #[derive(Serialize)]
        struct Persist<'a> {
            recipes: Vec<&'a Recipe>,
            build_envs: Vec<&'a BuildEnv>,
            history: &'a [BuildEntry],
        }
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let p = Persist {
            recipes: self.recipes.values().collect(),
            build_envs: self.build_envs.values().collect(),
            history: &self.history,
        };
        fs::write(&self.state_path, serde_json::to_string_pretty(&p)?)?;
        Ok(())
    }

    pub fn add_recipe(&mut self, recipe: Recipe) {
        self.recipes.insert(recipe.id.clone(), recipe);
    }

    pub fn remove_recipe(&mut self, id: &str) -> Result<(), PackageError> {
        self.recipes
            .remove(id)
            .ok_or_else(|| PackageError::RecipeNotFound(id.to_string()))?;
        Ok(())
    }

    pub fn add_build_env(&mut self, env: BuildEnv) {
        self.build_envs.insert(env.id.clone(), env);
    }

    pub fn record_build(&mut self, entry: BuildEntry) {
        self.history.push(entry);
    }

    pub fn get_recipe(&self, id: &str) -> Option<&Recipe> {
        self.recipes.get(id)
    }

    pub fn recipes_by_format(&self, format: &PackageFormat) -> Vec<&Recipe> {
        self.recipes
            .values()
            .filter(|r| &r.format == format)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_builder_creation() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("package-builder.json");
        let builder = PackageBuilder::new(path).unwrap();
        assert_eq!(builder.recipes.len(), 0);
    }

    #[test]
    fn test_add_recipe() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("package-builder.json");
        let mut builder = PackageBuilder::new(path).unwrap();
        let recipe = Recipe {
            id: "myapp".to_string(),
            name: "My App".to_string(),
            version: "1.0.0".to_string(),
            format: PackageFormat::Deb,
            source_url: "https://example.com/myapp.tar.gz".to_string(),
            build_script: PathBuf::from("/build/build.sh"),
            output_dir: PathBuf::from("/output"),
            build_env_id: "default".to_string(),
        };
        builder.add_recipe(recipe);
        assert_eq!(builder.recipes.len(), 1);
    }

    #[test]
    fn test_add_build_env() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("package-builder.json");
        let mut builder = PackageBuilder::new(path).unwrap();
        let env = BuildEnv {
            id: "default".to_string(),
            name: "Default".to_string(),
            base_image: "sigmaos:latest".to_string(),
            path: PathBuf::from("/buildenv/default"),
            enabled: true,
        };
        builder.add_build_env(env);
        assert_eq!(builder.build_envs.len(), 1);
    }

    #[test]
    fn test_record_build() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("package-builder.json");
        let mut builder = PackageBuilder::new(path).unwrap();
        builder.record_build(BuildEntry {
            id: "build1".to_string(),
            recipe_id: "myapp".to_string(),
            started_at: Utc::now(),
            completed_at: Some(Utc::now()),
            success: true,
            output_path: Some(PathBuf::from("/output/myapp_1.0.0.deb")),
            error: None,
        });
        assert_eq!(builder.history.len(), 1);
    }

    #[test]
    fn test_persistence() {
        let temp_dir = tempdir().unwrap();
        let path = temp_dir.path().join("package-builder.json");
        let mut builder = PackageBuilder::new(path.clone()).unwrap();
        builder.add_recipe(Recipe {
            id: "myapp".to_string(),
            name: "My App".to_string(),
            version: "1.0.0".to_string(),
            format: PackageFormat::Deb,
            source_url: "https://example.com/myapp.tar.gz".to_string(),
            build_script: PathBuf::from("/build/build.sh"),
            output_dir: PathBuf::from("/output"),
            build_env_id: "default".to_string(),
        });
        builder.save().unwrap();
        let loaded = PackageBuilder::new(path).unwrap();
        assert_eq!(loaded.recipes.len(), 1);
    }
}
