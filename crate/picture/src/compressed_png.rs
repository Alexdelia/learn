use png::{BitDepth, Compression, Encoder};

use crate::error::Error;

pub(crate) fn compressed_png(
	width: u32,
	height: u32,
	data: &[u8],
	configure: &dyn Fn(&mut Encoder<'_, &mut Vec<u8>>),
) -> Result<Vec<u8>, Error> {
	let mut byte = Vec::new();
	let mut encoder = Encoder::new(&mut byte, width, height);
	encoder.set_depth(BitDepth::Eight);
	encoder.set_compression(Compression::High);
	configure(&mut encoder);
	let mut writer = encoder.write_header()?;
	writer.write_image_data(data)?;
	writer.finish()?;
	Ok(byte)
}
