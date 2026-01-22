use tracing::instrument;

#[instrument(skip(values))]
pub fn calculate_z_score(values: &Vec<f64>) -> Vec<f64> {
    if values.is_empty() {
        return vec![];
    }

    let n = values.len() as f64;
    let mean: f64 = values.iter().sum::<f64>() / n;
    let variance: f64 = values.iter().map(|&x| (x - mean).powi(2)).sum::<f64>() / n;
    let std_dev = variance.sqrt();

    if std_dev == 0.0 {
        return vec![0.0; values.len()];
    }

    values.iter().map(|&x| (x - mean) / std_dev).collect()
}

#[instrument(skip(values))]
pub fn detect_outliers(values: &Vec<f64>) -> Vec<bool> {
    let z_scores = calculate_z_score(values);
    z_scores.iter().map(|&z| z.abs() > 3.0).collect()
}
