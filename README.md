<div align="center">

<img src="assets/crapsort-mascot.png" alt="CrapSort Mascot" width="200" />

# CrapSort

**Organizador nativo de archivos de oficina, bibliotecas matemáticas, ciencia y proyectos — 100% en Rust.**

### 🌐 Sitio web oficial: [mhalberto.github.io/crabsort](https://mhalberto.github.io/crabsort/)

[![CI](https://github.com/MHAlberto/crabsort/actions/workflows/ci.yml/badge.svg)](https://github.com/MHAlberto/crabsort/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/MHAlberto/crabsort?color=00E5FF&label=Release)](https://github.com/MHAlberto/crabsort/releases/latest)
[![Pages](https://github.com/MHAlberto/crabsort/actions/workflows/pages.yml/badge.svg)](https://mhalberto.github.io/crabsort/)
[![Downloads](https://img.shields.io/github/downloads/MHAlberto/crabsort/total?color=10B981&label=Descargas)](https://github.com/MHAlberto/crabsort/releases)
[![Last Commit](https://img.shields.io/github/last-commit/MHAlberto/crabsort?label=%C3%9Altima%20actividad)](https://github.com/MHAlberto/crabsort/commits/main)
[![License: MIT](https://img.shields.io/badge/License-MIT-F59E0B.svg)](LICENSE)

[**Descargas**](https://mhalberto.github.io/crabsort/descargas/) · [**Arquitectura**](https://mhalberto.github.io/crabsort/arquitectura/) · [**Simulador**](https://mhalberto.github.io/crabsort/simulador/) · [**Historial**](https://mhalberto.github.io/crabsort/historial/) · [**Roadmap**](https://mhalberto.github.io/crabsort/roadmap/)

</div>

---

## ¿Qué es CrapSort?

**CrapSort** es una aplicación de escritorio **100% nativa en Rust** (Windows y Linux) diseñada para ordenar cualquier carpeta desordenada en segundos, con **vista previa Dry-Run** antes de tocar el disco y **Rollback exacto en SQLite** para deshacer cualquier cambio en un clic.

### Características principales (`v0.4.2`)

- **Interfaz limpia con barra superior integrada:** ventana moderna sin marcos externos desperdiciados (logo, pestañas *Organizar / Personalizar*, cambio de tema *Claro / Oscuro*, *Deshacer* y controles de ventana integrados).
- **Taxonomía sencilla y directa por defecto:** el perfil *Oficina* ordena al instante en carpetas limpias de 1 nivel (`PDF/`, `Word/`, `Excel/`, `PowerPoint/`, `Texto/`, `Correo y Contactos/`, `Comprimidos/`, `Datos y BI/`, etc.). En *Personalizar* puedes cambiar a *Por año*, *Año / Mes* o *Autor / Año* en 1 clic.
- **Perfiles especializados precargados:** *Oficina*, *Todo (Universal)*, *Biblioteca Matemática*, *Física y Ciencias* (`.fits`, `.h5`, `.nc`, `.mat`, `.ipynb`), *Creativos y Multimedia*, *Descargas* y *Proyectos*.
- **100% declarativo (`reglas.toml`):** añade extensiones personalizadas (`.mnota`, `.crap`, `.apunte`) y clona perfiles sin tocar código.
- **Extractores nativos + caché SQLite:** PDF (`lopdf` UTF-16BE + MediaBox + clasificación automática), Office XML (`docProps/core.xml`) y fallback Regex.
- **Protección atómica de proyectos:** nunca desarma carpetas que contengan `.git`, `Cargo.toml`, `pyproject.toml`, `package.json`, `main.typ` o `main.tex`.
- **Rápido y apto para PCs de bajos recursos:** planificación paralela con `rayon`, renderizador CPU ligero `tiny-skia` (sin requisito de GPU) e instaladores nativos para Windows (`setup.exe`) y Linux (`.deb`).

---

## Descargar

Visita [**mhalberto.github.io/crabsort/descargas/**](https://mhalberto.github.io/crabsort/descargas/) o descarga directamente desde [**GitHub Releases**](https://github.com/MHAlberto/crabsort/releases/latest):

- **Windows 10 / 11 x64:** Instalador (`*-windows-x64-setup.exe`) · Portable (`*-windows-x64.zip`)
- **Ubuntu / Debian Linux x64:** Paquete (`*-linux-x64.deb`) · Binario (`*-linux-x64.tar.gz`)
- **Integridad:** `SHA256SUMS.txt` incluido en cada release.

---

## Arquitectura (Cargo Workspace)

```text
crabsort/
├── Cargo.toml                    # Workspace raíz (edition = "2024", resolver = "2")
├── LICENSE                       # Licencia MIT
├── ROADMAP.md                    # Auditoría técnica y hoja de ruta v0.1 → v1.0
├── CONTRIBUTING.md               # Guía de contribución
├── docs/INSTALLER_ANALYSIS.md    # Análisis técnico del instalador Windows/Linux
├── installer/                    # Inno Setup (Windows) y generador .deb (Linux)
├── crates/
│   ├── domain/                   # Entidades puras, reglas TOML/JSON, plantillas, puertos
│   ├── application/              # Planificación Dry-Run paralela (rayon), ejecución, rollback
│   ├── infrastructure/           # lopdf, Office XML, FS, SQLite (rollback + caché), Auto-Updater
│   └── gui/                      # App nativa en Iced (tiny-skia) con barra superior integrada
└── web/                          # Portal multipágina en GitHub Pages
```

---

## Actividad y Compilación Local

```bash
cargo test --workspace
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo run --release --bin crapsort
```

- **Actividad reciente:** [Commits en `main`](https://github.com/MHAlberto/crabsort/commits/main) · [Historial de Releases](https://github.com/MHAlberto/crabsort/releases) · [Pipelines de GitHub Actions](https://github.com/MHAlberto/crabsort/actions)
- **Hoja de ruta completa (`v0.1` → `v1.0`):** [ROADMAP.md](ROADMAP.md) · [Roadmap en la web](https://mhalberto.github.io/crabsort/roadmap/)

---

## Contribuidores

<a href="https://github.com/MHAlberto/crabsort/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=MHAlberto/crabsort" alt="Contribuidores de CrapSort" />
</a>

¿Quieres proponer una regla, perfil o mejora? Revisa [CONTRIBUTING.md](CONTRIBUTING.md) o abre un [Issue](https://github.com/MHAlberto/crabsort/issues).

---

## Licencia

Distribuido bajo licencia **MIT**. Consulta el archivo [LICENSE](LICENSE) para más detalles.
