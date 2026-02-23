use zcash_keys::address::UnifiedAddress;
use zcash_primitives::zip32::{AccountId, DiversifierIndex};
use zcash_protocol::{consensus::BlockHeight, TxId};

use crate::types::{Balance, BlockMeta};

pub trait WalletStoreRead {
    type Error;

    // --- Wallet identity / configuration ---
    fn network_id(&self) -> Result<String, Self::Error>; // or a stronger enum you define
    fn wallet_birthday(&self) -> Result<Option<BlockHeight>, Self::Error>;

    // --- Accounts / keys ---
    fn list_accounts(&self) -> Result<Vec<AccountId>, Self::Error>;
    fn account_name(&self, account: AccountId) -> Result<Option<String>, Self::Error>;

    fn get_default_account(&self) -> Result<Option<AccountId>, Self::Error>;

    // Store may hold viewing/spending capabilities in whatever representation you choose.
    fn has_spend_capability(&self, account: AccountId) -> Result<bool, Self::Error>;
    fn has_view_capability(&self, account: AccountId) -> Result<bool, Self::Error>;

    // --- Addresses ---
    fn get_current_address(&self, account: AccountId) -> Result<UnifiedAddress, Self::Error>;
    fn get_address_at(
        &self,
        account: AccountId,
        index: DiversifierIndex,
    ) -> Result<UnifiedAddress, Self::Error>;

    // --- Chain sync state ---
    fn get_max_scanned_height(&self) -> Result<Option<BlockHeight>, Self::Error>;
    fn get_block_meta(&self, height: BlockHeight) -> Result<Option<BlockMeta>, Self::Error>;

    /// A small rolling “checkpoint set” is enough for reorg handling.
    fn get_recent_block_metas(&self, count: usize) -> Result<Vec<BlockMeta>, Self::Error>;

    // --- Notes / UTXOs / balances ---
    fn balance(&self, account: AccountId) -> Result<Balance, Self::Error>;

    /// You’ll likely want richer note selection later; keep a basic query shape now.
    fn list_spendable_notes(
        &self,
        account: AccountId,
        min_confirmations: u32,
    ) -> Result<Vec<NoteRecord>, Self::Error>;

    fn list_utxos(
        &self,
        account: AccountId,
        min_confirmations: u32,
    ) -> Result<Vec<UtxoRecord>, Self::Error>;

    // --- Transactions ---
    fn get_tx(&self, txid: TxId) -> Result<Option<TxRecord>, Self::Error>;
    fn list_txs(
        &self,
        account: AccountId,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<TxRecord>, Self::Error>;
}

/// Keep records as plain structs so stores can implement easily.
#[derive(Clone, Debug)]
pub struct NoteRecord {
    pub account: AccountId,
    pub value_zat: u64,
    pub received_height: BlockHeight,
    pub spent: bool,
    // add nullifier/commitment fields as needed
}

#[derive(Clone, Debug)]
pub struct UtxoRecord {
    pub account: AccountId,
    pub value_zat: u64,
    pub received_height: BlockHeight,
    pub spent: bool,
    // add outpoint/script fields as needed
}

#[derive(Clone, Debug)]
pub struct TxRecord {
    pub txid: TxId,
    pub mined_height: Option<BlockHeight>,
    pub created_time: u32,
    pub raw: Option<Vec<u8>>, // optional: some stores keep raw tx
    pub value_delta_zat: i64,
    pub status: TxStatus,
}

#[derive(Clone, Debug)]
pub enum TxStatus {
    Pending,
    Mined { height: BlockHeight },
    Expired,
    Failed(String),
}
