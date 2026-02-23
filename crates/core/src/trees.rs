use zcash_protocol::consensus::BlockHeight;

pub trait WalletStoreTrees {
    type Error;

    fn put_sapling_tree_checkpoint(
        &mut self,
        height: BlockHeight,
        checkpoint: Vec<u8>,
    ) -> Result<(), Self::Error>;

    fn put_orchard_tree_checkpoint(
        &mut self,
        height: BlockHeight,
        checkpoint: Vec<u8>,
    ) -> Result<(), Self::Error>;

    fn get_sapling_tree_checkpoint(
        &self,
        height: BlockHeight,
    ) -> Result<Option<Vec<u8>>, Self::Error>;

    fn get_orchard_tree_checkpoint(
        &self,
        height: BlockHeight,
    ) -> Result<Option<Vec<u8>>, Self::Error>;
}
