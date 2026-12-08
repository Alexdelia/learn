use png::{BitDepth, ColorType, Encoder};

use crate::bitmap::Bitmap;
use crate::error::Error;

fn encoded(color: ColorType, data: &[u8], palette: Option<&[u8]>) -> Vec<u8> {
	encoded_with(color, BitDepth::Eight, data, palette, None)
}

fn encoded_with(
	color: ColorType,
	depth: BitDepth,
	data: &[u8],
	palette: Option<&[u8]>,
	trns: Option<&[u8]>,
) -> Vec<u8> {
	let mut byte = Vec::new();
	let mut encoder = Encoder::new(&mut byte, 2, 1);
	encoder.set_color(color);
	encoder.set_depth(depth);
	if let Some(entry_list) = palette {
		encoder.set_palette(entry_list.to_vec());
	}
	if let Some(alpha_list) = trns {
		encoder.set_trns(alpha_list.to_vec());
	}
	let mut writer = encoder.write_header().unwrap();
	writer.write_image_data(data).unwrap();
	writer.finish().unwrap();
	byte
}

#[test]
fn rgb_png_becomes_rgba() {
	let png = encoded(ColorType::Rgb, &[1, 2, 3, 4, 5, 6], None);

	assert_eq!(
		Bitmap::from_png(&png),
		Ok(Bitmap {
			width: 2,
			height: 1,
			rgba: vec![1, 2, 3, 255, 4, 5, 6, 255],
		})
	);
}

#[test]
fn palette_png_becomes_rgba() {
	let png = encoded(ColorType::Indexed, &[1, 0], Some(&[10, 20, 30, 40, 50, 60]));

	assert_eq!(
		Bitmap::from_png(&png).map(|bitmap| bitmap.rgba),
		Ok(vec![40, 50, 60, 255, 10, 20, 30, 255])
	);
}

#[test]
fn grayscale_png_becomes_rgba() {
	let png = encoded(ColorType::Grayscale, &[7, 9], None);

	assert_eq!(
		Bitmap::from_png(&png).map(|bitmap| bitmap.rgba),
		Ok(vec![7, 7, 7, 255, 9, 9, 9, 255])
	);
}

#[test]
fn gray_alpha_png_becomes_rgba() {
	let png = encoded(ColorType::GrayscaleAlpha, &[7, 128, 9, 0], None);

	assert_eq!(
		Bitmap::from_png(&png).map(|bitmap| bitmap.rgba),
		Ok(vec![7, 7, 7, 128, 9, 9, 9, 0])
	);
}

#[test]
fn palette_trns_png_becomes_rgba() {
	let png = encoded_with(
		ColorType::Indexed,
		BitDepth::Eight,
		&[1, 0],
		Some(&[10, 20, 30, 40, 50, 60]),
		Some(&[0]),
	);

	assert_eq!(
		Bitmap::from_png(&png).map(|bitmap| bitmap.rgba),
		Ok(vec![40, 50, 60, 255, 10, 20, 30, 0])
	);
}

#[test]
fn sixteen_bit_png_becomes_rgba8() {
	let png = encoded_with(
		ColorType::Rgba,
		BitDepth::Sixteen,
		&[1, 99, 2, 99, 3, 99, 255, 99, 4, 99, 5, 99, 6, 99, 0, 99],
		None,
		None,
	);

	assert_eq!(
		Bitmap::from_png(&png).map(|bitmap| bitmap.rgba),
		Ok(vec![1, 2, 3, 255, 4, 5, 6, 0])
	);
}

#[test]
fn sub_eight_bit_gray_png_becomes_rgba() {
	let png = encoded_with(
		ColorType::Grayscale,
		BitDepth::One,
		&[0b0100_0000],
		None,
		None,
	);

	assert_eq!(
		Bitmap::from_png(&png).map(|bitmap| bitmap.rgba),
		Ok(vec![0, 0, 0, 255, 255, 255, 255, 255])
	);
}

#[test]
fn sub_eight_bit_palette_png_becomes_rgba() {
	let png = encoded_with(
		ColorType::Indexed,
		BitDepth::Two,
		&[0b1000_0000],
		Some(&[10, 20, 30, 40, 50, 60, 70, 80, 90]),
		None,
	);

	assert_eq!(
		Bitmap::from_png(&png).map(|bitmap| bitmap.rgba),
		Ok(vec![70, 80, 90, 255, 10, 20, 30, 255])
	);
}

#[test]
fn not_png_is_error() {
	assert!(matches!(Bitmap::from_png(b"GIF89a"), Err(Error::Image(_))));
}

#[test]
fn cropped_to_keeps_top_rows() {
	let bitmap = Bitmap {
		width: 1,
		height: 3,
		rgba: vec![1, 1, 1, 255, 2, 2, 2, 255, 3, 3, 3, 255],
	};

	assert_eq!(
		bitmap.cropped_to(2),
		Bitmap {
			width: 1,
			height: 2,
			rgba: vec![1, 1, 1, 255, 2, 2, 2, 255],
		}
	);
}

#[test]
fn cropped_to_taller_keeps_all() {
	let bitmap = Bitmap {
		width: 1,
		height: 1,
		rgba: vec![1, 1, 1, 255],
	};

	assert_eq!(bitmap.clone().cropped_to(5), bitmap);
}

#[test]
fn transparent_pixel_is_not_opaque() {
	let opaque = Bitmap {
		width: 2,
		height: 1,
		rgba: vec![0, 0, 0, 255, 9, 9, 9, 255],
	};
	let transparent = Bitmap {
		width: 2,
		height: 1,
		rgba: vec![0, 0, 0, 255, 9, 9, 9, 254],
	};

	assert!(opaque.is_opaque());
	assert!(!transparent.is_opaque());
}

#[test]
fn truncated_png_is_error() {
	let png = encoded(ColorType::Rgb, &[1, 2, 3, 4, 5, 6], None);
	let truncated = &png[..png.len() - 16];

	assert!(matches!(Bitmap::from_png(truncated), Err(Error::Image(_))));
}
