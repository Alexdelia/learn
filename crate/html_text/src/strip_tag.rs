pub(crate) fn strip_tag(html: &str) -> String {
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
