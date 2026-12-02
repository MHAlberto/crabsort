#![allow(clippy::literal_string_with_formatting_args)]

use crate::error::{DomainError, DomainResult};
use crate::model::{FileEntry, FileMetadata, PdfClassification};
use chrono::Datelike;
use regex::Regex;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Nombres de dispositivo reservados en Windows que nunca deben aparecer como segmento de ruta.
const WINDOWS_RESERVED_NAMES: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Limpia basura típica de descargas en el nombre de archivo (ej. `(z-library.sk, 1lib.sk, z-lib.sk)`,
/// `(Z-Library)`, `(libgen.li)`, `(anna's archive)`), conservando el nombre legible.
pub fn clean_download_stem(stem: &str) -> String {
    let mut cleaned = stem.to_string();
    let junk_patterns = [
        r"(?i)\s*\([^)]*(?:z-lib|z-library|zlib|1lib|libgen|b-ok|anna'?s\s*archive|pdfdrive|oceanofpdf|dokumen\.pub|epdf\.pub)[^)]*\)",
        r"(?i)\s*\[[^\]]*(?:z-lib|z-library|zlib|1lib|libgen|b-ok|anna'?s\s*archive|pdfdrive)[^\]]*\]",
    ];
    for pat in junk_patterns {
        if let Ok(re) = Regex::new(pat) {
            cleaned = re.replace_all(&cleaned, "").into_owned();
        }
    }
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = collapsed.trim().trim_end_matches(['.', '-', '_']).trim();
    if trimmed.is_empty() {
        stem.to_string()
    } else {
        trimmed.to_string()
    }
}

/// Limpia un segmento individual de ruta para garantizar compatibilidad segura en Windows y Linux.
pub fn sanitize_segment(raw: &str) -> String {
    let mut cleaned = String::with_capacity(raw.len());
    for ch in raw.chars() {
        let forbidden = matches!(
            ch,
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' | '\0'..='\x1f'
        );
        if forbidden {
            cleaned.push('_');
        } else {
            cleaned.push(ch);
        }
    }

    // Colapsar espacios múltiples y recortar puntos/espacios finales (inválidos en Windows)
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = collapsed.trim().trim_end_matches(['.', ' ']).to_string();

    if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
        return "Sin_Nombre".to_string();
    }

    let upper_stem = trimmed
        .split('.')
        .next()
        .unwrap_or(&trimmed)
        .to_ascii_uppercase();
    if WINDOWS_RESERVED_NAMES.contains(&upper_stem.as_str()) {
        return format!("_{trimmed}");
    }

    // Limitar longitud de segmento para evitar límites de ruta en Windows/Linux
    const MAX_SEGMENT_CHARS: usize = 120;
    if trimmed.chars().count() > MAX_SEGMENT_CHARS {
        trimmed
            .chars()
            .take(MAX_SEGMENT_CHARS)
            .collect::<String>()
            .trim_end_matches(['.', ' '])
            .to_string()
    } else {
        trimmed
    }
}

/// Extrae metadatos a partir de una expresión regular aplicada al nombre de archivo (sin extensión).
///
/// Grupos nombrados reconocidos automáticamente:
/// - `autor` / `author`
/// - `titulo` / `title`
/// - `anio` / `year`
/// - `mes` / `month`
/// - `categoria` / `category`
/// - Cualquier otro grupo nombrado se guarda en `metadata.extra`.
pub fn extract_from_filename_regex(pattern: &str, stem: &str) -> DomainResult<FileMetadata> {
    let regex = Regex::new(pattern).map_err(|err| DomainError::InvalidRegex {
        pattern: pattern.to_string(),
        message: err.to_string(),
    })?;

    let mut metadata = FileMetadata::default();
    let Some(captures) = regex.captures(stem) else {
        return Ok(metadata);
    };

    for name in regex.capture_names().flatten() {
        let Some(matched) = captures.name(name) else {
            continue;
        };
        let value = matched.as_str().trim();
        if value.is_empty() {
            continue;
        }
        match name.to_ascii_lowercase().as_str() {
            "autor" | "author" => metadata.author = Some(value.to_string()),
            "titulo" | "title" => metadata.title = Some(value.to_string()),
            "anio" | "year" => {
                if let Ok(year) = value.parse::<u16>() {
                    metadata.year = Some(year);
                }
            }
            "mes" | "month" => {
                if let Ok(month) = value.parse::<u8>()
                    && (1..=12).contains(&month)
                {
                    metadata.month = Some(month);
                }
            }
            "categoria" | "category" => metadata.category_override = Some(value.to_string()),
            other => {
                metadata.extra.insert(other.to_string(), value.to_string());
            }
        }
    }

    Ok(metadata)
}

