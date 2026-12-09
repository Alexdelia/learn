use crate::error::Error;

#[test]
fn decode_display_names_geojson() {
	assert_eq!(Error::Decode("bad".to_owned()).to_string(), "geojson: bad");
}
