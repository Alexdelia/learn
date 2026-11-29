#[must_use]
pub(crate) fn html_from_text(text: &str) -> String {
	text.replace('&', "&amp;")
		.replace('<', "&lt;")
		.replace('>', "&gt;")
		.replace('\n', "<br>")
}

#[must_use]
pub(crate) fn text_from_html(html: &str) -> String {
	decode_entity(&strip_tag(html))
}

fn strip_tag(html: &str) -> String {
	let mut text = String::new();
	let mut rest = html;
	while let Some((before, after)) = rest.split_once('<') {
		text.push_str(&before.replace('\n', " "));
		if after.starts_with(opens_tag) {
			let (tag, after_tag) = after.split_once('>').unwrap_or((after, ""));
			apply_tag(&mut text, tag);
			rest = after_tag;
		} else {
			text.push('<');
			rest = after;
		}
	}
	text.push_str(&rest.replace('\n', " "));
	text
}

const fn opens_tag(letter: char) -> bool {
	letter.is_ascii_alphabetic() || letter == '/' || letter == '!'
}

fn apply_tag(text: &mut String, tag: &str) {
	let opening = !tag.starts_with('/');
	let name = tag
		.trim_start_matches('/')
		.split(|letter: char| letter.is_whitespace() || letter == '/')
		.next()
		.unwrap_or_default()
		.to_ascii_lowercase();
	let starts_line = text.is_empty() || text.ends_with('\n');
	if name == "br" || (opening && matches!(name.as_str(), "div" | "p") && !starts_line) {
		text.push('\n');
	}
}

fn decode_entity(text: &str) -> String {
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

#[must_use]
pub(crate) fn field_text(html: &str) -> String {
	trim_newline(&text_from_html(html)).to_owned()
}

#[must_use]
pub(crate) fn trim_newline(text: &str) -> &str {
	text.trim_end_matches('\n')
}
