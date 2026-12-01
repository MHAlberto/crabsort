#!/usr/bin/env bash
set -euo pipefail

VERSION="${1:?Uso: build-deb.sh <version> <output_deb>}"
OUTPUT_DEB="${2:?Uso: build-deb.sh <version> <output_deb>}"
CLEAN_VERSION="${VERSION#v}"

STAGE_DIR="$(mktemp -d)"
trap 'rm -rf "$STAGE_DIR"' EXIT

mkdir -p "$STAGE_DIR/DEBIAN"
mkdir -p "$STAGE_DIR/usr/bin"
mkdir -p "$STAGE_DIR/usr/share/applications"
mkdir -p "$STAGE_DIR/usr/share/doc/crapsort"

cp target/release/crapsort "$STAGE_DIR/usr/bin/crapsort"
chmod 755 "$STAGE_DIR/usr/bin/crapsort"

cp installer/linux/crapsort.desktop "$STAGE_DIR/usr/share/applications/crapsort.desktop"
cp LICENSE "$STAGE_DIR/usr/share/doc/crapsort/copyright"
cp README.md "$STAGE_DIR/usr/share/doc/crapsort/README.md"

for size in 16 32 48 64 128 256 512; do
  ICON_DIR="$STAGE_DIR/usr/share/icons/hicolor/${size}x${size}/apps"
  mkdir -p "$ICON_DIR"
  cp "assets/icons/crapsort-${size}.png" "$ICON_DIR/crapsort.png"
done

INSTALLED_KB="$(du -sk "$STAGE_DIR/usr" | awk '{print $1}')"

cat > "$STAGE_DIR/DEBIAN/control" <<EOF
Package: crapsort
Version: ${CLEAN_VERSION}
Section: utils
Priority: optional
Architecture: amd64
Installed-Size: ${INSTALLED_KB}
Depends: libc6, libgtk-3-0, libxkbcommon0
Maintainer: MHAlberto <https://github.com/MHAlberto/crabsort>
Homepage: https://mhalberto.github.io/crabsort/
Description: Organizador nativo de archivos en Rust
 Aplicación de escritorio 100% nativa en Rust para organizar archivos de oficina,
 bibliotecas matemáticas, datasets científicos y proyectos de código con Dry-Run
 y Rollback exacto en SQLite.
EOF

cat > "$STAGE_DIR/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database -q /usr/share/applications || true
fi
EOF
chmod 755 "$STAGE_DIR/DEBIAN/postinst"

cat > "$STAGE_DIR/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database -q /usr/share/applications || true
fi
EOF
chmod 755 "$STAGE_DIR/DEBIAN/postrm"

mkdir -p "$(dirname "$OUTPUT_DEB")"
dpkg-deb --build --root-owner-group "$STAGE_DIR" "$OUTPUT_DEB"
echo "Paquete generado: $OUTPUT_DEB"
