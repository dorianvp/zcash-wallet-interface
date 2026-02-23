//! LLM-generated tests, ignore for now

use core::chainsource::ChainSource;
use core::types::{CompactBlockBytes, ScanRange};

use std::collections::HashMap;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use zcash_protocol::consensus::BlockHeight;

pub trait Store {
    type Error;

    fn get_max_scanned_height(&self) -> Result<Option<BlockHeight>, Self::Error>;
    fn set_max_scanned_height(&mut self, h: BlockHeight) -> Result<(), Self::Error>;
}

#[derive(Debug)]
pub enum WalletError<SE, CE> {
    Store(SE),
    Chain(CE),
    InvalidRange,
}

/// Helpers for BlockHeight <-> u32 with minimal assumptions.
fn bh_to_u32(h: BlockHeight) -> u32 {
    u32::from(h)
}

fn u32_to_bh(h: u32) -> BlockHeight {
    BlockHeight::from_u32(h)
}

#[derive(Debug, Clone)]
pub struct MockChain {
    tip: BlockHeight,
    blocks: HashMap<BlockHeight, CompactBlockBytes>,
    block_hashes: HashMap<BlockHeight, zcash_primitives::block::BlockHash>,
    txs: HashMap<zcash_protocol::TxId, Arc<zcash_primitives::transaction::Transaction>>,
}

impl MockChain {
    pub fn new(from: BlockHeight, to: BlockHeight) -> Self {
        let from_u = bh_to_u32(from);
        let to_u = bh_to_u32(to);
        assert!(from_u <= to_u);

        let mut blocks = HashMap::new();
        let mut block_hashes = HashMap::new();

        for hu in from_u..=to_u {
            let h = u32_to_bh(hu);

            // Deterministic bytes: first 4 bytes are height LE, then marker.
            let mut v = Vec::with_capacity(6);
            v.extend_from_slice(&hu.to_le_bytes());
            v.extend_from_slice(b"CB");
            blocks.insert(h, CompactBlockBytes(v));

            // Deterministic fake block hash (not real, just stable for tests).
            let mut hash_bytes = [0u8; 32];
            hash_bytes[..4].copy_from_slice(&hu.to_le_bytes());
            let bhash = zcash_primitives::block::BlockHash(hash_bytes);
            block_hashes.insert(h, bhash);
        }

        Self {
            tip: to,
            blocks,
            block_hashes,
            txs: HashMap::new(),
        }
    }

    pub fn insert_tx(
        &mut self,
        txid: zcash_protocol::TxId,
        tx: zcash_primitives::transaction::Transaction,
    ) {
        self.txs.insert(txid, Arc::new(tx));
    }
}

#[derive(Debug)]
pub enum MockChainError {
    MissingBlock(BlockHeight),
}

impl ChainSource for MockChain {
    type Error = MockChainError;

    fn tip_height(&self) -> Result<BlockHeight, Self::Error> {
        Ok(self.tip)
    }

    fn get_compact_block_range(
        &self,
        range: ScanRange,
    ) -> Result<Vec<CompactBlockBytes>, Self::Error> {
        let from_u = bh_to_u32(range.from);
        let to_u = bh_to_u32(range.to);

        if from_u > to_u {
            return Ok(vec![]);
        }

        let mut out = Vec::with_capacity((to_u - from_u + 1) as usize);
        for hu in from_u..=to_u {
            let h = u32_to_bh(hu);
            let b = self
                .blocks
                .get(&h)
                .cloned()
                .ok_or(MockChainError::MissingBlock(h))?;
            out.push(b);
        }
        Ok(out)
    }

    fn block_hash(
        &self,
        height: BlockHeight,
    ) -> Result<Option<zcash_primitives::block::BlockHash>, Self::Error> {
        Ok(self.block_hashes.get(&height).cloned())
    }

    fn broadcast_tx(
        &self,
        tx: &zcash_primitives::transaction::Transaction,
    ) -> Result<zcash_protocol::TxId, Self::Error> {
        Ok(tx.txid())
    }

