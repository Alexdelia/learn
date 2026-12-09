use std::fs;

use store::Store;
use test_support::FakeTransport;

use crate::error::Error;
use crate::natural_earth::{NATURAL_EARTH_FILE, NATURAL_EARTH_URL, download_natural_earth};

#[test]
fn download_saved_in_cache() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	let fake = FakeTransport::new();
	fake.respond(
		NATURAL_EARTH_URL,
		Ok(b"{\"type\":\"FeatureCollection\"}".to_vec()),
	);

	let size = download_natural_earth(&fake, &store).unwrap();

	assert_eq!(size, 28);
	assert_eq!(
		fs::read(
			directory
				.path()
				.join(".cache/natural-earth/ne_10m_admin_0_map_units.geojson")
		)
		.unwrap(),
		b"{\"type\":\"FeatureCollection\"}"
	);
	assert!(NATURAL_EARTH_FILE.starts_with(".cache/natural-earth/"));
}

#[test]
fn url_is_pinned_release() {
	assert!(NATURAL_EARTH_URL.contains("/natural-earth-vector/v5.1.2/"));
	assert!(NATURAL_EARTH_URL.ends_with("/ne_10m_admin_0_map_units.geojson"));
}

#[test]
fn unreachable_is_fetch_error() {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());

	let error = download_natural_earth(&FakeTransport::new(), &store).unwrap_err();

	assert!(matches!(error, Error::Fetch(_)));
}

#[test]
fn unwritable_cache_is_store_error() {
	let directory = tempfile::tempdir().unwrap();
	fs::write(directory.path().join(".cache"), b"").unwrap();
	let store = Store::new(directory.path().to_path_buf());
	let fake = FakeTransport::new();
	fake.respond(NATURAL_EARTH_URL, Ok(b"{}".to_vec()));

	let error = download_natural_earth(&fake, &store).unwrap_err();

	assert!(matches!(error, Error::Store(_)));
}
