use zcash_keys::address::UnifiedAddress;
use zcash_primitives::zip32::AccountId;
use zcash_protocol::TxId;

use crate::{
    chainsource::ChainSource,
    types::{Balance, SpendRequest, WalletInit},
    walletstore::{read::WalletStoreRead, write::WalletStoreWrite},
};

pub mod chainsource;
pub mod trees;
pub mod walletstore;

pub mod types {
    use zcash_primitives::{block::BlockHash, zip32::AccountId};
    use zcash_protocol::{consensus::BlockHeight, memo::MemoBytes};

    pub enum WalletInit {
        Randomness,
        Mnemonic {
            phrase: String,
            passphrase: Option<String>,
        },
        ViewingKey {
            vk: ViewingKeyMaterial,
        },
    }

    pub enum ViewingKeyMaterial {
        UfVk(String),
        Ivk(String),
        Fvk(String),
    }

    #[derive(Clone, Debug)]
    pub struct BlockMeta {
        pub height: BlockHeight,
        pub hash: BlockHash,
        pub time: u32,
    }

    #[derive(Clone, Debug)]
    pub struct ScanRange {
        pub from: BlockHeight,
        pub to: BlockHeight,
    }

    #[derive(Clone, Debug)]
    pub struct SpendRequest {
        pub account: AccountId,
        pub to: String, // ...
        pub amount_zat: u64,
        pub memo: Option<MemoBytes>,
        pub fee_policy: FeePolicy,
    }

    #[derive(Clone, Debug)]
    pub enum FeePolicy {
        Standard,
        Fixed(u64),
        // ...
    }

    #[derive(Clone, Debug)]
    pub struct Balance {
        pub transparent: u64,
        pub sapling: u64,
        pub orchard: u64,
        pub total: u64,
    }

    #[derive(Clone, Debug)]
    pub struct CompactBlockBytes(pub Vec<u8>);
}

// TODO: ASYNC!!!
pub trait Wallet<S, C>
where
    S: WalletStoreRead + WalletStoreWrite,
    C: ChainSource,
{
    type Error;

    fn store(&self) -> &S;
    fn store_mut(&mut self) -> &mut S;

    fn chain(&self) -> &C;
    fn chain_mut(&mut self) -> &mut C;

    fn create(store: S, chain: C, init: WalletInit) -> Result<Self, Self::Error>
    where
        Self: Sized;

    // TODO: This definitely would need to have some sort of ID or something that identifies "what" to load
    fn load(store: S, chain: C) -> Result<Self, Self::Error>
    where
        Self: Sized;

    fn sync(&mut self) -> Result<(), Self::Error>;

    fn balance(&self, account: AccountId) -> Result<Balance, Self::Error>;

    fn new_address(&mut self, account: AccountId) -> Result<UnifiedAddress, Self::Error>;

    fn send(&mut self, req: SpendRequest) -> Result<TxId, Self::Error>;
}
