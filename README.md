<div align="center">

<img src="assets/crapsort-mascot.png" alt="CrapSort Mascot" width="220" />

# CrapSort

**Organizador nativo de archivos de oficina, bibliotecas matemáticas y proyectos de código — 100% en Rust.**

[![CI](https://github.com/MHAlberto/crabsort/actions/workflows/ci.yml/badge.svg)](https://github.com/MHAlberto/crabsort/actions/workflows/ci.yml)
[![Release](https://github.com/MHAlberto/crabsort/actions/workflows/release.yml/badge.svg)](https://github.com/MHAlberto/crabsort/releases)
[![Pages](https://github.com/MHAlberto/crabsort/actions/workflows/pages.yml/badge.svg)](https://mhalberto.github.io/crabsort/)
![Rust](https://img.shields.io/badge/Rust-100%25_Native-orange?logo=rust)
![License](https://img.shields.io/badge/License-MIT-00E5FF)

[**Portal Web, Descargas & Roadmap →**](https://mhalberto.github.io/crabsort/) · [**GitHub Releases**](https://github.com/MHAlberto/crabsort/releases) · [**Historial v0.1**](#historial-y-roadmap-v01--v10)

</div>

---

## ¿Qué es CrapSort?

**CrapSort** (*"organizar todo tu crap"* + guiño al *crab* de Rust) es una aplicación de escritorio **100% nativa** para **Windows y Linux** construida con **Arquitectura Hexagonal** y una interfaz **Precision HUD** en **Iced (MVU)**.

### Características principales (v0.1.0)

- **Taxonomía completa de Oficina y Bibliotecas Matemáticas:**
  - *Básicos:* PDF (`.pdf`, `.xps`), Texto (`.docx`, `.doc`, `.odt`, `.rtf`, `.txt`, `.md`), Hojas de cálculo (`.xlsx`, `.xls`, `.ods`, `.csv`, `.tsv`), Presentaciones (`.pptx`, `.ppt`, `.odp`), Correo/Contactos (`.msg`, `.eml`, `.ics`, `.vcf`), Comprimidos (`.zip`, `.rar`, `.7z`, `.tar`, `.gz`).
  - *Avanzados:* Publicación/Matemáticas (`.typ`, `.tex`, `.bib`, `.epub`, `.djvu`), Datos y BI (`.sqlite`, `.db`, `.parquet`, `.pbix`, `.twbx`), Diagramas/CAD (`.vsdx`, `.drawio`, `.dwg`, `.svg`), Datos estructurados (`.xml`, `.json`, `.yaml`, `.toml`).
- **Extractores nativos de metadatos:**
  - **PDF (`lopdf`):** lee `Title`, `Author`, `Subject`, `Keywords`, `Creator`, `Producer`, `CreationDate` (con decodificación UTF-16BE BOM `0xFE 0xFF` y UTF-8), número de páginas y orientación (`MediaBox`) para clasificar automáticamente entre *Libros/Manuales*, *Artículos/Notas*, *Presentaciones*, *Facturas/Recibos* y *Escaneados*.
  - **Office XML (`.docx`, `.xlsx`, `.pptx`):** extrae `docProps/core.xml` directamente del contenedor ZIP.
  - **Fallback Regex:** patrones configurables sobre el nombre de archivo.
- **Sistema 100% declarativo (`reglas.toml`):** ninguna extensión está hardcodeada en el motor. Puedes añadir extensiones personalizadas o inventadas (`.mnota`, `.crap`, `.apunte`) con plantillas dinámicas como `{categoria}/{autor}/{anio} - {titulo}.{ext}` directamente desde el Modo Avanzado.
- **Protección atómica de proyectos:** si una carpeta contiene `.git`, `Cargo.toml`, `pyproject.toml`, `package.json`, `main.typ` o `main.tex`, se protege como una unidad atómica y jamás se desarman sus archivos internos.
- **Seguridad total (Dry-Run + Rollback SQLite):** toda operación genera primero un *Diff* en vivo con detección de colisiones y un **Inspector de Metadatos** editable antes de tocar el disco. Cada lote aplicado se guarda en **SQLite** para permitir **Deshacer lote (Rollback)** exacto en un clic.
- **Auto-Updater silencioso:** consulta GitHub Releases API al iniciar usando `semver` y avisa discretamente en la barra superior cuando existe una nueva versión.

---

## Arquitectura (Cargo Workspace)

```text
crabsort/
├── Cargo.toml                    # Workspace raíz (edition = "2024", resolver = "2")
├── assets/                       # Mascota oficial de CrapSort
├── .github/workflows/
│   ├── ci.yml                    # cargo fmt, clippy y test en Windows + Linux
│   ├── release.yml               # Compilación release Windows (.exe) + Linux + SHA-256
│   └── pages.yml                 # Despliegue automático de /web a GitHub Pages
├── crates/
│   ├── domain/                   # Entidades puras, reglas TOML/JSON, plantillas, puertos
│   ├── application/              # Casos de uso: Planificación Dry-Run, Ejecución, Rollback
│   ├── infrastructure/           # Adaptadores: lopdf, Office XML, FS, SQLite, Auto-Updater
│   └── gui/                      # App nativa en Iced (estética Precision HUD)
└── web/                          # Portal web con descargas, historial y roadmap v0.1 → v1.0
```

---

## Compilar y ejecutar localmente

```bash
# Ejecutar pruebas del workspace
cargo test --workspace

# Verificar formato y lints
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings

# Lanzar la interfaz nativa Precision HUD
cargo run --bin crapsort
```

> En Linux (Ubuntu/Debian) instala las dependencias gráficas de Iced/rfd:
> `sudo apt-get install pkg-config libgtk-3-dev libxkbcommon-dev libwayland-dev libfontconfig1-dev libasound2-dev`

---

## Historial y Roadmap (`v0.1` → `v1.0`)

| Versión | Estado | Hitos principales |
| --- | --- | --- |
| **v0.1.0** | Completada | Motor hexagonal 100% Rust, `lopdf` + Office XML + Regex, `reglas.toml`, protección de proyectos, Dry-Run + SQLite Rollback, GUI Precision HUD en Iced, CI/CD + GitHub Pages. |
| **v0.2.0** | Completada | Perfil Universal (+100 extensiones en carpetas numeradas `01_Documentos`..`10_Comprimidos`), iconos nativos de carpeta Windows/Linux, planificación paralela `rayon` con telemetría en vivo, benchmark de 1,000 archivos y filtros/búsqueda en el Diff. |
| **v0.4.0** | Siguiente | Enriquecimiento opcional de papers (arXiv/DOI), sincronización de `.bib` y detección de duplicados por hash BLAKE3. |
| **v0.6.0** | Planeada | Modo Watcher en segundo plano para `~/Downloads` y binario CLI headless para automatización. |
| **v0.8.0** | Planeada | Instaladores firmados (MSI, `.deb`, `AppImage`) y soporte nativo para macOS Apple Silicon (`.dmg`). |
| **v1.0.0** | Meta final | Esquema congelado de `reglas.toml`, rendimiento validado en +50,000 archivos y soporte multilingüe. |

---

## Licencia

Distribuido bajo licencia **MIT**.
