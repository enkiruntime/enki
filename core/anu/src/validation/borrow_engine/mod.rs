pub mod spatial;
pub mod temporal;
pub mod violation;

pub use spatial::SpatialBorrowChecker;
pub use temporal::FrameBorrowLedger;
pub use violation::BorrowViolation;

use crate::nam_args_api::{NamDispatchMap, ResourceAccessKind};
use std::collections::HashSet;
use std::sync::{OnceLock, RwLock};

static VERIFIED_DISPATCH_CACHE: OnceLock<RwLock<HashSet<u64>>> = OnceLock::new();

fn get_verified_cache() -> &'static RwLock<HashSet<u64>> {
    VERIFIED_DISPATCH_CACHE.get_or_init(|| RwLock::new(HashSet::with_capacity(512)))
}

#[inline(always)]
fn fast_dispatch_fingerprint(map: &NamDispatchMap) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    const PRIME: u64 = 0x100000001b3;

    if let Some((file, line, col)) = map.call_site {
        h = (h ^ (file.as_ptr() as usize as u64)).wrapping_mul(PRIME);
        h = (h ^ (line as u64)).wrapping_mul(PRIME);
        h = (h ^ (col as u64)).wrapping_mul(PRIME);
    }

    h = (h ^ (map.safety_mode.is_unchecked() as u64)).wrapping_mul(PRIME);
    h = (h ^ (map.space.total_cells as u64)).wrapping_mul(PRIME);

    for input in map.inputs {
        h = (h ^ (input.root_id.unwrap_or(usize::MAX) as u64)).wrapping_mul(PRIME);
        h = (h ^ (input.is_mutable as u64)).wrapping_mul(PRIME);

        match &input.access_kind {
            ResourceAccessKind::PerCell { element_count } => {
                h = (h ^ (*element_count as u64)).wrapping_mul(PRIME);
            }
            ResourceAccessKind::Slice { element_range, .. } => {
                h = (h ^ (element_range.start as u64)).wrapping_mul(PRIME);
                h = (h ^ (element_range.end as u64)).wrapping_mul(PRIME);
            }
            ResourceAccessKind::Atomic { element_count } => {
                h = (h ^ (*element_count as u64)).wrapping_mul(PRIME);
            }
            ResourceAccessKind::ValueUniform { byte_size } => {
                h = (h ^ (*byte_size as u64)).wrapping_mul(PRIME);
            }
        }
    }

    h
}

pub struct BorrowEngine;

impl BorrowEngine {
    pub fn validate_dispatch(
        map: &NamDispatchMap,
        ledger: &mut FrameBorrowLedger,
    ) -> Result<(), BorrowViolation> {
        let fingerprint = fast_dispatch_fingerprint(map);

        let is_spatially_verified = {
            let cache = get_verified_cache();
            cache
                .read()
                .map(|guard| guard.contains(&fingerprint))
                .unwrap_or(false)
        };

        if !is_spatially_verified {
            SpatialBorrowChecker::verify(map)?;

            let cache = get_verified_cache();
            if let Ok(mut guard) = cache.write() {
                guard.insert(fingerprint);
            }
        }

        ledger.record_dispatch(map)?;

        Ok(())
    }
}
