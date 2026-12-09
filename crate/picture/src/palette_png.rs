use imagequant::{Attributes, Image, RGBA};
use png::{ColorType, Filter};

use crate::bitmap::Bitmap;
use crate::compressed_png::compressed_png;
use crate::error::Error;

const QUALITY_MIN: u8 = 80;
const QUALITY_TARGET: u8 = 95;
const SRGB_GAMMA: f64 = 0.0;

pub(crate) fn palette_png(bitmap: &Bitmap) -> Result<Option<Vec<u8>>, Error> {
	let pixel_list = pixel_list_of(&bitmap.rgba);
	let mut attribute = imagequant::new();
	let remapped = attribute
		.set_quality(QUALITY_MIN, QUALITY_TARGET)
		.and_then(|()| image_of(&attribute, bitmap, &pixel_list))
		.and_then(|mut image| {
			attribute
				.quantize(&mut image)
				.map(|quantized| (quantized, image))
		})
		.and_then(|(mut quantized, mut image)| quantized.remapped(&mut image));
	match remapped {
		Err(imagequant::Error::QualityTooLow) => Ok(None),
		Err(error) => Err(error.into()),
		Ok((palette, index)) => indexed_png(bitmap, &palette, &index).map(Some),
	}
}

fn image_of<'pixel>(
	attribute: &Attributes,
	bitmap: &Bitmap,
	pixel_list: &'pixel [RGBA],
) -> Result<Image<'pixel>, imagequant::Error> {
	Image::new_borrowed(
		attribute,
		pixel_list,
		usize::try_from(bitmap.width).unwrap_or(usize::MAX),
		usize::try_from(bitmap.height).unwrap_or(usize::MAX),
		SRGB_GAMMA,
	)
}

fn pixel_list_of(rgba: &[u8]) -> Vec<RGBA> {
	rgba.as_chunks::<4>()
		.0
		.iter()
		.map(|&[red, green, blue, alpha]| RGBA::new(red, green, blue, alpha))
		.collect()
}

fn indexed_png(bitmap: &Bitmap, palette: &[RGBA], index: &[u8]) -> Result<Vec<u8>, Error> {
	compressed_png(bitmap.width, bitmap.height, index, &|encoder| {
		encoder.set_color(ColorType::Indexed);
		encoder.set_filter(Filter::NoFilter);
		encoder.set_palette(
			palette
				.iter()
				.flat_map(|colour| [colour.r, colour.g, colour.b])
				.collect::<Vec<u8>>(),
		);
		let alpha_list = alpha_list_of(palette);
		if !alpha_list.is_empty() {
			encoder.set_trns(alpha_list);
		}
	})
}

fn alpha_list_of(palette: &[RGBA]) -> Vec<u8> {
	let mut alpha_list: Vec<u8> = palette.iter().map(|colour| colour.a).collect();
	let kept = alpha_list
		.iter()
		.rposition(|alpha| *alpha < u8::MAX)
		.map_or(0, |last| last.saturating_add(1));
	alpha_list.truncate(kept);
	alpha_list
}
