use clock::Clock;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use store::Store;

use crate::ascii_json::ascii_escaped;
use crate::error::Error;

const SOURCE_DIR: &str = "source";

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot<Row> {
	pub fetched: String,
	pub row_list: Vec<Row>,
	pub source: String,
}

impl<Row> Snapshot<Row> {
	pub fn new(source: &str, clock: &dyn Clock, row_list: Vec<Row>) -> Self {
		Self {
			fetched: clock.now().date().to_string(),
			source: source.to_owned(),
			row_list,
		}
	}
}

#[must_use]
pub fn snapshot_path(name: &str) -> String {
	format!("{SOURCE_DIR}/{name}.json")
}

pub fn read_snapshot<Row>(store: &Store, name: &str) -> Result<Snapshot<Row>, Error>
where
	Row: DeserializeOwned,
{
	let path = snapshot_path(name);
	let text = store.read_required_text(&path)?;
	serde_json::from_str(&text).map_err(Error::decode(&path))
}

pub fn write_snapshot<Row>(store: &Store, name: &str, snapshot: &Snapshot<Row>) -> Result<(), Error>
where
	Row: Serialize,
{
	write_text(
		store,
		&snapshot_path(name),
		serde_json::to_string_pretty(snapshot),
	)
}

fn write_text(
	store: &Store,
	path: &str,
	encoded: Result<String, serde_json::Error>,
) -> Result<(), Error> {
	let text = encoded.map_err(|error| Error::Encode {
		what: path.to_owned(),
		message: error.to_string(),
	})?;
	store.write(path, format!("{}\n", ascii_escaped(&text)).as_bytes())?;
	Ok(())
}
