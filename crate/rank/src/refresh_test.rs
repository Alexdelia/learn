extern crate alloc;

use alloc::collections::VecDeque;
use core::cell::{Cell, RefCell};
use core::time::Duration;
use std::fs;

use jiff::civil::date;
use jiff::tz::TimeZone;
use store::Store;
use test_support::{FakeClock, FakeTransport};
use transport::{Error as TransportError, Transport};

use crate::entry::Entry;
use crate::error::Error;
use crate::pageview::pageview_url;
use crate::period::last_twelve_months;
use crate::refresh::refresh;

struct ScriptedTransport {
	get_count: Cell<usize>,
	response_list: RefCell<VecDeque<Result<Vec<u8>, TransportError>>>,
}

impl ScriptedTransport {
	fn new(response_list: Vec<Result<Vec<u8>, TransportError>>) -> Self {
		Self {
			get_count: Cell::new(0),
			response_list: RefCell::new(response_list.into()),
		}
	}
}

impl Transport for ScriptedTransport {
	fn get(&self, url: &str) -> Result<Vec<u8>, TransportError> {
		self.get_count.set(self.get_count.get().saturating_add(1));
		self.response_list
			.borrow_mut()
			.pop_front()
			.unwrap_or_else(|| {
				Err(TransportError::Status {
					code: 429,
					url: url.to_owned(),
				})
			})
	}

	fn post_json(&self, url: &str, _body: &str) -> Result<String, TransportError> {
		Err(TransportError::Unreachable {
			message: "refused".to_owned(),
			url: url.to_owned(),
		})
	}
}

fn entry(id: &str, kind: &str, wikipedia: &str) -> Entry {
	Entry {
		id: id.to_owned(),
		kind: kind.to_owned(),
		wikipedia: wikipedia.to_owned(),
	}
}

fn entry_list() -> Vec<Entry> {
	vec![
		entry("iron", "element", "Iron"),
		entry("gold", "element", "Gold"),
		entry("bronze", "alloy", "Bronze"),
	]
}

fn iron_list() -> Vec<Entry> {
	vec![entry("iron", "element", "Iron")]
}

fn clock() -> FakeClock {
	FakeClock::at(
		date(2026, 11, 28)
			.at(0, 0, 0, 0)
			.to_zoned_datetime(TimeZone::UTC)
			.unwrap(),
	)
}

fn respond_views(fake: &FakeTransport, title: &str, views: u64) {
	let period = last_twelve_months(date(2026, 11, 28));
	fake.respond(
		&pageview_url(title, &period),
		Ok(format!(r#"{{"items":[{{"views":{views}}}]}}"#).into_bytes()),
	);
}

fn store() -> (tempfile::TempDir, Store) {
	let directory = tempfile::tempdir().unwrap();
	let store = Store::new(directory.path().to_path_buf());
	(directory, store)
}

#[test]
fn writes_rank_file() {
	let (_directory, store) = store();
	let fake = FakeTransport::new();
	respond_views(&fake, "Iron", 5);
	respond_views(&fake, "Gold", 10);
	respond_views(&fake, "Bronze", 7);

	let file = refresh(&store, &entry_list(), &fake, &clock(), &mut Vec::new()).unwrap();

	assert_eq!(file.get("gold").map(|ranked| ranked.rank), Some(1));
	assert_eq!(
		store.read("rank.tsv").unwrap().unwrap(),
		b"id\tkind\tviews\trank\tfirst\tlast\n\
		gold\telement\t10\t1\t2025-11-01\t2026-10-31\n\
		iron\telement\t5\t2\t2025-11-01\t2026-10-31\n\
		bronze\talloy\t7\t1\t2025-11-01\t2026-10-31\n"
	);
}

#[test]
fn failed_title_leaves_rank_file_untouched() {
	for code in [404, 429] {
		let (_directory, store) = store();
		store.write("rank.tsv", b"old\n").unwrap();
		let fake = FakeTransport::new();
		respond_views(&fake, "Iron", 5);
		respond_views(&fake, "Bronze", 7);
		let url = pageview_url("Gold", &last_twelve_months(date(2026, 11, 28)));
		fake.respond(
			&url,
			Err(TransportError::Status {
				code,
				url: url.clone(),
			}),
		);

		let error = refresh(&store, &entry_list(), &fake, &clock(), &mut Vec::new()).unwrap_err();

		assert!(error.to_string().starts_with("gold: "));
		assert_eq!(store.read("rank.tsv").unwrap().unwrap(), b"old\n");
	}
}

#[test]
fn unwritable_rank_file_is_store_error() {
	let (directory, store) = store();
	fs::create_dir_all(directory.path().join("rank.tsv")).unwrap();
	let fake = FakeTransport::new();
	respond_views(&fake, "Iron", 5);
	respond_views(&fake, "Gold", 10);
	respond_views(&fake, "Bronze", 7);

	let error = refresh(&store, &entry_list(), &fake, &clock(), &mut Vec::new()).unwrap_err();

	assert!(matches!(error, Error::Store(_)));
}

fn rate_limited() -> Result<Vec<u8>, TransportError> {
	Err(TransportError::Status {
		code: 429,
		url: "u".to_owned(),
	})
}

#[test]
fn rate_limited_title_waits_then_succeeds() {
	let (_directory, store) = store();
	let transport = ScriptedTransport::new(vec![
		rate_limited(),
		Ok(br#"{"items":[{"views":5}]}"#.to_vec()),
	]);
	let clock = clock();
	let mut out = Vec::new();

	drop(refresh(&store, &iron_list(), &transport, &clock, &mut out).unwrap());

	assert_eq!(clock.sleep_list(), [Duration::from_secs(30)]);
	assert_eq!(
		String::from_utf8(out).unwrap(),
		"rate limited at iron, waiting 30 s\n"
	);
	assert!(store.read("rank.tsv").unwrap().is_some());
}

#[test]
fn rate_limit_gives_up_after_ten_attempts() {
	let (_directory, store) = store();
	let transport = ScriptedTransport::new(Vec::new());
	let clock = clock();

	let error = refresh(&store, &iron_list(), &transport, &clock, &mut Vec::new()).unwrap_err();

	assert!(error.to_string().starts_with("iron: "));
	assert_eq!(transport.get_count.get(), 10);
	assert_eq!(clock.sleep_list().len(), 9);
	assert_eq!(store.read("rank.tsv").unwrap(), None);
}

#[test]
fn scripted_transport_has_no_post() {
	let transport = ScriptedTransport::new(Vec::new());

	assert_eq!(
		transport.post_json("u", "{}"),
		Err(TransportError::Unreachable {
			message: "refused".to_owned(),
			url: "u".to_owned()
		})
	);
}
