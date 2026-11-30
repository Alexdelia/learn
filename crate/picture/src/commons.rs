use serde::Deserialize;
use transport::Transport;

use crate::artist::clean;
use crate::error::Error;

const API_URL: &str = "https://commons.wikimedia.org/w/api.php?action=query&format=json&formatversion=2&prop=imageinfo&iiprop=url%7Cextmetadata&iiurlwidth=500&titles=";
const FILE_PREFIX: &str = "File:";
const JPEG: &str = "jpeg";
const JPG: &str = "jpg";
const UNRESERVED: &[u8] = b"-_.~";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fetched {
	pub author: String,
	pub bytes: Vec<u8>,
	pub extension: String,
	pub license: String,
	pub source: String,
}

#[derive(Default, Deserialize)]
struct Field {
	#[serde(default)]
	value: String,
}

#[derive(Default, Deserialize)]
struct Metadata {
	#[serde(default, rename = "Artist")]
	artist: Field,
	#[serde(default, rename = "LicenseShortName")]
	license: Field,
}

#[derive(Deserialize)]
struct Info {
	descriptionurl: String,
	#[serde(default)]
	extmetadata: Metadata,
	thumburl: String,
}

#[derive(Deserialize)]
struct Page {
	#[serde(default)]
	imageinfo: Vec<Info>,
}

#[derive(Deserialize)]
struct Query {
	pages: Vec<Page>,
}

#[derive(Deserialize)]
struct Response {
	query: Query,
}

pub fn fetch(transport: &dyn Transport, file_title: &str) -> Result<Fetched, Error> {
	let body = transport.get(&info_url(file_title))?;
	let response: Response =
		serde_json::from_slice(&body).map_err(|error| Error::Decode(error.to_string()))?;
	let info = response
		.query
		.pages
		.into_iter()
		.flat_map(|page| page.imageinfo)
		.next()
		.ok_or_else(|| Error::NotFound(file_title.to_owned()))?;
	let extension = extension(&info.thumburl)?;
	Ok(Fetched {
		author: clean(&info.extmetadata.artist.value),
		bytes: transport.get(&info.thumburl)?,
		extension,
		license: info.extmetadata.license.value,
		source: info.descriptionurl,
	})
}

#[must_use]
pub fn info_url(file_title: &str) -> String {
	let name = file_title
		.split_once(':')
		.filter(|&(prefix, _)| prefix.eq_ignore_ascii_case("file"))
		.map_or(file_title, |(_, rest)| rest);
	let title = format!("{FILE_PREFIX}{}", name.replace(' ', "_"));
	format!(
		"{API_URL}{}",
		title.bytes().map(encode_byte).collect::<String>()
	)
}

fn encode_byte(byte: u8) -> String {
	if byte.is_ascii_alphanumeric() || UNRESERVED.contains(&byte) {
		char::from(byte).to_string()
	} else {
		format!("%{byte:02X}")
	}
}

fn extension(thumburl: &str) -> Result<String, Error> {
	let path = thumburl.split(['?', '#']).next().unwrap_or(thumburl);
	let segment = path.rsplit('/').next().unwrap_or(path);
	segment
		.rsplit_once('.')
		.map(|(_, extension)| extension)
		.filter(|extension| {
			!extension.is_empty() && extension.bytes().all(|byte| byte.is_ascii_alphanumeric())
		})
		.map(str::to_ascii_lowercase)
		.map(standard_extension)
		.ok_or_else(|| Error::Decode(format!("{thumburl}: bad file extension")))
}

fn standard_extension(extension: String) -> String {
	if extension == JPEG {
		JPG.to_owned()
	} else {
		extension
	}
}
