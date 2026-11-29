pub(crate) fn decode_entity(text: &str) -> String {
	let mut decoded = String::new();
	let mut rest = text;
	while let Some((before, after)) = rest.split_once('&') {
		decoded.push_str(before);
		let entity = after
			.split_once(';')
			.and_then(|(name, tail)| entity_char(name).map(|found| (found, tail)));
		if let Some((found, tail)) = entity {
			decoded.push(found);
			rest = tail;
		} else {
			decoded.push('&');
			rest = after;
		}
	}
	decoded.push_str(rest);
	decoded
}

fn entity_char(name: &str) -> Option<char> {
	match name {
		"amp" => Some('&'),
		"apos" => Some('\''),
		"gt" => Some('>'),
		"lt" => Some('<'),
		"nbsp" => Some(' '),
		"quot" => Some('"'),
		_ => numeric_entity(name.strip_prefix('#')?),
	}
}

fn numeric_entity(digit: &str) -> Option<char> {
	let code = digit
		.strip_prefix(['x', 'X'])
		.map_or_else(|| digit.parse(), |hex| u32::from_str_radix(hex, 16));
	code.ok().and_then(char::from_u32)
}
