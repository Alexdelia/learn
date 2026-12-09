use crate::feature::Feature;
use crate::outline_svg::outline_svg;

const FIJI_EAST: [(f64, f64); 4] = [
	(178.0, -17.0),
	(179.0, -17.0),
	(179.0, -18.0),
	(178.0, -17.0),
];
const FIJI_WEST: [(f64, f64); 4] = [
	(-180.0, -16.0),
	(-179.0, -16.0),
	(-179.0, -17.0),
	(-180.0, -16.0),
];

const MAIN_LAND: [(f64, f64); 5] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)];
const FAR_ISLET: [(f64, f64); 5] = [
	(5.0, 0.0),
	(5.05, 0.0),
	(5.05, 0.05),
	(5.0, 0.05),
	(5.0, 0.0),
];
const NEAR_SPECK: [(f64, f64); 5] = [
	(1.5, 0.0),
	(1.501, 0.0),
	(1.501, 0.001),
	(1.5, 0.001),
	(1.5, 0.0),
];
const THIN_STRIP: [(f64, f64); 5] = [(0.0, 0.0), (10.0, 0.0), (10.0, 0.5), (0.0, 0.5), (0.0, 0.0)];
const SQUARE_VIEW_BOX: &str = r#"viewBox="-0.3 -0.3 200.6 200.6""#;

fn fiji() -> Feature {
	Feature {
		alpha_3: "FJI".to_owned(),
		name: "Fiji".to_owned(),
		polygon_list: vec![FIJI_EAST.to_vec(), FIJI_WEST.to_vec()],
	}
}

#[test]
fn outline_spans_antimeridian_without_stretch() {
	let svg = outline_svg(&fiji()).unwrap();

	assert!(svg.contains(r#"viewBox="-0.3 -0.3 200.6 140.0""#), "{svg}");
	assert_eq!(svg.matches("<path").count(), 1);
	assert_eq!(svg.matches('Z').count(), 2);
}

#[test]
fn feature_without_ring_has_no_outline() {
	let feature = Feature {
		polygon_list: Vec::new(),
		..fiji()
	};

	assert_eq!(outline_svg(&feature), None);
}

#[test]
fn thin_strip_has_no_outline() {
	let feature = Feature {
		polygon_list: vec![THIN_STRIP.to_vec()],
		..fiji()
	};

	assert_eq!(outline_svg(&feature), None);
}

#[test]
fn far_small_island_dropped() {
	let svg = outline_svg(&Feature {
		polygon_list: vec![MAIN_LAND.to_vec(), FAR_ISLET.to_vec()],
		..fiji()
	})
	.unwrap();

	assert!(svg.contains(SQUARE_VIEW_BOX), "{svg}");
	assert_eq!(svg.matches('Z').count(), 1);
}

#[test]
fn dropped_speck_does_not_widen_frame() {
	let svg = outline_svg(&Feature {
		polygon_list: vec![MAIN_LAND.to_vec(), NEAR_SPECK.to_vec()],
		..fiji()
	})
	.unwrap();

	assert!(svg.contains(SQUARE_VIEW_BOX), "{svg}");
}
