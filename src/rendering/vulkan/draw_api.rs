use std::{collections::HashMap, sync::Arc};

use vulkano::{
    Validated, VulkanError,
    swapchain::{self, SwapchainPresentInfo},
    sync::{self, GpuFuture},
};
use winit::dpi::PhysicalSize;

use crate::{
    objects::{GO, ObjectId, camera::Camera},
    rendering::vulkan::VulkanRender,
};

impl VulkanRender {
    pub fn resize(
        &mut self,
        size: PhysicalSize<u32>,
        objects: &HashMap<ObjectId, GO>,
        camera: &Camera,
    ) {
        let color_images = self.recreate(size);
        self.gpu_camera = Some(self.build_gpu_camera(camera, color_images.len()));
        self.update_gpu_objects(objects);
        self.frame_resources = self.create_frame_resources(color_images);
    }

    pub fn draw(
        &mut self,
        objects: &HashMap<ObjectId, GO>,
        camera: &Camera,
        size: PhysicalSize<u32>,
    ) {
        if self.update_gpu_objects(objects) {
            self.recreate_resources_command_buffers();
        }

        let (image_idx, suboptimal, acquire_future) =
            match swapchain::acquire_next_image(self.swapchain.clone(), None)
                .map_err(Validated::unwrap)
            {
                Ok(r) => r,
                Err(VulkanError::OutOfDate) => {
                    self.resize(size, objects, camera);
                    return;
                }
                Err(e) => panic!("failed to acquire next image: {e}"),
            };
        if suboptimal {
            self.resize(size, objects, camera);
            return;
        }

        if let Some(image_fence) = &self.frame_resources[image_idx as usize].fence {
            image_fence.wait(None).unwrap();
        }

        self.update_gpu_camera_ubo(camera, image_idx as usize);

        let previous_future = match self.frame_resources[self.prev_fence_idx].fence.clone() {
            // Create a NowFuture
            None => {
                let mut now = sync::now(self.device.clone());
                now.cleanup_finished();
                now.boxed()
            }
            // Use the existing FenceSignalFuture
            Some(fence) => fence.boxed(),
        };

        let future = previous_future
            .join(acquire_future)
            .then_execute(
                self.queue.clone(),
                self.frame_resources[image_idx as usize]
                    .command_buffer
                    .clone(),
            )
            .unwrap()
            .then_swapchain_present(
                self.queue.clone(),
                SwapchainPresentInfo::swapchain_image_index(self.swapchain.clone(), image_idx),
            )
            .boxed()
            .then_signal_fence_and_flush();

        self.frame_resources[image_idx as usize].fence = match future.map_err(Validated::unwrap) {
            Ok(value) => {
                self.prev_fence_idx = image_idx as usize;
                Some(Arc::new(value))
            }
            Err(VulkanError::OutOfDate) => {
                self.resize(size, objects, camera);
                return;
            }
            Err(e) => {
                println!("failed to flush future: {e}");
                None
            }
        };
    }
}
