mod artist;
#[cfg(test)]
mod artist_test;
mod commons;
#[cfg(test)]
mod commons_test;
mod error;
#[cfg(test)]
mod error_test;
mod save;
#[cfg(test)]
mod save_test;

pub use commons::{Fetched, fetch, info_url};
pub use error::Error;
pub use save::save;
