use html_text::text_from_html;

const TALK_PAGE: &str = "User_talk:";
const STYLE_ATTRIBUTE: &str = "style";
const HIDDEN_DECLARATION: &str = "display:none";

pub(crate) fn clean(html: &str) -> String {
	text_from_html(without_talk_link(&without_hidden(html)))
		.split_whitespace()
		.collect::<Vec<_>>()
		.join(" ")
}

fn without_hidden(html: &str) -> String {
	let mut visible = String::new();
	let mut rest = html;
	while let Some((before, after_open)) = rest.split_once('<') {
		visible.push_str(before);
		let Some((tag, tail)) = after_open.split_once('>') else {
			visible.push('<');
			rest = after_open;
			break;
		};
		if let Some((junk, _)) = tag.rsplit_once('<') {
			let (skipped, remaining) = after_open.split_at(junk.len());
			visible.push('<');
			visible.push_str(skipped);
			rest = remaining;
			continue;
		}
		rest = tail;
		if is_hidden(tag) {
			if !tag.ends_with('/') {
				rest = after_close(tail, tag_name(tag)).unwrap_or(tail);
			}
		} else {
			visible.push('<');
			visible.push_str(tag);
			visible.push('>');
		}
	}
	visible.push_str(rest);
	visible
}

fn is_hidden(tag: &str) -> bool {
	style_declaration(&tag.to_ascii_lowercase()).is_some_and(|style| {
		style
			.split_whitespace()
			.collect::<String>()
			.contains(HIDDEN_DECLARATION)
	})
}

fn style_declaration(tag: &str) -> Option<&str> {
	tag.match_indices(STYLE_ATTRIBUTE)
		.find_map(|(position, _)| style_value(tag, position))
}

fn style_value(tag: &str, position: usize) -> Option<&str> {
	let (before, from_name) = tag.split_at(position);
	if !before.ends_with(|character: char| character.is_ascii_whitespace()) {
		return None;
	}
	let value = from_name
		.split_at(STYLE_ATTRIBUTE.len())
		.1
		.trim_start()
		.strip_prefix('=')?
		.trim_start();
	let opening = value
		.chars()
		.next()
		.filter(|character| matches!(character, '"' | '\''));
	opening.map_or_else(
		|| value.split_whitespace().next(),
		|quote| value.split(quote).nth(1),
	)
}

fn tag_name(tag: &str) -> &str {
	tag.split(|character: char| !character.is_ascii_alphanumeric())
		.next()
		.unwrap_or_default()
}

fn after_close<'html>(html: &'html str, name: &str) -> Option<&'html str> {
	let mut depth = 1_usize;
	let mut rest = html;
	while let Some((_, after_open)) = rest.split_once('<') {
		let (tag, tail) = after_open.split_once('>')?;
		if let Some((junk, _)) = tag.rsplit_once('<') {
			rest = after_open.split_at(junk.len()).1;
			continue;
		}
		rest = tail;
		if let Some(closing) = tag.strip_prefix('/') {
			if tag_name(closing).eq_ignore_ascii_case(name) {
				depth = depth.saturating_sub(1);
			}
		} else if tag_name(tag).eq_ignore_ascii_case(name) && !tag.ends_with('/') {
			depth = depth.saturating_add(1);
		} else {
			continue;
		}
		if depth == 0 {
			return Some(rest);
		}
	}
	None
}

fn without_talk_link(html: &str) -> &str {
	html.trim_end()
		.strip_suffix(')')
		.and_then(|rest| rest.rsplit_once('('))
		.filter(|&(_, group)| group.contains(TALK_PAGE))
		.map_or(html, |(before, _)| before)
}
