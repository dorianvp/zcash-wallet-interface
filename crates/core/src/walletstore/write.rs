use zcash_primitives::zip32::{AccountId, DiversifierIndex};
use zcash_protocol::{consensus::BlockHeight, TxId};

use crate::{
    types::{BlockMeta, ViewingKeyMaterial, WalletInit},
    walletstore::read::{NoteRecord, TxRecord, TxStatus, UtxoRecord},
};

pub trait WalletStoreWrite {
    type Error;

    fn create_account_from_init(
        &mut self,
        init: WalletInit,
        name: Option<String>,
        birthday: Option<BlockHeight>,
    ) -> Result<AccountId, Self::Error>;

    fn set_default_account(&mut self, account: AccountId) -> Result<(), Self::Error>;

    fn import_viewing_key(
        &mut self,
        vk: ViewingKeyMaterial,
        name: Option<String>,
        birthday: Option<BlockHeight>,
    ) -> Result<AccountId, Self::Error>;

    fn ensure_address_index(
        &mut self,
        account: AccountId,
        index: DiversifierIndex,
    ) -> Result<(), Self::Error>;

    fn put_block_meta(&mut self, meta: BlockMeta) -> Result<(), Self::Error>;
    fn set_max_scanned_height(&mut self, height: BlockHeight) -> Result<(), Self::Error>;

    fn put_received_note(&mut self, note: NoteRecord) -> Result<(), Self::Error>;
    fn mark_note_spent(
        &mut self,
        account: AccountId,
        note_hint: Vec<u8>,
        spending_tx: TxId,
    ) -> Result<(), Self::Error>;

    fn put_utxo(&mut self, utxo: UtxoRecord) -> Result<(), Self::Error>;
    fn mark_utxo_spent(
        &mut self,
        account: AccountId,
        utxo_hint: Vec<u8>,
        spending_tx: TxId,
    ) -> Result<(), Self::Error>;

    fn put_tx(&mut self, tx: TxRecord) -> Result<(), Self::Error>;
    fn update_tx_status(&mut self, txid: TxId, status: TxStatus) -> Result<(), Self::Error>;

    fn rewind_to_height(&mut self, height: BlockHeight) -> Result<(), Self::Error>;

    // --- Atomicity boundary --- TODO: I think this is weird, maybe it is not generic enough
    fn commit(&mut self) -> Result<(), Self::Error>;
}
