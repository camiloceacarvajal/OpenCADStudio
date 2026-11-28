#![cfg(not(target_arch = "wasm32"))]

use document::entities::{LwPolyline, LwVertex};
use document::types::Vector2;
use document::{Document, EntityType};
use std::path::Path;

#[test]
fn generate_chile_central_regular_polygon_30_vertices() {
    let mut doc = Document::new();
    OpenCADStudio::io::linetypes::populate_document(&mut doc);

    // Coordenadas en Chile Central (Zona UTM 19S, área de Santiago / Región Metropolitana)
    let center_x = 348000.0; // Easting (metros)
    let center_y = 6298000.0; // Northing (metros)
    let radius = 100.0; // Radio de 100m (ideal para escala 1:2000)
    let num_vertices = 30;

    let mut pl = LwPolyline::new();
    pl.is_closed = true;
    pl.vertices = (0..num_vertices)
        .map(|i| {
            let angle = 2.0 * std::f64::consts::PI * (i as f64) / (num_vertices as f64);
            let x = center_x + radius * angle.cos();
            let y = center_y + radius * angle.sin();
            LwVertex::new(Vector2::new(x, y))
        })
        .collect();

    doc.add_entity(EntityType::LwPolyline(pl)).unwrap();

    let output_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("poligono_30_chile_central.dwg");
    OpenCADStudio::io::save_as_version(&doc, &output_path, document::DxfVersion::AC1032)
        .expect("failed to save DWG file");

    assert!(output_path.exists(), "DWG file must be generated");
}
