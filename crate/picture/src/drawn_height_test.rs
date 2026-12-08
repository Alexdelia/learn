use crate::drawn_height::drawn_height;

#[test]
fn el_salvador_flag() {
	assert_eq!(drawn_height(1005, 567, 500), Some(282));
}

#[test]
fn ecuador_flag() {
	assert_eq!(drawn_height(1440, 960, 500), Some(333));
}

#[test]
fn denmark_map() {
	assert_eq!(drawn_height(2045, 1720, 500), Some(420));
}

#[test]
fn globe() {
	assert_eq!(drawn_height(500, 500, 500), Some(500));
}

#[test]
fn zero_width_is_none() {
	assert_eq!(drawn_height(0, 10, 500), None);
}

#[test]
fn overflowing_height_saturates() {
	assert_eq!(drawn_height(1, u64::MAX, u64::MAX), Some(u32::MAX));
}

#[test]
fn zero_height_is_none() {
	assert_eq!(drawn_height(10, 0, 500), None);
}

#[test]
fn product_below_width_is_none() {
	assert_eq!(drawn_height(1000, 1, 500), None);
}
