use store::Store;
use transport::Transport;

use crate::error::Error;

pub const NATURAL_EARTH_URL: &str = "https://raw.githubusercontent.com/nvkelso/natural-earth-vector/v5.1.2/geojson/ne_10m_admin_0_map_units.geojson";
pub const NATURAL_EARTH_FILE: &str = ".cache/natural-earth/ne_10m_admin_0_map_units.geojson";

pub fn download_natural_earth(transport: &dyn Transport, store: &Store) -> Result<usize, Error> {
	let bytes = transport.get(NATURAL_EARTH_URL)?;
	store.write(NATURAL_EARTH_FILE, &bytes)?;
	Ok(bytes.len())
}
