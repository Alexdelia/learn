use serde::Deserialize;
use transport::Transport;

use crate::entry::Entry;
use crate::error::Error;
use crate::period::Period;

const BASE_URL: &str =
	"https://wikimedia.org/api/rest_v1/metrics/pageviews/per-article/en.wikipedia/all-access/user";
const UNRESERVED: &[u8] = b"-_.~";

#[derive(Deserialize)]
struct Month {
	views: u64,
}

#[derive(Deserialize)]
struct Response {
	items: Vec<Month>,
}

pub fn fetch_views(
	transport: &dyn Transport,
	entry: &Entry,
	period: &Period,
) -> Result<u64, Error> {
	let body = transport
		.get(&pageview_url(&entry.wikipedia, period))
		.map_err(|source| Error::Fetch {
			id: entry.id.clone(),
			source,
		})?;
	let response: Response = serde_json::from_slice(&body).map_err(|error| Error::Decode {
		id: entry.id.clone(),
		message: error.to_string(),
	})?;
	Ok(response.items.iter().map(|month| month.views).sum())
}

#[must_use]
pub fn pageview_url(wikipedia: &str, period: &Period) -> String {
	format!(
		"{BASE_URL}/{}/monthly/{}/{}",
		encode_title(wikipedia),
		period.first.strftime("%Y%m%d"),
		period.last.strftime("%Y%m%d"),
	)
}

fn encode_title(title: &str) -> String {
	title.replace(' ', "_").bytes().map(encode_byte).collect()
}

fn encode_byte(byte: u8) -> String {
	if byte.is_ascii_alphanumeric() || UNRESERVED.contains(&byte) {
		char::from(byte).to_string()
	} else {
		format!("%{byte:02X}")
	}
}
