use crate::error::Error;
use crate::feature::Feature;
use crate::geojson::parse_feature_list;

const FIJI_EAST: [(f64, f64); 4] = [
	(177.0, -17.0),
	(178.0, -17.0),
	(178.0, -18.0),
	(177.0, -17.0),
];
const FIJI_WEST: [(f64, f64); 4] = [
	(-180.0, -16.0),
	(-179.0, -16.0),
	(-179.0, -17.0),
	(-180.0, -16.0),
];
const FIJI_LAGOON: [(f64, f64); 4] = [
	(-179.5, -16.2),
	(-179.4, -16.2),
	(-179.4, -16.3),
	(-179.5, -16.2),
];
const KOSOVO: [(f64, f64); 4] = [(20.0, 42.0), (21.0, 42.0), (21.0, 43.0), (20.0, 42.0)];

const MULTIPOLYGON: &str = r#"{
	"type": "FeatureCollection",
	"features": [{
		"type": "Feature",
		"properties": {"ADM0_A3": "FJI", "ISO_A3": "FJI", "NAME": "Fiji", "POP_EST": 900000},
		"geometry": {"type": "MultiPolygon", "coordinates": [
			[[[177, -17], [178, -17], [178, -18], [177, -17]]],
			[[[-180, -16], [-179, -16], [-179, -17], [-180, -16]], [[-179.5, -16.2], [-179.4, -16.2], [-179.4, -16.3], [-179.5, -16.2]]]
		]}
	}]
}"#;

const POLYGON: &str = r#"{
	"type": "FeatureCollection",
	"features": [{
		"type": "Feature",
		"properties": {"ADM0_A3": "KOS", "ISO_A3": "-99", "NAME": "Kosovo"},
		"geometry": {"type": "Polygon", "coordinates": [[[20, 42], [21, 42], [21, 43], [20, 42]]]}
	}]
}"#;

#[test]
fn parses_multipolygon() {
	let feature_list = parse_feature_list(MULTIPOLYGON).unwrap();

	assert_eq!(
		feature_list,
		[Feature {
			alpha_3: "FJI".to_owned(),
			name: "Fiji".to_owned(),
			polygon_list: vec![FIJI_EAST.to_vec(), FIJI_WEST.to_vec(), FIJI_LAGOON.to_vec()],
		}]
	);
}

#[test]
fn parses_polygon() {
	let feature_list = parse_feature_list(POLYGON).unwrap();

	assert_eq!(feature_list[0].polygon_list, [KOSOVO.to_vec()]);
}

#[test]
fn missing_iso_alpha_3_falls_back_to_admin_alpha_3() {
	let feature_list = parse_feature_list(POLYGON).unwrap();

	assert_eq!(feature_list[0].alpha_3, "KOS");
}

fn alpha_3_list(json: &str) -> Vec<String> {
	parse_feature_list(json)
		.unwrap()
		.into_iter()
		.map(|feature| feature.alpha_3)
		.collect()
}

#[test]
fn unknown_geometry_skipped() {
	let json = r#"{"features": [
		{"properties": {"ADM0_A3": "PNT", "ISO_A3": "PNT", "NAME": "Point"}, "geometry": {"type": "Point", "coordinates": [0, 0]}},
		{"properties": {"ADM0_A3": "KOS", "ISO_A3": "KOS", "NAME": "Kosovo"}, "geometry": {"type": "Polygon", "coordinates": []}}
	]}"#;

	assert_eq!(alpha_3_list(json), ["KOS"]);
}

#[test]
fn null_geometry_skipped() {
	let json = r#"{"features": [
		{"properties": {"ADM0_A3": "NUL", "ISO_A3": "NUL", "NAME": "Null"}, "geometry": null},
		{"properties": {"ADM0_A3": "KOS", "ISO_A3": "KOS", "NAME": "Kosovo"}, "geometry": {"type": "Polygon", "coordinates": []}}
	]}"#;

	assert_eq!(alpha_3_list(json), ["KOS"]);
}

#[test]
fn missing_property_skipped() {
	let json = r#"{"features": [
		{"properties": {"ADM0_A3": "ANO", "ISO_A3": "ANO", "NAME": null}, "geometry": {"type": "Polygon", "coordinates": []}},
		{"properties": {"ADM0_A3": "KOS", "ISO_A3": "KOS", "NAME": "Kosovo"}, "geometry": {"type": "Polygon", "coordinates": []}}
	]}"#;

	assert_eq!(alpha_3_list(json), ["KOS"]);
}

#[test]
fn lowercase_property_read() {
	let json = r#"{"features": [
		{"properties": {"adm0_a3": "KOS", "iso_a3": "-99", "name": "Kosovo"}, "geometry": {"type": "Polygon", "coordinates": []}}
	]}"#;

	assert_eq!(parse_feature_list(json).unwrap()[0].name, "Kosovo");
	assert_eq!(alpha_3_list(json), ["KOS"]);
}

#[test]
fn malformed_json_is_decode_error() {
	assert!(matches!(
		parse_feature_list(r#"{"features": [}"#),
		Err(Error::Decode(_))
	));
}
