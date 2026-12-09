use crate::framing::Framing;

#[test]
fn framing_displays_lowercase() {
	for (framing, text) in [
		(Framing::Globe, "globe"),
		(Framing::Inset, "inset"),
		(Framing::Region, "region"),
	] {
		assert_eq!(framing.to_string(), text);
	}
}
