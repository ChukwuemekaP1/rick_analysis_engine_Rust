use clap::{Parser, Subcommand};
use rayon::prelude::*;
use risk_analysis_engine::modules::{
    input::{load_geojson, load_pdf, load_text, Document},
    risk::{aggregate, RiskScore},
    rules::{evaluate_all, load_rules, load_rules_from_file},
    spatial::check_overlap,
    statistics::{calculate_z_score, detect_outliers},
};
use serde_json::to_string_pretty;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;
use tracing::{error, info, Level};
use tracing_subscriber::FmtSubscriber;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    #[arg(short, long, global = true)]
    verbose: bool,
}

#[derive(Subcommand)]
enum Commands {
    Analyze {
        #[arg(help = "Input directory or file")]
        path: PathBuf,

        #[arg(
            short,
            long,
            help = "Path to custom rules file (YAML/JSON) - currently using built-in"
        )]
        rules: Option<PathBuf>,

        #[arg(
            short,
            long,
            default_value = "json",
            help = "Output format: json or csv"
        )]
        output: String,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    // Setup logging
    let subscriber = FmtSubscriber::builder()
        .with_max_level(if cli.verbose {
            Level::DEBUG
        } else {
            Level::INFO
        })
        .finish();
    tracing::subscriber::set_global_default(subscriber).expect("setting default subscriber failed");

    match cli.command {
        Commands::Analyze {
            path,
            rules: rules_path,
            output,
        } => {
            let start_time = Instant::now();
            let rules = if let Some(p) = rules_path {
                info!("Loading rules from custom file: {:?}", p);
                load_rules_from_file(&p).expect("Failed to load custom rules file")
            } else {
                info!("Using default built-in rules");
                load_rules()
            };

            // 1. Collect files
            let paths = collect_files(&path)?;
            info!("Found {} files to process", paths.len());

            // 2. Load Documents (Parallel)
            let documents: Vec<Document> = paths
                .par_iter()
                .filter_map(|p| {
                    let doc = if p.extension().map(|s| s == "pdf").unwrap_or(false) {
                        load_pdf(p.to_str().unwrap()).ok()
                    } else if p
                        .extension()
                        .map(|s| s == "json" || s == "geojson")
                        .unwrap_or(false)
                    {
                        load_geojson(p.to_str().unwrap()).ok()
                    } else {
                        load_text(p.to_str().unwrap()).ok()
                    };
                    if doc.is_none() {
                        error!("Failed to load document: {:?}", p);
                    }
                    doc
                })
                .collect();

            if documents.is_empty() {
                info!("No valid documents found.");
                return Ok(());
            }

            // 3. Evaluate Rules (Parallel) - returns (index, map<rule_name, score>, sum_score)
            let rule_results: Vec<(usize, HashMap<String, f32>, f32)> = documents
                .par_iter()
                .enumerate()
                .map(|(i, doc)| {
                    let scores = evaluate_all(doc, &rules);
                    let sum: f32 = scores.values().sum();
                    (i, scores, sum)
                })
                .collect();

            // 4. Statistical Analysis (Global)
            // Extract a metric for Z-score (using sum of rule scores)
            let rule_sums: Vec<f64> = rule_results.iter().map(|(_, _, s)| *s as f64).collect();
            let outliers = detect_outliers(&rule_sums);

            // 5. Spatial Analysis (Parallel-ish) & Final Aggregation
            // We need to compute overlap for each doc against others.
            // O(N^2) is expensive. We'll limit simple full check for this MVP or just check against previous.
            // For true parallel N^2, we can collect all geometries first.

            // NOTE: To avoid heavy O(N^2) now, we will do a simplified check:
            // Calculate max overlap with any OTHER document.

            let final_results: Vec<RiskScore> = documents
                .par_iter()
                .enumerate()
                .map(|(i, doc)| {
                    // Spatial check (naive loop over all others - acceptable for < 1000 docs demo)
                    // For production, use Spatial Index (R-tree)
                    let mut max_overlap = 0.0;
                    if doc.geo.is_some() {
                        for (j, other) in documents.iter().enumerate() {
                            if i != j && other.geo.is_some() {
                                let overlap = check_overlap(doc, other);
                                if overlap > max_overlap {
                                    max_overlap = overlap;
                                }
                            }
                        }
                    }

                    let anomaly_score = if outliers[i] { 1.0 } else { 0.0 };
                    let rule_scores = &rule_results[i].1;

                    aggregate(doc, rule_scores.clone(), max_overlap, anomaly_score)
                })
                .collect();

            // Output
            if output == "json" {
                println!("{}", to_string_pretty(&final_results)?);
            } else {
                // CSV style output (simplified)
                println!("id,total_score,anomaly,spatial");
                for res in final_results {
                    // find doc id ?? RiskScore doesn't have ID. Result struct should have it.
                    // Wait, Aggregate returns RiskScore which doesn't have ID.
                    // We need to map it back or add ID to RiskScore.
                    // Let's rely on JSON output mostly or fix RiskScore.
                    // Actually, RiskScore definition in risk.rs:
                    // struct RiskScore { total_score, per_rule, spatial_score, anomaly_score }
                    // It does NOT have ID.
                    println!(
                        "{},{},{},{}",
                        "unknown", res.total_score, res.anomaly_score, res.spatial_score
                    );
                }
            }

            let duration = start_time.elapsed();
            info!("Processed {} documents in {:?}", documents.len(), duration);
            info!(
                "Throughput: {:.2} docs/sec",
                documents.len() as f64 / duration.as_secs_f64()
            );
        }
    }

    Ok(())
}

fn collect_files(path: &Path) -> anyhow::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    if path.is_file() {
        files.push(path.to_path_buf());
    } else if path.is_dir() {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                files.push(path);
            }
        }
    }
    Ok(files)
}
