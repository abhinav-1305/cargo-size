//! Output formatting module.
//! 
//! This module provides functionality to format and display results in different output formats
//! including tables, JSON, and CSV.

use anyhow::Result;
use comfy_table::{Cell, Table};
use serde_json;
use crate::size_analyzer::{SizeResult, ComparisonResult, HistoryEntry};

pub fn print_results(results: &[SizeResult], format: &str) -> Result<()> {
    match format {
        "json" => print_json_results(results),
        "csv" => print_csv_results(results),
        _ => print_table_results(results),
    }
}

pub fn print_comparison(results: &[ComparisonResult], format: &str) -> Result<()> {
    match format {
        "json" => print_json_comparison(results),
        "csv" => print_csv_comparison(results),
        _ => print_table_comparison(results),
    }
}

pub fn print_history(results: &[HistoryEntry], format: &str) -> Result<()> {
    match format {
        "json" => print_json_history(results),
        "csv" => print_csv_history(results),
        _ => print_table_history(results),
    }
}

fn print_table_results(results: &[SizeResult]) -> Result<()> {
    let mut table = Table::new();
    table.set_header(vec![
        "Package", "Binary", "Size", "Build Type", "Target", "Timestamp"
    ]);
    
    for result in results {
        table.add_row(vec![
            Cell::new(&result.package_name),
            Cell::new(&result.binary_name),
            Cell::new(&result.size_formatted),
            Cell::new(&result.build_type),
            Cell::new(&result.target),
            Cell::new(&result.timestamp.format("%Y-%m-%d %H:%M:%S UTC")),
        ]);
    }
    
    println!("{}", table);
    Ok(())
}

fn print_table_comparison(results: &[ComparisonResult]) -> Result<()> {
    let mut table = Table::new();
    table.set_header(vec![
        "Package", "Size", "vs Baseline", "Difference", "Change %", "Build Type"
    ]);
    
    for result in results {
        let change_color = if result.percentage_change > 0.0 {
            "🔴" // Red for increase
        } else if result.percentage_change < 0.0 {
            "🟢" // Green for decrease
        } else {
            "⚪" // White for no change
        };
        
        table.add_row(vec![
            Cell::new(&result.current.package_name),
            Cell::new(&result.current.size_formatted),
            Cell::new(&result.baseline.size_formatted),
            Cell::new(&result.size_difference_formatted),
            Cell::new(&format!("{}{:.2}%", change_color, result.percentage_change)),
            Cell::new(&result.current.build_type),
        ]);
    }
    
    println!("{}", table);
    Ok(())
}

fn print_table_history(results: &[HistoryEntry]) -> Result<()> {
    let mut table = Table::new();
    table.set_header(vec![
        "Timestamp", "Package", "Binary", "Size", "Build Type", "Commit"
    ]);
    
    for entry in results {
        let commit_info = if let (Some(hash), Some(message)) = (&entry.commit_hash, &entry.commit_message) {
            format!("{}: {}", &hash[..8], message)
        } else {
            "N/A".to_string()
        };
        
        table.add_row(vec![
            Cell::new(&entry.size.timestamp.format("%Y-%m-%d %H:%M:%S UTC")),
            Cell::new(&entry.size.package_name),
            Cell::new(&entry.size.binary_name),
            Cell::new(&entry.size.size_formatted),
            Cell::new(&entry.size.build_type),
            Cell::new(&commit_info),
        ]);
    }
    
    println!("{}", table);
    Ok(())
}

fn print_json_results(results: &[SizeResult]) -> Result<()> {
    let json = serde_json::to_string_pretty(results)?;
    println!("{}", json);
    Ok(())
}

fn print_json_comparison(results: &[ComparisonResult]) -> Result<()> {
    let json = serde_json::to_string_pretty(results)?;
    println!("{}", json);
    Ok(())
}

fn print_json_history(results: &[HistoryEntry]) -> Result<()> {
    let json = serde_json::to_string_pretty(results)?;
    println!("{}", json);
    Ok(())
}

fn print_csv_results(results: &[SizeResult]) -> Result<()> {
    println!("Package,Binary,Size,Build Type,Target,Timestamp");
    for result in results {
        println!(
            "{},{},{},{},{},{}",
            result.package_name,
            result.binary_name,
            result.size_formatted,
            result.build_type,
            result.target,
            result.timestamp.format("%Y-%m-%d %H:%M:%S UTC")
        );
    }
    Ok(())
}

fn print_csv_comparison(results: &[ComparisonResult]) -> Result<()> {
    println!("Package,Size,Baseline Size,Difference,Change %,Build Type");
    for result in results {
        println!(
            "{},{},{},{},{:.2}%,{}",
            result.current.package_name,
            result.current.size_formatted,
            result.baseline.size_formatted,
            result.size_difference_formatted,
            result.percentage_change,
            result.current.build_type
        );
    }
    Ok(())
}

fn print_csv_history(results: &[HistoryEntry]) -> Result<()> {
    println!("Timestamp,Package,Binary,Size,Build Type,Commit Hash,Commit Message");
    for entry in results {
        let commit_hash = entry.commit_hash.as_deref().unwrap_or("N/A");
        let commit_message = entry.commit_message.as_deref().unwrap_or("N/A");
        
        println!(
            "{},{},{},{},{},{},{}",
            entry.size.timestamp.format("%Y-%m-%d %H:%M:%S UTC"),
            entry.size.package_name,
            entry.size.binary_name,
            entry.size.size_formatted,
            entry.size.build_type,
            commit_hash,
            commit_message
        );
    }
    Ok(())
}
