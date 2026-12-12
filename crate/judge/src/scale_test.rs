use crate::feedback::{Mark, Scale, Tick};
use crate::scale::{mark, scale};

fn tick(value: i64, label: &str) -> Tick {
	Tick {
		label: label.to_owned(),
		value,
	}
}

#[test]
fn number_ticks_and_range() {
	assert_eq!(
		scale(-20, 15, 30, "%"),
		Scale {
			close_limit: 15,
			gap: -20,
			label: "-20%".to_owned(),
			range: 45,
			tick_list: vec![
				tick(-30, "-30"),
				tick(-15, "-15"),
				tick(0, "0"),
				tick(15, "+15"),
				tick(30, "+30"),
			],
			wrong_limit: 30,
		}
	);
}

#[test]
fn share_ticks_and_range() {
	assert_eq!(
		scale(5, 5, 10, "pp"),
		Scale {
			close_limit: 5,
			gap: 5,
			label: "+5pp".to_owned(),
			range: 15,
			tick_list: vec![
				tick(-10, "-10"),
				tick(-5, "-5"),
				tick(0, "0"),
				tick(5, "+5"),
				tick(10, "+10"),
			],
			wrong_limit: 10,
		}
	);
}

#[test]
fn zero_label_has_no_sign() {
	assert_eq!(scale(0, 15, 30, "%").label, "0%");
	assert_eq!(scale(0, 5, 10, "pp").label, "0pp");
}

#[test]
fn limits_inclusive() {
	assert_eq!(mark(15, 15, 30), Mark::Right);
	assert_eq!(mark(-15, 15, 30), Mark::Right);
	assert_eq!(mark(16, 15, 30), Mark::Close);
	assert_eq!(mark(-30, 15, 30), Mark::Close);
	assert_eq!(mark(31, 15, 30), Mark::Wrong);
	assert_eq!(mark(-31, 15, 30), Mark::Wrong);
}

#[test]
fn range_saturates() {
	assert_eq!(scale(0, 200, 255, "%").range, 255);
}
