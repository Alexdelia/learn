use anki::{CardInfo, Flag, Review};
use jiff::Timestamp;
use jiff::civil::Date;
use jiff::tz::TimeZone;

const MATURE_INTERVAL: i64 = 21;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct CardProgress {
	pub first_mature: Option<Date>,
	pub first_seen: Option<Date>,
	pub flag: Option<Flag>,
	pub lapses: u32,
	pub mature: bool,
	pub reviews: u32,
}

pub(crate) fn card_progress(
	card: &CardInfo,
	flag: Option<Flag>,
	review_list: &[Review],
	zone: &TimeZone,
) -> CardProgress {
	let mut chronological: Vec<Review> = review_list
		.iter()
		.filter(|review| review.ease > 0)
		.copied()
		.collect();
	chronological.sort_by_key(|review| review.time_ms);
	CardProgress {
		first_mature: chronological
			.iter()
			.find(|review| review.interval >= MATURE_INTERVAL)
			.and_then(|review| local_date(review.time_ms, zone)),
		first_seen: chronological
			.first()
			.and_then(|review| local_date(review.time_ms, zone)),
		flag,
		lapses: card.lapses,
		mature: card.interval >= MATURE_INTERVAL,
		reviews: u32::try_from(chronological.len()).unwrap_or(u32::MAX),
	}
}

fn local_date(time_ms: i64, zone: &TimeZone) -> Option<Date> {
	Timestamp::from_millisecond(time_ms)
		.ok()
		.map(|timestamp| zone.to_datetime(timestamp).date())
}
