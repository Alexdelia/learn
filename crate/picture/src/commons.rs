use item::{JPEG_EXTENSION, JPG_EXTENSION};
use transport::Transport;

use crate::artist::clean;
use crate::commons_response::Response;
use crate::drawn_height::drawn_height;
use crate::error::Error;

const API_URL: &str = "https://commons.wikimedia.org/w/api.php?action=query&format=json&formatversion=2&prop=imageinfo&iiprop=url%7Csize%7Cmime%7Cextmetadata&iiurlwidth=500&titles=";
const FILE_PREFIX: &str = "File:";
const SVG_MIME: &str = "image/svg+xml";
const UNRESERVED: &[u8] = b"-_.~";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fetched {
	pub author: String,
	pub bytes: Vec<u8>,
	pub drawn_height: Option<u32>,
	pub extension: String,
	pub license: String,
	pub original: Option<Vec<u8>>,
	pub source: String,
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
	let is_svg = info.mime == SVG_MIME;
	let bytes = transport.get(&info.thumburl)?;
	let original = if is_svg {
		Some(transport.get(&info.url)?)
	} else {
		None
	};
	Ok(Fetched {
		author: clean(&info.extmetadata.artist.value),
		bytes,
		drawn_height: is_svg
			.then(|| drawn_height(info.width, info.height, info.thumbwidth))
			.flatten(),
		extension,
		license: info.extmetadata.license.value,
		original,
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
	if extension == JPEG_EXTENSION {
		JPG_EXTENSION.to_owned()
	} else {
		extension
	}
}
