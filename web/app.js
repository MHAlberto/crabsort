(() => {
  const REPO = "MHAlberto/crabsort";
  const API_URL = `https://api.github.com/repos/${REPO}/releases/latest`;
  const FALLBACK_URL = `https://github.com/${REPO}/releases`;

  // 1. Tema claro / oscuro persistente (igual que CrabPDF)
  const root = document.documentElement;
  const toggleBtn = document.getElementById("theme-toggle");
  const savedTheme = localStorage.getItem("crapsort-theme");
  if (savedTheme === "light" || savedTheme === "dark") {
    root.setAttribute("data-theme", savedTheme);
  }
  if (toggleBtn) {
    toggleBtn.addEventListener("click", () => {
      const next = root.getAttribute("data-theme") === "light" ? "dark" : "light";
      root.setAttribute("data-theme", next);
      localStorage.setItem("crapsort-theme", next);
    });
  }

  // 2. Detección de OS y enlaces de GitHub Releases
  function detectOS() {
    const ua = navigator.userAgent.toLowerCase();
    const platform = (navigator.platform || "").toLowerCase();
    if (ua.includes("win") || platform.includes("win")) return "windows";
    if (ua.includes("linux") || platform.includes("linux")) return "linux";
    if (ua.includes("mac") || platform.includes("mac")) return "macos";
    return "unknown";
  }

  function formatMB(bytes) {
    return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
  }

  const os = detectOS();
  const osHint = document.getElementById("os-hint");
  const primaryBtn = document.getElementById("primary-download");
  const badge = document.getElementById("release-badge");
  const activeRow = document.querySelector(`tr[data-os-row="${os}"]`);
  if (activeRow) activeRow.classList.add("os-active");

  if (os === "windows") {
    osHint.textContent = "Sistema detectado: Windows x64 — descarga directa lista.";
    primaryBtn.textContent = "Descargar para Windows (.exe)";
  } else if (os === "linux") {
    osHint.textContent = "Sistema detectado: Linux x64 — paquete .tar.gz listo.";
    primaryBtn.textContent = "Descargar para Linux (.tar.gz)";
  } else if (os === "macos") {
    osHint.textContent = "Sistema detectado: macOS — soporte nativo planeado para v0.8 (puedes compilar con cargo).";
  } else {
    osHint.textContent = "Selecciona tu plataforma en la tabla de descargas.";
  }

  fetch(API_URL, { headers: { Accept: "application/vnd.github+json" } })
    .then((res) => (res.ok ? res.json() : null))
    .then((release) => {
      if (!release || !release.tag_name) return;
      badge.textContent = `CrapSort ${release.tag_name} · 100% Rust`;

      const assets = Array.isArray(release.assets) ? release.assets : [];
      const winExe = assets.find((a) => a.name.endsWith(".exe"));
      const winZip = assets.find((a) => a.name.includes("windows") && a.name.endsWith(".zip"));
      const linuxTar = assets.find((a) => a.name.includes("linux") && a.name.endsWith(".tar.gz"));
      const sums = assets.find((a) => a.name.includes("SHA256SUMS"));

      const winLinks = document.getElementById("win-links");
      const winSize = document.getElementById("win-size");
      if (winLinks && (winExe || winZip)) {
        const parts = [];
        if (winExe) parts.push(`<a href="${winExe.browser_download_url}" target="_blank" rel="noopener">Ejecutable (.exe)</a>`);
        if (winZip) parts.push(`<a href="${winZip.browser_download_url}" target="_blank" rel="noopener">Portable (.zip)</a>`);
        winLinks.innerHTML = parts.join(" · ");
        if (winSize) winSize.textContent = formatMB((winExe || winZip).size);
      }

      const linuxLinks = document.getElementById("linux-links");
      const linuxSize = document.getElementById("linux-size");
      if (linuxLinks && linuxTar) {
        linuxLinks.innerHTML = `<a href="${linuxTar.browser_download_url}" target="_blank" rel="noopener">Binario (.tar.gz)</a>`;
        if (linuxSize) linuxSize.textContent = formatMB(linuxTar.size);
      }

      const sumLinks = document.getElementById("sum-links");
      if (sumLinks && sums) {
        sumLinks.innerHTML = `<a href="${sums.browser_download_url}" target="_blank" rel="noopener">SHA256SUMS.txt</a> · <a href="https://github.com/${REPO}" target="_blank" rel="noopener">Código fuente</a>`;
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
    .catch(() => {});

  // 3. Simulador interactivo de plantillas reglas.toml
  const simProfile = document.getElementById("sim-profile");
  const simFile = document.getElementById("sim-file");
  const simAuthor = document.getElementById("sim-author");
  const simTitle = document.getElementById("sim-title");
  const simYear = document.getElementById("sim-year");
  const simCategory = document.getElementById("sim-category");
  const simResult = document.getElementById("sim-result");

  function sanitize(seg) {
    return seg
      .replace(/[<>:"/\\|?*\x00-\x1f]/g, "_")
      .replace(/\s+/g, " ")
      .trim()
      .replace(/[. ]+$/, "") || "Sin_Nombre";
  }

  function updateSim() {
    if (!simResult) return;
    const rawFile = (simFile.value || "documento.pdf").trim();
    const dotIdx = rawFile.lastIndexOf(".");
    const stem = dotIdx > 0 ? rawFile.slice(0, dotIdx) : rawFile;
    const ext = dotIdx > 0 ? rawFile.slice(dotIdx + 1).toLowerCase() : "";
    const author = sanitize(simAuthor.value || "Desconocido");
    const title = sanitize(simTitle.value || stem);
    const year = sanitize(simYear.value || "Sin_Anio");
    const category = sanitize(simCategory.value || "General");

    let rendered = "";
    if (simProfile.value === "math") {
      rendered = `${category}/${author}/${year} - ${title}.${ext}`;
    } else if (simProfile.value === "office") {
      rendered = `${category}/${year}/09/${sanitize(stem)}.${ext}`;
    } else {
      rendered = `${category}/${year}/${title}.${ext || "mnota"}`;
    }
    simResult.textContent = rendered;
  }

  if (simProfile) {
    simProfile.addEventListener("change", () => {
      if (simProfile.value === "office") {
        simFile.value = "Reporte_Q4.docx";
        simCategory.value = "Texto";
        simYear.value = "2026";
      } else if (simProfile.value === "custom") {
        simFile.value = "Topologia_Espacios.mnota";
        simCategory.value = "Notas_Custom";
        simTitle.value = "Espacios Metricos";
        simYear.value = "2026";
      } else {
        simFile.value = "rudin_principles.pdf";
        simCategory.value = "Libros y Manuales";
        simAuthor.value = "Walter Rudin";
        simTitle.value = "Principles of Mathematical Analysis";
        simYear.value = "1976";
      }
      updateSim();
    });
    [simFile, simAuthor, simTitle, simYear, simCategory].forEach((el) => {
      el.addEventListener("input", updateSim);
    });
    updateSim();
  }
})();