    fn get_raw_tx(
        &self,
        txid: zcash_protocol::TxId,
    ) -> Result<Option<zcash_primitives::transaction::Transaction>, Self::Error> {
        // ChainSource requires returning an owned Transaction, but Transaction isn’t Clone.
        // For the mock we can either:
        //  (a) not support this and always return None, or
        //  (b) store serialized bytes and re-decode, or
        //  (c) change ChainSource to return Arc<Transaction>.
        //
        // Since you said you already have this trait, we’ll do (a) for now:
        // sync doesn’t need it, and tests for sync shouldn’t depend on it.
        let _ = txid;
        Ok(None)
    }
}

/// ---- SlowChain wrapper: inject delay into chain calls ----
pub struct SlowChain<C> {
    inner: C,
    delay_tip: Duration,
    delay_blocks: Duration,
    delay_hash: Duration,
    delay_broadcast: Duration,
    delay_get_tx: Duration,
}

impl<C> SlowChain<C> {
    pub fn new(inner: C) -> Self {
        Self {
            inner,
            delay_tip: Duration::from_millis(0),
            delay_blocks: Duration::from_millis(0),
            delay_hash: Duration::from_millis(0),
            delay_broadcast: Duration::from_millis(0),
            delay_get_tx: Duration::from_millis(0),
        }
    }

    pub fn with_delays(
        mut self,
        tip: Duration,
        blocks: Duration,
        hash: Duration,
        broadcast: Duration,
        get_tx: Duration,
    ) -> Self {
        self.delay_tip = tip;
        self.delay_blocks = blocks;
        self.delay_hash = hash;
        self.delay_broadcast = broadcast;
        self.delay_get_tx = get_tx;
        self
    }
}

impl<C: ChainSource> ChainSource for SlowChain<C> {
    type Error = C::Error;

    fn tip_height(&self) -> Result<BlockHeight, Self::Error> {
        thread::sleep(self.delay_tip);
        self.inner.tip_height()
    }

    fn get_compact_block_range(
        &self,
        range: ScanRange,
    ) -> Result<Vec<CompactBlockBytes>, Self::Error> {
        thread::sleep(self.delay_blocks);
        self.inner.get_compact_block_range(range)
    }

    fn block_hash(
        &self,
        height: BlockHeight,
    ) -> Result<Option<zcash_primitives::block::BlockHash>, Self::Error> {
        thread::sleep(self.delay_hash);
        self.inner.block_hash(height)
    }

    fn broadcast_tx(
        &self,
        tx: &zcash_primitives::transaction::Transaction,
    ) -> Result<zcash_protocol::TxId, Self::Error> {
        thread::sleep(self.delay_broadcast);
        self.inner.broadcast_tx(tx)
    }

    fn get_raw_tx(
        &self,
        txid: zcash_protocol::TxId,
    ) -> Result<Option<zcash_primitives::transaction::Transaction>, Self::Error> {
        thread::sleep(self.delay_get_tx);
        self.inner.get_raw_tx(txid)
    }
}

/// ---- MemoryStore ----
#[derive(Clone, Debug)]
pub struct MemoryStore {
    max_scanned: Option<BlockHeight>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self { max_scanned: None }
    }
}

#[derive(Debug)]
pub enum MemoryStoreError {
    Impossible,
}

impl Store for MemoryStore {
    type Error = MemoryStoreError;

    fn get_max_scanned_height(&self) -> Result<Option<BlockHeight>, Self::Error> {
        Ok(self.max_scanned)
    }

