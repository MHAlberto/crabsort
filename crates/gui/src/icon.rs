use iced::widget::image;
use iced::window;

/// Mascota oficial de CrapSort (PNG transparente) embebida en el binario para la barra superior.
const MASCOT_PNG: &[u8] = include_bytes!("../../../assets/crapsort-mascot.png");

/// Icono pre-escalado con Lanczos (64×64) para la ventana y la barra de tareas: nítido y ligero.
const WINDOW_ICON_PNG: &[u8] = include_bytes!("../../../assets/icons/crapsort-64.png");

/// Devuelve el `Handle` de imagen para renderizar el cangrejito en la barra superior y estados vacíos.
pub fn mascot_handle() -> image::Handle {
    image::Handle::from_bytes(MASCOT_PNG)
}

/// Decodifica el icono embebido a RGBA para establecerlo como icono nativo de ventana.
pub fn window_icon() -> Option<window::Icon> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(WINDOW_ICON_PNG));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let data = &buf[..info.buffer_size()];

    let rgba = match info.color_type {
        png::ColorType::Rgba => data.to_vec(),
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity(data.len() / 3 * 4);
            for &[r, g, b] in data.as_chunks::<3>().0 {
                out.extend_from_slice(&[r, g, b, 255]);
            }
            out
        }
        _ => return None,
    };

    window::icon::from_rgba(rgba, info.width, info.height).ok()
}
