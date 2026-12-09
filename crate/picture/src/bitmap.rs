use std::io::Cursor;

use png::{ColorType, Decoder, Transformations};

use crate::error::Error;

const CHANNEL_COUNT: u64 = 4;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Bitmap {
	pub height: u32,
	pub rgba: Vec<u8>,
	pub width: u32,
}

impl Bitmap {
	#[must_use]
	pub(crate) fn cropped_to(mut self, height: u32) -> Self {
		self.height = self.height.min(height);
		let byte_count = u64::from(self.width)
			.saturating_mul(u64::from(self.height))
			.saturating_mul(CHANNEL_COUNT);
		self.rgba
			.truncate(usize::try_from(byte_count).unwrap_or(usize::MAX));
		self
	}

	pub(crate) fn from_png(png: &[u8]) -> Result<Self, Error> {
		let mut decoder = Decoder::new(Cursor::new(png));
		decoder.set_transformations(Transformations::STRIP_16 | Transformations::ALPHA);
		let mut reader = decoder.read_info()?;
		let mut sample = vec![0; reader.output_buffer_size().unwrap_or_default()];
		let frame = reader.next_frame(&mut sample)?;
		sample.truncate(frame.buffer_size());
		Ok(Self {
			height: frame.height,
			rgba: if frame.color_type == ColorType::GrayscaleAlpha {
				rgba_of_gray(&sample)
			} else {
				sample
			},
			width: frame.width,
		})
	}

	#[must_use]
	pub(crate) fn is_opaque(&self) -> bool {
		self.rgba
			.as_chunks::<4>()
			.0
			.iter()
			.all(|&[_, _, _, alpha]| alpha == u8::MAX)
	}
}

fn rgba_of_gray(gray_alpha: &[u8]) -> Vec<u8> {
	gray_alpha
		.as_chunks::<2>()
		.0
		.iter()
		.flat_map(|&[gray, alpha]| [gray, gray, gray, alpha])
		.collect()
}
