use crate::office::extract_office_metadata;
use crate::pdf::extract_pdf_metadata;
use crapsort_domain::{
    DomainResult, ExtractorKind, FileEntry, FileMetadata, MetadataExtractor,
    extract_from_filename_regex,
};

/// Adaptador compuesto de extracción de metadatos que delega según `ExtractorKind`
/// y aplica el respaldo de `filename_regex` cuando faltan campos embebidos.
#[derive(Debug, Default, Clone)]
pub struct CompositeMetadataExtractor;

impl CompositeMetadataExtractor {
    pub fn new() -> Self {
        Self
    }
}

impl MetadataExtractor for CompositeMetadataExtractor {
    fn extract(
        &self,
        entry: &FileEntry,
        kind: ExtractorKind,
        filename_regex: Option<&str>,
    ) -> DomainResult<FileMetadata> {
        let mut metadata = match kind {
            ExtractorKind::PdfMeta => {
                if entry.extension.as_deref() == Some("pdf") {
                    // Si un PDF está corrupto o protegido, degradamos suavemente al fallback
                    extract_pdf_metadata(&entry.path).unwrap_or_default()
                } else {
                    FileMetadata::default()
                }
            }
            ExtractorKind::OfficeXml => {
                if matches!(entry.extension.as_deref(), Some("docx" | "xlsx" | "pptx")) {
                    extract_office_metadata(&entry.path).unwrap_or_default()
                } else {
                    FileMetadata::default()
                }
            }
            ExtractorKind::FilenameRegex => {
                if let Some(pattern) = filename_regex {
                    extract_from_filename_regex(pattern, &entry.stem)?
                } else {
                    FileMetadata::default()
                }
            }
            ExtractorKind::None => FileMetadata::default(),
        };

        // Aplicar regex de respaldo cuando el extractor principal dejó campos vacíos
        if !matches!(kind, ExtractorKind::FilenameRegex | ExtractorKind::None)
            && let Some(pattern) = filename_regex
            && let Ok(fallback) = extract_from_filename_regex(pattern, &entry.stem)
        {
            metadata.merge_fallback(fallback);
        }

        Ok(metadata)
    }
}
