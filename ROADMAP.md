# Auditoría Técnica y Roadmap Completo de CrapSort (`v0.1` → `v1.0`)

Este documento recoge la **auditoría técnica actual (`v0.2.0`)** y la **hoja de ruta completa** para llevar a CrapSort hasta una versión `1.0` rápida, liviana en computadoras de bajos recursos, simple el día uno y profundamente personalizable.

---

## 1. Auditoría General (`v0.2.0`)

### Estado actual del repositorio
- **Código 100% Rust:** `5,371 LOC` distribuidas en 4 crates desacoplados (`domain`: 2,038 LOC · `application`: 639 LOC · `infrastructure`: 1,284 LOC · `gui`: 1,410 LOC).
- **Calidad verificada en CI:** `17/17` pruebas automatizadas, `rustfmt`, `clippy -D warnings` en `ubuntu-latest` y `windows-latest`, más Release automático con `SHA256SUMS.txt`.
- **Portal web multipágina:** 6 páginas estáticas (`< 60 KB` HTML/CSS/JS) desplegadas en GitHub Pages (`https://mhalberto.github.io/crabsort/`).

### Hallazgos y áreas concretas de mejora

| Área | Diagnóstico actual (`v0.2.0`) | Oportunidad de mejora |
| --- | --- | --- |
| **PCs de bajos recursos** | `iced` compila `wgpu` (Vulkan/DX12), produciendo un `.exe` de `16.73 MB` y exigiendo drivers gráficos modernos. | Usar renderizador software ligero **`tiny-skia`** (o modo *Lite* sin GPU) + `lto = "thin"` + `strip = true` → binario `~5–7 MB`, RAM `< 40 MB` y compatibilidad total con laptops viejas y VMs. |
| **Velocidad de ejecución** | Plan paralelo: `193 ms` (`5,082 arch/s`), pero `exec` tarda `1,284 ms` en 1,000 archivos por llamadas repetidas a `create_dir_all` y subprocesos `attrib.exe` en Windows. | Caché de directorios creados en `executor.rs` + llamada directa Win32 `SetFileAttributesW` (cero subprocesos) → objetivo **`< 250 ms`** para 1,000 archivos. |
| **Bibliotecas PDF grandes** | `lopdf::Document::load` re-parsea cada PDF en cada escaneo. | Caché persistente de metadatos en SQLite (`path + size + mtime`) + límite seguro de lectura → re-escaneos en **`< 15 ms`**. |
| **Experiencia de usuario (UX)** | Interfaz única técnica de 3 columnas (`1380 px`), densa para usuarios nuevos o pantallas `1366×768`. | **Diseño en 2 capas:** *Capa Simple (Día 1)* en 3 pasos claros y *Capa Personalizada (Studio)* para diseñar carpetas, iconos y reglas al detalle. |
| **Perfiles especializados** | 5 perfiles iniciales (`Universal`, `Biblioteca Matemática`, `Oficina`, `Descargas`, `Proyectos`). | Añadir perfiles curados y clonables para **Físicos y Ciencias**, **Oficinistas / Contabilidad**, **Programadores** y **Creativos**, con personalización de nombres, profundidad y estilos por carpeta. |
| **Distribución y Updates** | Binarios sueltos (`.exe`, `.zip`, `.tar.gz`) y Auto-Updater solo informativo. | Instaladores nativos (**MSI / InnoSetup**, **`.deb` / `AppImage`**, **macOS `.dmg`**) + **Auto-Updater completo** con descarga y verificación SHA-256 automática. |

---

## 2. Pilares de Diseño hacia `v1.0`

1. **Dos capas de uso (Simplicidad Día 1 + Poder Total):**
   - **Capa Simple:** abrir → elegir carpeta → elegir perfil → ver vista previa visual de tus carpetas → clic en **Organizar** (con **Deshacer** a un clic).
   - **Capa Personalizada (Studio):** elegir cuántas carpetas quieres, renombrarlas, decidir la profundidad (plano, por año, por año/mes, por autor), asignar iconos/estilos distintos a cada carpeta, clonar perfiles y crear reglas propias.
2. **Perfiles precargados por disciplina:**
   - **Universal** (todos los archivos en carpetas numeradas).
   - **Oficina / Oficinistas** (Excel/BI, Word, PowerPoint, Facturas/CFDI, Contabilidad, Correos).
   - **Matemáticos** (Libros, Papers, LaTeX/Typst, BibTeX, Notas, Beamer).
   - **Físicos y Ciencias** (arXiv, Datasets `.h5`/`.nc`/`.fits`/`.csv`, Notebooks `.ipynb`, Simulaciones, Gráficas, Lab Reports).
   - **Programadores / Proyectos** (protección atómica de repositorios y configuraciones).
   - **Creativos / Multimedia** (RAW, PSD/Figma, Audio, Video, 3D/CAD, Fuentes).
