use crapsort_domain::{DomainError, DomainResult, FileMetadata};
use quick_xml::Reader;
use quick_xml::events::Event;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use zip::ZipArchive;

/// Extrae metadatos (`title`, `author`, `subject`, `keywords`, `year`, `month`)
/// leyendo `docProps/core.xml` dentro de contenedores Office XML (`.docx`, `.xlsx`, `.pptx`).
pub fn extract_office_metadata(path: &Path) -> DomainResult<FileMetadata> {
    let file = File::open(path).map_err(|err| DomainError::MetadataExtraction {
        path: path.to_path_buf(),
        message: format!("No se pudo abrir archivo Office: {err}"),
    })?;

    let mut archive = ZipArchive::new(file).map_err(|err| DomainError::MetadataExtraction {
        path: path.to_path_buf(),
        message: format!("Archivo Office no es un ZIP válido: {err}"),
    })?;

    let mut core_xml = String::new();
    match archive.by_name("docProps/core.xml") {
        Ok(mut entry) => {
            entry
                .read_to_string(&mut core_xml)
                .map_err(|err| DomainError::MetadataExtraction {
                    path: path.to_path_buf(),
                    message: format!("No se pudo leer docProps/core.xml: {err}"),
                })?;
        }
        Err(_) => {
            // Algunos archivos Office generados por terceros omiten core.xml
            return Ok(FileMetadata::default());
        }
    }

    parse_core_xml(&core_xml).map_err(|msg| DomainError::MetadataExtraction {
        path: path.to_path_buf(),
        message: msg,
    })
}

/// Parsea el XML de `docProps/core.xml` extrayendo etiquetas Dublin Core / Core Properties.
pub fn parse_core_xml(xml: &str) -> Result<FileMetadata, String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut metadata = FileMetadata::default();
    let mut current_tag: Option<String> = None;

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let name = String::from_utf8_lossy(e.local_name().as_ref()).to_string();
                current_tag = Some(name);
            }
            Ok(Event::Text(e)) => {
                let Some(tag) = current_tag.as_deref() else {
                    continue;
                };
                let value = e
                    .unescape()
                    .map_err(|err| format!("Error al decodificar texto XML: {err}"))?
                    .trim()
                    .to_string();
                if value.is_empty() {
                    continue;
                }

                match tag {
                    "title" => metadata.title = Some(value),
                    "creator" => metadata.author = Some(value),
                    "subject" => metadata.subject = Some(value),
                    "keywords" => {
                        metadata.keywords = value
                            .split([',', ';'])
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty())
                            .collect();
                    }
                    "created" => {
                        metadata.creation_date = Some(value.clone());
                        if let Some((y, m)) = parse_iso_date(&value) {
                            metadata.year = Some(y);
                            metadata.month = m;
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::End(_)) => {
                current_tag = None;
            }
            Ok(Event::Eof) => break,
            Err(err) => return Err(format!("XML inválido en docProps/core.xml: {err}")),
            _ => {}
        }
    }

    Ok(metadata)
}

fn parse_iso_date(raw: &str) -> Option<(u16, Option<u8>)> {
    let s = raw.trim();
    if s.len() < 4 {
        return None;
    }
    let year: u16 = s.get(0..4)?.parse().ok()?;
    let month = if s.len() >= 7 && s.as_bytes()[4] == b'-' {
        s.get(5..7)?
            .parse::<u8>()
            .ok()
            .filter(|m| (1..=12).contains(m))
    } else {
        None
    };
    Some((year, month))
}
