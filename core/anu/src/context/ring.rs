use anyhow::{Context, Result};
use ash::vk;
use utu::vulkan::VulkanCommandPool;

pub struct CommandSlot {
    pub cmd: vk::CommandBuffer,
    pub last_submitted_timeline_value: u64,
    pub recorded_recipe_hash: Option<u64>,
    pub recorded_generation: Option<u64>,
    pub recorded_image_index: Option<u32>,
}

pub struct TimelineCommandRing {
    pub command_pool: VulkanCommandPool,
    pub slots: Vec<CommandSlot>,
    pub next_slot_idx: usize,
}

impl TimelineCommandRing {
    pub fn new(device: &ash::Device, queue_family_index: u32, capacity: usize) -> Result<Self> {
        let command_pool = VulkanCommandPool::new(
            device,
            queue_family_index,
            vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER,
        )
        .context("[TimelineCommandRing] Failed to create command pool")?;

        let raw_buffers = command_pool
            .allocate_buffers(vk::CommandBufferLevel::PRIMARY, capacity as u32)
            .context("[TimelineCommandRing] Failed to allocate initial command buffers")?;

        let slots = raw_buffers
            .into_iter()
            .map(|cmd| CommandSlot {
                cmd,
                last_submitted_timeline_value: 0,
                recorded_recipe_hash: None,
                recorded_generation: None,
                recorded_image_index: None,
            })
            .collect();

        Ok(Self {
            command_pool,
            slots,
            next_slot_idx: 0,
        })
    }

    pub fn acquire_next_cmd(
        &mut self,
        device: &ash::Device,
        timeline_semaphore: vk::Semaphore,
    ) -> Result<(vk::CommandBuffer, usize)> {
        let slot_idx = self.next_slot_idx % self.slots.len();
        let slot = &mut self.slots[slot_idx];

        let current_gpu_value = unsafe {
            device
                .get_semaphore_counter_value(timeline_semaphore)
                .context("[TimelineCommandRing] Failed to query timeline semaphore counter value")?
        };

        if current_gpu_value < slot.last_submitted_timeline_value {
            let semaphores = [timeline_semaphore];
            let values = [slot.last_submitted_timeline_value];
            let wait_info = vk::SemaphoreWaitInfo::default()
                .semaphores(&semaphores)
                .values(&values);

            unsafe {
                device
                    .wait_semaphores(&wait_info, u64::MAX)
                    .context("[TimelineCommandRing] Backpressure wait failed")?;
            }
        }

        self.next_slot_idx += 1;

        Ok((slot.cmd, slot_idx))
    }

    pub fn update_slot_timeline(&mut self, slot_idx: usize, value: u64) {
        if slot_idx < self.slots.len() {
            self.slots[slot_idx].last_submitted_timeline_value = value;
        }
    }

    pub fn invalidate_slot_hash(&mut self, slot_idx: usize) {
        if slot_idx < self.slots.len() {
            self.slots[slot_idx].recorded_recipe_hash = None;
        }
    }
}
