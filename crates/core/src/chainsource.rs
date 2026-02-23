use zcash_primitives::{block::BlockHash, transaction::Transaction};
use zcash_protocol::{consensus::BlockHeight, TxId};

use crate::types::{CompactBlockBytes, ScanRange};

pub trait ChainSource {
    type Error;

    fn tip_height(&self) -> Result<BlockHeight, Self::Error>;

    /// Fetch compact blocks suitable for scanning.
    fn get_compact_block_range(
        &self,
        range: ScanRange,
    ) -> Result<Vec<CompactBlockBytes>, Self::Error>;

    fn block_hash(&self, height: BlockHeight) -> Result<Option<BlockHash>, Self::Error>;

    fn broadcast_tx(&self, tx: &Transaction) -> Result<TxId, Self::Error>;

    fn get_raw_tx(&self, txid: TxId) -> Result<Option<Transaction>, Self::Error>;
}
