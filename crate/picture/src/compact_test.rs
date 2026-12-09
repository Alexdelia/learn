use png::{BitDepth, ColorType, Compression, Encoder};

use crate::bitmap::Bitmap;
use crate::commons::Fetched;
use crate::compact::compact;
use crate::error::Error;
use crate::palette_png::palette_png;
use crate::plain_png::plain_png;

const WIDTH: u32 = 64;

fn bitmap_of(width: u32, height: u32, pixel: impl Fn(u32, u32) -> [u8; 4]) -> Bitmap {
	let rgba = (0..height)
		.flat_map(|y| (0..width).map(move |x| (x, y)))
		.flat_map(|(x, y)| pixel(x, y))
		.collect();
	Bitmap {
		height,
		rgba,
		width,
	}
}

fn byte(level: u32) -> u8 {
	level.to_le_bytes()[0]
}

fn stripe(x: u32, _y: u32) -> [u8; 4] {
	match x & 63 {
		0..16 => [0, 56, 168, 255],
		16..32 => [255, 255, 255, 255],
		32..48 => [206, 17, 38, 255],
		_ => [0, 122, 61, 255],
	}
}

fn gradient(x: u32, y: u32) -> [u8; 4] {
	[
		byte(x.wrapping_mul(4)),
		byte(y.wrapping_mul(4)),
		byte(x.wrapping_add(y).wrapping_mul(2)),
		255,
	]
}

fn noise(x: u32, y: u32) -> [u8; 4] {
	let hash = (x.wrapping_mul(2_654_435_761) ^ y.wrapping_mul(40_503)).wrapping_mul(2_246_822_519);
	let [red, green, blue, _] = gradient(x, y);
	[
		red.wrapping_add(byte(hash) & 7),
		green.wrapping_add(byte(hash >> 8) & 7),
		blue.wrapping_add(byte(hash >> 16) & 7),
		255,
	]
}

fn transparent_noise(x: u32, y: u32) -> [u8; 4] {
	let [red, green, blue, _] = noise(x, y);
	[red, green, blue, if x == 0 { 0 } else { 255 }]
}

fn transparent_gradient(x: u32, y: u32) -> [u8; 4] {
	let [red, green, blue, _] = gradient(x, y);
	[red, green, blue, if x == 0 { 0 } else { 255 }]
}

fn square(pixel: fn(u32, u32) -> [u8; 4]) -> Bitmap {
	bitmap_of(WIDTH, WIDTH, pixel)
}

fn fast_png(bitmap: &Bitmap) -> Vec<u8> {
	let mut bytes = Vec::new();
	let mut encoder = Encoder::new(&mut bytes, bitmap.width, bitmap.height);
	encoder.set_color(ColorType::Rgba);
	encoder.set_compression(Compression::Fast);
	let mut writer = encoder.write_header().unwrap();
	writer.write_image_data(&bitmap.rgba).unwrap();
	writer.finish().unwrap();
	bytes
}

fn two_bit_png(bitmap: &Bitmap) -> Vec<u8> {
	let palette = [[0, 56, 168], [255, 255, 255], [206, 17, 38], [0, 122, 61]];
	let row = [0x00, 0x55, 0xAA, 0xFF]
		.into_iter()
		.flat_map(|packed| [packed; 4])
		.collect::<Vec<u8>>();
	let mut bytes = Vec::new();
	let mut encoder = Encoder::new(&mut bytes, bitmap.width, bitmap.height);
	encoder.set_color(ColorType::Indexed);
	encoder.set_depth(BitDepth::Two);
	encoder.set_compression(Compression::High);
	encoder.set_palette(palette.concat());
	let mut writer = encoder.write_header().unwrap();
	writer
		.write_image_data(&row.repeat(usize::try_from(bitmap.height).unwrap()))
		.unwrap();
	writer.finish().unwrap();
	bytes
}

fn fetched(bytes: Vec<u8>, extension: &str) -> Fetched {
	Fetched {
		author: "A".to_owned(),
		bytes,
		drawn_height: None,
		extension: extension.to_owned(),
		license: "CC0".to_owned(),
		original: None,
		source: "https://d".to_owned(),
	}
}

fn png_fetched(bitmap: &Bitmap) -> Fetched {
	fetched(plain_png(bitmap).unwrap(), "png")
}

fn height_of(compacted: &Fetched) -> u32 {
	Bitmap::from_png(&compacted.bytes).unwrap().height
}

#[test]
fn tiny_svg_beats_png() {
	let mut input = png_fetched(&square(stripe));
	input.original = Some(b"<svg/>".to_vec());

	let compacted = compact(input).unwrap();

	assert_eq!(compacted.bytes, b"<svg/>");
	assert_eq!(compacted.extension, "svg");
}

#[test]
fn svg_tie_keeps_svg() {
	let mut input = fetched(vec![1, 2, 3], "gif");
	input.original = Some(vec![4, 5, 6]);

	let compacted = compact(input).unwrap();

	assert_eq!(compacted.bytes, vec![4, 5, 6]);
	assert_eq!(compacted.extension, "svg");
}

