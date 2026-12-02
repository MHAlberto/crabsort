use crapsort_domain::{DomainError, DomainResult, ReleaseInfo, UpdateChecker};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// Repositorio oficial de GitHub para comprobación y descarga de actualizaciones.
pub const DEFAULT_GITHUB_REPO: &str = "MHAlberto/crabsort";

/// Adaptador de Auto-Updater que consulta la GitHub Releases API, compara versiones con `semver`,
/// descarga el instalador oficial, verifica su SHA-256 contra `SHA256SUMS.txt` y lanza la actualización.
#[derive(Debug, Clone)]
pub struct GitHubUpdateChecker {
    repo: String,
    timeout: Duration,
}

impl Default for GitHubUpdateChecker {
    fn default() -> Self {
        Self::new(DEFAULT_GITHUB_REPO)
    }
}

impl GitHubUpdateChecker {
    pub fn new(repo: impl Into<String>) -> Self {
        Self {
            repo: repo.into(),
            timeout: Duration::from_secs(8),
        }
    }

    /// Compara una etiqueta de release (ej. `"v0.5.2"`) contra la versión actual usando `semver`.
    pub fn is_newer_version(current_version: &str, latest_tag: &str) -> bool {
        let current = Version::parse(current_version.trim().trim_start_matches('v'));
        let latest = Version::parse(latest_tag.trim().trim_start_matches('v'));
        match (current, latest) {
            (Ok(cur), Ok(lat)) => lat > cur,
            _ => false,
        }
    }

    /// Calcula el hash SHA-256 hexadecimal en minúsculas de un archivo en disco.
    pub fn compute_file_sha256(path: &Path) -> DomainResult<String> {
        let mut file = fs::File::open(path).map_err(|err| DomainError::FileSystem {
            path: path.to_path_buf(),
            message: format!("No se pudo leer el instalador descargado: {err}"),
        })?;
        let mut hasher = Sha256::new();
        io::copy(&mut file, &mut hasher).map_err(|err| DomainError::FileSystem {
            path: path.to_path_buf(),
            message: format!("Error al calcular SHA-256: {err}"),
        })?;
        let digest = hasher.finalize();
        Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
    }

    /// Verifica un hash SHA-256 calculado contra el contenido de `SHA256SUMS.txt`.
    /// Soporta prefijos `*`, `./` o rutas relativas (ej. `dist/crapsort-...`).
    pub fn verify_sha256_manifest(manifest: &str, file_name: &str, actual_hex: &str) -> bool {
        let expected_lower = actual_hex.trim().to_ascii_lowercase();
        if expected_lower.len() != 64 || !expected_lower.chars().all(|c| c.is_ascii_hexdigit()) {
            return false;
        }
        for line in manifest.lines() {
            let mut parts = line.split_whitespace();
            let Some(hash) = parts.next() else {
                continue;
            };
            let Some(name) = parts.next() else {
                continue;
            };
            let clean_name = name.trim_start_matches('*');
            let base_name = Path::new(clean_name)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(clean_name);
            if clean_name == file_name || base_name == file_name {
                return hash.eq_ignore_ascii_case(&expected_lower);
            }
        }
        false
    }

