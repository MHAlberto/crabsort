use crapsort_domain::{DomainResult, ReleaseInfo, UpdateChecker};
use semver::Version;
use serde::Deserialize;
use std::time::Duration;

/// Repositorio oficial de GitHub para comprobación de actualizaciones.
pub const DEFAULT_GITHUB_REPO: &str = "MHAlberto/crabsort";

/// Adaptador de Auto-Updater que consulta la GitHub Releases API y compara versiones con `semver`.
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
            timeout: Duration::from_secs(6),
        }
    }

    /// Compara una etiqueta de release (ej. `"v0.2.0"`) contra la versión actual usando `semver`.
    pub fn is_newer_version(current_version: &str, latest_tag: &str) -> bool {
        let current = Version::parse(current_version.trim().trim_start_matches('v'));
        let latest = Version::parse(latest_tag.trim().trim_start_matches('v'));
        match (current, latest) {
            (Ok(cur), Ok(lat)) => lat > cur,
            _ => false,
        }
    }
}

#[derive(Debug, Deserialize)]
struct GitHubReleaseResponse {
    tag_name: String,
    html_url: String,
    body: Option<String>,
}

impl UpdateChecker for GitHubUpdateChecker {
    fn check_for_update(&self, current_version: &str) -> DomainResult<Option<ReleaseInfo>> {
        let url = format!("https://api.github.com/repos/{}/releases/latest", self.repo);
        let agent = ureq::AgentBuilder::new().timeout(self.timeout).build();

        let response = match agent
            .get(&url)
            .set("Accept", "application/vnd.github+json")
            .set("User-Agent", &format!("CrapSort/{current_version}"))
            .call()
        {
            Ok(resp) => resp,
            Err(_) => {
                // Sin conexión, rate-limit o aún sin releases publicados: degradar silenciosamente
                return Ok(None);
            }
        };

        let release: GitHubReleaseResponse = match response.into_json() {
            Ok(parsed) => parsed,
            Err(_) => return Ok(None),
        };

        if Self::is_newer_version(current_version, &release.tag_name) {
            Ok(Some(ReleaseInfo {
                version: release.tag_name.trim_start_matches('v').to_string(),
                download_url: release.html_url,
                release_notes: release.body,
            }))
        } else {
            Ok(None)
        }
    }
}
