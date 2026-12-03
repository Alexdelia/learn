use anki::Error;

#[derive(Debug, Default)]
pub(crate) struct SyncGate {
	pub full_sync_required: bool,
	pub schema_changed: bool,
}

impl SyncGate {
	pub(crate) fn check(&self) -> Result<(), Error> {
		if self.full_sync_required || self.schema_changed {
			return Err(Error::FullSyncNeeded(
				"fake collection: full sync needed".to_owned(),
			));
		}
		Ok(())
	}

	pub(crate) fn upload_done(&mut self) {
		*self = Self::default();
	}
}
