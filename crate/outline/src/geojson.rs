use crate::error::Error;
use crate::feature::Feature;
use serde::Deserialize;
use serde_json::{Map, Value};

const MISSING_CODE: &str = "-99";

#[derive(Deserialize)]
struct Collection {
	features: Vec<Value>,
}

#[derive(Deserialize)]
struct RawFeature {
	geometry: Geometry,
	properties: Map<String, Value>,
}

#[derive(Deserialize)]
struct Property {
	#[serde(rename = "adm0_a3")]
	admin_alpha_3: String,
	#[serde(rename = "iso_a3")]
	iso_alpha_3: String,
	name: String,
}

#[derive(Deserialize)]
#[serde(tag = "type", content = "coordinates")]
enum Geometry {
	MultiPolygon(Vec<Vec<Vec<(f64, f64)>>>),
	Polygon(Vec<Vec<(f64, f64)>>),
}

pub fn parse_feature_list(json: &str) -> Result<Vec<Feature>, Error> {
	let collection: Collection =
		serde_json::from_str(json).map_err(|error| Error::Decode(error.to_string()))?;
	Ok(collection
		.features
		.into_iter()
		.filter_map(feature_from_value)
		.collect())
}

fn feature_from_value(value: Value) -> Option<Feature> {
	let raw: RawFeature = serde_json::from_value(value).ok()?;
	let property: Property = serde_json::from_value(lowercase_key(raw.properties)).ok()?;
	Some(Feature {
		alpha_3: if property.iso_alpha_3 == MISSING_CODE {
			property.admin_alpha_3
		} else {
			property.iso_alpha_3
		},
		name: property.name,
		polygon_list: match raw.geometry {
			Geometry::MultiPolygon(polygon_list) => polygon_list.into_iter().flatten().collect(),
			Geometry::Polygon(ring_list) => ring_list,
		},
	})
}

fn lowercase_key(property_map: Map<String, Value>) -> Value {
	Value::Object(
		property_map
			.into_iter()
			.map(|(key, value)| (key.to_ascii_lowercase(), value))
			.collect(),
	)
}
