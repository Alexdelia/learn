use crate::currency::Currency;
use crate::currency_text::{line_list, typed};

fn currency(name: &str, code: Option<&str>, symbol: Option<&str>) -> Currency {
	Currency {
		code: code.map(str::to_owned),
		name: name.to_owned(),
		symbol: symbol.map(str::to_owned),
	}
}

fn euro_and_franc() -> Vec<Currency> {
	vec![
		currency("Euro", Some("EUR"), Some("\u{20ac}")),
		currency("CFP franc", Some("XPF"), None),
	]
}

#[test]
fn typed_joins_names() {
	assert_eq!(typed(&euro_and_franc()), "Euro, CFP franc");
}

#[test]
fn line_list_names_code_and_symbol() {
	assert_eq!(
		line_list(&euro_and_franc()),
		["Euro (EUR, \u{20ac})", "CFP franc (XPF)"]
	);
}

#[test]
fn line_of_symbol_alone_and_of_bare_name() {
	assert_eq!(
		line_list(&[
			currency("Somaliland shilling", None, Some("Sl.Sh.")),
			currency("Transnistrian ruble", None, None),
		]),
		["Somaliland shilling (Sl.Sh.)", "Transnistrian ruble"]
	);
}

#[test]
fn no_currency_gives_empty_text() {
	assert_eq!(line_list(&[]), Vec::<String>::new());
	assert_eq!(typed(&[]), "");
}
