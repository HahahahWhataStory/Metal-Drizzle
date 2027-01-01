//! Draws scenes with Metal or Vulkan.
use crate::{
    scene::{COLUMNS, Cell, Quad, ROWS, Scene, View},
    video::{H, W},
};
use std::sync::Arc;
use wgpu::*;
use winit::window::Window;

const PICTURE: TextureFormat = TextureFormat::Rgba8Unorm;
const DEPTH: TextureFormat = TextureFormat::Depth16Unorm;

/// The graphics interfaces to try, in order.
pub fn backends(choice: Option<Backends>) -> Vec<Backends> {
    match choice {
        Some(backend) => vec![backend],
        None if cfg!(target_vendor = "apple") => vec![Backends::METAL, Backends::VULKAN],
        None => vec![Backends::VULKAN],
    }
}

/// Textures that depend on the width of the scene.
struct Picture {
    texture: Texture,
    color: TextureView,
    depth: TextureView,
    bindings: BindGroup,
}

pub struct Renderer {
    device: Device,
    queue: Queue,
    view: Buffer,
    patterns: Buffer,
    tiles: Buffer,
    cells: Buffer,
    quads: Buffer,
    layout: BindGroupLayout,
    bindings: BindGroup,
    background: RenderPipeline,
    sprites: RenderPipeline,
    faded: RenderPipeline,
    scale: RenderPipeline,
    sampler: Sampler,
    picture: Picture,
}