#[test]
fn heavy_svg_loses_to_palette_png() {
	let bitmap = square(stripe);
	let mut input = png_fetched(&bitmap);
	input.original = Some(vec![b'x'; 1_000_000]);

	let compacted = compact(input).unwrap();

	assert_eq!(compacted.extension, "png");
	assert_eq!(Bitmap::from_png(&compacted.bytes), Ok(bitmap));
	assert!(compacted.bytes.len() < 1_000_000);
}

#[test]
fn transparent_image_never_jpg() {
	let compacted = compact(png_fetched(&square(transparent_noise))).unwrap();

	assert_eq!(compacted.extension, "png");
}

#[test]
fn opaque_photo_like_png_becomes_jpg_when_smaller() {
	let input = png_fetched(&square(noise));
	let png_length = input.bytes.len();

	let compacted = compact(input).unwrap();

	assert_eq!(compacted.extension, "jpg");
	assert_eq!(
		compacted.bytes.get(..3),
		Some([0xFF, 0xD8, 0xFF].as_slice())
	);
	assert!(compacted.bytes.len() < png_length);
}

#[test]
fn jpg_thumbnail_kept_byte_identical() {
	let mut input = fetched(vec![0xFF, 0xD8, 0xFF, 1, 2, 3], "jpg");
	input.drawn_height = Some(1);

	let compacted = compact(input.clone()).unwrap();

	assert_eq!(compacted, input);
}

#[test]
fn taller_than_drawn_height_cropped() {
	let mut input = png_fetched(&bitmap_of(500, 283, stripe));
	input.drawn_height = Some(282);

	let compacted = compact(input).unwrap();

	assert_eq!(compacted.extension, "png");
	assert_eq!(height_of(&compacted), 282);
}

#[test]
fn two_row_gap_kept_whole() {
	let mut input = png_fetched(&bitmap_of(500, 284, stripe));
	input.drawn_height = Some(282);

	let compacted = compact(input).unwrap();

	assert_eq!(height_of(&compacted), 284);
}

#[test]
fn drawn_height_equal_kept() {
	let mut input = png_fetched(&bitmap_of(500, 282, stripe));
	input.drawn_height = Some(282);

	let compacted = compact(input).unwrap();

	assert_eq!(height_of(&compacted), 282);
}

#[test]
fn uncropped_below_floor_keeps_fetched_bytes() {
	let bitmap = square(transparent_gradient);
	let input = fetched(fast_png(&bitmap), "png");
	assert_ne!(input.bytes, plain_png(&bitmap).unwrap());

	let compacted = compact(input.clone()).unwrap();

	assert_eq!(compacted.bytes, input.bytes);
	assert_eq!(compacted.extension, "png");
}

#[test]
fn uncropped_smaller_fetched_png_beats_palette() {
	let bitmap = square(stripe);
	let input = fetched(two_bit_png(&bitmap), "png");
	assert!(input.bytes.len() < palette_png(&bitmap).unwrap().unwrap().len());

	let compacted = compact(input.clone()).unwrap();

	assert_eq!(compacted.bytes, input.bytes);
	assert_eq!(compacted.extension, "png");
}

#[test]
fn uncropped_smaller_palette_beats_fetched_png() {
	let bitmap = square(stripe);
	let input = fetched(fast_png(&bitmap), "png");
	let palette = palette_png(&bitmap).unwrap().unwrap();
	assert!(palette.len() < input.bytes.len());

	let compacted = compact(input).unwrap();

	assert_eq!(compacted.bytes, palette);
}

#[test]
fn cropped_below_floor_is_plain_png() {
	let bitmap = square(transparent_gradient);
	let mut input = fetched(fast_png(&bitmap), "png");
	input.drawn_height = Some(WIDTH - 1);

	let compacted = compact(input).unwrap();

	let cropped = bitmap.cropped_to(WIDTH - 1);
	assert_eq!(compacted.bytes, plain_png(&cropped).unwrap());
	assert_eq!(compacted.extension, "png");
}

#[test]
fn svg_with_text_is_no_candidate() {
	let mut input = png_fetched(&square(stripe));
	input.original = Some(b"<svg><text>x</text></svg>".to_vec());

	let compacted = compact(input).unwrap();

	assert_eq!(compacted.extension, "png");
}

#[test]
fn whole_height_kept() {
	let input = png_fetched(&bitmap_of(500, 500, stripe));

	let compacted = compact(input).unwrap();

	assert_eq!(height_of(&compacted), 500);
}

#[test]
fn other_extension_kept() {
	let input = fetched(b"GIF89a".to_vec(), "gif");

	let compacted = compact(input.clone()).unwrap();

	assert_eq!(compacted, input);
}

#[test]
fn other_fields_unchanged() {
	let mut input = png_fetched(&square(stripe));
	input.original = Some(b"<svg/>".to_vec());

	let compacted = compact(input.clone()).unwrap();

	assert_eq!(compacted.author, input.author);
	assert_eq!(compacted.license, input.license);
	assert_eq!(compacted.source, input.source);
	assert_eq!(compacted.original, input.original);
}

#[test]
fn too_wide_for_jpg_is_error() {
	let result = compact(png_fetched(&bitmap_of(70_000, 1, stripe)));

	assert!(matches!(result, Err(Error::Image(_))));
}

#[test]
fn bad_png_is_error() {
	let result = compact(fetched(vec![1, 2, 3], "png"));

	assert!(matches!(result, Err(Error::Image(_))));
}
