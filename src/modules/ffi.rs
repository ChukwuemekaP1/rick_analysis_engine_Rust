#![allow(clippy::all)]
use crate::modules::input::{load_text, Document};
use crate::modules::risk::{aggregate, RiskScore};
use crate::modules::rules::{evaluate_all, load_rules};
use napi::bindgen_prelude::*;
use napi_derive::napi;
use std::collections::HashMap;

#[napi]
pub fn score_document_path(path: String) -> Result<String> {
    let doc = load_text(&path).map_err(|e| Error::from_reason(e.to_string()))?;
    let rules = load_rules();
    let rule_scores = evaluate_all(&doc, &rules);

    // For FFI simple scoring, we might assume no spatial/stats context yet
    let risk_score = aggregate(&doc, rule_scores, 0.0, 0.0);

    serde_json::to_string(&risk_score).map_err(|e| Error::from_reason(e.to_string()))
}
