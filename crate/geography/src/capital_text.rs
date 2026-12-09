use crate::capital::Capital;
use crate::capital_role::CapitalRole;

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
	let role = if capital.role == CapitalRole::Official {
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
