use super::descriptor::ArgDescriptor;
use super::dispatch_map::InputResourceRecord;

pub struct IngressContext {
    pub packed_data: Vec<u8>,
    pub descriptors: Vec<ArgDescriptor>,
    pub inputs: Vec<InputResourceRecord>,
}

impl IngressContext {
    pub fn new() -> Self {
        Self {
            packed_data: Vec::with_capacity(128),
            descriptors: Vec::with_capacity(8),
            inputs: Vec::with_capacity(8),
        }
    }

    #[inline(always)]
    pub fn push_bytes(
        &mut self,
        bytes: &[u8],
        descriptor: ArgDescriptor,
        record: InputResourceRecord,
    ) {
        self.packed_data.extend_from_slice(bytes);
        if bytes.len() < descriptor.arena_size_bytes {
            let padding = descriptor.arena_size_bytes - bytes.len();
            self.packed_data.resize(self.packed_data.len() + padding, 0);
        }
        self.descriptors.push(descriptor);
        self.inputs.push(record);
    }

    #[inline(always)]
    pub fn push_bda(&mut self, bda: u64, descriptor: ArgDescriptor, record: InputResourceRecord) {
        self.packed_data.extend_from_slice(&bda.to_ne_bytes());
        self.descriptors.push(descriptor);
        self.inputs.push(record);
    }

    #[inline(always)]
    pub fn push_slice_bda(
        &mut self,
        bda: u64,
        count: u64,
        descriptor: ArgDescriptor,
        record: InputResourceRecord,
    ) {
        self.packed_data.extend_from_slice(&bda.to_ne_bytes());
        self.packed_data.extend_from_slice(&count.to_ne_bytes());
        self.descriptors.push(descriptor);
        self.inputs.push(record);
    }
}

impl Default for IngressContext {
    fn default() -> Self {
        Self::new()
    }
}
