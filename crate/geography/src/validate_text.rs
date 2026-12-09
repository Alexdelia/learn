use crate::item::Item;
use crate::validate::Problem;

const QUOTE: char = '"';
const COMMA: char = ',';

pub(crate) fn text_problem_list(item: &Item) -> Vec<Problem> {
	let quote = quotable_text_list(item)
		.into_iter()
		.filter(|&(_, text)| text.contains(QUOTE))
		.map(|(field, _)| Problem::Quote(field));
	let comma = typed_list_text_list(item)
		.into_iter()
		.filter(|&(_, text)| text.contains(COMMA))
		.map(|(problem, _)| problem);
	quote.chain(comma).collect()
}

fn quotable_text_list(item: &Item) -> Vec<(&'static str, &str)> {
	let name = &item.name;
	[
		("name.official", Some(name.official.as_str())),
		("name.long", name.long.as_deref()),
	]
	.into_iter()
	.filter_map(|(field, text)| text.map(|found| (field, found)))
	.chain(tagged("name.variant", &name.variant_list))
	.chain(tagged("name.former", &name.former_list))
	.chain(tagged("capital.city", capital_city_list(item)))
	.chain(tagged("currency.name", currency_name_list(item)))
	.chain(tagged("script", &item.script_list))
	.chain(tagged("language", language_name_list(item)))
	.chain(tagged("host", &item.host_list))
	.collect()
}

fn typed_list_text_list(item: &Item) -> Vec<(Problem, &str)> {
	tagged(Problem::CommaInCapital, capital_city_list(item))
		.chain(tagged(Problem::CommaInCurrency, currency_name_list(item)))
		.chain(tagged(Problem::CommaInScript, &item.script_list))
		.chain(tagged(Problem::CommaInLanguage, language_name_list(item)))
		.chain(tagged(Problem::CommaInHost, &item.host_list))
		.collect()
}

fn capital_city_list(item: &Item) -> impl Iterator<Item = &String> {
	item.capital_list.iter().map(|capital| &capital.city)
}

fn currency_name_list(item: &Item) -> impl Iterator<Item = &String> {
	item.currency_list.iter().map(|currency| &currency.name)
}

fn language_name_list(item: &Item) -> impl Iterator<Item = &String> {
	let language = &item.language;
	language
		.official_list
		.iter()
		.chain(&language.second_list)
		.chain(&language.minority_list)
		.chain(language.spoken_list.iter().map(|spoken| &spoken.name))
}

fn tagged<'text, T, L>(tag: T, text_list: L) -> impl Iterator<Item = (T, &'text str)>
where
	T: Clone,
	L: IntoIterator<Item = &'text String>,
{
	text_list
		.into_iter()
		.map(move |text| (tag.clone(), text.as_str()))
}
