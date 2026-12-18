pub mod arithmetic;
pub mod ballot;
pub mod basic;
pub mod clustered;
pub mod shuffle;
pub mod vote;

pub use arithmetic::{
    SubgroupArithmeticExt, SubgroupBitArithmeticExt, SubgroupInt, SubgroupLogicalExt, SubgroupNum,
    bit_and, bit_or, bit_xor, logical_and, logical_or, logical_xor, max, max_to_leader, min,
    min_to_leader, product, reduce_to_leader, scan, sum, sum_to_leader,
};
pub use ballot::{
    Ballot, BallotLanes, SubgroupBallotVoteExt, SubgroupBroadcastExt, active_ballot, ballot,
    broadcast, broadcast_first,
};
pub use basic::{
    Leader, count, elect, fence, id, is_first_lane, is_lane, is_last_lane, is_leader, lane_id,
    on_leader, size, sync, with_leader,
};
pub use clustered::{SubgroupClusterBitExt, SubgroupClusterExt, SubgroupClusterLogicalExt};
pub use shuffle::{
    SubgroupShuffleExt, down, down_or, lane, try_down, try_lane, try_up, try_xor, up, up_or, xor,
};
pub use vote::{SubgroupBoolVoteExt, SubgroupVoteExt, all, all_equal, any, none};

#[inline(always)]
pub(crate) fn exchange_words<T: Copy + 'static>(mut val: T, mut op: impl FnMut(u32) -> u32) -> T {
    let size = core::mem::size_of::<T>();
    if size == 0 {
        return val;
    }

    let ptr = (&mut val as *mut T).cast::<u8>();
    let mut offset = 0usize;

    while offset + 4 <= size {
        unsafe {
            let word = ptr.add(offset).cast::<u32>().read_unaligned();
            let exchanged = op(word);
            ptr.add(offset).cast::<u32>().write_unaligned(exchanged);
        }
        offset += 4;
    }

    let rem = size - offset;
    if rem > 0 {
        unsafe {
            let mut word = 0u32;
            if (rem & 2) != 0 {
                word |= ptr.add(offset).cast::<u16>().read_unaligned() as u32;
            }
            if (rem & 1) != 0 {
                let b_off = offset + (rem & 2);
                word |= (ptr.add(b_off).read() as u32) << ((rem & 2) * 8);
            }

            let exchanged = op(word);

            if (rem & 2) != 0 {
                ptr.add(offset)
                    .cast::<u16>()
                    .write_unaligned((exchanged & 0xFFFF) as u16);
            }
            if (rem & 1) != 0 {
                let b_off = offset + (rem & 2);
                ptr.add(b_off)
                    .write(((exchanged >> ((rem & 2) * 8)) & 0xFF) as u8);
            }
        }
    }

    val
}
