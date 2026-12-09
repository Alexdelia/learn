use crate::fit::Fitted;
use crate::svg::render;

const FRAME: [(f64, f64); 4] = [(0.0, 0.0), (200.0, 0.0), (200.0, 100.0), (0.0, 0.0)];
const HOLE: [(f64, f64); 4] = [(10.0, 10.0), (20.0, 10.0), (20.0, 20.0), (10.0, 10.0)];
const UNROUNDED: [(f64, f64); 4] = [(0.04, 0.96), (1.0, 0.0), (0.0, 0.0), (0.04, 0.96)];

#[test]
fn single_path_fits_view_box() {
	let fitted = Fitted {
		height: 100.0,
		ring_list: vec![FRAME.to_vec(), HOLE.to_vec()],
		width: 200.0,
	};

	assert_eq!(
		render(&fitted),
		concat!(
			r#"<svg xmlns="http://www.w3.org/2000/svg" width="200.6" height="100.6" viewBox="-0.3 -0.3 200.6 100.6">"#,
			r#"<path fill="currentColor" fill-rule="nonzero" stroke="currentColor" stroke-width="0.6" stroke-linejoin="round" d="M0.0 0.0L200.0 0.0L200.0 100.0Z M10.0 10.0L20.0 10.0L20.0 20.0Z"/>"#,
			"</svg>\n",
		)
	);
}

#[test]
fn coordinate_rounds_to_tenth() {
	let fitted = Fitted {
		height: 1.0,
		ring_list: vec![UNROUNDED.to_vec()],
		width: 1.0,
	};

	assert!(render(&fitted).contains(r#"d="M0.0 1.0L1.0 0.0L0.0 0.0Z""#));
}

#[test]
fn stroke_closes_seam() {
	let fitted = Fitted {
		height: 1.0,
		ring_list: vec![UNROUNDED.to_vec()],
		width: 1.0,
	};

	assert!(render(&fitted).contains(
		r#"fill="currentColor" fill-rule="nonzero" stroke="currentColor" stroke-width="0.6" stroke-linejoin="round""#
	));
}

#[test]
fn view_box_padded_by_half_stroke() {
	let fitted = Fitted {
		height: 1.0,
		ring_list: vec![UNROUNDED.to_vec()],
		width: 1.0,
	};

	assert!(render(&fitted).contains(r#"width="1.6" height="1.6" viewBox="-0.3 -0.3 1.6 1.6""#));
}
