use crate::svg_safety::is_plain;

#[test]
fn plain_svg_is_plain() {
	assert!(is_plain(b"<svg><path d=\"M0 0\"/></svg>"));
}

#[test]
fn each_marker_makes_svg_unsafe() {
	for marker in ["<text", "<switch", "<image", "<foreignObject", "<filter"] {
		let svg = format!("<svg>{marker} x=\"1\"/></svg>");

		assert!(!is_plain(svg.as_bytes()), "{marker}");
	}
}

#[test]
fn marker_is_case_sensitive() {
	assert!(is_plain(b"<svg><TEXT/></svg>"));
}

#[test]
fn empty_svg_is_plain() {
	assert!(is_plain(b""));
}
