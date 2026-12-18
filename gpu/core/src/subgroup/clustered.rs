use super::arithmetic::{SubgroupInt, SubgroupNum};

#[inline(always)]
const fn assert_valid_cluster<const CLUSTER: u32>() {
    assert!(
        CLUSTER >= 1 && CLUSTER.is_power_of_two(),
        "Subgroup cluster size must be a power of 2 (>= 1)"
    );
}

#[inline(always)]
pub fn sum<T: SubgroupNum, const CLUSTER: u32>(val: T) -> T {
    const {
        assert_valid_cluster::<CLUSTER>();
    }
    if CLUSTER == 1 {
        return val;
    }
    val.__sg_clustered_sum(CLUSTER)
}

#[inline(always)]
pub fn product<T: SubgroupNum, const CLUSTER: u32>(val: T) -> T {
    const {
        assert_valid_cluster::<CLUSTER>();
    }
    if CLUSTER == 1 {
        return val;
    }
    val.__sg_clustered_product(CLUSTER)
}

#[inline(always)]
pub fn min<T: SubgroupNum, const CLUSTER: u32>(val: T) -> T {
    const {
        assert_valid_cluster::<CLUSTER>();
    }
    if CLUSTER == 1 {
        return val;
    }
    val.__sg_clustered_min(CLUSTER)
}

#[inline(always)]
pub fn max<T: SubgroupNum, const CLUSTER: u32>(val: T) -> T {
    const {
        assert_valid_cluster::<CLUSTER>();
    }
    if CLUSTER == 1 {
        return val;
    }
    val.__sg_clustered_max(CLUSTER)
}

#[inline(always)]
pub fn bit_and<T: SubgroupInt, const CLUSTER: u32>(val: T) -> T {
    const {
        assert_valid_cluster::<CLUSTER>();
    }
    if CLUSTER == 1 {
        return val;
    }
    val.__sg_clustered_bit_and(CLUSTER)
}

#[inline(always)]
pub fn bit_or<T: SubgroupInt, const CLUSTER: u32>(val: T) -> T {
    const {
        assert_valid_cluster::<CLUSTER>();
    }
    if CLUSTER == 1 {
        return val;
    }
    val.__sg_clustered_bit_or(CLUSTER)
}

#[inline(always)]
pub fn bit_xor<T: SubgroupInt, const CLUSTER: u32>(val: T) -> T {
    const {
        assert_valid_cluster::<CLUSTER>();
    }
    if CLUSTER == 1 {
        return val;
    }
    val.__sg_clustered_bit_xor(CLUSTER)
}

#[inline(always)]
pub fn logical_and<const CLUSTER: u32>(pred: bool) -> bool {
    (bit_and::<u32, CLUSTER>(u32::from(pred)) & 1) != 0
}

#[inline(always)]
pub fn logical_or<const CLUSTER: u32>(pred: bool) -> bool {
    (bit_or::<u32, CLUSTER>(u32::from(pred)) & 1) != 0
}

#[inline(always)]
pub fn logical_xor<const CLUSTER: u32>(pred: bool) -> bool {
    (bit_xor::<u32, CLUSTER>(u32::from(pred)) & 1) != 0
}

pub trait SubgroupClusterExt: SubgroupNum {
    #[inline(always)]
    fn sg_cluster_sum<const CLUSTER: u32>(self) -> Self {
        sum::<Self, CLUSTER>(self)
    }
    #[inline(always)]
    fn sg_cluster_product<const CLUSTER: u32>(self) -> Self {
        product::<Self, CLUSTER>(self)
    }
    #[inline(always)]
    fn sg_cluster_min<const CLUSTER: u32>(self) -> Self {
        min::<Self, CLUSTER>(self)
    }
    #[inline(always)]
    fn sg_cluster_max<const CLUSTER: u32>(self) -> Self {
        max::<Self, CLUSTER>(self)
    }
}

impl<T: SubgroupNum> SubgroupClusterExt for T {}

pub trait SubgroupClusterBitExt: SubgroupInt {
    #[inline(always)]
    fn sg_cluster_bit_and<const CLUSTER: u32>(self) -> Self {
        bit_and::<Self, CLUSTER>(self)
    }
    #[inline(always)]
    fn sg_cluster_bit_or<const CLUSTER: u32>(self) -> Self {
        bit_or::<Self, CLUSTER>(self)
    }
    #[inline(always)]
    fn sg_cluster_bit_xor<const CLUSTER: u32>(self) -> Self {
        bit_xor::<Self, CLUSTER>(self)
    }
}

impl<T: SubgroupInt> SubgroupClusterBitExt for T {}

pub trait SubgroupClusterLogicalExt: Copy {
    fn sg_cluster_logical_and<const CLUSTER: u32>(self) -> bool;
    fn sg_cluster_logical_or<const CLUSTER: u32>(self) -> bool;
    fn sg_cluster_logical_xor<const CLUSTER: u32>(self) -> bool;
}

impl SubgroupClusterLogicalExt for bool {
    #[inline(always)]
    fn sg_cluster_logical_and<const CLUSTER: u32>(self) -> bool {
        logical_and::<CLUSTER>(self)
    }
    #[inline(always)]
    fn sg_cluster_logical_or<const CLUSTER: u32>(self) -> bool {
        logical_or::<CLUSTER>(self)
    }
    #[inline(always)]
    fn sg_cluster_logical_xor<const CLUSTER: u32>(self) -> bool {
        logical_xor::<CLUSTER>(self)
    }
}
