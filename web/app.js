(() => {
  const REPO = "MHAlberto/crabsort";
  const API_URL = `https://api.github.com/repos/${REPO}/releases/latest`;
  const FALLBACK_URL = `https://github.com/${REPO}/releases`;

  function detectOS() {
    const ua = navigator.userAgent.toLowerCase();
    const platform = (navigator.platform || "").toLowerCase();
    if (ua.includes("win") || platform.includes("win")) return "windows";
    if (ua.includes("linux") || platform.includes("linux")) return "linux";
    if (ua.includes("mac") || platform.includes("mac")) return "macos";
    return "unknown";
  }

  const os = detectOS();
  const osHint = document.getElementById("os-hint");
  const primaryBtn = document.getElementById("primary-download");
  const badge = document.getElementById("release-badge");
  const dlWin = document.getElementById("dl-windows");
  const dlLinux = document.getElementById("dl-linux");
  const dlChecksums = document.getElementById("dl-checksums");

  // Resaltar tarjeta del OS detectado
  const matchingCard = document.querySelector(`.download-card[data-os="${os}"]`);
  if (matchingCard) {
    matchingCard.classList.add("highlight");
  }

  if (os === "windows") {
    osHint.textContent = "Sistema detectado: Windows x64 — enlace directo listo.";
    primaryBtn.textContent = "Descargar CrapSort para Windows (.exe)";
  } else if (os === "linux") {
    osHint.textContent = "Sistema detectado: Linux x64 — paquete .tar.gz listo.";
    primaryBtn.textContent = "Descargar CrapSort para Linux (.tar.gz)";
  } else if (os === "macos") {
    osHint.textContent = "Sistema detectado: macOS — soporte nativo planeado para v0.8 (puedes compilar desde código fuente con cargo).";
  } else {
    osHint.textContent = "Elige tu plataforma en la sección de descargas.";
  }

  // Consultar la GitHub Releases API para enlazar los binarios más recientes
  fetch(API_URL, { headers: { Accept: "application/vnd.github+json" } })
    .then((res) => (res.ok ? res.json() : null))
    .then((release) => {
      if (!release || !release.tag_name) return;

      badge.textContent = `ÚLTIMO RELEASE: ${release.tag_name} · RUST EDITION 2024`;

      const assets = Array.isArray(release.assets) ? release.assets : [];
      const winExe = assets.find((a) => a.name.endsWith(".exe"));
      const winZip = assets.find((a) => a.name.includes("windows") && a.name.endsWith(".zip"));
      const linuxTar = assets.find((a) => a.name.includes("linux") && a.name.endsWith(".tar.gz"));
      const sums = assets.find((a) => a.name.includes("SHA256SUMS"));

      if (winExe || winZip) {
        const target = winExe || winZip;
        dlWin.href = target.browser_download_url;
        dlWin.textContent = `Descargar ${target.name}`;
      }
      if (linuxTar) {
        dlLinux.href = linuxTar.browser_download_url;
        dlLinux.textContent = `Descargar ${linuxTar.name}`;
      }
      if (sums) {
        dlChecksums.href = sums.browser_download_url;
        dlChecksums.textContent = `Descargar ${sums.name}`;
      }

      if (os === "windows" && (winExe || winZip)) {
        primaryBtn.href = (winExe || winZip).browser_download_url;
        primaryBtn.textContent = `Descargar ${release.tag_name} para Windows`;
      } else if (os === "linux" && linuxTar) {
        primaryBtn.href = linuxTar.browser_download_url;
        primaryBtn.textContent = `Descargar ${release.tag_name} para Linux`;
      } else {
        primaryBtn.href = release.html_url || FALLBACK_URL;
      }
    })
    .catch(() => {
      // Mantiene enlaces de respaldo a GitHub Releases si no hay conexión o aún no existe tag
    });
})();
