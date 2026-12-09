use core::mem;

use crate::bitmap::Bitmap;
use crate::commons::Fetched;
use crate::error::Error;
use crate::jpeg::jpeg;
use crate::palette_png::palette_png;
use crate::plain_png::plain_png;

const JPG: &str = "jpg";
const PNG: &str = "png";
const SVG: &str = "svg";

struct Candidate {
	bytes: Vec<u8>,
	extension: String,
}

pub fn compact(mut fetched: Fetched) -> Result<Fetched, Error> {
	let (raster, photo) = if fetched.extension == PNG {
		png_candidate_pair(&mut fetched)?
	} else {
		(kept(&mut fetched), None)
	};
	let smallest = photo
		.filter(|candidate| candidate.bytes.len() < raster.bytes.len())
		.unwrap_or(raster);
	let winner = fetched
		.original
		.as_ref()
		.filter(|svg| svg.len() <= smallest.bytes.len())
		.map_or(smallest, |svg| candidate(svg.clone(), SVG));
	Ok(Fetched {
		bytes: winner.bytes,
		extension: winner.extension,
		..fetched
	})
}

fn candidate(bytes: Vec<u8>, extension: &str) -> Candidate {
	Candidate {
		bytes,
		extension: extension.to_owned(),
	}
}

fn kept(fetched: &mut Fetched) -> Candidate {
	Candidate {
		bytes: mem::take(&mut fetched.bytes),
		extension: mem::take(&mut fetched.extension),
	}
}

fn png_candidate_pair(fetched: &mut Fetched) -> Result<(Candidate, Option<Candidate>), Error> {
	let decoded = Bitmap::from_png(&fetched.bytes)?;
	let decoded_height = decoded.height;
	let bitmap = match fetched.drawn_height {
		Some(height) => decoded.cropped_to(height),
		None => decoded,
	};
	let is_cropped = bitmap.height < decoded_height;
	let fetched_bytes = mem::take(&mut fetched.bytes);
	palette_png(&bitmap)
		.and_then(|palette| palette_or_floor(palette, fetched_bytes, &bitmap, is_cropped))
		.and_then(|png| jpeg(&bitmap).map(|photo| (png, photo)))
		.map(|(png, photo)| {
			(
				candidate(png, PNG),
				photo.map(|bytes| candidate(bytes, JPG)),
			)
		})
}

fn palette_or_floor(
	palette: Option<Vec<u8>>,
	fetched_bytes: Vec<u8>,
	bitmap: &Bitmap,
	is_cropped: bool,
) -> Result<Vec<u8>, Error> {
	match palette {
		Some(png) => Ok(png),
		None if is_cropped => plain_png(bitmap),
		None => Ok(fetched_bytes),
	}
}
