const MARKER_LIST: [&[u8]; 5] = [
	b"<text",
	b"<switch",
	b"<image",
	b"<foreignObject",
	b"<filter",
];

pub(crate) fn is_plain(svg: &[u8]) -> bool {
	MARKER_LIST
		.iter()
		.all(|marker| !svg.windows(marker.len()).any(|window| window == *marker))
}