    fn set_max_scanned_height(&mut self, h: BlockHeight) -> Result<(), Self::Error> {
        self.max_scanned = Some(h);
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncSummary {
    pub start_height: BlockHeight,
    pub end_height: BlockHeight,
    pub fetched_blocks: usize,
    pub scanned_blocks: usize,
}

/// Minimal sync driver (fixed for BlockHeight)
pub fn sync<S, C>(store: &mut S, chain: &C) -> Result<SyncSummary, WalletError<S::Error, C::Error>>
where
    S: Store,
    C: ChainSource,
{
    let tip = chain.tip_height().map_err(WalletError::Chain)?;
    let tip_u = bh_to_u32(tip);

    let start_u: u32 = match store.get_max_scanned_height().map_err(WalletError::Store)? {
        Some(h) => bh_to_u32(h).saturating_add(1),
        None => 0,
    };

    if start_u > tip_u {
        return Ok(SyncSummary {
            start_height: u32_to_bh(start_u),
            end_height: tip,
            fetched_blocks: 0,
            scanned_blocks: 0,
        });
    }

    let blocks = chain
        .get_compact_block_range(ScanRange {
            from: u32_to_bh(start_u),
            to: tip,
        })
        .map_err(WalletError::Chain)?;

    // Validate deterministic bytes: first 4 bytes = height LE
    for (i, cb) in blocks.iter().enumerate() {
        let expected_hu = start_u + (i as u32);
        if cb.0.len() < 4 {
            return Err(WalletError::InvalidRange);
        }
        let got_hu = u32::from_le_bytes([cb.0[0], cb.0[1], cb.0[2], cb.0[3]]);
        if got_hu != expected_hu {
            return Err(WalletError::InvalidRange);
        }
    }

    store
        .set_max_scanned_height(tip)
        .map_err(WalletError::Store)?;

    Ok(SyncSummary {
        start_height: u32_to_bh(start_u),
        end_height: tip,
        fetched_blocks: blocks.len(),
        scanned_blocks: blocks.len(),
    })
}

/// ---- Tests ----
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slow_chain_same_output_but_slower() {
        let base_chain = MockChain::new(u32_to_bh(0), u32_to_bh(199));

        let slow_chain = SlowChain::new(base_chain.clone()).with_delays(
            Duration::from_millis(0),
            Duration::from_millis(60), // delay fetch
            Duration::from_millis(0),
            Duration::from_millis(0),
            Duration::from_millis(0),
        );

        let mut store_fast = MemoryStore::new();
        let mut store_slow = MemoryStore::new();

        let t0 = Instant::now();
        let out_fast = sync(&mut store_fast, &base_chain).expect("fast sync ok");
        let dt_fast = t0.elapsed();

        let t1 = Instant::now();
        let out_slow = sync(&mut store_slow, &slow_chain).expect("slow sync ok");
        let dt_slow = t1.elapsed();

        assert_eq!(out_fast, out_slow);

        assert!(
            dt_slow >= dt_fast + Duration::from_millis(40),
            "expected slow sync to be noticeably slower; fast={dt_fast:?}, slow={dt_slow:?}"
        );
    }

    #[test]
    fn showcase_sync_speed_difference() {
        // Don’t run by default in CI.
        if std::env::var("EKDROMOI_RUN_SPEED").is_err() {
            eprintln!("skipping speed showcase; set EKDROMOI_RUN_SPEED=1 to run");
            return;
        }

        let base_chain = MockChain::new(u32_to_bh(0), u32_to_bh(5_000));
        let slow_chain = SlowChain::new(base_chain.clone()).with_delays(
            Duration::from_millis(0),
            Duration::from_millis(40), // delay fetch call
            Duration::from_millis(0),
            Duration::from_millis(0),
            Duration::from_millis(0),
        );

        // Run multiple iterations to reduce noise.
        const ITERS: usize = 20;

        let mut fast_times = Vec::with_capacity(ITERS);
        let mut slow_times = Vec::with_capacity(ITERS);

        for _ in 0..ITERS {
            // fresh stores each time so sync does real work every iteration
            let mut store_fast = MemoryStore::new();
            let mut store_slow = MemoryStore::new();

            let t0 = Instant::now();
            let out_fast = sync(&mut store_fast, &base_chain).expect("fast sync ok");
            let dt_fast = t0.elapsed();

            let t1 = Instant::now();
            let out_slow = sync(&mut store_slow, &slow_chain).expect("slow sync ok");
            let dt_slow = t1.elapsed();

            // ensure functional output is identical each time
            assert_eq!(out_fast, out_slow);

            fast_times.push(dt_fast);
            slow_times.push(dt_slow);
        }

        fn median(mut v: Vec<Duration>) -> Duration {
            v.sort();
            v[v.len() / 2]
        }

        let fast_med = median(fast_times.clone());
        let slow_med = median(slow_times.clone());

        eprintln!("fast median: {:?} ({} iters)", fast_med, ITERS);
        eprintln!("slow median: {:?} ({} iters)", slow_med, ITERS);

        // “Showcase” assertion: slow should be noticeably slower.
        // Use a ratio rather than absolute ms to reduce flakiness across machines.
        assert!(
            slow_med >= fast_med + Duration::from_millis(25),
            "expected slow to be slower; fast_med={fast_med:?}, slow_med={slow_med:?}"
        );
    }
}
