use crate::drawable::is_drawable;
use crate::feature::Feature;
use crate::fitted_outline::fitted_outline;
use crate::svg::render;

#[must_use]
pub fn outline_svg(feature: &Feature) -> Option<String> {
	let fitted = fitted_outline(feature);
	is_drawable(&fitted).then(|| render(&fitted))
}
