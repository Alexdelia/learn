use item::PictureKind;

pub(crate) const fn is_plain(kind: PictureKind) -> bool {
	matches!(
		kind,
		PictureKind::Flag | PictureKind::Map | PictureKind::Outline
	)
}
