//! Render the loadout screen offscreen to PNGs, no window and no game data:
//!
//!     cargo run -p ui --example loadout_shot -- [OUT_DIR] [WIDTH] [HEIGHT]
//!
//! Writes `loadout.png`, `gunsmith.png`, `gunsmith_scrolled.png` and
//! `gunsmith_long.png` (8 effects, five fitted) and `gunsmith_empty.png` (the sample Breacher, `ui::loadout::sample`). Without a bake the menu face is not installed,
//! so egui's own face stands in at the same sizes (`typography::egui_font`);
//! in the game the screen draws in the shell's BF2 font.

use std::path::PathBuf;

fn main() {
    let mut args = std::env::args().skip(1);
    let out = PathBuf::from(args.next().unwrap_or_else(|| ".".into()));
    let w: u32 = args.next().and_then(|a| a.parse().ok()).unwrap_or(1920);
    let h: u32 = args.next().and_then(|a| a.parse().ok()).unwrap_or(1080);
    std::fs::create_dir_all(&out).expect("out dir");

    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
        backends: wgpu::Backends::from_env().unwrap_or(wgpu::Backends::PRIMARY),
        ..Default::default()
    });
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: false,
    }))
    .expect("no GPU adapter (a software one such as lavapipe will do)");
    println!("adapter: {}", adapter.get_info().name);
    let (device, queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
            .expect("device");
    eprintln!("device ok");

    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("loadout shot"),
        size: wgpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = texture.create_view(&Default::default());
    let mut overlay = ui::overlay::EguiOverlay::headless(&device, format);

    // The gunsmith on a weapon with all 54 attachments: the first optic
    // list, the 12th option scrolled to with a refusal note, and the empty
    // Barrel category.
    let smith = |f: &dyn Fn(&mut ui::loadout::Gunsmith)| {
        let mut m = ui::loadout::sample(true);
        f(m.gunsmith.as_mut().unwrap());
        m
    };
    let shots = [
        ("loadout", ui::loadout::sample(false)),
        ("gunsmith", ui::loadout::sample(true)),
        (
            "gunsmith_scrolled",
            smith(&|g| {
                g.cursor = 11;
                g.note = "5 attachments max - remove one first".into();
            }),
        ),
        (
            "gunsmith_long",
            smith(&|g| {
                g.options[g.cursor].effects = [
                    ("Zoom 3x", true),
                    ("+7% Vertical recoil control", true),
                    ("+5% Accuracy", true),
                    ("+9% Horizontal recoil control", true),
                    ("-12% Aim down sight speed", false),
                    ("-6% Aim walking speed", false),
                    ("-4% Sprint to fire speed", false),
                    ("-3% Movement speed", false),
                ]
                .iter()
                .map(|(e, b)| (e.to_string(), *b))
                .collect();
                // The cap is five attachments.
                for (i, s) in g.slots.iter_mut().enumerate() {
                    s.equipped = (i != 2 && i != 4 && i != 6).then(|| format!("Fitted Part {i}"));
                }
            }),
        ),
        (
            "gunsmith_empty",
            smith(&|g| {
                (g.slot, g.options, g.cursor) = (2, Vec::new(), 0);
            }),
        ),
    ];
    for (name, model) in shots {
        let frame =
            overlay.begin_headless([w, h], 1.0, |ctx| ui::loadout::draw_loadout(ctx, &model));
        eprintln!("{name}: ui laid out");
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let _clear = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("clear"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
        }
        overlay.paint(&frame, &device, &queue, &mut encoder, &view, [w, h]);

        let padded = (4 * w).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)
            * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("readback"),
            size: u64::from(padded) * u64::from(h),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded),
                    rows_per_image: Some(h),
                },
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
        queue.submit([encoder.finish()]);
        eprintln!("{name}: submitted");
        buffer
            .slice(..)
            .map_async(wgpu::MapMode::Read, |r| r.expect("map"));
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("poll");
        let data = buffer.slice(..).get_mapped_range();
        let mut rgb = Vec::with_capacity((w * h * 3) as usize);
        for row in data.chunks(padded as usize).take(h as usize) {
            for px in row[..(4 * w) as usize].chunks(4) {
                rgb.extend_from_slice(&px[..3]);
            }
        }
        drop(data);
        buffer.unmap();

        let path = out.join(format!("{name}.png"));
        let file = std::io::BufWriter::new(std::fs::File::create(&path).expect("png file"));
        let mut enc = png::Encoder::new(file, w, h);
        enc.set_color(png::ColorType::Rgb);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()
            .and_then(|mut wr| wr.write_image_data(&rgb))
            .expect("png");
        println!("wrote {}", path.display());
    }
}
