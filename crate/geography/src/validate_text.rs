use crate::item::Item;
use crate::validate::Problem;

const QUOTE: char = '"';
const COMMA: char = ',';

pub(crate) fn text_problem_list(item: &Item) -> Vec<Problem> {
	let name_quote = [
		("name.official", Some(item.name.official.as_str())),
		("name.long", item.name.long.as_deref()),
	]
	.into_iter()
	.filter(|&(_, text)| text.is_some_and(|found| found.contains(QUOTE)))
	.map(|(field, _)| Problem::Quote(field));
	let variant_quote = item
		.name
		.variant_list
		.iter()
		.filter(|variant| variant.contains(QUOTE))
		.map(|_| Problem::Quote("name.variant"));
	let former_quote = item
		.name
		.former_list
		.iter()
		.filter(|former| former.contains(QUOTE))
		.map(|_| Problem::Quote("name.former"));
	let city_quote = item
		.capital_list
		.iter()
		.filter(|capital| capital.city.contains(QUOTE))
		.map(|_| Problem::Quote("capital.city"));
	let city_comma = item
		.capital_list
		.iter()
		.filter(|capital| capital.city.contains(COMMA))
		.map(|_| Problem::CommaInCapital);
	name_quote
		.chain(variant_quote)
		.chain(former_quote)
		.chain(city_quote)
		.chain(city_comma)
		.collect()
}
