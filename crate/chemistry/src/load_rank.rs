use rank::RankFile;
use store::Store;
use subject::Error;

pub(crate) fn load_rank(store: &Store) -> Result<Option<RankFile>, Error> {
	rank::load(store).map_err(|error| Error::Load(error.to_string()))
}
