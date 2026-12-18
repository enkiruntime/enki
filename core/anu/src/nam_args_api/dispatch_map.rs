use std::ops::Range;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DispatchSafetyMode {
    #[default]
    Safe,
    Unchecked,
}

impl DispatchSafetyMode {
    #[inline(always)]
    pub fn is_safe(&self) -> bool {
        matches!(self, Self::Safe)
    }

    #[inline(always)]
    pub fn is_unchecked(&self) -> bool {
        matches!(self, Self::Unchecked)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResourceAccessKind {
    PerCell {
        element_count: usize,
    },
    Slice {
        element_range: Range<usize>,
        total_container_len: usize,
    },
    Atomic {
        element_count: usize,
    },
    ValueUniform {
        byte_size: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputResourceRecord {
    pub arg_index: usize,
    pub root_id: Option<usize>,
    pub access_kind: ResourceAccessKind,
    pub is_mutable: bool,
    pub element_type_name: &'static str,
}

impl InputResourceRecord {
    #[inline]
    pub fn as_slice_range(&self) -> Option<&Range<usize>> {
        match &self.access_kind {
            ResourceAccessKind::Slice { element_range, .. } => Some(element_range),
            _ => None,
        }
    }

    #[inline(always)]
    pub fn is_write(&self) -> bool {
        self.is_mutable
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpaceContract {
    pub dimensions: (usize, usize, usize),
    pub total_cells: usize,
}

impl SpaceContract {
    pub fn new(x: usize, y: usize, z: usize) -> Self {
        let x = x.max(1);
        let y = y.max(1);
        let z = z.max(1);
        let total_cells = x * y * z;

        Self {
            dimensions: (x, y, z),
            total_cells,
        }
    }
}

#[derive(Debug, Clone)]
pub struct NamDispatchMap<'a> {
    pub nam_name: &'a str,
    pub safety_mode: DispatchSafetyMode,
    pub space: SpaceContract,
    pub inputs: &'a [InputResourceRecord],
    pub call_site: Option<(&'static str, u32, u32)>,
}

impl<'a> NamDispatchMap<'a> {
    pub fn new(
        nam_name: &'a str,
        safety_mode: DispatchSafetyMode,
        space: SpaceContract,
        inputs: &'a [InputResourceRecord],
        call_site: Option<(&'static str, u32, u32)>,
    ) -> Self {
        Self {
            nam_name,
            safety_mode,
            space,
            inputs,
            call_site,
        }
    }
}
