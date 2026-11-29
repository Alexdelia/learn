use std::path::Path;
use std::{fs, io};

const CARD_FILE_LIST: [(&str, &str); 11] = [
	("fact_front.html", "{{hook}}"),
	("fact_back.html", "fact"),
	(
		"picture_front.html",
		"{{#picture_@slot@}}{{caption_@slot@}}{{/picture_@slot@}}",
	),
	("picture_back.html", "picture"),
	("table_front.html", "{{#number}}{{number}}{{/number}}"),
	("table_back.html", "table"),
	("symbol_front.html", "{{#symbol}}{{symbol}}{{/symbol}}"),
	("symbol_back.html", "symbol"),
	("style.css", "css"),
	("head.css", "head"),
	("table.css", "table"),
];

pub fn write_card_fixture(card_dir: &Path) -> io::Result<()> {
	fs::create_dir_all(card_dir)?;
	for (name, text) in CARD_FILE_LIST {
		fs::write(card_dir.join(name), text)?;
	}
	Ok(())
}
