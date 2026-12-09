use crate::currency::Currency;

#[must_use]
pub(crate) fn line_list(currency_list: &[Currency]) -> Vec<String> {
	currency_list.iter().map(line).collect()
}

#[must_use]
pub(crate) fn typed(currency_list: &[Currency]) -> String {
	currency_list
		.iter()
		.map(|currency| currency.name.as_str())
		.collect::<Vec<&str>>()
		.join(", ")
}

fn line(currency: &Currency) -> String {
	let detail_list: Vec<&str> = [currency.code.as_deref(), currency.symbol.as_deref()]
		.into_iter()
		.flatten()
		.collect();
	if detail_list.is_empty() {
		currency.name.clone()
	} else {
		format!("{} ({})", currency.name, detail_list.join(", "))
	}
}
