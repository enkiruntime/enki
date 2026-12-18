use std::ops::Range;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BorrowViolation {
    SpaceDomainOverflow {
        arg_index: usize,
        type_name: &'static str,
        provided_elements: usize,
        required_elements: usize,
        space_dimensions: (usize, usize, usize),
    },

    OverlappingSlices {
        root_id: usize,
        type_name: &'static str,
        first_arg_index: usize,
        first_range: Range<usize>,
        first_is_mut: bool,
        second_arg_index: usize,
        second_range: Range<usize>,
        second_is_mut: bool,
        intersection: Range<usize>,
    },

    UnrestrictedSliceMutInSafeMode {
        arg_index: usize,
        type_name: &'static str,
        element_range: Range<usize>,
        total_cells: usize,
    },

    TemporalPresentationHazard {
        arg_index: usize,
        root_id: usize,
    },
}
