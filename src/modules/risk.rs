use crate::modules::input::Document;
use std::collections::HashMap;
use tracing::{info, instrument};

#[derive(Debug, Clone, serde::Serialize)]
pub struct RiskScore {
    pub total_score: f32,
    pub per_rule: HashMap<String, f32>,
    pub spatial_score: f32,
    pub anomaly_score: f32,
}

#[instrument(skip(doc, rule_scores))]
pub fn aggregate(
    doc: &Document,
    rule_scores: HashMap<String, f32>,
    spatial_score: f32,
    anomaly_score: f32,
) -> RiskScore {
    let mut total = 0.0;

    // Sum rule scores
    for score in rule_scores.values() {
        total += score;
    }

    // Add spatial score (weight 50.0)
    let weighted_spatial = spatial_score * 50.0;
    total += weighted_spatial;

    // Add anomaly score (weight 100.0 if outlier)
    // Assuming anomaly_score is 1.0 (outlier) or 0.0 (normal)
    let weighted_anomaly = anomaly_score * 100.0;
    total += weighted_anomaly;

    info!("Risk aggregation for {}: total_score={}", doc.id, total);

    RiskScore {
        total_score: total,
        per_rule: rule_scores,
        spatial_score: weighted_spatial,
        anomaly_score: weighted_anomaly,
    }
}
