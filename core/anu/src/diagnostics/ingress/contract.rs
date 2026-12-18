use super::event::{Diagnostic, DynamicPayload};
use crate::diagnostics::source::Span;
use crate::nam_args_api::NamDispatchMap;
use crate::validation::borrow_engine::BorrowViolation;

pub struct ContractDiagnosticBuilder;

impl ContractDiagnosticBuilder {
    pub fn from_violation(violation: BorrowViolation, map: &NamDispatchMap) -> Diagnostic {
        let call_site = map.call_site;

        let mut diag = match violation {
            BorrowViolation::OverlappingSlices {
                type_name,
                first_arg_index,
                first_range,
                second_arg_index,
                second_range,
                intersection,
                ..
            } => Diagnostic {
                code: 1007,
                spans: Vec::new(),
                payload: Some(DynamicPayload::OverlappingSlices {
                    first_arg: first_arg_index,
                    first_range,
                    second_arg: second_arg_index,
                    second_range,
                    intersection,
                    element_type: type_name,
                }),
            },

            BorrowViolation::SpaceDomainOverflow {
                arg_index,
                type_name,
                provided_elements,
                required_elements,
                space_dimensions,
            } => Diagnostic {
                code: 1008,
                spans: Vec::new(),
                payload: Some(DynamicPayload::SpaceDomainOverflow {
                    arg_index,
                    type_name,
                    provided_elements,
                    required_elements,
                    space_dimensions,
                }),
            },

            BorrowViolation::UnrestrictedSliceMutInSafeMode {
                arg_index,
                type_name,
                element_range,
                total_cells,
            } => Diagnostic {
                code: 1009,
                spans: Vec::new(),
                payload: Some(DynamicPayload::UnrestrictedSliceMut {
                    arg_index,
                    type_name,
                    element_range,
                    total_cells,
                }),
            },

            BorrowViolation::TemporalPresentationHazard { arg_index, root_id } => Diagnostic {
                code: 1010,
                spans: Vec::new(),
                payload: Some(DynamicPayload::TemporalPresentationHazard { arg_index, root_id }),
            },
        };

        if let Some((file, line, col)) = call_site {
            diag.add_span(Span::primary(file, line as usize, col as usize, 1));
        }

        diag
    }
}
