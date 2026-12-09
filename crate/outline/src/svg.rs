use crate::fit::Fitted;
use core::ops::Add as _;

const STROKE_WIDTH: f64 = 0.6_f64;
const HALF_STROKE_WIDTH: f64 = 0.3_f64;

pub(crate) fn render(fitted: &Fitted) -> String {
	let path = fitted
		.ring_list
		.iter()
		.map(|ring| ring_path(ring))
		.collect::<Vec<_>>()
		.join(" ");
	format!(
		concat!(
			r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width:.1}" height="{height:.1}" viewBox="-{padding:.1} -{padding:.1} {width:.1} {height:.1}">"#,
			r#"<path fill="currentColor" fill-rule="nonzero" stroke="currentColor" stroke-width="{stroke:.1}" stroke-linejoin="round" d="{path}"/>"#,
			"</svg>\n",
		),
		height = fitted.height.add(STROKE_WIDTH),
		padding = HALF_STROKE_WIDTH,
		path = path,
		stroke = STROKE_WIDTH,
		width = fitted.width.add(STROKE_WIDTH),
	)
}

fn ring_path(ring: &[(f64, f64)]) -> String {
	let open_ring = ring.split_last().map_or(ring, |(_, open)| open);
	let point_text = open_ring
		.iter()
		.map(|&(x, y)| format!("{x:.1} {y:.1}"))
		.collect::<Vec<_>>()
		.join("L");
	format!("M{point_text}Z")
}
