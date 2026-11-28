use core::time::Duration;
use std::io::Write;

use clock::Clock;
use item::{Entry, Store};
use transport::Transport;

use crate::error::Error;
use crate::pageview::fetch_views;
use crate::period::{Period, last_twelve_months};
use crate::rank_file::{RankFile, render};
use crate::ranking::{Views, rank};

const MAX_ATTEMPT: u8 = 10;
const RANK_FILE: &str = "rank.tsv";
const RATE_LIMIT_CODE: u16 = 429;
const RATE_LIMIT_WAIT: Duration = Duration::from_secs(30);

pub fn refresh(
	store: &Store,
	transport: &dyn Transport,
	clock: &dyn Clock,
	out: &mut dyn Write,
) -> Result<RankFile, Error> {
	let entry_list = store.index().map_err(Error::Store)?;
	let period = last_twelve_months(clock.now().date());
	let mut view_list = Vec::new();
	for entry in &entry_list {
		let views = fetch_patiently(transport, clock, out, entry, period)?;
		view_list.push(Views {
			id: entry.id.clone(),
			kind: entry.kind,
			views,
		});
	}
	let file = RankFile {
		period,
		ranked: rank(view_list),
	};
	render(&file).and_then(|text| {
		store
			.write(RANK_FILE, text.as_bytes())
			.map_err(Error::Store)
	})?;
	Ok(file)
}

fn fetch_patiently(
	transport: &dyn Transport,
	clock: &dyn Clock,
	out: &mut dyn Write,
	entry: &Entry,
	period: Period,
) -> Result<u64, Error> {
	let mut attempt: u8 = 1;
	loop {
		let result = fetch_views(transport, entry, &period);
		if attempt >= MAX_ATTEMPT || !is_rate_limited(&result) {
			return result;
		}
		drop(writeln!(
			out,
			"rate limited at {}, waiting {} s",
			entry.id,
			RATE_LIMIT_WAIT.as_secs()
		));
		clock.sleep(RATE_LIMIT_WAIT);
		attempt = attempt.saturating_add(1);
	}
}

const fn is_rate_limited(result: &Result<u64, Error>) -> bool {
	matches!(
		result,
		Err(Error::Fetch {
			source: transport::Error::Status {
				code: RATE_LIMIT_CODE,
				url: _url
			},
			id: _id
		})
	)
}
