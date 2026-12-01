use iced::widget::image;
use iced::window;

/// Mascota oficial de CrapSort (PNG transparente) embebida directamente en el binario nativo.
const MASCOT_PNG: &[u8] = include_bytes!("../../../assets/crapsort-mascot.png");

/// Devuelve el `Handle` de imagen para renderizar el cangrejito en la barra superior y estado vacío.
pub fn mascot_handle() -> image::Handle {
    image::Handle::from_bytes(MASCOT_PNG)
}

/// Decodifica el PNG embebido a RGBA (64×64) para establecerlo como icono nativo de ventana/barra de tareas.
pub fn window_icon() -> Option<window::Icon> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(MASCOT_PNG));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;

    let src_w = info.width as usize;
    let src_h = info.height as usize;
    let src_rgba = match info.color_type {
        png::ColorType::Rgba => buf[..info.buffer_size()].to_vec(),
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity(src_w * src_h * 4);
            for &[r, g, b] in buf[..info.buffer_size()].as_chunks::<3>().0 {
                out.extend_from_slice(&[r, g, b, 255]);
            }
            out
        }
        _ => return None,
    };

    // Reescalar suavemente (nearest-box) a 64×64 para icono ligero de ventana OS
    const TARGET: usize = 64;
    let mut resized = vec![0u8; TARGET * TARGET * 4];
    for ty in 0..TARGET {
        let sy = (ty * src_h) / TARGET;
        for tx in 0..TARGET {
            let sx = (tx * src_w) / TARGET;
            let s_idx = (sy * src_w + sx) * 4;
            let d_idx = (ty * TARGET + tx) * 4;
            resized[d_idx..d_idx + 4].copy_from_slice(&src_rgba[s_idx..s_idx + 4]);
        }
    }

    window::icon::from_rgba(resized, TARGET as u32, TARGET as u32).ok()
}
