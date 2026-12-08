mod decode_entity;
#[cfg(test)]
mod decode_entity_test;
mod field_text;
#[cfg(test)]
mod field_text_test;
mod html_from_text;
#[cfg(test)]
mod html_from_text_test;
mod strip_tag;
#[cfg(test)]
mod strip_tag_test;
mod text_from_html;
#[cfg(test)]
mod text_from_html_test;

pub use field_text::{field_text, trim_newline};
pub use html_from_text::html_from_text;
pub use text_from_html::text_from_html;
