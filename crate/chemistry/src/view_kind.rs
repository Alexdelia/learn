use item::Kind;
use subject::ItemView;

pub(crate) fn view_kind(view: &ItemView) -> Kind {
	view.field
		.get("kind")
		.and_then(|kind| kind.parse().ok())
		.unwrap_or(Kind::Element)
}
