//! # cargo-size
//! 
//! A tool to check and compare binary sizes of Rust projects.
//! 
//! This crate provides functionality to:
//! - Check binary sizes for individual packages or entire workspaces
//! - Compare sizes between different packages, builds, or versions
//! - View size history and trends over time
//! - Output results in multiple formats (table, JSON, CSV)
//! 
//! ## Usage
//! 
//! ```bash
//! cargo size check --release
//! cargo size compare --packages package1 package2
//! cargo size history --limit 20
//! ```

use clap::Parser;
use anyhow::Result;

mod cli;
mod cargo_api;
mod size_analyzer;
mod output;

use cli::Cli;
use cli::Commands;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Check { package, manifest_path, release, target } => {
            let analyzer = size_analyzer::SizeAnalyzer::new(manifest_path, target)?;
            let results = analyzer.check_size(package.as_deref(), release).await?;
            
            output::print_results(&results, &cli.output_format)?;
        }
        
        Commands::Compare { 
            packages, 
            manifest_path, 
            release, 
            target,
            baseline 
        } => {
            let analyzer = size_analyzer::SizeAnalyzer::new(manifest_path, target)?;
            let results = analyzer.compare_sizes(packages, release, baseline.as_deref()).await?;
            
            output::print_comparison(&results, &cli.output_format)?;
        }
        
        Commands::History { 
            package, 
            manifest_path, 
            target,
            limit 
        } => {
            let analyzer = size_analyzer::SizeAnalyzer::new(manifest_path, target)?;
            let results = analyzer.get_size_history(package.as_deref(), limit).await?;
            
            output::print_history(&results, &cli.output_format)?;
        }
    }
    
    Ok(())
}
