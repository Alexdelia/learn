use html_text::text_from_html;

const TALK_PAGE: &str = "User_talk:";

pub(crate) fn clean(html: &str) -> String {
	text_from_html(without_talk_link(html))
		.split_whitespace()
		.collect::<Vec<_>>()
		.join(" ")
}

fn without_talk_link(html: &str) -> &str {
	html.trim_end()
		.strip_suffix(')')
		.and_then(|rest| rest.rsplit_once('('))
		.filter(|&(_, group)| group.contains(TALK_PAGE))
		.map_or(html, |(before, _)| before)
}
