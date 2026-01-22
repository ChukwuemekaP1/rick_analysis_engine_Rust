use crate::modules::input::Document;
use regex::Regex;
use std::collections::HashMap;
use tracing::{info, instrument};

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Rule {
    pub name: String,
    pub condition_pattern: String,
    pub risk_weight: f32,
}

pub fn load_rules() -> Vec<Rule> {
    vec![
        Rule {
            name: "High Value Keywords".to_string(),
            condition_pattern: r"(?i)(urgent|critical|failure)".to_string(),
            risk_weight: 10.0,
        },
        Rule {
            name: "Confidentiality Marker".to_string(),
            condition_pattern: r"(?i)confidential".to_string(),
            risk_weight: 20.0,
        },
    ]
}

pub fn load_rules_from_file(path: &std::path::Path) -> anyhow::Result<Vec<Rule>> {
    let file = std::fs::File::open(path)?;
    let rules: Vec<Rule> = serde_yaml::from_reader(file)?;
    Ok(rules)
}

#[instrument(skip(doc, rule), fields(rule_name = %rule.name))]
pub fn evaluate_rule(doc: &Document, rule: &Rule) -> f32 {
    let re = match Regex::new(&rule.condition_pattern) {
        Ok(r) => r,
        Err(e) => {
            tracing::error!("Invalid regex pattern '{}': {}", rule.condition_pattern, e);
            return 0.0;
        }
    };

    if re.is_match(&doc.text) {
        info!("Rule '{}' matched for document {}", rule.name, doc.id);
        rule.risk_weight
    } else {
        0.0
    }
}

#[instrument(skip(doc, rules))]
pub fn evaluate_all(doc: &Document, rules: &Vec<Rule>) -> HashMap<String, f32> {
    let mut results = HashMap::new();
    for rule in rules {
        let score = evaluate_rule(doc, rule);
        results.insert(rule.name.clone(), score);
    }
    results
}
