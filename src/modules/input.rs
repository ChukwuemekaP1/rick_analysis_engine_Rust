use anyhow::{Context, Result};
use geo::Geometry;
use geojson::GeoJson;
use pdf_extract::extract_text;
use std::collections::HashMap;
use std::convert::TryInto;
use std::fs;
use std::path::Path;
use tracing::{info, instrument, warn};

#[derive(Debug, Clone)]
pub struct Document {
    pub id: String,
    pub text: String,
    pub geo: Option<Geometry<f64>>,
    pub metadata: HashMap<String, String>,
}

#[instrument]
pub fn load_text(file_path: &str) -> Result<Document> {
    info!("Loading text file: {}", file_path);
    let text = fs::read_to_string(file_path).context("Failed to read text file")?;
    let id = Path::new(file_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string();

    Ok(Document {
        id,
        text,
        geo: None,
        metadata: HashMap::new(),
    })
}

#[instrument]
pub fn load_pdf(file_path: &str) -> Result<Document> {
    info!("Loading PDF file: {}", file_path);
    let text = extract_text(file_path).context("Failed to extract text from PDF")?;
    let id = Path::new(file_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string();

    Ok(Document {
        id,
        text,
        geo: None,
        metadata: HashMap::new(),
    })
}

#[instrument]
pub fn load_geojson(file_path: &str) -> Result<Document> {
    info!("Loading GeoJSON file: {}", file_path);
    let content = fs::read_to_string(file_path).context("Failed to read GeoJSON file")?;
    let geojson = content
        .parse::<GeoJson>()
        .context("Failed to parse GeoJSON")?;

    let (geo, text) = match geojson {
        GeoJson::Feature(feature) => {
            let geometry: Option<Geometry<f64>> =
                feature.geometry.map(|g| g.try_into().ok()).flatten();
            let text = feature
                .properties
                .map(|p| format!("{:?}", p))
                .unwrap_or_default();
            (geometry, text)
        }
        GeoJson::Geometry(geometry) => {
            let geometry: Option<Geometry<f64>> = geometry.try_into().ok();
            (geometry, String::new())
        }
        _ => {
            warn!("Unsupported GeoJSON type");
            (None, String::new())
        }
    };

    let id = Path::new(file_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string();

    Ok(Document {
        id,
        text,
        geo,
        metadata: HashMap::new(),
    })
}
