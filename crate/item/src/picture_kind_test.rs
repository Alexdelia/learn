use crate::picture_kind::PictureKind;

#[test]
fn kind_round_trips_text() {
	for (kind, text) in [
		(PictureKind::Namesake, "namesake"),
		(PictureKind::Nature, "nature"),
		(PictureKind::Pure, "pure"),
		(PictureKind::Use, "use"),
	] {
		assert_eq!(kind.to_string(), text);
		assert_eq!(kind.to_string().parse(), Ok(kind));
	}
}

#[test]
fn unknown_kind_is_error() {
	assert_eq!(
		"ore".parse::<PictureKind>(),
		Err("unknown picture kind ore".to_owned())
	);
}
