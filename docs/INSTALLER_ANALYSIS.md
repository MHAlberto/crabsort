# Análisis Profundo del Instalador y Empaquetado de CrapSort (`v0.4.1`)

Este análisis documenta las decisiones técnicas detrás del instalador nativo de **CrapSort `v0.4.1`**, los problemas reales que resuelve en Windows y Linux, y las mejoras planificadas para futuras versiones.

---

## 1. Cobertura de Iconos a Nivel de Sistema Operativo

Para que una aplicación de escritorio se sienta verdaderamente nativa, el icono debe existir en **5 lugares distintos**:

1. **Recurso Win32 del ejecutable (`crapsort.exe`):** embebido en tiempo de compilación mediante [crates/gui/build.rs](file:///c:/Users/Mario/Desktop/Organizador%20De%20Archivos/crates/gui/build.rs) (`winresource`) con un archivo multi-resolución [assets/crapsort.ico](file:///c:/Users/Mario/Desktop/Organizador%20De%20Archivos/assets/crapsort.ico) (`16, 24, 32, 48, 64, 128, 256 px`). Esto garantiza que el Explorador de Windows, la barra de tareas y *Agregar o quitar programas* muestren el cangrejito nítido en pantallas 100%, 125%, 150% y 200% DPI.
2. **Icono del propio instalador (`crapsort-v0.4.1-windows-x64-setup.exe`):** configurado vía `SetupIconFile` y `UninstallDisplayIcon` en [installer/windows/crapsort.iss](file:///c:/Users/Mario/Desktop/Organizador%20De%20Archivos/installer/windows/crapsort.iss), además de gráficos propios del asistente (`wizard-large.bmp` en fondo obsidiana + `wizard-small.bmp`).
3. **Icono de ventana en tiempo de ejecución:** decodificado desde `assets/icons/crapsort-64.png` (pre-escalado con filtro Lanczos para máxima nitidez y menor consumo de CPU al arrancar) en [crates/gui/src/icon.rs](file:///c:/Users/Mario/Desktop/Organizador%20De%20Archivos/crates/gui/src/icon.rs).
4. **Integración Linux Freedesktop (`.deb`):** iconos en los 7 tamaños estándar (`/usr/share/icons/hicolor/{16,32,48,64,128,256,512}x.../apps/crapsort.png`) + `crapsort.desktop` con `StartupWMClass=crapsort` enlazado a `application_id = "crapsort"` en Wayland/X11, y actualización automática de caché (`gtk-update-icon-cache` + `update-desktop-database`) en `postinst`/`postrm`.
5. **Iconos del portal web:** `web/favicon.ico` multi-resolución y `web/assets/apple-touch-icon.png` (`180×180`).

---

## 2. Decisiones Clave del Instalador Windows (Inno Setup 6)

| Aspecto | Implementación en `v0.4.1` | Por qué importa |
| --- | --- | --- |
| **Instalación sin admin obligatorio** | `PrivilegesRequired=lowest` + `PrivilegesRequiredOverridesAllowed=dialog` | Permite instalar en `%LocalAppData%\Programs\CrapSort` sin pedir contraseña de administrador (ideal para PCs de oficina o universidad), o para todos los usuarios si se elige. |
| **Actualizaciones limpias** | `AppId` GUID fijo + `CloseApplications=yes` | Instalar una versión nueva actualiza sobre la anterior sin duplicar entradas en *Agregar o quitar programas* y cerrando instancias previas de forma ordenada. |
| **Preservación de datos de usuario** | `reglas.toml`, `history.sqlite` y `metadata_cache.sqlite` viven en `%AppData%\MHAlberto\CrapSort` | Desinstalar o actualizar jamás borra tus reglas personalizadas ni tu historial de Rollback. |
| **Compresión máxima** | `Compression=lzma2/max` + `SolidCompression=yes` | Reduce el peso del instalador a ~4–5 MB, rápido de descargar incluso en conexiones lentas. |
| **Idiomas nativos** | Español + Inglés (`Spanish.isl`, `Default.isl`) | Detecta automáticamente el idioma de Windows del usuario. |

---

## 3. Mejoras Identificadas para Futuras Versiones (`v0.5 → v0.8`)

1. **Firma de código y SmartScreen (Windows):** actualmente el instalador no está firmado digitalmente, por lo que Windows SmartScreen puede mostrar advertencia en descargas nuevas. Solución planificada: firma con **SignPath.io** (gratuito para proyectos open-source) o certificado EV + verificación de procedencia (`SLSA` / GitHub Attestations).
2. **Menú contextual opcional en Explorador (`Organizar esta carpeta con CrapSort`):** añadir en Inno Setup una tarea opcional `[Tasks]` que registre el comando en `HKCU\Software\Classes\Directory\shell\CrapSort` (sin requerir admin) y aceptar una ruta de carpeta como argumento CLI en `crapsort.exe <ruta>`.
3. **Soporte macOS (`.dmg`) y Linux `AppImage`:** añadir runner `macos-latest` en `release.yml` para generar `.app` bundle con `Info.plist` + `.icns` empaquetado en `.dmg`, y `AppImage` universal para distros no basadas en Debian.
4. **Actualización automática en un clic (in-app):** cuando `GitHubUpdateChecker` detecte una nueva versión, descargar el instalador `*-setup.exe` / `*.deb`, verificar su hash contra `SHA256SUMS.txt` y ofrecer ejecutar la actualización silenciosa (`/SILENT`).
