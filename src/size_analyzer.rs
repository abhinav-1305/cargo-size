//! Size analysis and comparison module.
//! 
//! This module provides functionality to analyze binary sizes, compare different builds,
//! and track size history over time.

use anyhow::Result;
use crate::cargo_api::CargoApi;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SizeResult {
    pub package_name: String,
    pub binary_name: String,
    pub size: u64,
    pub size_formatted: String,
    pub build_type: String,
    pub target: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComparisonResult {
    pub baseline: SizeResult,
    pub current: SizeResult,
    pub size_difference: i64,
    pub size_difference_formatted: String,
    pub percentage_change: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub size: SizeResult,
    pub commit_hash: Option<String>,
    pub commit_message: Option<String>,
}

pub struct SizeAnalyzer {
    manifest_path: Option<String>,
    target: Option<String>,
}

impl SizeAnalyzer {
    pub fn new(manifest_path: Option<String>, target: Option<String>) -> Result<Self> {
        // Validate manifest path if provided
        if let Some(ref path) = manifest_path {
            if !Path::new(path).exists() {
                anyhow::bail!("Manifest path does not exist: {}", path);
            }
        }
        
        Ok(Self {
            manifest_path,
            target,
        })
    }
    
    pub async fn check_size(
        &self,
        package_name: Option<&str>,
        release: bool,
    ) -> Result<Vec<SizeResult>> {
        let packages_to_check = if let Some(name) = package_name {
            vec![name.to_string()]
        } else {
            CargoApi::get_package_list(self.manifest_path.as_deref())?
        };
        
        let mut results = Vec::new();
        
        for package in packages_to_check {
            let build_info = CargoApi::build_package(
                &package,
                self.manifest_path.as_deref(),
                release,
                self.target.as_deref(),
            )?;
            
            results.push(SizeResult {
                package_name: build_info.package_name,
                binary_name: build_info.binary_name,
                size: build_info.size,
                size_formatted: self.format_size(build_info.size),
                build_type: build_info.build_type,
                target: build_info.target,
                timestamp: build_info.timestamp,
            });
        }
        
        Ok(results)
    }
    
    pub async fn compare_sizes(
        &self,
        packages: Vec<String>,
        release: bool,
        baseline: Option<&str>,
    ) -> Result<Vec<ComparisonResult>> {
        if packages.len() < 2 {
            anyhow::bail!("At least 2 packages required for comparison");
        }
        
        let mut results = Vec::new();
        
        // Build all packages
        let mut build_infos = Vec::new();
        for package in &packages {
            let build_info = CargoApi::build_package(
                package,
                self.manifest_path.as_deref(),
                release,
                self.target.as_deref(),
            )?;
            
            build_infos.push(SizeResult {
                package_name: build_info.package_name,
                binary_name: build_info.binary_name,
                size: build_info.size,
                size_formatted: self.format_size(build_info.size),
                build_type: build_info.build_type,
                target: build_info.target,
                timestamp: build_info.timestamp,
            });
        }
        
        // Compare each package with the baseline (first package or specified one)
        let baseline_package = if let Some(baseline_name) = baseline {
            build_infos.iter()
                .find(|info| info.package_name == baseline_name)
                .ok_or_else(|| anyhow::anyhow!("Baseline package '{}' not found", baseline_name))?
        } else {
            &build_infos[0]
        };
        
        for current in &build_infos {
            if current.package_name != baseline_package.package_name {
                let size_difference = current.size as i64 - baseline_package.size as i64;
                let percentage_change = if baseline_package.size > 0 {
                    (size_difference as f64 / baseline_package.size as f64) * 100.0
                } else {
                    0.0
                };
                
                results.push(ComparisonResult {
                    baseline: baseline_package.clone(),
                    current: current.clone(),
                    size_difference,
                    size_difference_formatted: self.format_size_difference(size_difference),
                    percentage_change,
                });
            }
        }
        
        Ok(results)
    }
    
    pub async fn get_size_history(
        &self,
        package_name: Option<&str>,
        _limit: usize,
    ) -> Result<Vec<HistoryEntry>> {
        // This is a simplified implementation
        // In a real-world scenario, you'd integrate with git to get historical data
        // or maintain a database of build sizes
        
        let package = if let Some(name) = package_name {
            name.to_string()
        } else {
            let packages = CargoApi::get_package_list(self.manifest_path.as_deref())?;
            packages.into_iter().next()
                .ok_or_else(|| anyhow::anyhow!("No packages found"))?
        };
        
        // For now, just return current size as a single history entry
        let current_size = self.check_size(Some(&package), true).await?;
        
        if let Some(size_result) = current_size.into_iter().next() {
            Ok(vec![HistoryEntry {
                size: size_result,
                commit_hash: None,
                commit_message: None,
            }])
        } else {
            Ok(vec![])
        }
    }
    
    fn format_size(&self, size: u64) -> String {
        const UNITS: &[&str] = &["B", "KB", "MB", "GB"];
        let mut size = size as f64;
        let mut unit_index = 0;
        
        while size >= 1024.0 && unit_index < UNITS.len() - 1 {
            size /= 1024.0;
            unit_index += 1;
        }
        
        if unit_index == 0 {
            format!("{} {}", size as u64, UNITS[unit_index])
        } else {
            format!("{:.2} {}", size, UNITS[unit_index])
        }
    }
    
    fn format_size_difference(&self, difference: i64) -> String {
        let sign = if difference >= 0 { "+" } else { "" };
        let abs_difference = difference.abs() as u64;
        format!("{}{}", sign, self.format_size(abs_difference))
    }
}
