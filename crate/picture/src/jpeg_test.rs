use crate::bitmap::Bitmap;
use crate::error::Error;
use crate::jpeg::jpeg;

fn flat(width: u32, alpha: u8) -> Bitmap {
	Bitmap {
		width,
		height: 1,
		rgba: [200, 30, 40, alpha].repeat(usize::try_from(width).unwrap()),
	}
}

#[test]
fn opaque_encodes() {
	let encoded = jpeg(&flat(16, 255)).unwrap().unwrap();

	assert_eq!(encoded.get(..3), Some([0xFF, 0xD8, 0xFF].as_slice()));
}

#[test]
fn transparent_is_none() {
	let mut bitmap = flat(16, 255);
	bitmap.rgba[7] = 0;

	assert_eq!(jpeg(&bitmap), Ok(None));
}

#[test]
fn wider_than_jpeg_limit_is_error() {
	assert!(matches!(jpeg(&flat(70_000, 255)), Err(Error::Image(_))));
}

#[test]
fn taller_than_jpeg_limit_is_error() {
	let bitmap = Bitmap {
		height: 70_000,
		rgba: [0, 0, 0, 255].repeat(70_000),
		width: 1,
	};

	assert!(matches!(jpeg(&bitmap), Err(Error::Image(_))));
}

#[test]
fn zero_width_is_error() {
	assert!(matches!(jpeg(&flat(0, 255)), Err(Error::Image(_))));
}
