use std::sync::Arc;

use vulkano::image::ImageLayout;
use vulkano::pipeline::graphics::depth_stencil::{CompareOp, DepthState, DepthStencilState};
use vulkano::pipeline::graphics::vertex_input::{Vertex, VertexDefinition};
use vulkano::{
    device::Device,
    format::Format,
    image::{Image, ImageCreateInfo, ImageType, ImageUsage, view::ImageView},
    memory::allocator::{AllocationCreateInfo, StandardMemoryAllocator},
    pipeline::{
        GraphicsPipeline, PipelineLayout, PipelineShaderStageCreateInfo,
        graphics::{
            GraphicsPipelineCreateInfo,
            color_blend::{ColorBlendAttachmentState, ColorBlendState},
            input_assembly::InputAssemblyState,
            multisample::MultisampleState,
            rasterization::RasterizationState,
            viewport::{Viewport, ViewportState},
        },
        layout::PipelineDescriptorSetLayoutCreateInfo,
    },
    render_pass::{Framebuffer, FramebufferCreateInfo, RenderPass, Subpass},
    swapchain::{Surface, Swapchain, SwapchainCreateInfo},
};
use winit::dpi::PhysicalSize;

use crate::backend::vulkan::shaders::{fs, vs};
use crate::objects::mesh::V;

#[derive(Clone)]
pub struct VulkanRenderer {
    pub framebuffers: Vec<Arc<Framebuffer>>,
    pub color_images: Vec<Arc<Image>>,
    pub depth_images: Vec<Arc<Image>>,
    pub swapchain: Arc<Swapchain>,
    pub render_pass: Arc<RenderPass>,
    pub viewport: Viewport,
    pub pipeline: Arc<GraphicsPipeline>,
}

impl VulkanRenderer {
    pub fn new(
        size: PhysicalSize<u32>,
        surface: Arc<Surface>,
        device: Arc<Device>,
        alloc: Arc<StandardMemoryAllocator>,
    ) -> Self {
        let (swapchain, color_images) = Self::create_swapchain(size, device.clone(), surface);
        let depth_images = Self::create_depth_images(alloc, &color_images);
        let render_pass = Self::create_render_pass(device.clone(), swapchain.clone());
        let framebuffers = Self::create_framebuffers(
            render_pass.clone(),
            color_images.clone(),
            depth_images.clone(),
        );
        let viewport = Self::create_viewport(size);
        let pipeline = Self::create_pipeline(device, render_pass.clone(), viewport.clone());

        Self {
            framebuffers,
            color_images,
            depth_images,
            swapchain,
            render_pass,
            viewport,
            pipeline,
        }
    }

    pub fn recreate(
        &mut self,
        size: PhysicalSize<u32>,
        surface: Arc<Surface>,
        device: Arc<Device>,
        alloc: Arc<StandardMemoryAllocator>,
    ) {
        let (swapchain, color_images) = self.recreate_swapchain(size, device.clone(), surface);
        self.swapchain = swapchain;
        self.color_images = color_images;
        self.depth_images = Self::create_depth_images(alloc, &self.color_images);
        self.render_pass = Self::create_render_pass(device.clone(), self.swapchain.clone());
        self.framebuffers = Self::create_framebuffers(
            self.render_pass.clone(),
            self.color_images.clone(),
            self.depth_images.clone(),
        );
        self.viewport.extent = size.into();
        self.pipeline = Self::create_pipeline(
            device.clone(),
            self.render_pass.clone(),
            self.viewport.clone(),
        );
    }

    fn get_swapchain_create_info(
        size: PhysicalSize<u32>,
        device: &Arc<Device>,
        surface: &Arc<Surface>,
    ) -> SwapchainCreateInfo {
        let phys_device = device.physical_device();

        let caps = phys_device
            .surface_capabilities(&surface, Default::default())
            .unwrap();
        let composite_alpha = caps.supported_composite_alpha.into_iter().next().unwrap();
        let image_format = phys_device
            .surface_formats(&surface, Default::default())
            .unwrap()[0]
            .0;
        SwapchainCreateInfo {
            min_image_count: caps.min_image_count + 1,
            image_format,
            image_extent: size.into(),
            image_usage: ImageUsage::COLOR_ATTACHMENT,
            composite_alpha,
            ..Default::default()
        }
    }

    fn recreate_swapchain(
        &mut self,
        size: PhysicalSize<u32>,
        device: Arc<Device>,
        surface: Arc<Surface>,
    ) -> (Arc<Swapchain>, Vec<Arc<Image>>) {
        let create_info = Self::get_swapchain_create_info(size, &device, &surface);
        self.swapchain.recreate(create_info).unwrap()
    }

    fn create_swapchain(
        size: PhysicalSize<u32>,
        device: Arc<Device>,
        surface: Arc<Surface>,
    ) -> (Arc<Swapchain>, Vec<Arc<Image>>) {
        let create_info = Self::get_swapchain_create_info(size, &device, &surface);
        Swapchain::new(device, surface, create_info).unwrap()
    }

