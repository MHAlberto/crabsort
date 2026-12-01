use crapsort_domain::{DomainError, DomainResult, FileMetadata};
use quick_xml::Reader;
use quick_xml::events::Event;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use zip::ZipArchive;

/// Extrae metadatos Dublin Core (`dc:title`, `dc:creator`, `dc:subject`, `dc:description`)
/// de un libro `.epub` leyendo `META-INF/container.xml` y su paquete `.opf`.
pub fn extract_epub_metadata(path: &Path) -> DomainResult<FileMetadata> {
    let file = File::open(path).map_err(|err| DomainError::MetadataExtraction {
        path: path.to_path_buf(),
        message: format!("No se pudo abrir EPUB: {err}"),
    })?;

    let mut archive = ZipArchive::new(file).map_err(|err| DomainError::MetadataExtraction {
        path: path.to_path_buf(),
        message: format!("EPUB no es un archivo ZIP válido: {err}"),
    })?;

    let opf_path = find_opf_path(&mut archive).unwrap_or_else(|| "content.opf".to_string());

    let mut opf_xml = String::new();
    match archive.by_name(&opf_path) {
        Ok(mut entry) => {
            entry
                .read_to_string(&mut opf_xml)
                .map_err(|err| DomainError::MetadataExtraction {
                    path: path.to_path_buf(),
                    message: format!("No se pudo leer OPF '{opf_path}': {err}"),
                })?;
        }
        Err(_) => return Ok(FileMetadata::default()),
    }

    parse_opf_xml(&opf_xml).map_err(|msg| DomainError::MetadataExtraction {
        path: path.to_path_buf(),
        message: msg,
    })
}

fn find_opf_path(archive: &mut ZipArchive<File>) -> Option<String> {
    let mut container_xml = String::new();
    archive
        .by_name("META-INF/container.xml")
        .ok()?
        .read_to_string(&mut container_xml)
        .ok()?;

    let mut reader = Reader::from_str(&container_xml);
    loop {
        match reader.read_event() {
            Ok(Event::Empty(e) | Event::Start(e)) => {
                if e.local_name().as_ref() == b"rootfile" {
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"full-path"
                            && let Ok(val) = attr.unescape_value()
                        {
                            return Some(val.into_owned());
                        }
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    None
}

/// Parsea las etiquetas Dublin Core de un archivo `.opf` de EPUB.
pub fn parse_opf_xml(xml: &str) -> Result<FileMetadata, String> {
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
                    .map_err(|err| format!("Error decodificando XML OPF: {err}"))?
                    .trim()
                    .to_string();
                if value.is_empty() {
                    continue;
                }

                match tag {
                    "title" if metadata.title.is_none() => metadata.title = Some(value),
                    "creator" if metadata.author.is_none() => metadata.author = Some(value),
                    "subject" => {
                        if metadata.subject.is_none() {
                            metadata.subject = Some(value.clone());
                        }
                        metadata.keywords.push(value);
                    }
                    "description" if metadata.subject.is_none() => {
                        // Usar los primeros 200 caracteres como señal temática si no hay subject
                        let snippet: String = value.chars().take(200).collect();
                        metadata.subject = Some(snippet);
                    }
                    _ => {}
                }
            }
            Ok(Event::End(_)) => current_tag = None,
            Ok(Event::Eof) => break,
            Err(err) => return Err(format!("XML inválido en OPF: {err}")),
            _ => {}
        }
    }

    Ok(metadata)
}
