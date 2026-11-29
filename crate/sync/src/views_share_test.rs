use crate::views_share::views_share;

#[test]
fn views_share_format() {
	let top = 876_519;

	assert_eq!(views_share(876_519, top), "100%");
	assert_eq!(views_share(438_260, top), "50%");
	assert_eq!(views_share(20_000, top), "2.3%");
	assert_eq!(views_share(500, top), "<0.1%");
	assert_eq!(views_share(0, top), "<0.1%");
}

#[test]
fn views_share_rounds_half_up() {
	assert_eq!(views_share(545, 1000), "55%");
	assert_eq!(views_share(95, 1000), "9.5%");
	assert_eq!(views_share(9995, 100_000), "10%");
	assert_eq!(views_share(1, 1000), "0.1%");
	assert_eq!(views_share(0, 0), "<0.1%");
}
