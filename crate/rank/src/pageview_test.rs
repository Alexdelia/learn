use item::{Entry, Kind};
use jiff::civil::date;
use test_support::FakeTransport;
use transport::Error as TransportError;

use crate::error::Error;
use crate::pageview::{fetch_views, pageview_url};
use crate::period::Period;

fn period() -> Period {
	Period {
		first: date(2025, 11, 1),
		last: date(2026, 10, 31),
	}
}

fn entry(wikipedia: &str) -> Entry {
	Entry {
		id: "steel".to_owned(),
		kind: Kind::Alloy,
		name: "Steel".to_owned(),
		number: None,
		symbol: None,
		wikipedia: wikipedia.to_owned(),
	}
}

#[test]
fn url_for_title() {
	assert_eq!(
		pageview_url("Stainless steel", &period()),
		"https://wikimedia.org/api/rest_v1/metrics/pageviews/per-article/en.wikipedia/all-access/user/Stainless_steel/monthly/20251101/20261031"
	);
}

#[test]
fn url_encodes_parenthesis_title() {
	assert!(pageview_url("Mercury (element)", &period()).contains("/Mercury_%28element%29/"));
}

#[test]
fn sums_monthly_views() {
	let fake = FakeTransport::new();
	fake.respond(
		&pageview_url("Steel", &period()),
		Ok(br#"{"items":[{"views":3},{"views":4}]}"#.to_vec()),
	);

	assert_eq!(fetch_views(&fake, &entry("Steel"), &period()), Ok(7));
}

#[test]
fn status_error_names_id() {
	let fake = FakeTransport::new();
	let url = pageview_url("Steel", &period());
	let source = TransportError::Status {
		code: 404,
		url: url.clone(),
	};
	fake.respond(&url, Err(source.clone()));

	let error = fetch_views(&fake, &entry("Steel"), &period()).unwrap_err();

	assert_eq!(
		error,
		Error::Fetch {
			id: "steel".to_owned(),
			source,
		}
	);
	assert!(error.to_string().starts_with("steel: "));
}

#[test]
fn bad_json_names_id() {
	let fake = FakeTransport::new();
	fake.respond(&pageview_url("Steel", &period()), Ok(b"nope".to_vec()));

	let error = fetch_views(&fake, &entry("Steel"), &period()).unwrap_err();

	assert!(error.to_string().starts_with("steel: "));
}

#[test]
fn url_encodes_non_ascii_title() {
	assert!(pageview_url("Sk\u{142}odowska", &period()).contains("/Sk%C5%82odowska/"));
}