    /// Descarga el instalador del release, valida su SHA-256 contra `SHA256SUMS.txt` y lo ejecuta.
    /// Retorna la ruta del instalador lanzado (en Windows conviene cerrar la app justo después).
    pub fn download_and_install(release: &ReleaseInfo) -> DomainResult<PathBuf> {
        let Some(installer_url) = release.installer_url.as_deref() else {
            Self::open_url_in_browser(&release.download_url);
            return Err(DomainError::InvalidConfig(
                "No se encontró un instalador directo para este sistema; se abrió GitHub Releases."
                    .into(),
            ));
        };

        let file_name = release
            .installer_name
            .clone()
            .unwrap_or_else(|| format!("crapsort-v{}-update.bin", release.version));

        let update_dir = std::env::temp_dir().join("crapsort-updates");
        fs::create_dir_all(&update_dir).map_err(|err| DomainError::FileSystem {
            path: update_dir.clone(),
            message: format!("No se pudo crear carpeta temporal de actualización: {err}"),
        })?;
        let target_path = update_dir.join(&file_name);

        let agent = ureq::AgentBuilder::new()
            .timeout(Duration::from_secs(90))
            .build();

        // 1. Descargar el instalador
        let resp = agent
            .get(installer_url)
            .set(
                "User-Agent",
                &format!("CrapSort/{}", env!("CARGO_PKG_VERSION")),
            )
            .call()
            .map_err(|err| {
                DomainError::Storage(format!("Error al descargar actualización: {err}"))
            })?;

        let mut reader = resp.into_reader();
        let mut out_file =
            fs::File::create(&target_path).map_err(|err| DomainError::FileSystem {
                path: target_path.clone(),
                message: format!("No se pudo guardar el instalador: {err}"),
            })?;
        let written_bytes = io::copy(&mut reader, &mut out_file).map_err(|err| {
            let _ = fs::remove_file(&target_path);
            DomainError::FileSystem {
                path: target_path.clone(),
                message: format!("Error escribiendo el instalador: {err}"),
            }
        })?;
        drop(out_file);

        // Verificar tamaño exacto reportado por GitHub Releases (patrón CrabPDF)
        if let Some(expected_size) = release.installer_size
            && written_bytes != expected_size
        {
            let _ = fs::remove_file(&target_path);
            return Err(DomainError::Storage(format!(
                "Descarga incompleta ({written_bytes} de {expected_size} bytes). Intenta nuevamente."
            )));
        }

        // 2. Verificar integridad criptográfica SHA-256:
        //    Primero contra el digest nativo de GitHub (`asset.digest`), y si no existe, contra `SHA256SUMS.txt`.
        let actual_sha = Self::compute_file_sha256(&target_path)?;
        if let Some(expected_sha) = release.installer_sha256.as_deref() {
            if !actual_sha.eq_ignore_ascii_case(expected_sha) {
                let _ = fs::remove_file(&target_path);
                return Err(DomainError::Storage(
                    "Verificación SHA-256 fallida contra GitHub: el instalador fue descartado por seguridad.".into(),
                ));
            }
        } else if let Some(sums_url) = release.checksums_url.as_deref() {
            let sums_text = agent
                .get(sums_url)
                .set(
                    "User-Agent",
                    &format!("CrapSort/{}", env!("CARGO_PKG_VERSION")),
                )
                .call()
                .map_err(|err| {
                    let _ = fs::remove_file(&target_path);
                    DomainError::Storage(format!("No se pudo descargar SHA256SUMS.txt: {err}"))
                })?
                .into_string()
                .map_err(|err| {
                    let _ = fs::remove_file(&target_path);
                    DomainError::Storage(format!("SHA256SUMS.txt inválido: {err}"))
                })?;

            if !Self::verify_sha256_manifest(&sums_text, &file_name, &actual_sha) {
                let _ = fs::remove_file(&target_path);
                return Err(DomainError::Storage(
                    "Verificación SHA-256 fallida: el instalador descargado fue descartado por seguridad.".into(),
                ));
            }
        }

        // 3. Lanzar el instalador nativo
        #[cfg(windows)]
        {
            let mut cmd = Command::new(&target_path);
            if file_name.ends_with("-setup.exe") {
                cmd.args([
                    "/SILENT",
                    "/CLOSEAPPLICATIONS",
                    "/RESTARTAPPLICATIONS",
                    "/NORESTART",
                ]);
            }
            cmd.spawn().map_err(|err| DomainError::FileSystem {
                path: target_path.clone(),
                message: format!("No se pudo iniciar el instalador: {err}"),
            })?;
        }

        #[cfg(not(windows))]
        {
            let _ = Command::new("xdg-open").arg(&target_path).spawn();
        }

        Ok(target_path)
    }

    fn open_url_in_browser(url: &str) {
        #[cfg(windows)]
        {
            let _ = Command::new("cmd").args(["/C", "start", "", url]).spawn();
        }
        #[cfg(not(windows))]
        {
            let _ = Command::new("xdg-open").arg(url).spawn();
        }
    }

