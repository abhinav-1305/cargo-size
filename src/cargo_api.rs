//! Cargo API integration module.
//! 
//! This module provides functionality to interact with Cargo's metadata and build systems
//! to gather information about packages and their binary sizes.

use anyhow::{Result, Context};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CargoMetadata {
    pub packages: Vec<PackageInstruction>,
    pub workspace_members: Vec<String>,
    pub workspace_root: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageInstruction {
    pub name: String,
    pub version: String,
    pub manifest_path: String,
    pub targets: Vec<TargetInstruction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetInstruction {
    pub name: String,
    #[serde(rename = "kind")]
    pub kinds: Vec<String>,
    pub src_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildInfo {
    pub package_name: String,
    pub binary_name: String,
    pub size: u64,
    pub build_type: String,
    pub target: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

pub struct CargoApi;

impl CargoApi {
    pub fn get_metadata(manifest_path: Option<&str>) -> Result<CargoMetadata> {
        let mut cmd = Command::new("cargo");
        cmd.arg("metadata");
        cmd.arg("--format-version");
        cmd.arg("1");
        cmd.arg("--no-deps");
        
        if let Some(path) = manifest_path {
            cmd.arg("--manifest-path");
            cmd.arg(path);
        }
        
        let output = cmd.output()
            .context("Failed to run cargo metadata")?;
            
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Cargo metadata failed: {}", stderr);
        }
        
        let metadata: CargoMetadata = serde_json::from_slice(&output.stdout)
            .context("Failed to parse cargo metadata")?;
            
        Ok(metadata)
    }
    
    pub fn build_package(
        package_name: &str,
        manifest_path: Option<&str>,
        release: bool,
        target: Option<&str>,
    ) -> Result<BuildInfo> {
        let mut cmd = Command::new("cargo");
        cmd.arg("build");
        
        if release {
            cmd.arg("--release");
        }
        
        if let Some(path) = manifest_path {
            cmd.arg("--manifest-path");
            cmd.arg(path);
        }
        
        if let Some(target_triple) = target {
            cmd.arg("--target");
            cmd.arg(target_triple);
        }
        
        cmd.arg("--package");
        cmd.arg(package_name);
        
        let output = cmd.output()
            .context("Failed to build package")?;
            
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("Build failed: {}", stderr);
        }
        
        // Get binary path and size
        let metadata = Self::get_metadata(manifest_path)?;
        let package = metadata.packages
            .iter()
            .find(|p| p.name == package_name)
            .context("Package not found in metadata")?;
            
        let binary_target = package.targets
            .iter()
            .find(|t| t.kinds.contains(&"bin".to_string()))
            .context("No binary target found")?;
            
        let binary_path = Self::get_binary_path(
            &metadata.workspace_root,
            &binary_target.name,
            release,
            target,
        )?;
        
        let size = std::fs::metadata(&binary_path)
            .context("Failed to get binary metadata")?
            .len();
            
        Ok(BuildInfo {
            package_name: package_name.to_string(),
            binary_name: binary_target.name.clone(),
            size,
            build_type: if release { "release".to_string() } else { "debug".to_string() },
            target: target.unwrap_or("host").to_string(),
            timestamp: chrono::Utc::now(),
        })
    }
    
    fn get_binary_path(
        workspace_root: &str,
        binary_name: &str,
        release: bool,
        target: Option<&str>,
    ) -> Result<String> {
        let target_dir = if let Some(target_triple) = target {
            format!("{}/target/{}/{}", 
                workspace_root, 
                target_triple, 
                if release { "release" } else { "debug" }
            )
        } else {
            format!("{}/target/{}", 
                workspace_root, 
                if release { "release" } else { "debug" }
            )
        };
        
        let binary_path = format!("{}/{}", target_dir, binary_name);
        
        if !Path::new(&binary_path).exists() {
            anyhow::bail!("Binary not found at: {}", binary_path);
        }
        
        Ok(binary_path)
    }
    
    pub fn get_package_list(manifest_path: Option<&str>) -> Result<Vec<String>> {
        let metadata = Self::get_metadata(manifest_path)?;
        Ok(metadata.packages
            .into_iter()
            .filter(|p| p.targets.iter().any(|t| t.kinds.contains(&"bin".to_string())))
            .map(|p| p.name)
            .collect())
    }
}
