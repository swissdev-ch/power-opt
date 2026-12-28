(() => {
  const I18N = {
    de: {
      nav_features: "Funktionen",
      nav_benchmarks: "Benchmarks",
      nav_download: "Download",
      nav_docs: "Docs",
      hero_title: "Power & Display Utility fÃ¼r Windows 11",
      hero_desc:
        "Schaltet Bildwiederholfrequenz, HDR, Windows-Energieplan, CPU-Turbo-Boost, Prozessorlimit und Battery Saver direkt Ã¼ber native Win32-APIs. Kompiliert in Rust als einzelne <code>~470 KB</code>-Binary mit <code>~2â€“5 MB</code> RAM im Tray und <code>0 %</code> Idle-Last.",
      hero_dl: "Download v2.1.0",
      hero_gh: "GitHub-Repository â†—",
      hero_foot_prefix: "Installer fÃ¼r",
      hero_foot_zip: "Portable ZIP & SHA256SUMS.txt",
      sim_off: "Windows steuert Energieplan und Display selbststÃ¤ndig",
      sim_caption: "Interaktive Vorschau â€” Modi anklickbar",
      bench_title: "Ressourcenverbrauch & Architektur",
      bench_sub: "Messwerte im Leerlauf (Windows 11, System-Tray)",
      th_impl: "Implementierung",
      th_ram: "Tray-RAM (Working Set)",
      th_size: "Binary-GrÃ¶ÃŸe",
      th_deps: "Runtime-AbhÃ¤ngigkeiten",
      th_poll: "Polling / Timer",
      td_deps_rust: "Keine (+crt-static)",
      td_poll_rust: "0 (Event-basiert)",
      td_poll_mid: "Oft DispatcherTimer",
      td_poll_high: "Dauerhafte Dienste & Telemetrie",
      g1: "Kein Polling, kein Hintergrunddienst: reine Win32-Nachrichtenschleife mit <code>WM_POWERBROADCAST</code> fÃ¼r Stromwechsel und <code>K32EmptyWorkingSet</code> beim Minimieren ins Tray.",
      g2: "Kompiliert mit LTO und statisch gelinkter C-Runtime (<code>+crt-static</code>). BenÃ¶tigt weder .NET noch WebView2 oder Visual C++ Redistributable.",
      g3: "Doppelt gepuffertes GDI-Rendering mit <code>Per-Monitor-V2</code>-DPI-Skalierung und nativer dunkler Titelleiste (<code>DWMWA_USE_IMMERSIVE_DARK_MODE</code>) ohne GPU-Animationsoverhead.",
      feat_title: "Technische Spezifikation",
      feat_sub: "Kompatibel mit LCD, Mini-LED, OLED Â· SDR & HDR",
      f1_t: "Bildwiederholfrequenz ohne AuflÃ¶sungswechsel",
      f1_d: "Liest alle vom Grafiktreiber gemeldeten Modi via <code>EnumDisplaySettingsExW</code> aus und wechselt ausschlieÃŸlich <code>dmDisplayFrequency</code>.",
      f2_t: "Natives HDR & Entertainment-Profil",
      f2_d: "Steuert <code>DISPLAYCONFIG_DEVICE_INFO_SET_ADVANCED_COLOR_STATE</code> pro Modus. Das Entertainment-Profil aktiviert HDR bei 60 Hz mit Power Saver und 70 % CPU-Limit fÃ¼r Videostreaming.",
      f3_t: "Turbo-Boost & Prozessorlimit",
      f3_d: "Deaktiviert optional CPU-Turbo-Boost und begrenzt den maximalen Prozessorzustand (<code>50 %â€“100 %</code>) Ã¼ber <code>powercfg</code> fÃ¼r ruhigen LÃ¼fterbetrieb und geringere Leistungsaufnahme.",
      f4_t: "Getrennte Stromregeln (standardmÃ¤ÃŸig aus)",
      f4_d: "UnabhÃ¤ngige Zielmodi beim Ausstecken (DC) und Einstecken (AC). StandardmÃ¤ÃŸig deaktiviert, damit Windows-Energieoptionen nicht ungefragt Ã¼berschrieben werden.",
      f5_t: "Profile, Export/Import & optionale Helligkeit",
      f5_d: "Alle Parameter pro Modus konfigurierbar inkl. Transparenz und optionaler WMI-Helligkeit (Standard: unverÃ¤ndert fÃ¼r Umgebungslichtsensoren). Profile lassen sich als JSON exportieren und importieren.",
      f6_t: "Dienst-Scanner mit Backup & Defender-Schutz",
      f6_d: "PrÃ¼ft auf verzichtbare OEM-Telemetrie- und Updater-Dienste und erstellt vor Ã„nderungen ein JSON-Backup samt PowerShell-Rollback. Microsoft Defender und Windows Security sind fest ausgeschlossen.",
      dl_title: "Download & Verifikation",
      dl_th_arch: "Architektur",
      dl_th_type: "Paket",
      dl_th_file: "Datei",
      dl_pkg_inst: "Installer (Inno Setup)",
      dl_pkg_port: "Portable ZIP",
      dl_pkg_hash: "PrÃ¼fsummen",
      note_inst_t: "INSTALLATIONSZIEL",
      note_inst_d: "Installiert nach <code>C:\\Program Files\\PowerOpt</code> inklusive StartmenÃ¼-Eintrag, optionalem <code>--minimized</code>-Autostart und Deinstaller. Keine zusÃ¤tzlichen Runtimes erforderlich.",
      note_ss_t: "SMARTSCREEN-HINWEIS",
      note_ss_d:
        'Die Binaries werden Ã¼ber <a href="https://github.com/swissdev-ch/power-opt/blob/main/.github/workflows/release.yml" target="_blank" rel="noopener noreferrer">GitHub Actions</a> gebaut, sind aber nicht kommerziell signiert. Bei einer SmartScreen-Meldung: <strong>Weitere Informationen â†’ Trotzdem ausfÃ¼hren</strong>, Hash gegen <code>SHA256SUMS.txt</code> prÃ¼fen oder lokal per <code>cargo build --release</code> bauen.',
      note_src_t: "QUELLCODE & FEEDBACK",
      note_src_d:
        'Source-Code, Releases und Issues auf <a href="https://github.com/swissdev-ch/power-opt" target="_blank" rel="noopener noreferrer">github.com/swissdev-ch/power-opt</a> (ein Star hilft beim Auffinden des Projekts).',
      legal_imprint: "Impressum",
      legal_privacy: "Datenschutz",
      legal_license: "Lizenz",
    },
    en: {
      nav_features: "Features",
      nav_benchmarks: "Benchmarks",
      nav_download: "Download",
      nav_docs: "Docs",
      hero_title: "Power & Display Utility for Windows 11",
      hero_desc:
        "Switches refresh rate, HDR, Windows power plan, CPU Turbo Boost, max processor state, and Battery Saver via native Win32 APIs. Compiled in Rust as a single <code>~470 KB</code> binary using <code>~2â€“5 MB</code> tray RAM and <code>0%</code> idle CPU.",
      hero_dl: "Download v2.1.0",
      hero_gh: "GitHub Repository â†—",
      hero_foot_prefix: "Installers for",
      hero_foot_zip: "Portable ZIP & SHA256SUMS.txt",
      sim_off: "Let Windows manage power plan and display settings",
      sim_caption: "Interactive preview â€” click any mode",
      bench_title: "Resource Footprint & Architecture",
      bench_sub: "Idle measurements (Windows 11, system tray)",
      th_impl: "Implementation",
      th_ram: "Tray RAM (Working Set)",
      th_size: "Binary Size",
      th_deps: "Runtime Dependencies",
      th_poll: "Polling / Timers",
      td_deps_rust: "None (+crt-static)",
      td_poll_rust: "0 (Event-driven)",
      td_poll_mid: "Often DispatcherTimer",
      td_poll_high: "Background services & telemetry",
      g1: "No polling, no background service: pure Win32 message loop handling <code>WM_POWERBROADCAST</code> power events and calling <code>K32EmptyWorkingSet</code> when minimized to tray.",
      g2: "Compiled with LTO and statically linked C runtime (<code>+crt-static</code>). Requires no .NET, no WebView2, and no Visual C++ Redistributable.",
      g3: "Double-buffered GDI rendering with <code>Per-Monitor-V2</code> DPI scaling and native dark title bar (<code>DWMWA_USE_IMMERSIVE_DARK_MODE</code>) with zero GPU animation overhead.",
      feat_title: "Technical Specification",
      feat_sub: "Compatible with LCD, Mini-LED, OLED Â· SDR & HDR",
      f1_t: "Refresh Rate Without Resolution Change",
      f1_d: "Enumerates all driver-reported modes via <code>EnumDisplaySettingsExW</code> and modifies only <code>dmDisplayFrequency</code>.",
      f2_t: "Native HDR & Entertainment Profile",
      f2_d: "Controls <code>DISPLAYCONFIG_DEVICE_INFO_SET_ADVANCED_COLOR_STATE</code> per mode. Entertainment mode enables HDR at 60 Hz with Power Saver and a 70% CPU cap for video streaming.",
      f3_t: "Turbo Boost & Max Processor State",
      f3_d: "Optionally disables CPU Turbo Boost and caps maximum processor state (<code>50%â€“100%</code>) via <code>powercfg</code> for quiet fans and lower power draw.",
      f4_t: "Separate AC/DC Rules (Off by Default)",
      f4_d: "Independent target modes on unplug (DC) and plug-in (AC). Disabled by default so Windows power settings are never overridden unexpectedly.",
      f5_t: "Profiles, Export/Import & Optional Brightness",
      f5_d: "Every parameter is configurable per mode, including transparency and optional WMI brightness (defaults to unchanged to preserve ambient light sensors). Export and import profiles as JSON.",
      f6_t: "Service Scanner with Backup & Defender Guard",
      f6_d: "Scans dispensable OEM telemetry and updater services, creating a JSON backup and PowerShell rollback before changes. Microsoft Defender and Windows Security are strictly excluded.",
      dl_title: "Download & Verification",
      dl_th_arch: "Architecture",
      dl_th_type: "Package",
      dl_th_file: "File",
      dl_pkg_inst: "Installer (Inno Setup)",
      dl_pkg_port: "Portable ZIP",
      dl_pkg_hash: "Checksums",
      note_inst_t: "INSTALL PATH",
      note_inst_d: "Installs to <code>C:\\Program Files\\PowerOpt</code> with Start Menu entry, optional <code>--minimized</code> autostart, and standard uninstaller. No extra runtimes required.",
      note_ss_t: "SMARTSCREEN NOTE",
      note_ss_d:
        'Binaries are built via <a href="https://github.com/swissdev-ch/power-opt/blob/main/.github/workflows/release.yml" target="_blank" rel="noopener noreferrer">GitHub Actions</a> but are not commercially signed. On a SmartScreen prompt: click <strong>More info â†’ Run anyway</strong>, verify against <code>SHA256SUMS.txt</code>, or build locally with <code>cargo build --release</code>.',
      note_src_t: "SOURCE & FEEDBACK",
      note_src_d:
        'Source code, releases, and issues at <a href="https://github.com/swissdev-ch/power-opt" target="_blank" rel="noopener noreferrer">github.com/swissdev-ch/power-opt</a> (starring helps others find the project).',
      legal_imprint: "Legal Notice",
      legal_privacy: "Privacy Policy",
      legal_license: "License",
    },
  };

  const HTML_KEYS = new Set(["hero_desc", "g1", "g2", "g3", "f1_d", "f2_d", "f3_d", "f5_d", "note_inst_d", "note_ss_d", "note_src_d"]);

  const LEGAL = {
    de: {
      impressum: {
        title: "Impressum",
        html: `
          <h4>Verantwortlich</h4>
          <p><strong>SwissDev (PowerOpt)</strong><br/>Privates, nicht-kommerzielles Softwareprojekt Â· Schweiz</p>
          <h4>Kontakt</h4>
          <p>E-Mail: <a href="mailto:swissdev.ch@gmail.com">swissdev.ch@gmail.com</a><br/>
          Repository: <a href="https://github.com/swissdev-ch/power-opt" target="_blank" rel="noopener noreferrer">github.com/swissdev-ch/power-opt</a></p>
          <h4>Haftungsausschluss</h4>
          <p>PowerOpt wird kostenlos und ohne GewÃ¤hrleistung (â€žAS ISâ€œ) bereitgestellt. Jegliche Haftung fÃ¼r SchÃ¤den aus der Nutzung dieser Website oder der Software wird im gesetzlich zulÃ¤ssigen Umfang ausgeschlossen.</p>
        `,
      },
      privacy: {
        title: "Datenschutz (CH-DSG / EU-DSGVO)",
        html: `
          <h4>Keine Cookies, kein Tracking</h4>
          <p>Diese Website verwendet keine Cookies, kein Login, keine Analyse-Tools, kein Tracking und keine Drittanbieter-IP-Abfragen.</p>
          <h4>Sprachauswahl</h4>
          <p>Die Standardsprache ist Deutsch. Beim manuellen Umschalten auf EN/DE wird die Auswahl ausschlieÃŸlich lokal in <code>localStorage</code> gespeichert und nicht Ã¼bertragen.</p>
          <h4>Hosting (Firebase Hosting)</h4>
          <p>Diese statische Website wird Ã¼ber Firebase Hosting (Google Ireland Limited / Google LLC) ausgeliefert. Dabei kÃ¶nnen technisch notwendige Server-Zugriffslogs (IP-Adresse, Zeitstempel, URL, User-Agent) zur Auslieferung und Missbrauchsabwehr verarbeitet werden.</p>
          <h4>Externe Links &amp; Kontakt</h4>
          <p>Download- und Repository-Links fÃ¼hren zu GitHub (GitHub, Inc.). Kontaktanfragen an <a href="mailto:swissdev.ch@gmail.com">swissdev.ch@gmail.com</a> werden ausschlieÃŸlich zur Beantwortung verwendet.</p>
        `,
      },
      license: {
        title: "PowerOpt Source-Available Personal License",
        html: `
          <h4>Erlaubt</h4>
          <p>Quellcode einsehen, kompilieren und ausschlieÃŸlich fÃ¼r den eigenen persÃ¶nlichen Gebrauch verÃ¤ndern.</p>
          <h4>Nicht erlaubt</h4>
          <p>Ohne schriftliche Zustimmung (<a href="mailto:swissdev.ch@gmail.com">swissdev.ch@gmail.com</a>) keine Weiterverbreitung, NeuverÃ¶ffentlichung (auch modifizierter Versionen) und keine kommerzielle Nutzung.</p>
          <h4>VollstÃ¤ndiger Lizenztext</h4>
          <p><a href="https://github.com/swissdev-ch/power-opt/blob/main/LICENSE" target="_blank" rel="noopener noreferrer">github.com/swissdev-ch/power-opt/blob/main/LICENSE</a></p>
        `,
      },
    },
    en: {
      impressum: {
        title: "Legal Notice",
        html: `
          <h4>Operator</h4>
          <p><strong>SwissDev (PowerOpt)</strong><br/>Private, non-commercial software project Â· Switzerland</p>
          <h4>Contact</h4>
          <p>Email: <a href="mailto:swissdev.ch@gmail.com">swissdev.ch@gmail.com</a><br/>
          Repository: <a href="https://github.com/swissdev-ch/power-opt" target="_blank" rel="noopener noreferrer">github.com/swissdev-ch/power-opt</a></p>
          <h4>Disclaimer</h4>
          <p>PowerOpt is provided free of charge ("AS IS") without warranty. Liability for damages resulting from use of this website or software is excluded to the maximum extent permitted by law.</p>
        `,
      },
      privacy: {
        title: "Privacy Policy (CH-DSG / EU-GDPR)",
        html: `
          <h4>No Cookies, No Tracking</h4>
          <p>This website uses no cookies, no accounts, no analytics, no tracking, and no third-party IP geolocation services.</p>
          <h4>Language Preference</h4>
          <p>Manual language switching stores only your preference locally in browser <code>localStorage</code> and never transmits it.</p>
          <h4>Hosting (Firebase Hosting)</h4>
          <p>Hosted statically via Firebase Hosting (Google Ireland Limited / Google LLC). Standard technical access logs (IP address, timestamp, URL, user agent) may be processed temporarily for delivery and abuse prevention.</p>
          <h4>External Links &amp; Contact</h4>
          <p>Download and repository links point to GitHub (GitHub, Inc.). Emails sent to <a href="mailto:swissdev.ch@gmail.com">swissdev.ch@gmail.com</a> are used solely to respond to your inquiry.</p>
        `,
      },
      license: {
        title: "PowerOpt Source-Available Personal License",
        html: `
          <h4>Permitted</h4>
          <p>View and inspect source code, compile, and modify strictly for your own private, personal use.</p>
          <h4>Restricted</h4>
          <p>Without prior written permission (<a href="mailto:swissdev.ch@gmail.com">swissdev.ch@gmail.com</a>), redistribution, republishing (including modified builds/forks), and commercial use are prohibited.</p>
          <h4>Full License</h4>
          <p><a href="https://github.com/swissdev-ch/power-opt/blob/main/LICENSE" target="_blank" rel="noopener noreferrer">github.com/swissdev-ch/power-opt/blob/main/LICENSE</a></p>
        `,
      },
    },
  };

  function initialLang() {
    try {
      const saved = localStorage.getItem("poweropt_lang");
      if (saved === "de" || saved === "en") return saved;
    } catch {}
    return "de";
  }

  let currentLang = initialLang();

  function applyLang(lang) {
    currentLang = lang === "en" ? "en" : "de";
    document.documentElement.lang = currentLang;
    const dict = I18N[currentLang];

    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const key = el.getAttribute("data-i18n");
      if (dict[key] === undefined) return;
      if (HTML_KEYS.has(key)) el.innerHTML = dict[key];
      else el.textContent = dict[key];
    });

    document.querySelectorAll(".lang-opt").forEach((opt) => {
      opt.classList.toggle("active", opt.getAttribute("data-lang") === currentLang);
    });
  }

  document.getElementById("langToggle")?.addEventListener("click", () => {
    const next = currentLang === "de" ? "en" : "de";
    try {
      localStorage.setItem("poweropt_lang", next);
    } catch {}
    applyLang(next);
  });

  applyLang(currentLang);

  // Interactive Win32 Window Preview
  const SIM_STATES = {
    eco: {
      meta: "2880 Ã— 1800 Â· 60 Hz Â· HDR Off Â· Battery 78%",
      status: "Eco Mode active Â· ~4.1 W Â· Fan Off",
    },
    entertainment: {
      meta: "2880 Ã— 1800 Â· 60 Hz Â· HDR On Â· Battery 78%",
      status: "Entertainment active Â· ~5.4 W Â· Fan Silent",
    },
    balanced: {
      meta: "2880 Ã— 1800 Â· 60 Hz Â· HDR Off Â· Battery 78%",
      status: "Balanced active Â· ~8.2 W Â· Full CPU",
    },
    performance: {
      meta: "2880 Ã— 1800 Â· 120 Hz Â· HDR On Â· AC Power 100%",
      status: "Performance active Â· 120 Hz Â· Max Boost",
    },
    off: {
      meta: "2880 Ã— 1800 Â· Windows Default Â· Battery 78%",
      status: "Windows Default active Â· OS Managed",
    },
  };

  const modeRows = document.querySelectorAll(".mode-row");
  const simMeta = document.getElementById("simMeta");
  const simStatus = document.getElementById("simStatus");

  modeRows.forEach((row) => {
    row.addEventListener("click", () => {
      const st = SIM_STATES[row.getAttribute("data-mode")];
      if (!st) return;
      modeRows.forEach((r) => r.classList.toggle("active", r === row));
      if (simMeta) simMeta.textContent = st.meta;
      if (simStatus) simStatus.textContent = st.status;
    });
  });

  // Legal Modals
  const modal = document.getElementById("legalModal");
  const modalTitle = document.getElementById("modalTitle");
  const modalBody = document.getElementById("modalBody");
  const modalClose = document.getElementById("modalClose");

  function openLegal(key) {
    const item = LEGAL[currentLang][key];
    if (!item || !modal) return;
    modalTitle.textContent = item.title;
    modalBody.innerHTML = item.html;
    modal.classList.add("open");
    modal.setAttribute("aria-hidden", "false");
  }

  function closeLegal() {
    if (!modal) return;
    modal.classList.remove("open");
    modal.setAttribute("aria-hidden", "true");
  }

  document.querySelectorAll("[data-modal]").forEach((btn) => {
    btn.addEventListener("click", () => openLegal(btn.getAttribute("data-modal")));
  });

  modalClose?.addEventListener("click", closeLegal);
  modal?.addEventListener("click", (e) => {
    if (e.target === modal) closeLegal();
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") closeLegal();
  });
})();
