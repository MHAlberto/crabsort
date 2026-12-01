<div align="center">

<img src="assets/crapsort-mascot.png" alt="CrapSort Mascot" width="220" />

# CrapSort

**Organizador nativo de archivos de oficina, bibliotecas científicas, proyectos de código y multimedia — 100% en Rust.**

[![CI](https://github.com/MHAlberto/crabsort/actions/workflows/ci.yml/badge.svg)](https://github.com/MHAlberto/crabsort/actions/workflows/ci.yml)
[![Release](https://github.com/MHAlberto/crabsort/actions/workflows/release.yml/badge.svg)](https://github.com/MHAlberto/crabsort/releases)
[![Pages](https://github.com/MHAlberto/crabsort/actions/workflows/pages.yml/badge.svg)](https://mhalberto.github.io/crabsort/)
[![Version](https://img.shields.io/badge/version-v0.4.0-ff6b35)](https://github.com/MHAlberto/crabsort/releases/tag/v0.4.0)
[![Rust](https://img.shields.io/badge/Rust-100%25_Native-orange?logo=rust)](https://www.rust-lang.org/)
[![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20Linux-0078D6)](https://github.com/MHAlberto/crabsort/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-00E5FF)](LICENSE)
[![Contributors](https://img.shields.io/github/contributors/MHAlberto/crabsort?color=brightgreen)](#-contribuidores)

[**Portal Web, Descargas & Simulador →**](https://mhalberto.github.io/crabsort/) · [**GitHub Releases**](https://github.com/MHAlberto/crabsort/releases) · [**Roadmap (`v0.1` → `v1.0`)**](ROADMAP.md) · [**Contribuir**](CONTRIBUTING.md)

</div>

---

## ¿Qué es CrapSort?

**CrapSort** (*"organizar todo tu crap"* + guiño al *crab* de Rust) es una aplicación de escritorio **100% nativa** para **Windows y Linux** construida con **Arquitectura Hexagonal** y una interfaz en **Iced (MVU)** con renderizado software **`tiny-skia`** (sin requisito de GPU dedicada).

### Características principales (`v0.4.0`)

- **Diseño en 2 Capas (Simple + Studio) y Temas Claro / Oscuro:**
  - **Capa Simple (Día 1):** elige carpeta, selecciona perfil, previsualiza el árbol de carpetas y organiza en un clic.
  - **Capa Studio:** personaliza carpetas, profundidad, iconos nativos, reglas y perfiles propios, con soporte para pantallas compactas (`720p`) y temas **Claro / Oscuro**.
- **Perfiles especializados por disciplina:**
  - **Universal** (`+100` extensiones en carpetas numeradas `01_Documentos`..`10_Comprimidos`), **Oficina**, **Biblioteca Matemática**, **Física y Ciencias**, **Creativos / Multimedia** y **Proyectos**.
- **Extractores nativos + Caché SQLite:**
  - **PDF (`lopdf`):** lee `Title`, `Author`, `Subject`, `Keywords`, `Creator`, `Producer`, `CreationDate` (UTF-16BE BOM y UTF-8), páginas y orientación (`MediaBox`).
  - **Office XML (`.docx`, `.xlsx`, `.pptx`):** extrae `docProps/core.xml` directamente del contenedor ZIP.
  - **Caché persistente SQLite (`path + size + mtime`):** re-escaneos casi instantáneos en bibliotecas grandes.
- **Motor paralelo y rápido (`rayon` + Win32):**
  - Planificación paralela con `rayon`, caché de directorios creados y llamada directa Win32 `SetFileAttributesW` en Windows (sin subprocesos).
- **Sistema 100% declarativo (`reglas.toml`) y protección de proyectos:**
  - Ninguna extensión está hardcodeada; puedes definir extensiones y plantillas como `{categoria}/{autor}/{anio} - {titulo}.{ext}`.
  - Si una carpeta contiene `.git`, `Cargo.toml`, `pyproject.toml`, `package.json`, `main.typ` o `main.tex`, se protege como unidad atómica.
- **Seguridad total (Dry-Run + Rollback SQLite + Auto-Updater):**
  - Toda operación genera primero un *Diff* en vivo con detección de colisiones e **Inspector de Metadatos** editable antes de tocar el disco.
  - Cada lote aplicado se registra en **SQLite** para permitir **Deshacer lote (Rollback)** exacto en un clic.
  - Consulta silenciosa a GitHub Releases API con `semver` para avisar cuando hay una nueva versión.

---

## Descarga rápida

Descarga los binarios compilados para **Windows** y **Linux** (con verificación `SHA256SUMS.txt`) desde:

- [**GitHub Releases (última versión)**](https://github.com/MHAlberto/crabsort/releases/latest)
- [**Portal Web de Descargas**](https://mhalberto.github.io/crabsort/descargas/)

---

## Arquitectura (Cargo Workspace)

```text
crabsort/
├── Cargo.toml                    # Workspace raíz (edition = "2024", resolver = "2")
├── LICENSE                       # Licencia MIT
├── CONTRIBUTING.md               # Guía de contribución
├── CODE_OF_CONDUCT.md            # Código de conducta
├── .gitattributes                # Configuración de Linguist (100% Rust) y finales de línea
├── assets/                       # Mascota e iconos oficiales de CrapSort
├── .github/workflows/
│   ├── ci.yml                    # cargo fmt, clippy y test en Windows + Linux
│   ├── release.yml               # Compilación release Windows (.exe) + Linux + SHA-256
│   └── pages.yml                 # Despliegue automático de /web a GitHub Pages
├── crates/
│   ├── domain/                   # Entidades puras, reglas TOML/JSON, plantillas, puertos
│   ├── application/              # Casos de uso: Planificación Dry-Run, Ejecución, Rollback
│   ├── infrastructure/           # Adaptadores: lopdf, Office XML, FS, SQLite, Auto-Updater
│   └── gui/                      # App nativa en Iced (Capa Simple + Studio, tiny-skia)
└── web/                          # Portal web con descargas, simulador, historial y roadmap
```

---

## Compilar y ejecutar localmente

```bash
# Ejecutar pruebas del workspace
cargo test --workspace

# Verificar formato y lints
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings

# Lanzar la interfaz nativa
cargo run --bin crapsort
```

> **En Linux (Ubuntu/Debian)** instala las dependencias gráficas de `iced` y `rfd`:
> ```bash
> sudo apt-get install pkg-config libgtk-3-dev libxkbcommon-dev libwayland-dev libfontconfig1-dev libasound2-dev
> ```

---

## Historial y Roadmap (`v0.1` → `v1.0`)

| Versión | Estado | Hitos principales |
| --- | --- | --- |
| **v0.1.0** | Completada | Motor hexagonal 100% Rust, `lopdf` + Office XML + Regex, `reglas.toml`, protección de proyectos, Dry-Run + SQLite Rollback, GUI Precision HUD en Iced, CI/CD + GitHub Pages. |
| **v0.2.0** | Completada | Perfil Universal (`+100` extensiones en carpetas `01_Documentos`..`10_Comprimidos`), iconos nativos Windows/Linux, planificación paralela `rayon`, benchmark de 1,000 archivos y filtros en el Diff. |
| **v0.3.0** | Completada | Renderizador software `tiny-skia` (sin GPU), Win32 `SetFileAttributesW` directo, caché de directorios, caché SQLite de metadatos y layout responsive `720p`. |
| **v0.4.0** | Completada | Icono de cangrejo embebido, **Diseño en 2 Capas (Simple + Studio)**, temas **Claro / Oscuro** y perfiles **Ciencia** y **Creativos**. |
| **v0.5.0** | Siguiente | Deduplicación ultrarrápida por hash **BLAKE3**, enriquecimiento opcional de papers (arXiv / DOI / CrossRef) y sincronización `.bib`. |
| **v0.6.0** | Planeada | Modo Watcher en segundo plano para `~/Downloads` y binario CLI headless (`crapsort-cli`). |
| **v0.8.0** | Planeada | Instaladores nativos (MSI / InnoSetup, `.deb`, `AppImage`, macOS `.dmg`) y Auto-Updater con verificación SHA-256 automática. |
| **v1.0.0** | Meta final | Esquema congelado de `reglas.toml`, rendimiento validado en `+50,000` archivos y soporte multilingüe (ES/EN). |

---

## Contribuidores

¡Gracias a todas las personas que ayudan a hacer crecer **CrapSort**!

<a href="https://github.com/MHAlberto/crabsort/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=MHAlberto/crabsort" alt="Contribuidores de CrapSort" />
</a>

¿Quieres contribuir? Lee la [Guía de Contribución](CONTRIBUTING.md) y nuestro [Código de Conducta](CODE_OF_CONDUCT.md), o abre un [Issue](https://github.com/MHAlberto/crabsort/issues) / [Pull Request](https://github.com/MHAlberto/crabsort/pulls).

---

## Licencia

Distribuido bajo licencia **MIT**. Consulta el archivo [LICENSE](LICENSE) para más detalles.
