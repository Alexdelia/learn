use png::ColorType;

use crate::compressed_png::compressed_png;
use crate::error::Error;

#[test]
fn short_data_is_error() {
	let encoded = compressed_png(2, 2, &[0; 3], &|encoder| {
		encoder.set_color(ColorType::Grayscale);
	});

	assert!(matches!(encoded, Err(Error::Image(_))));
}

#[test]
fn missing_frame_is_error() {
	let encoded = compressed_png(1, 1, &[0], &|encoder| {
		encoder.set_color(ColorType::Grayscale);
		encoder.set_animated(2, 0).unwrap();
		encoder.validate_sequence(true);
	});

	assert!(matches!(encoded, Err(Error::Image(_))));
}
