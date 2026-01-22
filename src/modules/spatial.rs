use crate::modules::input::Document;
use geo::{Area, Intersects};
use tracing::{info, instrument};

#[instrument(skip(doc1, doc2))]
pub fn check_overlap(doc1: &Document, doc2: &Document) -> f32 {
    let geo1 = match &doc1.geo {
        Some(g) => g,
        None => return 0.0,
    };
    let geo2 = match &doc2.geo {
        Some(g) => g,
        None => return 0.0,
    };

    if geo1.intersects(geo2) {
        info!(
            "Spatial overlap detected between {} and {}",
            doc1.id, doc2.id
        );
        // Simple binary overlap for now (100% risk if overlaps),
        // can be refined to calculate percentage intersection area if needed.
        // For 'percentage overlap', we'd need to cast to polygons and compute intersection area.
        // Since generic Geometry intersection area is complex, we return 1.0 (100%) for intersection.
        1.0
    } else {
        0.0
    }
}
