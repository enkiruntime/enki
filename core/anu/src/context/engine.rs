use anyhow::{Context, Result};
use ash::vk;
use parsu::drivers::DriverSpecializer;
use parsu::profile::HardwareProfile;
use std::collections::HashMap;
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex};

use apsu::{ApsuAllocator, ApsuArena, GpuTransferManager};

use utu::vulkan::{VulkanCommandPool, VulkanDevice, VulkanInstance, VulkanQueue, VulkanSemaphore};

use crate::context::ring::TimelineCommandRing;
use crate::pipeline_synthesis::PipelineSynthesizer;
use crate::recording::compiler::FrameCompiler;
use crate::recording::queue::TaskQueue;
use crate::recording::recipe::CompiledExecutionRecipe;

pub struct EnkiEngine {
    pub transfer_manager: GpuTransferManager,
    pub param_arena: ApsuArena,
    pub _transfer_command_pool: VulkanCommandPool,

    pub driver_specializer: Arc<dyn DriverSpecializer>,
    pub hardware_profile: HardwareProfile,
    pub pipeline_cache: Mutex<vk::PipelineCache>,
    pub pipeline_cache_uuid: [u8; 16],

    pub synthesizer: PipelineSynthesizer,
    pub recipe_cache: Mutex<HashMap<u64, Arc<CompiledExecutionRecipe>>>,

    pub query_pool: vk::QueryPool,
    pub max_timestamp_queries: u32,
    pub timestamp_period: f32,

    pub timeline_semaphore: VulkanSemaphore,
    pub timeline_counter: AtomicU64,
    pub command_ring: Mutex<TimelineCommandRing>,

    pub allocator: Arc<ApsuAllocator>,
    pub queue: VulkanQueue,
    pub device: Arc<VulkanDevice>,
    pub instance: Arc<VulkanInstance>,
}

impl EnkiEngine {
    pub fn compile_recipe(&self, queue: &TaskQueue) -> Arc<CompiledExecutionRecipe> {
        let structure_hash = queue.calculate_structure_hash();
        let mut cache = self.recipe_cache.lock().unwrap();

        if let Some(recipe) = cache.get(&structure_hash) {
            return recipe.clone();
        }

        let new_recipe = FrameCompiler::compile(queue);
        let recipe_arc = Arc::new(new_recipe);
        cache.insert(structure_hash, recipe_arc.clone());

        recipe_arc
    }

    pub fn raw_device(&self) -> &ash::Device {
        &self.device.logical_device
    }

    pub fn raw_instance(&self) -> &ash::Instance {
        &self.instance.instance
    }

    pub fn raw_physical_device(&self) -> vk::PhysicalDevice {
        self.allocator.physical_device
    }

    pub fn wait_idle(&self) -> Result<()> {
        unsafe {
            self.device
                .logical_device
                .device_wait_idle()
                .map_err(|e| anyhow::anyhow!("[EnkiEngine] device_wait_idle failed: {}", e))
        }
    }

    pub fn get_timestamp_query_result(&self, query_index: u32) -> Result<u64> {
        let mut results = [0u64; 1];
        unsafe {
            self.raw_device()
                .get_query_pool_results(
                    self.query_pool,
                    query_index,
                    &mut results,
                    vk::QueryResultFlags::TYPE_64 | vk::QueryResultFlags::WAIT,
                )
                .context("[EnkiEngine] Failed to retrieve timestamp query results from Vulkan")?;
        }
        Ok(results[0])
    }
}

impl Drop for EnkiEngine {
    fn drop(&mut self) {
        let _ = self.wait_idle();

        let artifacts = self.synthesizer.cache.drain_all();
        let cache_lock = self.pipeline_cache.lock().unwrap();
        let device = self.raw_device();

        unsafe {
            device.destroy_pipeline_cache(*cache_lock, None);
            device.destroy_query_pool(self.query_pool, None);

            for artifact in artifacts {
                device.destroy_pipeline(artifact.pipeline, None);
                device.destroy_pipeline_layout(artifact.layout, None);
            }
        }
    }
}
