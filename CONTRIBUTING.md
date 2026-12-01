# Contribuir a CrapSort

¡Gracias por tu interés en contribuir a **CrapSort**! Toda ayuda es bienvenida, desde reportar errores o proponer nuevos perfiles de organización hasta enviar Pull Requests en Rust.

---

## Cómo empezar

1. **Haz un Fork** del repositorio y clona tu copia:
   ```bash
   git clone https://github.com/<tu-usuario>/crabsort.git
   cd crabsort
   ```
2. **Crea una rama** descriptiva para tu cambio:
   ```bash
   git checkout -b feat/mi-mejora
   ```
3. **Verifica tu entorno Rust** (edition `2024`):
   ```bash
   cargo test --workspace
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   ```

> **En Linux (Ubuntu/Debian)** instala las dependencias de sistema para `iced` y `rfd`:
> ```bash
> sudo apt-get install pkg-config libgtk-3-dev libxkbcommon-dev libwayland-dev libfontconfig1-dev libasound2-dev
> ```

---

## Arquitectura del proyecto

CrapSort sigue una **Arquitectura Hexagonal** separada en 4 crates dentro de `crates/`:

- `crates/domain`: Entidades puras, reglas `TOML`/`JSON`, plantillas de rutas, perfiles y puertos (traits). Sin I/O ni dependencias de plataforma.
- `crates/application`: Casos de uso (`Dry-Run` paralelo, ejecución, rollback, caché).
- `crates/infrastructure`: Adaptadores concretos (`lopdf`, Office XML, sistema de archivos, SQLite, Auto-Updater).
- `crates/gui`: Interfaz nativa en **Iced** (arquitectura MVU, renderizador software `tiny-skia`).

---

## Estándares para Pull Requests

- Asegúrate de que `cargo fmt --all -- --check` y `cargo clippy --workspace --all-targets -- -D warnings` pasen sin advertencias.
- Incluye pruebas unitarias o de integración si agregas lógica nueva en `domain`, `application` o `infrastructure`.
- Mantén los cambios enfocados y describe claramente el *porqué* en tu Pull Request.
- Respeta el [Código de Conducta](CODE_OF_CONDUCT.md).
