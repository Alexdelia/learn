use crate::bitmap::Bitmap;
use crate::error::Error;
use crate::plain_png::plain_png;

#[test]
fn round_trip() {
	let bitmap = Bitmap {
		width: 2,
		height: 2,
		rgba: vec![1, 2, 3, 255, 4, 5, 6, 0, 7, 8, 9, 128, 10, 11, 12, 255],
	};

	assert_eq!(
		plain_png(&bitmap).and_then(|png| Bitmap::from_png(&png)),
		Ok(bitmap)
	);
}

#[test]
fn zero_width_is_error() {
	let bitmap = Bitmap {
		width: 0,
		height: 1,
		rgba: Vec::new(),
	};

	assert!(matches!(plain_png(&bitmap), Err(Error::Image(_))));
}
