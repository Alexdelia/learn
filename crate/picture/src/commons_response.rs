use serde::Deserialize;

#[derive(Default, Deserialize)]
pub(crate) struct Field {
	#[serde(default)]
	pub value: String,
}

#[derive(Default, Deserialize)]
pub(crate) struct Metadata {
	#[serde(default, rename = "Artist")]
	pub artist: Field,
	#[serde(default, rename = "LicenseShortName")]
	pub license: Field,
}

#[derive(Deserialize)]
pub(crate) struct Info {
	pub descriptionurl: String,
	#[serde(default)]
	pub extmetadata: Metadata,
	pub height: u64,
	pub mime: String,
	pub thumburl: String,
	pub thumbwidth: u64,
	pub url: String,
	pub width: u64,
}

#[derive(Deserialize)]
pub(crate) struct Page {
	#[serde(default)]
	pub imageinfo: Vec<Info>,
}

#[derive(Deserialize)]
pub(crate) struct Query {
	pub pages: Vec<Page>,
}

#[derive(Deserialize)]
pub(crate) struct Response {
	pub query: Query,
}
