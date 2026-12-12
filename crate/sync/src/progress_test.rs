use anki::{CardInfo, Flag, Review};
use jiff::civil::date;
use jiff::tz::TimeZone;

use crate::progress::{CardProgress, card_progress};

const DAY_MS: i64 = 86_400_000;
const NOV_28_2330Z: i64 = 1_795_908_600_000;

fn card(new: bool, interval: i64, lapses: u32) -> CardInfo {
	CardInfo {
		card_id: 1,
		due: 0,
		flag: None,
		interval,
		lapses,
		new,
		note_id: 1,
		ord: 0,
	}
}

fn review(time_ms: i64, interval: i64) -> Review {
	Review {
		ease: 3,
		interval,
		time_ms,
	}
}

fn paris() -> TimeZone {
	TimeZone::posix("CET-1CEST,M3.5.0,M10.5.0/3").unwrap()
}

#[test]
fn unseen_card_is_empty() {
	assert_eq!(
		card_progress(&card(true, 0, 0), None, &[], &TimeZone::UTC),
		CardProgress {
			first_mature: None,
			first_seen: None,
			flag: None,
			lapses: 0,
			mature: false,
			reviews: 0,
		}
	);
}

#[test]
fn first_seen_is_first_review_date_in_zone() {
	let review_list = [
		review(NOV_28_2330Z.saturating_add(DAY_MS), 1),
		review(NOV_28_2330Z, -600),
	];

	let progress = card_progress(&card(false, 1, 0), None, &review_list, &paris());

	assert_eq!(progress.first_seen, Some(date(2026, 11, 29)));
	assert_eq!(progress.reviews, 2);
	assert_eq!(
		card_progress(&card(false, 1, 0), None, &review_list, &TimeZone::UTC).first_seen,
		Some(date(2026, 11, 28))
	);
}

#[test]
fn first_mature_is_first_interval_21() {
	let review_list = [
		review(NOV_28_2330Z.saturating_add(DAY_MS.saturating_mul(40)), 30),
		review(NOV_28_2330Z.saturating_add(DAY_MS.saturating_mul(20)), 21),
		review(NOV_28_2330Z, 3),
	];

	let progress = card_progress(&card(false, 30, 1), None, &review_list, &TimeZone::UTC);

	assert_eq!(progress.first_mature, Some(date(2026, 12, 18)));
	assert_eq!(progress.lapses, 1);
}

#[test]
fn negative_interval_is_learning_not_mature() {
	let review_list = [review(NOV_28_2330Z, -86_400)];

	let progress = card_progress(&card(false, 0, 0), None, &review_list, &TimeZone::UTC);

	assert_eq!(progress.first_mature, None);
	assert!(!progress.mature);
}

#[test]
fn mature_from_card_interval() {
	assert!(card_progress(&card(false, 21, 0), None, &[], &TimeZone::UTC).mature);
	assert!(!card_progress(&card(false, 20, 0), None, &[], &TimeZone::UTC).mature);
}

#[test]
fn out_of_range_review_time_has_no_date() {
	let review_list = [review(i64::MAX, 30)];

	let progress = card_progress(&card(false, 30, 0), None, &review_list, &TimeZone::UTC);

	assert_eq!(progress.first_seen, None);
	assert_eq!(progress.first_mature, None);
}

#[test]
fn manual_entries_are_not_reviews() {
	let review_list = [
		Review {
			ease: 0,
			interval: 30,
			time_ms: NOV_28_2330Z,
		},
		review(NOV_28_2330Z.saturating_add(DAY_MS), 3),
	];

	let progress = card_progress(&card(false, 3, 0), None, &review_list, &TimeZone::UTC);

	assert_eq!(progress.reviews, 1);
	assert_eq!(progress.first_seen, Some(date(2026, 11, 29)));
	assert_eq!(progress.first_mature, None);
}

#[test]
fn card_progress_takes_written_flag_not_anki_flag() {
	let flagged = CardInfo {
		flag: Some(Flag::Purple),
		..card(false, 1, 0)
	};

	assert_eq!(
		card_progress(&flagged, Some(Flag::Red), &[], &TimeZone::UTC).flag,
		Some(Flag::Red)
	);
	assert_eq!(
		card_progress(&flagged, None, &[], &TimeZone::UTC).flag,
		None
	);
}
