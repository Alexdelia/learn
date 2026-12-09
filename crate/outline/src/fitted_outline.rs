use crate::antimeridian::contiguous_longitude;
use crate::feature::Feature;
use crate::fit::{Fitted, fit};
use crate::frame::frame;
use crate::projection::project;
use crate::simplify::simplify;

pub(crate) fn fitted_outline(feature: &Feature) -> Fitted {
	let framed = frame(&project(&contiguous_longitude(&feature.polygon_list)));
	fit(&simplify(&fit(&framed).ring_list))
}
