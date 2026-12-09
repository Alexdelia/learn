mod artist;
#[cfg(test)]
mod artist_test;
mod bitmap;
#[cfg(test)]
mod bitmap_test;
mod commons;
mod commons_response;
#[cfg(test)]
mod commons_test;
mod compact;
#[cfg(test)]
mod compact_test;
mod compressed_png;
#[cfg(test)]
mod compressed_png_test;
mod drawn_height;
#[cfg(test)]
mod drawn_height_test;
mod error;
#[cfg(test)]
mod error_test;
mod jpeg;
#[cfg(test)]
mod jpeg_test;
mod palette_png;
#[cfg(test)]
mod palette_png_test;
mod plain_png;
#[cfg(test)]
mod plain_png_test;
mod save;
#[cfg(test)]
mod save_test;
mod svg_safety;
#[cfg(test)]
mod svg_safety_test;

pub use commons::{Fetched, fetch, info_url};
pub use compact::compact;
pub use error::Error;
pub use save::save;
