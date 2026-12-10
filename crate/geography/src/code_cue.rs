use crate::code::Code;

const FAMOUS_TLD_LIST: [&str; 5] = [".tv", ".io", ".ai", ".me", ".uk"];

#[must_use]
pub(crate) fn field_list(code: Option<&Code>) -> [(&'static str, String); 2] {
	[
		("tld_cue", code.map_or_default(tld_cue)),
		("ioc_cue", code.map_or_default(ioc_cue)),
	]
}

fn tld_cue(code: &Code) -> String {
	let own = code
		.alpha_2
		.as_deref()
		.map(|alpha_2| format!(".{}", alpha_2.to_lowercase()));
	let notable = code
		.tld_list
		.iter()
		.any(|tld| Some(tld) != own.as_ref() || FAMOUS_TLD_LIST.contains(&tld.as_str()));
	if notable {
		code.tld_list.join(", ")
	} else {
		String::new()
	}
}

fn ioc_cue(code: &Code) -> String {
	match code.ioc.as_deref() {
		Some(ioc) if code.alpha_3.as_deref() != Some(ioc) => ioc.to_owned(),
		_ => String::new(),
	}
}