    fn pick_platform_installer(assets: &[GitHubAsset]) -> Option<&GitHubAsset> {
        let is_ready = |a: &&GitHubAsset| {
            a.state.eq_ignore_ascii_case("uploaded") && a.size > 0 && a.size <= 512 * 1024 * 1024
        };
        #[cfg(windows)]
        {
            assets
                .iter()
                .filter(is_ready)
                .find(|a| a.name.ends_with("-windows-x64-setup.exe"))
                .or_else(|| {
                    assets
                        .iter()
                        .filter(is_ready)
                        .find(|a| a.name.ends_with(".exe") && !a.name.contains("linux"))
                })
        }
        #[cfg(not(windows))]
        {
            assets
                .iter()
                .filter(is_ready)
                .find(|a| a.name.ends_with(".deb"))
                .or_else(|| {
                    assets
                        .iter()
                        .filter(is_ready)
                        .find(|a| a.name.ends_with(".tar.gz"))
                })
        }
    }

    fn parse_github_digest(digest: Option<&str>) -> Option<String> {
        let hex = digest?.strip_prefix("sha256:")?.trim();
        if hex.len() == 64 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
            Some(hex.to_ascii_lowercase())
        } else {
            None
        }
    }
}

#[derive(Debug, Deserialize)]
struct GitHubAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
    #[serde(default = "default_asset_state")]
    state: String,
    #[serde(default)]
    digest: Option<String>,
}

fn default_asset_state() -> String {
    "uploaded".to_string()
}

#[derive(Debug, Deserialize)]
struct GitHubReleaseResponse {
    tag_name: String,
    html_url: String,
    body: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GitHubAsset>,
}

impl UpdateChecker for GitHubUpdateChecker {
    fn check_for_update(&self, current_version: &str) -> DomainResult<Option<ReleaseInfo>> {
        // Igual que CrabPDF: consultamos la lista de releases estables para ignorar
        // borradores, pre-releases o releases recién creados cuyo instalador aún se está subiendo.
        let url = format!(
            "https://api.github.com/repos/{}/releases?per_page=20",
            self.repo
        );
        let agent = ureq::AgentBuilder::new().timeout(self.timeout).build();

        let response = agent
            .get(&url)
            .set("Accept", "application/vnd.github+json")
            .set("User-Agent", &format!("CrapSort/{current_version}"))
            .call()
            .map_err(|err| {
                DomainError::Storage(format!("Error consultando GitHub Releases: {err}"))
            })?;

        let releases: Vec<GitHubReleaseResponse> = response.into_json().map_err(|err| {
            DomainError::Storage(format!("Respuesta JSON inválida de GitHub Releases: {err}"))
        })?;

        let current = Version::parse(current_version.trim().trim_start_matches('v'))
            .map_err(|err| DomainError::InvalidConfig(format!("Versión actual inválida: {err}")))?;

        let mut best: Option<(Version, ReleaseInfo)> = None;
        for release in releases.into_iter().filter(|r| !r.draft && !r.prerelease) {
            let Ok(ver) = Version::parse(release.tag_name.trim().trim_start_matches('v')) else {
                continue;
            };
            if ver <= current || !ver.pre.is_empty() || !ver.build.is_empty() {
                continue;
            }
            let Some(asset) = Self::pick_platform_installer(&release.assets) else {
                continue;
            };
            let checksums_url = release
                .assets
                .iter()
                .find(|a| a.name.eq_ignore_ascii_case("SHA256SUMS.txt"))
                .map(|a| a.browser_download_url.clone());

            let info = ReleaseInfo {
                version: ver.to_string(),
                download_url: release.html_url,
                installer_name: Some(asset.name.clone()),
                installer_url: Some(asset.browser_download_url.clone()),
                installer_sha256: Self::parse_github_digest(asset.digest.as_deref()),
                installer_size: (asset.size > 0).then_some(asset.size),
                checksums_url,
                release_notes: release.body,
            };

            if best.as_ref().is_none_or(|(best_ver, _)| ver > *best_ver) {
                best = Some((ver, info));
            }
        }

        Ok(best.map(|(_, info)| info))
    }
}
