use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "cargo-size")]
#[command(about = "Tool to check and compare binary sizes of Rust projects")]
#[command(version)]
pub struct Cli {
    /// Output format (table, json, csv)
    #[arg(short, long, default_value = "table")]
    pub output_format: String,
    
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Check the size of a package
    Check {
        /// Package name to check (defaults to current package)
        #[arg(short, long)]
        package: Option<String>,
        
        /// Path to Cargo.toml
        #[arg(short, long)]
        manifest_path: Option<String>,
        
        /// Check release build instead of debug
        #[arg(long)]
        release: bool,
        
        /// Target triple to build for
        #[arg(long)]
        target: Option<String>,
    },
    
    /// Compare sizes between packages or builds
    Compare {
        /// Package names to compare
        #[arg(short, long, num_args = 1..)]
        packages: Vec<String>,
        
        /// Path to Cargo.toml
        #[arg(short, long)]
        manifest_path: Option<String>,
        
        /// Compare release builds instead of debug
        #[arg(long)]
        release: bool,
        
        /// Target triple to build for
        #[arg(long)]
        target: Option<String>,
        
        /// Use a specific build as baseline for comparison
        #[arg(long)]
        baseline: Option<String>,
    },
    
    /// Show size history for a package
    History {
        /// Package name to check history for
        #[arg(short, long)]
        package: Option<String>,
        
        /// Path to Cargo.toml
        #[arg(short, long)]
        manifest_path: Option<String>,
        
        /// Target triple to build for
        #[arg(long)]
        target: Option<String>,
        
        /// Limit number of history entries
        #[arg(short, long, default_value = "10")]
        limit: usize,
    },
}
