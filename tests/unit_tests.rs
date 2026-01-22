use geo::{point, Rect};
use risk_analysis_engine::modules::input::Document;
use risk_analysis_engine::modules::rules::{evaluate_rule, Rule};
use risk_analysis_engine::modules::spatial::check_overlap;
use risk_analysis_engine::modules::statistics::{calculate_z_score, detect_outliers};
use std::collections::HashMap;

#[test]
fn test_rule_evaluation() {
    let doc = Document {
        id: "test1".to_string(),
        text: "This is a critical failure".to_string(),
        geo: None,
        metadata: HashMap::new(),
    };
    let rule = Rule {
        name: "Critical".to_string(),
        condition_pattern: "critical".to_string(),
        risk_weight: 10.0,
    };
    assert_eq!(evaluate_rule(&doc, &rule), 10.0);
}

#[test]
fn test_spatial_overlap() {
    // Create two overlapping rectangles
    let rect1 = Rect::new(point!(x: 0.0, y: 0.0), point!(x: 10.0, y: 10.0));
    let rect2 = Rect::new(point!(x: 5.0, y: 5.0), point!(x: 15.0, y: 15.0));

    let doc1 = Document {
        id: "d1".to_string(),
        text: "".to_string(),
        geo: Some(geo::Geometry::Rect(rect1)),
        metadata: HashMap::new(),
    };
    let doc2 = Document {
        id: "d2".to_string(),
        text: "".to_string(),
        geo: Some(geo::Geometry::Rect(rect2)),
        metadata: HashMap::new(),
    };

    assert!(check_overlap(&doc1, &doc2) > 0.0);
}

#[test]
fn test_statistics_outliers() {
    let values = vec![10.0, 10.0, 10.0, 10.0, 100.0]; // 100 is clearly outlier
    let outliers = detect_outliers(&values);
    // idx 4 should be true
    assert!(outliers[4]);
    assert!(!outliers[0]);
}

#[test]
fn test_z_score() {
    let values = vec![2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0];
    let z = calculate_z_score(&values);
    assert_eq!(z.len(), values.len());
}