/// Renderiza una plantilla declarativa con tokens dinámicos a una ruta relativa segura.
///
/// Tokens soportados:
/// - `{categoria}`: categoría efectiva (`category_override` > `rule_category`, resolviendo `{tipo_pdf}` si aplica)
/// - `{tipo_pdf}` / `{subcategoria}`: clasificación semántica del PDF
/// - `{autor}`: autor extraído o `"Desconocido"`
/// - `{titulo}`: título extraído o `entry.stem`
/// - `{anio}`: año de metadatos, fecha de modificación o `"Sin_Anio"`
/// - `{mes}`: mes en dos dígitos (`01`..`12`) o `"00"`
/// - `{nombre_original}`: nombre original sin extensión (`entry.stem`)
/// - `{ext}`: extensión normalizada (si existe)
/// - `{<extra>}`: cualquier token adicional presente en `metadata.extra`
pub fn render_destination_path(
    template: &str,
    rule_category: &str,
    entry: &FileEntry,
    metadata: &FileMetadata,
) -> DomainResult<PathBuf> {
    if template.trim().is_empty() {
        return Err(DomainError::InvalidTemplate(
            "La plantilla no puede estar vacía".into(),
        ));
    }

    let pdf_label = metadata
        .pdf_classification
        .unwrap_or(PdfClassification::Unclassified)
        .as_folder_label()
        .to_string();

    let resolved_rule_category = rule_category.replace("{tipo_pdf}", &pdf_label);
    let effective_category = metadata
        .category_override
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(&resolved_rule_category)
        .to_string();

    let author = metadata
        .author
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("Desconocido")
        .to_string();

    let title = metadata
        .title
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(&entry.stem)
        .to_string();

    let year = metadata
        .year
        .or_else(|| entry.modified_at.map(|dt| dt.year() as u16))
        .map(|y| y.to_string())
        .unwrap_or_else(|| "Sin_Anio".to_string());

    let month = metadata
        .month
        .or_else(|| entry.modified_at.map(|dt| dt.month() as u8))
        .map(|m| format!("{m:02}"))
        .unwrap_or_else(|| "00".to_string());

    let ext = entry.extension.as_deref().unwrap_or_default().to_string();
    let topic = metadata
        .topic
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("Otros")
        .to_string();

    let mut tokens: BTreeMap<String, String> = BTreeMap::new();
    tokens.insert("categoria".into(), effective_category);
    tokens.insert("tema".into(), topic);
    tokens.insert("tipo_pdf".into(), pdf_label.clone());
    tokens.insert("subcategoria".into(), pdf_label);
    tokens.insert("autor".into(), author);
    tokens.insert("titulo".into(), title);
    tokens.insert("anio".into(), year);
    tokens.insert("mes".into(), month);
    tokens.insert("nombre_original".into(), entry.stem.clone());
    tokens.insert("ext".into(), ext.clone());

    for (k, v) in &metadata.extra {
        tokens
            .entry(k.to_ascii_lowercase())
            .or_insert_with(|| v.clone());
    }

    let normalized_template = template.replace('\\', "/");
    let mut path = PathBuf::new();

    for raw_segment in normalized_template.split('/') {
        if raw_segment.trim().is_empty() {
            continue;
        }
        let mut rendered = raw_segment.to_string();
        for (key, value) in &tokens {
            let placeholder = format!("{{{key}}}");
            if rendered.contains(&placeholder) {
                rendered = rendered.replace(&placeholder, value);
            }
        }

        // Si el archivo no tiene extensión, eliminar el punto colgante de ".{ext}"
        if ext.is_empty() && raw_segment.ends_with(".{ext}") {
            rendered = rendered.trim_end_matches('.').to_string();
        }

        let safe_segment = sanitize_segment(&rendered);
        path.push(safe_segment);
    }

    if path.as_os_str().is_empty() {
        return Err(DomainError::InvalidTemplate(format!(
            "La plantilla '{template}' produjo una ruta vacía"
        )));
    }

    Ok(path)
}