3. **Ultrarrápido y apto para PCs modestas:**
   - Funciona fluido en equipos con 2–4 GB de RAM y sin GPU dedicada.
   - Todo medido con benchmarks automatizados en CI (`1,000`, `10,000` y `50,000` archivos).
4. **Multiplataforma profesional + Auto-Update real:**
   - Instaladores oficiales para **Windows**, **Linux** y **macOS**, más actualizaciones automáticas verificadas criptográficamente.

---

## 3. Hoja de Ruta Detallada (`v0.1` → `v1.0`)

### `v0.1.0` — Fundación Nativa *(Completada)*
- Arquitectura Hexagonal (4 crates Rust 2024), extractores `lopdf` / Office XML / Regex, `reglas.toml`, protección atómica de proyectos, Dry-Run + SQLite Rollback, GUI Precision HUD y CI/CD en GitHub Actions.

### `v0.2.0` — Perfil Universal, Iconos y Motor Paralelo *(Completada)*
- Perfil Universal (`+100` extensiones en carpetas numeradas `01_Documentos`..`10_Comprimidos`), iconos nativos Windows/Linux, planificación paralela con `rayon`, telemetría en vivo, benchmark de 1,000 archivos, filtros en el Diff y portal web multipágina.

### `v0.3.0` — Velocidad Extrema y Modo PC de Bajos Recursos *(Siguiente)*
- Renderizador ligero `tiny-skia` (sin requisito de GPU/Vulkan) + perfil release optimizado (`lto`, `strip`) para reducir tamaño del binario y RAM.
- Caché de directorios en `executor.rs` + Win32 `SetFileAttributesW` directo (eliminar subprocesos `attrib.exe` → `< 250 ms` en 1,000 archivos).
- Caché SQLite de metadatos PDF/Office (`path + size + mtime`) para re-escaneos instantáneos.
- Soporte responsive para pantallas pequeñas (`1280×720` / `1366×768`).

### `v0.4.0` — Diseño en 2 Capas (Simple + Studio) y Perfiles Científicos
- **Capa Simple (Día 1):** flujo guiado limpio con vista de árbol visual de carpetas antes de mover.
- **Capa Personalizada (Studio):** renombrar carpetas, elegir cantidad/profundidad de carpetas, elegir estilo e icono individual por carpeta, clonar e importar/exportar perfiles TOML/JSON.
- Nuevos perfiles precargados: **Física y Ciencias**, **Oficinistas Pro (Excel/Facturas/BI)** y **Creativos/Multimedia**.

### `v0.5.0` — Biblioteca Científica Pro y Deduplicación BLAKE3
- Deduplicación ultrarrápida por hash **BLAKE3** (detección de duplicados exactos antes de mover).
- Enriquecimiento opcional de papers científicos/matemáticos (arXiv / DOI / CrossRef) y generación automática de archivos `.bib`.

### `v0.6.0` — Modo Watcher y CLI Headless
- Binario CLI (`crapsort-cli`) para scripts, cron y automatización sin interfaz gráfica.
- Modo Watcher en segundo plano (ej. vigilar `~/Downloads` con bajo consumo de CPU/RAM y notificación no intrusiva).
- Reglas avanzadas por tamaño, fecha de creación/acceso y patrones de ruta.

### `v0.8.0` — Instaladores Oficiales (Windows, Linux, macOS) y Auto-Updater Real
- **Windows:** instalador oficial MSI / InnoSetup (acceso directo, desinstalador, asociación opcional) + Portable ZIP.
- **Linux:** paquetes `.deb` (Ubuntu/Debian), `AppImage` universal y `.tar.gz`.
- **macOS:** compilación nativa Apple Silicon (`arm64`) e Intel (`x64`) empaquetada en `.dmg`.
- **Auto-Updater completo:** descarga automática del release, verificación SHA-256 contra `SHA256SUMS.txt` y actualización segura en un clic.

### `v1.0.0` — Lanzamiento Estable
- Esquema congelado y retrocompatible de `reglas.toml` (`schema_version = 1.0`).
- Benchmarks validados en bibliotecas de `+50,000` archivos en PCs modestas.
- Homogeneización visual final (tema oscuro Precision HUD + tema claro nativo), documentación completa y soporte multilingüe (ES/EN).
