use crate::capital::Capital;

const PLAIN_ROLE: &str = "official";

#[must_use]
pub(crate) fn line_list(capital_list: &[Capital]) -> String {
	capital_list
		.iter()
		.map(line)
		.collect::<Vec<String>>()
		.join("\n")
}

#[must_use]
pub(crate) fn typed(capital_list: &[Capital]) -> String {
	capital_list
		.iter()
		.map(|capital| capital.city.as_str())
		.collect::<Vec<&str>>()
		.join(", ")
}

fn line(capital: &Capital) -> String {
	let role = if capital.role == PLAIN_ROLE {
		String::new()
	} else {
		format!(" ({})", capital.role)
	};
	let note = capital
		.note
		.as_ref()
		.map_or_default(|text| format!(": {text}"));
	format!("{}{role}{note}", capital.city)
}
