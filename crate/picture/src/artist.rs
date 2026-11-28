pub(crate) fn clean(html: &str) -> String {
	decode_entity_list(&strip_tag_list(html))
		.split_whitespace()
		.collect::<Vec<_>>()
		.join(" ")
}

fn strip_tag_list(html: &str) -> String {
	let mut part = html.split('<');
	let mut text = part.next().unwrap_or_default().to_owned();
	for after_tag in part.filter_map(|piece| piece.split_once('>').map(|(_, rest)| rest)) {
		text.push_str(after_tag);
	}
	text
}

fn decode_entity_list(text: &str) -> String {
	let mut decoded = String::new();
	let mut rest = text;
	while let Some((before, after)) = rest.split_once('&') {
		decoded.push_str(before);
		let entity_end = after
			.split_once(';')
			.and_then(|(name, tail)| Some((entity(name)?, tail)));
		if let Some((character, tail)) = entity_end {
			decoded.push(character);
			rest = tail;
		} else {
			decoded.push('&');
			rest = after;
		}
	}
	decoded.push_str(rest);
	decoded
}

fn entity(name: &str) -> Option<char> {
	match name {
		"amp" => Some('&'),
		"lt" => Some('<'),
		"gt" => Some('>'),
		"quot" => Some('"'),
		_ => name.strip_prefix('#').and_then(numeric_entity),
	}
}

fn numeric_entity(digit: &str) -> Option<char> {
	let code = digit
		.strip_prefix(['x', 'X'])
		.map_or_else(|| digit.parse(), |hex| u32::from_str_radix(hex, 16));
	code.ok().and_then(char::from_u32)
}
