use anki::{Error, NoteInfo};

enum Kind {
	Deck,
	Model,
	Tag,
}

struct Term {
	kind: Kind,
	value: String,
}

pub(crate) struct Query {
	term_list: Vec<Term>,
}

impl Query {
	pub(crate) fn matches(&self, note: &NoteInfo, deck: &str) -> bool {
		self.term_list.iter().all(|term| match term.kind {
			Kind::Deck => deck == term.value,
			Kind::Model => note.model_name == term.value,
			Kind::Tag => note.tag_list.contains(&term.value),
		})
	}

	pub(crate) fn parse(query: &str) -> Result<Self, Error> {
		let term_list = query
			.split_whitespace()
			.map(parse_term)
			.collect::<Result<_, _>>()?;
		Ok(Self { term_list })
	}
}

fn parse_term(token: &str) -> Result<Term, Error> {
	let (key, value) = token.split_once(':').unwrap_or((token, ""));
	let kind = match key {
		"deck" => Kind::Deck,
		"note" => Kind::Model,
		"tag" => Kind::Tag,
		_ => {
			return Err(Error::Anki(format!(
				"fake collection: unsupported search {token}"
			)));
		}
	};
	Ok(Term {
		kind,
		value: value.trim_matches('"').to_owned(),
	})
}
