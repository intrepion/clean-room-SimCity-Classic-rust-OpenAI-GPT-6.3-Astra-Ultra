use ebbstreet_graphics::{Harbor, Mesh, Painter};

#[test]
#[ignore = "requires a wgpu graphics adapter"]
fn both_tides_render_to_an_actual_color_attachment() {
    let instance =
        wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
    eprintln!("{:?}", adapter.get_info());
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut painter = Painter::new(&device, format);
    let size = wgpu::Extent3d {
        width: 960,
        height: 600,
        depth_or_array_layers: 1,
    };
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let image = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 960 * 600 * 4,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    for high in [false, true] {
        let mut mesh = Mesh::new(960, 600);
        Harbor {
            high,
            ..Harbor::default()
        }
        .paint(&mut mesh, 0.);
        let mut encoder = device.create_command_encoder(&Default::default());
        painter.draw(
            &device,
            &queue,
            &mut encoder,
            &target.create_view(&Default::default()),
            &mesh,
        );
        encoder.copy_texture_to_buffer(
            target.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &image,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(960 * 4),
                    rows_per_image: None,
                },
            },
            size,
        );
        queue.submit([encoder.finish()]);
        image.map_async(wgpu::MapMode::Read, .., |result| result.unwrap());
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        {
            let pixels = image.get_mapped_range(..).unwrap();
            let i = (300 * 960 + 480) * 4;
            assert_eq!(
                pixels[i] < pixels[i + 2],
                high,
                "crossing should be water only at high tide"
            );
            if let Ok(dir) = std::env::var("EBBSTREET_CAPTURE_DIR") {
                let name = if high { "high" } else { "low" };
                let f = std::fs::File::create(format!("{dir}/{name}.png")).unwrap();
                let mut encoder = png::Encoder::new(f, 960, 600);
                encoder.set_color(png::ColorType::Rgba);
                encoder
                    .write_header()
                    .unwrap()
                    .write_image_data(&pixels)
                    .unwrap();
            }
        }
        image.unmap();
    }
}
