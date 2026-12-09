use jpeg_encoder::{ColorType, Encoder};

use crate::bitmap::Bitmap;
use crate::error::Error;

const QUALITY: u8 = 85;

pub(crate) fn jpeg(bitmap: &Bitmap) -> Result<Option<Vec<u8>>, Error> {
	if !bitmap.is_opaque() {
		return Ok(None);
	}
	let width = u16::try_from(bitmap.width)?;
	let height = u16::try_from(bitmap.height)?;
	let mut output = Vec::new();
	let mut encoder = Encoder::new(&mut output, QUALITY);
	encoder.set_optimized_huffman_tables(true);
	encoder.encode(&bitmap.rgba, width, height, ColorType::Rgba)?;
	Ok(Some(output))
}
