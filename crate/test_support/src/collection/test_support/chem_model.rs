use anki::{Model, Template};

pub(crate) fn guarded(name: &str, field: &str) -> Template {
	Template {
		front: format!(" {{{{#{field}}}}}{{{{{field}}}}}{{{{/{field}}}}}"),
		..template(name)
	}
}

pub(crate) fn model() -> Model {
	Model {
		name: "Chem".to_owned(),
		field_list: vec!["name".to_owned(), "symbol".to_owned()],
		css: String::new(),
		template_list: vec![
			template("image"),
			template("name"),
			guarded("symbol", "symbol"),
		],
	}
}

pub(crate) fn template(name: &str) -> Template {
	Template {
		name: name.to_owned(),
		front: String::new(),
		back: String::new(),
	}
}