impl Renderer {
    /// `output` is the format of the window.
    fn new(adapter: &Adapter, output: TextureFormat, chr: &[u8]) -> Result<Self, String> {
        let (device, queue) = pollster::block_on(adapter.request_device(&DeviceDescriptor {
            required_limits: Limits::downlevel_defaults().using_resolution(adapter.limits()),
            ..Default::default()
        }))
        .map_err(|e| format!("Cannot use {}: {e}", adapter.get_info().name))?;
        let shader = device.create_shader_module(include_wgsl!("scene.wgsl"));
        let buffer = |size: usize, usage| {
            device.create_buffer(&BufferDescriptor {
                label: None,
                size: size as u64,
                usage: usage | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        };
        let view = buffer(size_of::<View>(), BufferUsages::UNIFORM);
        let patterns = buffer(chr.len(), BufferUsages::STORAGE);
        queue.write_buffer(&patterns, 0, chr);
        let tiles = buffer(COLUMNS * ROWS * 4, BufferUsages::STORAGE);
        let cells = buffer(size_of::<Cell>() * 2048, BufferUsages::STORAGE);
        let quads = buffer(size_of::<Quad>() * 128, BufferUsages::VERTEX);

        let entry = |binding, ty| BindGroupLayoutEntry {
            binding,
            visibility: ShaderStages::VERTEX_FRAGMENT,
            ty: BindingType::Buffer {
                ty,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let storage = BufferBindingType::Storage { read_only: true };
        let layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                entry(0, BufferBindingType::Uniform),
                entry(1, storage),
                entry(2, storage),
                entry(3, storage),
            ],
        });
        let bindings = bind(&device, &layout, [&view, &patterns, &tiles, &cells]);
        let scene_layout = layout;
        let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&scene_layout)],
            immediate_size: 0,
        });
        let pipeline = |names: [&str; 2],
                        layout: Option<&PipelineLayout>,
                        format: TextureFormat,
                        quads: &[Option<VertexBufferLayout>],
                        depth: Option<(CompareFunction, bool)>,
                        blend: Option<BlendState>| {
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(names[1]),
                layout,
                vertex: VertexState {
                    module: &shader,
                    entry_point: Some(names[0]),
                    compilation_options: Default::default(),
                    buffers: quads,
                },
                primitive: PrimitiveState {
                    topology: PrimitiveTopology::TriangleStrip,
                    ..Default::default()
                },
                depth_stencil: depth.map(|(compare, write)| DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(write),
                    depth_compare: Some(compare),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                fragment: Some(FragmentState {
                    module: &shader,
                    entry_point: Some(names[1]),
                    compilation_options: Default::default(),
                    targets: &[Some(ColorTargetState {
                        blend,
                        ..format.into()
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let background = pipeline(
            ["cover", "draw_background"],
            Some(&layout),
            PICTURE,
            &[],
            Some((CompareFunction::Always, false)),
            None,
        );
        let quad_layout = [Some(VertexBufferLayout {
            array_stride: size_of::<Quad>() as u64,
            step_mode: VertexStepMode::Instance,
            attributes: &vertex_attr_array![
                0 => Float32x2, 1 => Float32x2, 2 => Uint32x2, 3 => Uint32x2
            ],
        })];
        let sprites = pipeline(
            ["place_quad", "draw_quad"],
            Some(&layout),
            PICTURE,
            &quad_layout,
            Some((CompareFunction::Less, true)),
            None,
        );
        let faded = pipeline(
            ["place_quad", "draw_faded"],
            Some(&layout),
            PICTURE,
            &quad_layout,
            Some((CompareFunction::Less, false)),
            Some(BlendState::ALPHA_BLENDING),
        );
        let scale = pipeline(["cover_window", "scale"], None, output, &[], None, None);
        let sampler = device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..Default::default()
        });
        let picture = Picture::new(&device, &scale, &sampler, [W as u32, H as u32]);
        Ok(Self {
            device,
            queue,
            view,
            patterns,
            tiles,
            cells,
            quads,
            layout: scene_layout,
            bindings,
            background,
            sprites,
            faded,
            scale,
            sampler,
            picture,
        })
    }
    /// Draw at the game's own resolution, or at a multiple of it.
    fn draw(&mut self, scene: &Scene, detail: u32) -> CommandEncoder {
        let size = scene.view.size.map(|n| n * detail);
        let texture = &self.picture.texture;
        if [texture.width(), texture.height()] != size {
            self.picture = Picture::new(&self.device, &self.scale, &self.sampler, size);
        }
        let mut view = scene.view;
        view.detail = [detail as f32; 4];
        let quads: &[u8] = bytemuck::cast_slice(&scene.quads);
        let cells: &[u8] = bytemuck::cast_slice(&scene.cells);
        if let Some(larger) = larger(&self.device, &self.quads, quads) {
            self.quads = larger;
        }
        if let Some(larger) = larger(&self.device, &self.cells, cells) {
            self.cells = larger;
            let buffers = [&self.view, &self.patterns, &self.tiles, &self.cells];
            self.bindings = bind(&self.device, &self.layout, buffers);
        }
        self.queue
            .write_buffer(&self.view, 0, bytemuck::bytes_of(&view));
        self.queue
            .write_buffer(&self.tiles, 0, bytemuck::cast_slice(&scene.tiles));
        self.queue.write_buffer(&self.quads, 0, quads);
        self.queue.write_buffer(&self.cells, 0, cells);

        let mut encoder = self.device.create_command_encoder(&Default::default());
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            color_attachments: &[Some(attachment(&self.picture.color))],
            depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                view: &self.picture.depth,
                depth_ops: Some(Operations {
                    load: LoadOp::Clear(1.0),
                    store: StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_bind_group(0, &self.bindings, &[]);
        pass.set_pipeline(&self.background);
        pass.draw(0..3, 0..1);
        if !quads.is_empty() {
            pass.set_pipeline(&self.sprites);
            pass.set_vertex_buffer(0, self.quads.slice(..));
            pass.draw(0..4, 0..scene.quads.len() as u32);
            // From back to front, so that each one blends with those behind it.
            pass.set_pipeline(&self.faded);
            for (i, _) in scene.quads.iter().enumerate().rev().filter(|q| q.1.faded()) {
                pass.draw(0..4, i as u32..i as u32 + 1);
            }
        }
        drop(pass);
        encoder
    }
    /// Scale the picture to fill a window of this size without distortion.
    fn scale_to(&self, encoder: &mut CommandEncoder, view: &TextureView, size: [u32; 2]) {
        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            color_attachments: &[Some(attachment(view))],
            ..Default::default()
        });
        let [width, height] = size.map(|v| v as f32);
        let picture = &self.picture.texture;
        let (w, h) = (picture.width() as f32, picture.height() as f32);
        let scale = (width / w).min(height / h);
        let (w, h) = ((w * scale).round(), (h * scale).round());
        let (x, y) = ((width - w) / 2.0, (height - h) / 2.0);
        pass.set_viewport(x.floor(), y.floor(), w.min(width), h.min(height), 0.0, 1.0);
        pass.set_pipeline(&self.scale);
        pass.set_bind_group(0, &self.picture.bindings, &[]);
        pass.draw(0..3, 0..1);
    }
}

/// How much larger than the game's picture to draw a scene for a window. Two
/// samples for each pixel smooth a zoomed scene, up to a size that any GPU can fill.
fn detail(scene: &Scene, window: [u32; 2], limit: u32) -> u32 {
    if !scene.zoomed {
        return 1;
    }
    let [w, h] = scene.view.size;
    let scale = (window[0] as f32 / w as f32).min(window[1] as f32 / h as f32);
    let most = (limit / w.max(h)).max(1);
    let wanted = (2. * scale).ceil().min(scale.ceil().max(8.));
    (wanted as u32).clamp(1, most)
}

/// The buffers of a scene, in the order of the shader.
fn bind(device: &Device, layout: &BindGroupLayout, buffers: [&Buffer; 4]) -> BindGroup {
    let mut binding = 0..;
    device.create_bind_group(&BindGroupDescriptor {
        label: None,
        layout,
        entries: &buffers.map(|buffer| BindGroupEntry {
            binding: binding.next().unwrap(),
            resource: buffer.as_entire_binding(),
        }),
    })
}
/// A replacement for a buffer that is too small for its contents.
fn larger(device: &Device, buffer: &Buffer, contents: &[u8]) -> Option<Buffer> {
    let size = contents.len() as u64;
    (buffer.size() < size).then(|| {
        device.create_buffer(&BufferDescriptor {
            label: None,
            size: size.next_power_of_two(),
            usage: buffer.usage(),
            mapped_at_creation: false,
        })
    })
}

fn attachment(view: &TextureView) -> RenderPassColorAttachment<'_> {
    RenderPassColorAttachment {
        view,
        depth_slice: None,
        resolve_target: None,
        ops: Operations {
            load: LoadOp::Clear(Color::BLACK),
            store: StoreOp::Store,
        },
    }
}

impl Picture {
    fn new(device: &Device, scale: &RenderPipeline, sampler: &Sampler, size: [u32; 2]) -> Self {
        let texture = |format, usage| {
            device.create_texture(&TextureDescriptor {
                label: None,
                size: Extent3d {
                    width: size[0],
                    height: size[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format,
                usage: usage | TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
        };
        let picture = texture(
            PICTURE,
            TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_SRC,
        );
        let color = picture.create_view(&Default::default());
        let bindings = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &scale.get_bind_group_layout(0),
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::TextureView(&color),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::Sampler(sampler),
                },
            ],
        });
        Self {
            color,
            bindings,
            depth: texture(DEPTH, TextureUsages::empty()).create_view(&Default::default()),
            texture: picture,
        }
    }
}

/// A window to draw in.
pub struct Screen {
    instance: Instance,
    window: Arc<Window>,
    surface: Surface<'static>,
    config: SurfaceConfiguration,
    renderer: Renderer,
}

impl Screen {
    pub fn open(window: Arc<Window>, choice: Option<Backends>, chr: &[u8]) -> Result<Self, String> {
        let mut problem = String::new();
        for backend in backends(choice) {
            match Self::with_backend(window.clone(), backend, chr) {
                Ok(screen) => return Ok(screen),
                Err(e) => problem += &format!(" {backend:?}: {e}."),
            }
        }
        if cfg!(target_os = "macos") && choice == Some(Backends::VULKAN) {
            problem += " On a Mac, Vulkan needs the Vulkan loader and MoltenVK.";
        }
        Err(format!("No usable graphics.{problem}"))
    }
    fn with_backend(window: Arc<Window>, backend: Backends, chr: &[u8]) -> Result<Self, String> {
        let instance = instance(backend);
        let surface = instance
            .create_surface(window.clone())
            .map_err(|e| e.to_string())?;
        let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .map_err(|e| e.to_string())?;
        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .ok_or("The window cannot show its pictures.")?;
        let caps = surface.get_capabilities(&adapter);
        // The game's colors are ready for the display.
        if let Some(&format) = caps
            .formats
            .iter()
            .find(|f| matches!(f, TextureFormat::Bgra8Unorm | TextureFormat::Rgba8Unorm))
        {
            config.format = format;
        }
        config.present_mode = PresentMode::Fifo;
        let renderer = Renderer::new(&adapter, config.format, chr)?;
        surface.configure(&renderer.device, &config);
        Ok(Self {
            instance,
            window,
            surface,
            config,
            renderer,
        })
    }
    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 && (width, height) != (self.config.width, self.config.height) {
            (self.config.width, self.config.height) = (width, height);
            self.surface.configure(&self.renderer.device, &self.config);
        }
    }
    /// Show a scene. Skips it while the window cannot be seen.
    pub fn show(&mut self, scene: &Scene) -> Result<(), String> {
        use CurrentSurfaceTexture::*;
        let frame = match self.surface.get_current_texture() {
            Success(frame) | Suboptimal(frame) => frame,
            Timeout | Occluded => return Ok(()),
            Outdated | Validation => {
                self.surface.configure(&self.renderer.device, &self.config);
                return Ok(());
            }
            Lost => {
                self.surface = self
                    .instance
                    .create_surface(self.window.clone())
                    .map_err(|e| e.to_string())?;
                self.surface.configure(&self.renderer.device, &self.config);
                return Ok(());
            }
        };
        let view = frame.texture.create_view(&Default::default());
        let size = [self.config.width, self.config.height];
        let limit = self.renderer.device.limits().max_texture_dimension_2d;
        let mut encoder = self.renderer.draw(scene, detail(scene, size, limit));
        self.renderer.scale_to(&mut encoder, &view, size);
        self.renderer.queue.submit([encoder.finish()]);
        self.renderer.queue.present(frame);
        Ok(())
    }
}

fn instance(backends: Backends) -> Instance {
    Instance::new(InstanceDescriptor {
        backends,
        ..InstanceDescriptor::new_without_display_handle()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        game::{MAX_WIDTH, view_left},
        machine::Machine,
        reference::pad,
    };

    impl Renderer {
        /// Without a window. None if this computer lacks the interface.
        fn headless(backend: Backends, chr: &[u8]) -> Option<Self> {
            let adapter = instance(backend).request_adapter(&Default::default());
            let adapter = pollster::block_on(adapter).ok()?;
            println!("{:?}", adapter.get_info());
            Some(Self::new(&adapter, PICTURE, chr).unwrap())
        }
        /// Draw a scene and read it back.
        pub fn read(&mut self, scene: &Scene) -> Vec<u32> {
            let mut encoder = self.draw(scene, 1);
            let width = scene.view.size[0];
            let row = (width * 4).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
            let buffer = self.device.create_buffer(&BufferDescriptor {
                label: None,
                size: u64::from(row) * H as u64,
                usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            encoder.copy_texture_to_buffer(
                self.picture.texture.as_image_copy(),
                TexelCopyBufferInfo {
                    buffer: &buffer,
                    layout: TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(row),
                        rows_per_image: None,
                    },
                },
                self.picture.texture.size(),
            );
            self.queue.submit([encoder.finish()]);
            buffer.slice(..).map_async(MapMode::Read, |r| r.unwrap());
            self.device.poll(PollType::wait_indefinitely()).unwrap();
            let data = buffer.slice(..).get_mapped_range().unwrap();
            data.chunks(row as usize)
                .flat_map(|r| r[..width as usize * 4].as_chunks::<4>().0)
                .map(|p| u32::from_be_bytes([0, p[0], p[1], p[2]]))
                .collect()
        }
    }

    #[test]
    fn only_zoomed_scenes_get_more_detail() {
        let mut scene = Scene::plain(256, 0);
        assert_eq!(detail(&scene, [1536, 1440], 16384), 1);
        scene.zoomed = true;
        for (window, limit, expected) in [
            ([256, 240], 16384, 2),
            ([768, 720], 16384, 6),
            ([1536, 1440], 16384, 8),
            ([3840, 2160], 16384, 9),
            ([1536, 1440], 2048, 8),
            ([3840, 2160], 2048, 8),
            ([1, 1], 16384, 1),
        ] {
            assert_eq!(detail(&scene, window, limit), expected, "{window:?}");
        }
    }

    /// The GPU must draw exactly what the software renderer does.
    fn matches_the_reference(backend: Backends, stages: std::ops::Range<u8>) {
        let rom = std::fs::read("../Metal Storm (USA).nes").unwrap();
        let game = Machine::load(&rom).unwrap();
        let Some(mut gpu) = Renderer::headless(backend, &game.hw.video.chr) else {
            println!("No {backend:?} here. Nothing was compared.");
            return;
        };
        let mut expected = vec![0; W * H];
        let (mut wide_stages, mut larger_quads) = (0, 0);
        for stage in stages {
            let mut game = Machine::load(&rom).unwrap();
            game.hw.wide = true;
            game.hw.video.width = MAX_WIDTH;
            for f in 0..1800 {
                if f == 400 {
                    game.select_stage(stage);
                }
                let buttons = if f < 400 { 0 } else { pad(f, 977, 7919) };
                game.frame(buttons).unwrap();
                if f % 9 != 0 {
                    continue;
                }
                // A metasprite looks the same as its cells on their own.
                let whole = Scene::game(&game.hw, MAX_WIDTH);
                let parts = whole.split();
                larger_quads += u32::from(whole.quads.len() < parts.quads.len());
                assert!(
                    gpu.read(&whole) == gpu.read(&parts),
                    "stage {stage} frame {f}"
                );

                // The software renderer knows only the original sprite list.
                game.hw.video.sprites.list.fill(1);
                let video = &game.hw.video;
                video.render(&mut expected);
                let found = gpu.read(&Scene::game(&game.hw, W as u32));
                assert!(found == expected, "stage {stage} frame {f}");

                // In a wide stage, the score moves and enemies keep their own
                // colors. The background must stay the same.
                let mut scene = Scene::game(&game.hw, MAX_WIDTH);
                let wide_stage = video.stage_view().filter(|_| game.hw.wide_stage());
                let (origin, skip) = match wide_stage {
                    Some((level, at)) => {
                        let blocks = game.hw.data.stage(level).width;
                        let left = view_left(at, blocks, MAX_WIDTH);
                        // At the ends of a stage the far background stands still.
                        let still = video.backdrop[0] != video.backdrop[1];
                        if still || at - left != (MAX_WIDTH as i32 - W as i32) / 2 {
                            continue;
                        }
                        let mut narrow = Scene::game(&game.hw, W as u32);
                        narrow.quads.clear();
                        scene.quads.clear();
                        expected = gpu.read(&narrow);
                        wide_stages += 1;
                        ((at - left) as usize, 8)
                    }
                    None => ((MAX_WIDTH as usize - W) / 2, 0),
                };
                let wide = gpu.read(&scene);
                for y in 0..H {
                    let row = &wide[y * MAX_WIDTH as usize + origin..][skip..W];
                    let same = row == &expected[y * W + skip..(y + 1) * W];
                    assert!(same, "wide stage {stage} frame {f} line {y}");
                }
            }
        }
        assert!(wide_stages > 0 && larger_quads > 0);
    }
    macro_rules! parts {
        ($($name:ident: $backend:expr, $stages:expr,)*) => {$(
            #[test]
            #[ignore = "requires local US cartridge and a GPU"]
            fn $name() {
                matches_the_reference($backend, $stages);
            }
        )*};
    }
    parts! {
        metal_matches_a: Backends::METAL, 0..9,
        metal_matches_b: Backends::METAL, 9..18,
        metal_matches_c: Backends::METAL, 18..26,
        metal_matches_d: Backends::METAL, 26..33,
        vulkan_matches_a: Backends::VULKAN, 0..9,
        vulkan_matches_b: Backends::VULKAN, 9..18,
        vulkan_matches_c: Backends::VULKAN, 18..26,
        vulkan_matches_d: Backends::VULKAN, 26..33,
    }
}
