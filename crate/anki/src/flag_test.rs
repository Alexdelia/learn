use crate::flag::Flag;

const ALL: [(Flag, u8, &str); 7] = [
	(Flag::Red, 1, "red"),
	(Flag::Orange, 2, "orange"),
	(Flag::Green, 3, "green"),
	(Flag::Blue, 4, "blue"),
	(Flag::Pink, 5, "pink"),
	(Flag::Turquoise, 6, "turquoise"),
	(Flag::Purple, 7, "purple"),
];

#[test]
fn number_round_trips_for_every_color() {
	for (flag, number, _) in ALL {
		assert_eq!(flag.number(), number);
		assert_eq!(Flag::from_number(number), Some(flag));
	}
}

#[test]
fn zero_and_eight_are_no_flag() {
	assert_eq!(Flag::from_number(0), None);
	assert_eq!(Flag::from_number(8), None);
	assert_eq!(Flag::from_number(u8::MAX), None);
}

#[test]
fn name_round_trips_for_every_color() {
	for (flag, _, name) in ALL {
		assert_eq!(flag.name(), name);
		assert_eq!(Flag::from_name(name), Some(flag));
	}
}

#[test]
fn unknown_name_is_none() {
	assert_eq!(Flag::from_name("black"), None);
	assert_eq!(Flag::from_name("Red"), None);
	assert_eq!(Flag::from_name(""), None);
}

#[test]
fn display_writes_name() {
	for (flag, _, name) in ALL {
		assert_eq!(flag.to_string(), name);
	}
}

#[test]
fn flags_order_by_number() {
	assert!(Flag::Red < Flag::Purple);
}
