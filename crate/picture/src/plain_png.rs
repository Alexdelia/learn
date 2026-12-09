use png::ColorType;

use crate::bitmap::Bitmap;
use crate::compressed_png::compressed_png;
use crate::error::Error;

pub(crate) fn plain_png(bitmap: &Bitmap) -> Result<Vec<u8>, Error> {
	compressed_png(bitmap.width, bitmap.height, &bitmap.rgba, &|encoder| {
		encoder.set_color(ColorType::Rgba);
	})
}