    fn create_depth_images(
        alloc: Arc<StandardMemoryAllocator>,
        color_images: &Vec<Arc<Image>>,
    ) -> Vec<Arc<Image>> {
        let mut depth_images: Vec<Arc<Image>> = Vec::new();
        for c_image in color_images {
            let d_image = Image::new(
                alloc.clone(),
                ImageCreateInfo {
                    image_type: ImageType::Dim2d,
                    format: Format::D16_UNORM,
                    extent: c_image.extent(),
                    usage: ImageUsage::DEPTH_STENCIL_ATTACHMENT,
                    ..Default::default()
                },
                AllocationCreateInfo::default(),
            )
            .unwrap();
            depth_images.push(d_image);
        }
        depth_images
    }

    fn create_render_pass(device: Arc<Device>, swapchain: Arc<Swapchain>) -> Arc<RenderPass> {
        vulkano::single_pass_renderpass!(
            device,
            attachments: {
            color: {
                format: swapchain.image_format(),
                samples: 1,
                load_op: Clear,
                store_op: Store,
            },
            depth: {
                format: Format::D16_UNORM,
                samples: 1,
                load_op: Clear,
                store_op: DontCare,
                initial_layout: ImageLayout::DepthStencilAttachmentOptimal,
                final_layout: ImageLayout::DepthStencilAttachmentOptimal,
            },
        },
        pass: {
                color: [color],
                depth_stencil: {depth},
            },
        )
        .unwrap()
    }

    fn create_framebuffers(
        render_pass: Arc<RenderPass>,
        color_images: Vec<Arc<Image>>,
        depth_images: Vec<Arc<Image>>,
    ) -> Vec<Arc<Framebuffer>> {
        color_images
            .iter()
            .zip(depth_images.iter())
            .map(|(color_image, depth_image)| {
                let c_view = ImageView::new_default(color_image.clone()).unwrap();
                let d_view = ImageView::new_default(depth_image.clone()).unwrap();

                Framebuffer::new(
                    render_pass.clone(),
                    FramebufferCreateInfo {
                        attachments: vec![c_view, d_view],
                        ..Default::default()
                    },
                )
                .unwrap()
            })
            .collect()
    }

    fn create_viewport(size: PhysicalSize<u32>) -> Viewport {
        Viewport {
            offset: [0.0, 0.0],
            extent: [size.width as f32, size.height as f32],
            depth_range: 0.0..=1.0,
        }
    }

    fn create_pipeline(
        device: Arc<Device>,
        render_pass: Arc<RenderPass>,
        viewport: Viewport,
    ) -> Arc<GraphicsPipeline> {
        let vs = vs::load(device.clone()).expect("failed to create shader module");
        let fs = fs::load(device.clone()).expect("failed to create shader module");

        let vs_entry = vs.entry_point("main").unwrap();
        let fs_entry = fs.entry_point("main").unwrap();

        let vertex_input_state = V::per_vertex().definition(&vs_entry).unwrap();

        let stages = [
            PipelineShaderStageCreateInfo::new(vs_entry),
            PipelineShaderStageCreateInfo::new(fs_entry),
        ];

        let layout = PipelineLayout::new(
            device.clone(),
            PipelineDescriptorSetLayoutCreateInfo::from_stages(&stages)
                .into_pipeline_layout_create_info(device.clone())
                .unwrap(),
        )
        .unwrap();
        let subpass = Subpass::from(render_pass.clone(), 0).unwrap();

        GraphicsPipeline::new(
            device.clone(),
            None,
            GraphicsPipelineCreateInfo {
                stages: stages.into_iter().collect(),
                vertex_input_state: Some(vertex_input_state),
                input_assembly_state: Some(InputAssemblyState::default()),
                viewport_state: Some(ViewportState {
                    viewports: [viewport.clone()].into_iter().collect(),
                    ..Default::default()
                }),
                depth_stencil_state: Some(DepthStencilState {
                    depth: Some(DepthState {
                        compare_op: CompareOp::Less,
                        write_enable: true,
                        ..Default::default()
                    }),
                    ..Default::default()
                }),
                rasterization_state: Some(RasterizationState::default()),
                multisample_state: Some(MultisampleState::default()),
                color_blend_state: Some(ColorBlendState::with_attachment_states(
                    subpass.num_color_attachments(),
                    ColorBlendAttachmentState::default(),
                )),
                subpass: Some(subpass.into()),
                ..GraphicsPipelineCreateInfo::layout(layout)
            },
        )
        .unwrap()
    }

    pub fn aspect_ratio(&self) -> f32 {
        let extent = self.swapchain.image_extent();
        extent[0] as f32 / extent[1] as f32
    }
}
