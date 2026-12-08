use crate::bitmap::Bitmap;
use crate::error::Error;
use crate::palette_png::palette_png;
use crate::plain_png::plain_png;

const SIDE: u32 = 64;

fn bitmap_of(pixel: impl Fn(u32, u32) -> [u8; 4]) -> Bitmap {
	let rgba = (0..SIDE)
		.flat_map(|y| (0..SIDE).map(move |x| (x, y)))
		.flat_map(|(x, y)| pixel(x, y))
		.collect();
	Bitmap {
		width: SIDE,
		height: SIDE,
		rgba,
	}
}

fn alpha_list_of(bitmap: &Bitmap) -> Vec<u8> {
	bitmap.rgba.iter().skip(3).step_by(4).copied().collect()
}

fn stripe(x: u32, _y: u32) -> [u8; 4] {
	match x {
		0..16 => [0, 56, 168, 255],
		16..32 => [255, 255, 255, 255],
		32..48 => [206, 17, 38, 255],
		_ => [0, 122, 61, 255],
	}
}

#[test]
fn flat_colour_quantizes_smaller_than_plain() {
	let bitmap = bitmap_of(stripe);

	let palette = palette_png(&bitmap).unwrap().unwrap();

	assert!(palette.len() < plain_png(&bitmap).unwrap().len());
	assert_eq!(Bitmap::from_png(&palette), Ok(bitmap));
}

#[test]
fn keeps_transparency() {
	let bitmap = bitmap_of(|x, y| if x < 32 { [0, 0, 0, 0] } else { stripe(x, y) });

	let palette = palette_png(&bitmap).unwrap().unwrap();

	assert_eq!(
		alpha_list_of(&Bitmap::from_png(&palette).unwrap()),
		alpha_list_of(&bitmap)
	);
}

#[test]
fn opaque_has_no_trns_chunk() {
	let palette = palette_png(&bitmap_of(stripe)).unwrap().unwrap();

	assert!(!palette.windows(4).any(|chunk| chunk == b"tRNS"));
}

#[test]
fn gradient_below_floor_is_none() {
	let gradient = |x: u32, y: u32| {
		let [red, green, blue] =
			[x * 4, y * 4, (x + y) * 2].map(|level| u8::try_from(level).unwrap());
		[red, green, blue, 255]
	};

	assert_eq!(palette_png(&bitmap_of(gradient)), Ok(None));
}

#[test]
fn empty_is_error() {
	let bitmap = Bitmap {
		width: 0,
		height: 0,
		rgba: Vec::new(),
	};

	assert!(matches!(palette_png(&bitmap), Err(Error::Image(_))));
}
