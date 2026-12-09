use crate::item::parse_item;
use crate::picture_kind::PictureKind;

#[test]
fn kind_round_trips_text() {
	for (kind, text) in [
		(PictureKind::Flag, "flag"),
		(PictureKind::Landmark, "landmark"),
		(PictureKind::Map, "map"),
		(PictureKind::Namesake, "namesake"),
		(PictureKind::Nature, "nature"),
		(PictureKind::Outline, "outline"),
		(PictureKind::Pure, "pure"),
		(PictureKind::Use, "use"),
	] {
		assert_eq!(kind.to_string(), text);
		assert_eq!(kind.to_string().parse(), Ok(kind));
	}
}

#[test]
fn event_and_person_round_trip() {
	for (kind, text) in [
		(PictureKind::Event, "event"),
		(PictureKind::Person, "person"),
	] {
		assert_eq!(kind.to_string(), text);
		assert_eq!(text.parse(), Ok(kind));
	}
}

#[test]
fn unknown_kind_is_error() {
	assert_eq!(
		"ore".parse::<PictureKind>(),
		Err("unknown picture kind ore".to_owned())
	);
}

#[test]
fn geography_kind_parses_in_picture_table() {
	let item = parse_item(
		"id = \"a\"\nkind = \"element\"\nname = \"A\"\nhook = \"h\"\n[[picture]]\nslot = 1\nkind = \"outline\"\nfile = \"picture-1.png\"\n",
	)
	.unwrap();

	assert_eq!(item.picture(1).unwrap().kind, PictureKind::Outline);
}
