use crapsort_domain::{DomainError, DomainResult, FileMetadata, PageOrientation};
use lopdf::{Document, Object, ObjectId};
use std::path::Path;

/// Extrae metadatos, conteo de páginas y orientación de la primera página de un PDF usando `lopdf`.
pub fn extract_pdf_metadata(path: &Path) -> DomainResult<FileMetadata> {
    let doc = Document::load(path).map_err(|err| DomainError::MetadataExtraction {
        path: path.to_path_buf(),
        message: format!("No se pudo abrir PDF con lopdf: {err}"),
    })?;

    let mut metadata = FileMetadata::default();

    // 1. Leer diccionario /Info desde el trailer
    if let Ok(info_obj) = doc.trailer.get(b"Info")
        && let Ok(info_dict) = resolve_dict(&doc, info_obj)
    {
        metadata.title = get_info_string(&doc, info_dict, b"Title");
        metadata.author = get_info_string(&doc, info_dict, b"Author");
        metadata.subject = get_info_string(&doc, info_dict, b"Subject");
        metadata.creator = get_info_string(&doc, info_dict, b"Creator");
        metadata.producer = get_info_string(&doc, info_dict, b"Producer");
        metadata.creation_date = get_info_string(&doc, info_dict, b"CreationDate");

        if let Some(kw) = get_info_string(&doc, info_dict, b"Keywords") {
            metadata.keywords = kw
                .split([',', ';'])
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        }

        if let Some(raw_date) = metadata.creation_date.as_deref()
            && let Some((year, month)) = parse_pdf_date(raw_date)
        {
            metadata.year = Some(year);
            metadata.month = month;
        }
    }

    // 2. Conteo de páginas y orientación de la primera página (MediaBox)
    let pages = doc.get_pages();
    metadata.page_count = Some(pages.len() as u32);

    if let Some((_, &first_page_id)) = pages.iter().next() {
        metadata.orientation = extract_page_orientation(&doc, first_page_id);
    }

    // 3. Clasificación semántica automática
    metadata.classify_pdf();

    Ok(metadata)
}

fn resolve_dict<'a>(doc: &'a Document, obj: &'a Object) -> Result<&'a lopdf::Dictionary, ()> {
    match obj {
        Object::Dictionary(d) => Ok(d),
        Object::Reference(id) => doc.get_dictionary(*id).map_err(|_| ()),
        _ => Err(()),
    }
}

fn get_info_string(doc: &Document, dict: &lopdf::Dictionary, key: &[u8]) -> Option<String> {
    let obj = dict.get(key).ok()?;
    let resolved = match obj {
        Object::Reference(id) => doc.get_object(*id).ok()?,
        other => other,
    };

    match resolved {
        Object::String(bytes, _) => decode_pdf_string(bytes),
        Object::Name(bytes) => decode_pdf_string(bytes),
        _ => None,
    }
}

/// Decodifica una cadena PDF manejando UTF-16BE con BOM (`0xFE 0xFF`), UTF-16LE, UTF-8
/// y PDFDocEncoding / Latin-1 como respaldo.
pub fn decode_pdf_string(bytes: &[u8]) -> Option<String> {
    if bytes.is_empty() {
        return None;
    }

    let decoded = if bytes.len() >= 2 && bytes[0] == 0xFE && bytes[1] == 0xFF {
        // UTF-16BE con BOM
        let units: Vec<u16> = bytes[2..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&c| u16::from_be_bytes(c))
            .collect();
        String::from_utf16_lossy(&units)
    } else if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
        // UTF-16LE con BOM
        let units: Vec<u16> = bytes[2..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&c| u16::from_le_bytes(c))
            .collect();
        String::from_utf16_lossy(&units)
    } else if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        // UTF-8 con BOM
        String::from_utf8_lossy(&bytes[3..]).into_owned()
    } else if let Ok(utf8) = std::str::from_utf8(bytes) {
        utf8.to_string()
    } else {
        // Fallback Latin-1 / PDFDocEncoding
        bytes.iter().map(|&b| b as char).collect()
    };

    let trimmed = decoded.trim().trim_matches('\0').trim().to_string();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

/// Parsea fechas PDF (`D:YYYYMMDDHHmmSS...` o `YYYY-MM-DD`).
pub fn parse_pdf_date(raw: &str) -> Option<(u16, Option<u8>)> {
    let s = raw.trim().strip_prefix("D:").unwrap_or(raw.trim());
    let digits: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() < 4 {
        return None;
    }
    let year: u16 = digits[0..4].parse().ok()?;
    if !(1900..=2100).contains(&year) {
        return None;
    }
    let month = if digits.len() >= 6 {
        digits[4..6]
            .parse::<u8>()
            .ok()
            .filter(|m| (1..=12).contains(m))
    } else {
        None
    };
    Some((year, month))
}

fn extract_page_orientation(doc: &Document, page_id: ObjectId) -> Option<PageOrientation> {
    let media_box = find_inherited_mediabox(doc, page_id, 0)?;
    if media_box.len() < 4 {
        return None;
    }
    let x0 = object_to_f64(&media_box[0])?;
    let y0 = object_to_f64(&media_box[1])?;
    let x1 = object_to_f64(&media_box[2])?;
    let y1 = object_to_f64(&media_box[3])?;

    let mut width = (x1 - x0).abs();
    let mut height = (y1 - y0).abs();

    // Considerar rotación /Rotate de la página si es 90 o 270 grados
    if let Ok(dict) = doc.get_dictionary(page_id)
        && let Ok(rot_obj) = dict.get(b"Rotate")
        && let Some(rot) = object_to_f64(rot_obj)
    {
        let deg = (rot as i64).rem_euclid(360);
        if deg == 90 || deg == 270 {
            std::mem::swap(&mut width, &mut height);
        }
    }

    Some(PageOrientation::from_dimensions(width, height))
}

fn find_inherited_mediabox(doc: &Document, node_id: ObjectId, depth: u8) -> Option<Vec<Object>> {
    if depth > 16 {
        return None;
    }
    let dict = doc.get_dictionary(node_id).ok()?;
    if let Ok(mb) = dict.get(b"MediaBox") {
        let resolved = match mb {
            Object::Reference(r) => doc.get_object(*r).ok()?,
            other => other,
        };
        if let Object::Array(arr) = resolved {
            return Some(arr.clone());
        }
    }
    if let Ok(Object::Reference(parent_id)) = dict.get(b"Parent") {
        return find_inherited_mediabox(doc, *parent_id, depth + 1);
    }
    None
}

fn object_to_f64(obj: &Object) -> Option<f64> {
    match obj {
        Object::Integer(i) => Some(*i as f64),
        Object::Real(f) => Some(*f as f64),
        _ => None,
    }
}
