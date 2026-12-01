(() => {
  const REPO = "MHAlberto/crabsort";
  const API_URL = `https://api.github.com/repos/${REPO}/releases/latest`;
  const FALLBACK_URL = `https://github.com/${REPO}/releases`;

  // 1. Tema claro / oscuro persistente en todas las páginas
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

  // 2. Detección de OS y enlaces en vivo desde GitHub Releases (Inicio y Descargas)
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

  if (osHint) {
    if (os === "windows") {
      osHint.textContent = "Sistema detectado: Windows x64 — descarga directa lista.";
    } else if (os === "linux") {
      osHint.textContent = "Sistema detectado: Linux x64 — paquete .tar.gz listo.";
    } else if (os === "macos") {
      osHint.textContent = "Sistema detectado: macOS — soporte nativo planeado para v0.8 (compilable con cargo).";
    } else {
      osHint.textContent = "Elige tu plataforma en la sección de descargas.";
    }
  }

  if (primaryBtn || badge || document.getElementById("win-links")) {
    fetch(API_URL, { headers: { Accept: "application/vnd.github+json" } })
      .then((res) => (res.ok ? res.json() : null))
      .then((release) => {
        if (!release || !release.tag_name) return;
        if (badge) badge.textContent = `CrapSort ${release.tag_name} · 100% Rust`;

        const assets = Array.isArray(release.assets) ? release.assets : [];
        const winSetup = assets.find((a) => a.name.endsWith("-setup.exe"));
        const winExe = assets.find((a) => a.name.endsWith(".exe") && !a.name.endsWith("-setup.exe"));
        const winZip = assets.find((a) => a.name.includes("windows") && a.name.endsWith(".zip"));
        const linuxDeb = assets.find((a) => a.name.endsWith(".deb"));
        const linuxTar = assets.find((a) => a.name.includes("linux") && a.name.endsWith(".tar.gz"));
        const sums = assets.find((a) => a.name.includes("SHA256SUMS"));

        const winLinks = document.getElementById("win-links");
        const winSize = document.getElementById("win-size");
        if (winLinks && (winSetup || winExe || winZip)) {
          const parts = [];
          if (winSetup) parts.push(`<a href="${winSetup.browser_download_url}" target="_blank" rel="noopener"><strong>Instalador (.exe)</strong></a>`);
          if (winZip) parts.push(`<a href="${winZip.browser_download_url}" target="_blank" rel="noopener">Portable (.zip)</a>`);
          if (winExe) parts.push(`<a href="${winExe.browser_download_url}" target="_blank" rel="noopener">Binario (.exe)</a>`);
          winLinks.innerHTML = parts.join(" · ");
          if (winSize) winSize.textContent = formatMB((winSetup || winZip || winExe).size);
        }

        const linuxLinks = document.getElementById("linux-links");
        const linuxSize = document.getElementById("linux-size");
        if (linuxLinks && (linuxDeb || linuxTar)) {
          const parts = [];
          if (linuxDeb) parts.push(`<a href="${linuxDeb.browser_download_url}" target="_blank" rel="noopener"><strong>Paquete (.deb)</strong></a>`);
          if (linuxTar) parts.push(`<a href="${linuxTar.browser_download_url}" target="_blank" rel="noopener">Binario (.tar.gz)</a>`);
          linuxLinks.innerHTML = parts.join(" · ");
          if (linuxSize) linuxSize.textContent = formatMB((linuxDeb || linuxTar).size);
        }

        const sumLinks = document.getElementById("sum-links");
        if (sumLinks && sums) {
          sumLinks.innerHTML = `<a href="${sums.browser_download_url}" target="_blank" rel="noopener">SHA256SUMS.txt</a> · <a href="https://github.com/${REPO}" target="_blank" rel="noopener">Código fuente</a>`;
        }

        if (primaryBtn) {
          if (os === "windows" && (winSetup || winExe || winZip)) {
            const best = winSetup || winExe || winZip;
            primaryBtn.href = best.browser_download_url;
            primaryBtn.textContent = winSetup
              ? `Descargar instalador ${release.tag_name} (Windows)`
              : `Descargar ${release.tag_name} para Windows`;
          } else if (os === "linux" && (linuxDeb || linuxTar)) {
            const best = linuxDeb || linuxTar;
            primaryBtn.href = best.browser_download_url;
            primaryBtn.textContent = linuxDeb
              ? `Descargar paquete .deb ${release.tag_name} (Linux)`
              : `Descargar ${release.tag_name} para Linux`;
          } else if (primaryBtn.getAttribute("href") && primaryBtn.getAttribute("href").startsWith("http")) {
            primaryBtn.href = release.html_url || FALLBACK_URL;
          }
        }
      })
      .catch(() => {});
  }

  // 3. Simulador interactivo de plantillas reglas.toml (/simulador/)
  const simProfile = document.getElementById("sim-profile");
  const simFile = document.getElementById("sim-file");
  const simAuthor = document.getElementById("sim-author");
  const simTitle = document.getElementById("sim-title");
  const simYear = document.getElementById("sim-year");
  const simCategory = document.getElementById("sim-category");
  const simResult = document.getElementById("sim-result");
  const simToml = document.getElementById("sim-toml");
  const copyTomlBtn = document.getElementById("copy-toml");

  function sanitize(seg) {
    return (
      seg
        .replace(/[<>:"/\\|?*\x00-\x1f]/g, "_")
        .replace(/\s+/g, " ")
        .trim()
        .replace(/[. ]+$/, "") || "Sin_Nombre"
    );
  }

  function updateSim() {
    if (!simResult || !simProfile) return;
    const rawFile = (simFile.value || "documento.pdf").trim();
    const dotIdx = rawFile.lastIndexOf(".");
    const stem = dotIdx > 0 ? rawFile.slice(0, dotIdx) : rawFile;
    const ext = dotIdx > 0 ? rawFile.slice(dotIdx + 1).toLowerCase() : "txt";
    const author = sanitize(simAuthor.value || "Desconocido");
    const title = sanitize(simTitle.value || stem);
    const year = sanitize(simYear.value || "Sin_Anio");
    const category = sanitize(simCategory.value || "General");

    let rendered = "";
    let template = "";
    let extractor = "none";

    if (simProfile.value === "math") {
      template = "{categoria}/{autor}/{anio} - {titulo}.{ext}";
      extractor = "pdf_meta";
      rendered = `${category}/${author}/${year} - ${title}.${ext}`;
    } else if (simProfile.value === "office") {
      template = "{categoria}/{anio}/{mes}/{nombre_original}.{ext}";
      extractor = "office_xml";
      rendered = `${category}/${year}/09/${sanitize(stem)}.${ext}`;
    } else if (simProfile.value === "universal") {
      template = "{categoria}/{anio}/{nombre_original}.{ext}";
      extractor = "none";
      rendered = `${category}/${year}/${sanitize(stem)}.${ext}`;
    } else {
      template = "{categoria}/{anio}/{titulo}.{ext}";
      extractor = "filename_regex";
      rendered = `${category}/${year}/${title}.${ext}`;
    }

    simResult.textContent = rendered;

    if (simToml) {
      simToml.textContent = [
        "[[profiles.rules]]",
        `id = "regla_${ext}"`,
        `name = "Regla para .${ext}"`,
        `extensions = ["${ext}"]`,
        `category = "${category}"`,
        `extractor = "${extractor}"`,
        `destination_template = "${template}"`,
        "enabled = true",
        "priority = 20",
      ].join("\n");
    }
  }

  if (simProfile) {
    simProfile.addEventListener("change", () => {
      if (simProfile.value === "office") {
        simFile.value = "Reporte_Q4.docx";
        simCategory.value = "Texto";
        simYear.value = "2026";
      } else if (simProfile.value === "universal") {
        simFile.value = "modelo_pieza.stl";
        simCategory.value = "07_Diseno_y_3D";
        simTitle.value = "modelo_pieza";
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
      if (el) el.addEventListener("input", updateSim);
    });

    if (copyTomlBtn && simToml) {
      copyTomlBtn.addEventListener("click", () => {
        navigator.clipboard?.writeText(simToml.textContent).then(() => {
          copyTomlBtn.textContent = "¡Copiado!";
          setTimeout(() => {
            copyTomlBtn.textContent = "Copiar TOML";
          }, 1500);
        });
      });
    }

    updateSim();
  }
})();
