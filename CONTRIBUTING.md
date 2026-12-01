# Contribuir a CrapSort

¡Gracias por tu interés en mejorar **CrapSort**!

## Cómo empezar

1. Haz un fork del repositorio `https://github.com/MHAlberto/crabsort`.
2. Crea una rama descriptiva:
   ```bash
   git checkout -b feat/mi-mejora
   ```
3. Verifica formato, lints y pruebas antes de abrir un Pull Request:
   ```bash
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   ```
4. Abre un Pull Request explicando qué mejora o problema resuelve.

## Reglas arquitectónicas

- `crates/domain` debe mantenerse **100% puro** (sin dependencias de UI, SQLite ni sistema de archivos real).
- Ninguna extensión debe hardcodearse en el motor: toda nueva regla o perfil se declara en `crates/domain/src/presets.rs` (serializable a `reglas.toml`).
- Todas las operaciones sobre disco deben pasar por Dry-Run y soportar Rollback exacto.
