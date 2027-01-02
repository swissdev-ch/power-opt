(() => {
  const I18N = {
    en: {
      nav_features: "Features",
      nav_rust: "Efficiency",
      nav_download: "Download",
      nav_star: "Star on GitHub",
      hero_pill: "Native Rust + Win32 · Zero Dependencies · Windows 11 x64 & ARM64",
      hero_title: "Full control over your Windows 11 power & display. Zero bloat.",
      hero_sub:
        "Switch refresh rate, HDR, power plans, CPU Turbo Boost, max CPU state, and Battery Saver in a single click — engineered purely in Rust for ~470 KB size, ~2–5 MB RAM, and 0% idle CPU.",
      hero_btn_download: "Download Installer",
      hero_btn_github: "View on GitHub",
      stat_size: "Standalone Native EXE",
      stat_ram: "Idle Tray RAM",
      stat_cpu: "Idle CPU · Zero Timers",
      stat_deps: "Runtime Dependencies",
      sim_hint: "Interactive preview — click any mode below:",
      sim_off_sub: "Let Windows manage power and display settings",
      rust_eyebrow: "ENGINEERED IN NATIVE RUST",
      rust_title: "A battery utility shouldn't drain your battery.",
      rust_sub:
        "Most OEM power suites and tray utilities bundle Electron, Chromium, or heavy background services that wake your CPU every second. PowerOpt is written from scratch in pure Rust directly against Win32 APIs — compiled with LTO and a statically linked C runtime.",
      bench_ram_title: "Idle System Tray Memory (RAM)",
      bench_dotnet: "Typical .NET / WPF Utility",
      bench_electron: "Typical OEM Suite / Electron App",
      bench_size_title: "Binary Footprint & Runtime Dependencies",
      tech_1_t: "Zero Runtime Requirements",
      tech_1_d:
        "No .NET, no WebView2, no VC++ Redistributable. Runs out of the box on any clean Windows 11 x64 or ARM64 installation.",
      tech_2_t: "Zero Background Services & Zero Polling",
      tech_2_d:
        "Pure Win32 message loop reacting strictly to OS events (WM_POWERBROADCAST, WM_DISPLAYCHANGE, WM_DEVICECHANGE). Zero timer wakeups during sleep or battery use.",
      tech_3_t: "Instant Startup (< 30 ms)",
      tech_3_d:
        "Double-buffered GDI rendering with Per-Monitor V2 DPI scaling and pure #000000 OLED black surfaces.",
      feat_eyebrow: "BUILT FOR EVERY WINDOWS 11 DEVICE",
      feat_title: "LCD, Mini-LED, OLED, SDR or HDR — tailored to your workflow.",
      f1_t: "Instant Refresh Rate Control",
      f1_d: "Auto-detects every refresh rate supported by your display and switches seamlessly via ChangeDisplaySettingsEx without altering resolution.",
      f2_t: "Native HDR & Entertainment Mode",
      f2_d: "Toggle Windows HDR per mode via DisplayConfig API. The dedicated Entertainment mode enables HDR at 60 Hz for Netflix & Disney+ while throttling CPU power.",
      f3_t: "CPU Boost & Max State Cap",
      f3_d: "Disable CPU Turbo Boost (PERFBOOSTMODE) and cap maximum processor state (50%–100%) for whisper-quiet fans and hours of extra battery life.",
      f4_t: "Conflict-Free AC/DC Rules",
      f4_d: "Configure independent modes for unplugging (DC) and plugging in (AC). Off by default so Windows defaults remain untouched unless you choose otherwise.",
      f5_t: "Custom Profiles & Export/Import",
      f5_d: "Fine-tune Hz, HDR, Power Plan, Battery Saver, CPU Boost, Max CPU, Transparency & optional Brightness per mode — save, duplicate, or share as JSON.",
      f6_t: "Defender-Safe System Scanner",
      f6_d: "Optional scan for dispensable OEM telemetry & updater services with automatic JSON backup and PowerShell rollback. Microsoft Defender is strictly protected.",
      dock_eyebrow: "OPTIONAL · MULTI-VENDOR BATTERY PROTECTION",
      dock_tag: "0% Idle CPU · Event-Driven",
      dock_t: "Smart Dock Charge Hold & True-Bypass Fail-Safe",
      dock_d:
        "Automatically protects your battery whenever your laptop is docked (AC power + external monitor). Charges normally up to 80% and then engages EC Charge Hold / Bypass — or holds immediately at your current percentage (e.g. 88%) on Hold-capable hardware — and restores normal 100% charging the instant you undock.",
      dock_p1_t: "Event-Driven Dock Detection",
      dock_p1_d:
        "Reacts solely to native Win32 power & display events (WM_POWERBROADCAST, WM_DISPLAYCHANGE, WM_DEVICECHANGE) — zero background polling.",
      dock_p2_t: "Strict True-Bypass Verification",
      dock_p2_d:
        "Verifies zero charge/discharge current via IOCTL_BATTERY_QUERY_STATUS and protects against harmful AC micro-cycling or drain.",
      dock_p3_t: "Automatic Fail-Safe & Clean Fallback",
      dock_p3_d:
        "Reverts to Normal charging immediately if bypass isn't verified, and cleanly greys out the toggle with a clear reason on unsupported devices or non-admin runs.",
      dl_eyebrow: "FREE DOWNLOAD · WINDOWS 11",
      dl_title: "Install everything you need in 5 seconds.",
      dl_sub:
        "Choose the native installer for your CPU architecture. Installs cleanly to C:\\Program Files\\PowerOpt with Start Menu entry, optional silent tray autostart, and full Windows uninstaller — zero extra downloads required.",
      dl_x64_badge: "Intel & AMD",
      dl_arm_badge: "Snapdragon / ARM",
      dl_btn_x64: "Download x64 Installer",
      dl_btn_arm: "Download ARM64 Installer",
      dl_all_releases: "All releases, portable ZIPs & SHA256SUMS.txt on GitHub →",
      dl_smartscreen:
        "Built transparently via GitHub Actions. Because the binary is unsigned, Windows SmartScreen may ask on first run: click <strong>More info → Run anyway</strong> or inspect the source code on GitHub.",
      star_title: "Enjoying PowerOpt?",
      star_desc:
        "Leave a ★ Star on GitHub — it's free and helps others discover a lightweight alternative to bloated OEM suites.",
      star_cta: "Give a Star on GitHub",
      footer_built: "Built in Rust with Google Antigravity",
      legal_imprint: "Legal Notice",
      legal_privacy: "Privacy Policy",
      legal_license: "License",
    },
    de: {
      nav_features: "Funktionen",
      nav_rust: "Effizienz",
      nav_download: "Download",
      nav_star: "Star auf GitHub",
      hero_pill: "Natives Rust + Win32 · 0 Abhängigkeiten · Windows 11 x64 & ARM64",
      hero_title: "Volle Kontrolle über Energie & Display unter Windows 11. Ohne Ballast.",
      hero_sub:
        "Wechsle Bildwiederholfrequenz, HDR, Energieplan, CPU-Turbo-Boost, CPU-Limit und Stromsparmodus mit einem Klick — komplett in nativem Rust entwickelt: ~470 KB klein, ~2–5 MB RAM, 0 % Idle-CPU.",
      hero_btn_download: "Installer herunterladen",
      hero_btn_github: "Auf GitHub ansehen",
      stat_size: "Eigenständige Native EXE",
      stat_ram: "RAM im System-Tray",
      stat_cpu: "Idle-CPU · Keine Timer",
      stat_deps: "Runtime-Abhängigkeiten",
      sim_hint: "Interaktive Vorschau — klicke einen Modus an:",
      sim_off_sub: "Windows steuert Energieoptionen und Display selbstständig",
      rust_eyebrow: "KOMPLETT IN NATIVEM RUST GESCHRIEBEN",
      rust_title: "Ein Akku-Tool darf nicht selbst deinen Akku leersaugen.",
      rust_sub:
        "Typische Hersteller-Suites und Tray-Tools bringen Electron, Chromium oder dauerhaft laufende Hintergrunddienste mit. PowerOpt ist von Grund auf in reinem Rust direkt gegen die Win32-API programmiert — mit LTO und statisch eingebetteter C-Runtime.",
      bench_ram_title: "RAM-Verbrauch im System-Tray (Leerlauf)",
      bench_dotnet: "Typisches .NET / WPF-Tool",
      bench_electron: "Typische OEM-Suite / Electron-App",
      bench_size_title: "Dateigröße & Abhängigkeiten",
      tech_1_t: "Null Voraussetzungen",
      tech_1_d:
        "Kein .NET, kein WebView2, keine VC++ Redistributable. Läuft sofort auf jedem frischen Windows 11 x64- oder ARM64-System.",
      tech_2_t: "Keine Hintergrunddienste & kein Polling",
      tech_2_d:
        "Reine Win32-Nachrichtenschleife, die ausschließlich auf OS-Events (WM_POWERBROADCAST, WM_DISPLAYCHANGE, WM_DEVICECHANGE) reagiert. Null CPU-Wakeups im Leerlauf.",
      tech_3_t: "Sofortstart (< 30 ms)",
      tech_3_d:
        "Doppelt gepuffertes GDI-Rendering mit Per-Monitor-V2-DPI-Skalierung und reinem #000000 OLED-Schwarz.",
      feat_eyebrow: "FÜR ALLE WINDOWS-11-GERÄTE ENTWICKELT",
      feat_title: "LCD, Mini-LED, OLED, SDR oder HDR — exakt auf dich abgestimmt.",
      f1_t: "Sofortige Frequenz-Umschaltung",
      f1_d: "Erkennt automatisch alle vom Display unterstützten Hz-Modi und schaltet sauber über ChangeDisplaySettingsEx um — ohne Auflösungswechsel.",
      f2_t: "Natives HDR & Unterhaltungs-Modus",
      f2_d: "Schalte Windows-HDR pro Modus über die DisplayConfig-API. Der Entertainment-Modus aktiviert HDR bei 60 Hz für Netflix & Disney+ und spart maximal CPU-Strom.",
      f3_t: "CPU-Boost & Max-CPU-Limit",
      f3_d: "Deaktiviere CPU-Turbo-Boost (PERFBOOSTMODE) und begrenze den maximalen Prozessorzustand (50 %–100 %) für lautlose Lüfter und spürbar mehr Akkulaufzeit.",
      f4_t: "Konfliktfreie AC/DC-Auto-Regeln",
      f4_d: "Getrennte Regeln fürs Ausstecken (Akku) und Einstecken (Netzstrom). Standardmäßig AUS, sodass Windows-Einstellungen unangetastet bleiben.",
      f5_t: "Eigene Profile & JSON Export/Import",
      f5_d: "Passe Hz, HDR, Energieplan, Battery Saver, CPU-Boost, Max-CPU, Transparenz & optionale Helligkeit pro Modus frei an — speichere, dupliziere oder exportiere als JSON.",
      f6_t: "Defender-sicherer System-Scanner",
      f6_d: "Optionaler Scan nach verzichtbaren OEM-Telemetrie- & Updater-Diensten inkl. automatischem JSON-Backup und PowerShell-Rollback. Microsoft Defender bleibt strikt geschützt.",
      dock_eyebrow: "OPTIONAL · MULTI-VENDOR AKKU-SCHUTZ",
      dock_tag: "0 % Idle-CPU · Event-gesteuert",
      dock_t: "Smart Dock Charge Hold & Echter Bypass-Fail-Safe",
      dock_d:
        "Schützt deinen Akku automatisch, sobald der Laptop an einer Dockingstation hängt (Netzstrom + externer Monitor). Lädt bis 80 % und schaltet dann auf EC Charge Hold / Bypass — oder hält den aktuellen Stand (z. B. 88 %) auf Hold-fähiger Hardware sofort — und stellt beim Abdocken automatisch wieder normales 100-%-Laden her.",
      dock_p1_t: "Event-gesteuerte Dock-Erkennung",
      dock_p1_d:
        "Reagiert ausschließlich auf native Win32-Power- & Display-Events (WM_POWERBROADCAST, WM_DISPLAYCHANGE, WM_DEVICECHANGE) — komplett ohne Dauer-Polling.",
      dock_p2_t: "Strenge Bypass-Verifizierung",
      dock_p2_d:
        "Prüft per IOCTL_BATTERY_QUERY_STATUS auf echten Nullstrom (~0 mW) und schützt vor schädlichem Micro-Cycling oder Entladen im Netzbetrieb.",
      dock_p3_t: "Automatischer Fail-Safe & Fallback",
      dock_p3_d:
        "Schaltet bei fehlgeschlagener Prüfung sofort auf Normal zurück und graut den Toggle auf nicht unterstützten Geräten oder ohne Admin-Rechte sauber mit Hinweis aus.",
      dl_eyebrow: "KOSTENLOSER DOWNLOAD · WINDOWS 11",
      dl_title: "Installiert in 5 Sekunden alles, was du brauchst.",
      dl_sub:
        "Wähle den nativen Installer für deine CPU-Architektur. Installiert sauber nach C:\\Program Files\\PowerOpt mit Startmenü-Eintrag, optionalem Tray-Autostart und Windows-Deinstaller — ohne zusätzliche Downloads.",
      dl_x64_badge: "Intel & AMD",
      dl_arm_badge: "Snapdragon / ARM",
      dl_btn_x64: "x64 Installer herunterladen",
      dl_btn_arm: "ARM64 Installer herunterladen",
      dl_all_releases: "Alle Releases, portable ZIPs & SHA256SUMS.txt auf GitHub →",
      dl_smartscreen:
        "Transparent über GitHub Actions kompiliert. Da die Datei nicht kommerziell signiert ist, fragt Windows SmartScreen beim ersten Start ggf. nach: <strong>Weitere Informationen → Trotzdem ausführen</strong> oder Quellcode auf GitHub prüfen.",
      star_title: "Gefällt dir PowerOpt?",
      star_desc:
        "Gib dem Projekt gerne einen ★ Star auf GitHub — kostenlos und hilft anderen, eine extrem schlanke Alternative zu aufgeblähten OEM-Suites zu finden.",
      star_cta: "Star auf GitHub geben",
      footer_built: "In Rust entwickelt mit Google Antigravity",
      legal_imprint: "Impressum",
      legal_privacy: "Datenschutz",
      legal_license: "Lizenz",
    },
  };

  const LEGAL = {
    en: {
      impressum: {
        title: "Legal Notice (Impressum)",
        html: `
          <h4>Project &amp; Operator</h4>
          <p><strong>SwissDev (PowerOpt Project)</strong><br/>Private, non-commercial software project<br/>Switzerland</p>
          <h4>Contact</h4>
          <p>Email: <a href="mailto:swissdev.ch@gmail.com">swissdev.ch@gmail.com</a><br/>
          Repository: <a href="https://github.com/swissdev-ch/power-opt" target="_blank" rel="noopener noreferrer">github.com/swissdev-ch/power-opt</a></p>
          <h4>Disclaimer &amp; Liability</h4>
          <p>PowerOpt is provided free of charge as a private, non-commercial project ("AS IS") without any warranty. The author assumes no liability for damages resulting from the use of this website or software, except in cases of intent or gross negligence where mandatory law applies.</p>
          <h4>External Links</h4>
          <p>This website links to GitHub (GitHub, Inc.) for source code inspection and software downloads. We have no influence over the content or availability of external websites.</p>
        `,
      },
      privacy: {
        title: "Privacy Policy (CH-DSG / EU-GDPR)",
        html: `
          <h4>1. Privacy at a Glance</h4>
          <p>This website does <strong>not</strong> use cookies, user accounts, analytics, tracking pixels, advertising, or third-party IP geolocation APIs.</p>
          <h4>2. Local Language Preference</h4>
          <p>Your display language (English or German) is detected 100% locally in your browser using <code>navigator.language</code> and your browser time zone. If you switch languages manually, your preference is stored solely in your browser's local storage (<code>localStorage</code>) and never transmitted to any server.</p>
          <h4>3. Hosting (Firebase Hosting)</h4>
          <p>This static website is hosted on Firebase Hosting (Google Ireland Limited / Google LLC). When you access this page, standard technical server logs (such as IP address, timestamp, requested URL, and user agent) may be processed temporarily by Google to deliver the content and protect against abuse (legitimate interest, Art. 6(1)(f) GDPR / Swiss FADP).</p>
          <h4>4. External Downloads (GitHub)</h4>
          <p>Clicking download or repository links navigates to GitHub. GitHub's own privacy policy applies there.</p>
          <h4>5. Contact &amp; Rights</h4>
          <p>If you contact us by email (<a href="mailto:swissdev.ch@gmail.com">swissdev.ch@gmail.com</a>), your message is used solely to respond to your inquiry. You have the right to request access, correction, or deletion of personal data stored about you under applicable Swiss (DSG) and EU (GDPR) data protection laws.</p>
        `,
      },
      license: {
        title: "PowerOpt Source-Available Personal License",
        html: `
          <h4>Permitted Use</h4>
          <p>You may view and inspect the source code, download and compile PowerOpt, and modify it <strong>strictly for your own private, personal use</strong>.</p>
          <h4>Restrictions</h4>
          <p>Without prior written permission (<a href="mailto:swissdev.ch@gmail.com">swissdev.ch@gmail.com</a>), you may <strong>not</strong> redistribute, republish, share modified builds or public forks containing modified code, mirror installers, or use PowerOpt commercially.</p>
          <h4>Full License Text</h4>
          <p>Read the complete license in the repository: <a href="https://github.com/swissdev-ch/power-opt/blob/main/LICENSE" target="_blank" rel="noopener noreferrer">github.com/swissdev-ch/power-opt/blob/main/LICENSE</a></p>
        `,
      },
    },
    de: {
      impressum: {
        title: "Impressum & Rechtliche Hinweise",
        html: `
          <h4>Projekt &amp; Verantwortlichkeit</h4>
          <p><strong>SwissDev (PowerOpt Projekt)</strong><br/>Privates, nicht-kommerzielles Softwareprojekt<br/>Schweiz</p>
          <h4>Kontakt</h4>
          <p>E-Mail: <a href="mailto:swissdev.ch@gmail.com">swissdev.ch@gmail.com</a><br/>
          Repository: <a href="https://github.com/swissdev-ch/power-opt" target="_blank" rel="noopener noreferrer">github.com/swissdev-ch/power-opt</a></p>
          <h4>Haftungsausschluss</h4>
          <p>PowerOpt wird kostenlos im Rahmen eines privaten, nicht-kommerziellen Projekts („wie besehen“ / AS IS) ohne Gewährleistung bereitgestellt. Jegliche Haftung für Schäden aus der Nutzung dieser Website oder der Software wird im gesetzlich zulässigen Umfang ausgeschlossen.</p>
          <h4>Externe Links</h4>
          <p>Diese Website verlinkt für Quellcode und Downloads auf GitHub (GitHub, Inc.). Für Inhalte und Datenschutz externer Seiten sind ausschließlich deren Betreiber verantwortlich.</p>
        `,
      },
      privacy: {
        title: "Datenschutzerklärung (CH-DSG & EU-DSGVO)",
        html: `
          <h4>1. Grundsatz der Datensparsamkeit</h4>
          <p>Diese Website verwendet <strong>keine Cookies</strong>, kein Login, keine Analyse-Tools, kein Tracking, keine Werbung und keine Drittanbieter-IP-Abfragen.</p>
          <h4>2. Lokale Spracherkennung</h4>
          <p>Die automatische Auswahl zwischen Deutsch und Englisch erfolgt zu 100 % lokal in deinem Browser anhand der Browsersprache (<code>navigator.language</code>) und Zeitzone. Beim manuellen Umschalten wird lediglich deine Sprachwahl lokal im Browser (<code>localStorage</code>) gespeichert und niemals an einen Server übertragen.</p>
          <h4>3. Hosting über Firebase Hosting</h4>
          <p>Diese statische Website wird über Firebase Hosting (Google Ireland Limited / Google LLC) bereitgestellt. Beim Aufruf können technisch notwendige Verbindungsdaten (z. B. IP-Adresse, Zeitstempel, aufgerufene Datei, Browsertyp) kurzzeitig durch den Hoster zur Auslieferung und Missbrauchsabwehr verarbeitet werden (berechtigtes Interesse gem. CH-DSG / Art. 6 Abs. 1 lit. f DSGVO).</p>
          <h4>4. Externe Downloads (GitHub)</h4>
          <p>Beim Klick auf Download- oder Repository-Links verlässt du diese Website in Richtung GitHub. Dort gelten die Datenschutzbestimmungen von GitHub.</p>
          <h4>5. Kontakt &amp; Betroffenenrechte</h4>
          <p>Wenn du uns per E-Mail (<a href="mailto:swissdev.ch@gmail.com">swissdev.ch@gmail.com</a>) kontaktierst, werden deine Angaben ausschließlich zur Bearbeitung deiner Anfrage verwendet. Du hast das Recht auf Auskunft, Berichtigung und Löschung nach CH-DSG und EU-DSGVO.</p>
        `,
      },
      license: {
        title: "PowerOpt Source-Available Personal License",
        html: `
          <h4>Erlaubte Nutzung</h4>
          <p>Du darfst den Quellcode einsehen, PowerOpt herunterladen, selbst kompilieren und <strong>ausschließlich für deinen eigenen persönlichen Gebrauch</strong> anpassen.</p>
          <h4>Einschränkungen</h4>
          <p>Ohne vorherige schriftliche Zustimmung (<a href="mailto:swissdev.ch@gmail.com">swissdev.ch@gmail.com</a>) ist es <strong>nicht erlaubt</strong>, originale oder veränderte Versionen (Quellcode oder Binaries) neu zu veröffentlichen, weiterzuverbreiten oder kommerziell zu nutzen.</p>
          <h4>Vollständiger Lizenztext</h4>
          <p>Den verbindlichen Lizenztext findest du im Repository: <a href="https://github.com/swissdev-ch/power-opt/blob/main/LICENSE" target="_blank" rel="noopener noreferrer">github.com/swissdev-ch/power-opt/blob/main/LICENSE</a></p>
        `,
      },
    },
  };

  // 100% local language detection (no external IP API calls)
  function detectLocalLang() {
    try {
      const saved = localStorage.getItem("poweropt_lang");
      if (saved === "de" || saved === "en") return saved;
    } catch {}

    const langs = navigator.languages && navigator.languages.length ? navigator.languages : [navigator.language || "en"];
    if (langs.some((l) => String(l).toLowerCase().startsWith("de"))) return "de";

    try {
      const tz = Intl.DateTimeFormat().resolvedOptions().timeZone || "";
      if (/^Europe\/(Zurich|Berlin|Vienna|Vaduz|Busingen)$/i.test(tz)) return "de";
    } catch {}
    return "en";
  }

  let currentLang = detectLocalLang();

  function applyLang(lang) {
    currentLang = lang === "de" ? "de" : "en";
    document.documentElement.lang = currentLang;
    const dict = I18N[currentLang];

    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const key = el.getAttribute("data-i18n");
      if (dict[key] !== undefined) {
        if (key === "dl_smartscreen") {
          el.innerHTML = dict[key];
        } else {
          el.textContent = dict[key];
        }
      }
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

  // Interactive PowerOpt Simulator in Hero
  const SIM_STATES = {
    eco: {
      meta: "2880 × 1800 · 60 Hz · HDR Off · Battery 78%",
      toast: "Eco Mode active.",
      telemetry: "~4.1 W · Fan Off",
    },
    entertainment: {
      meta: "2880 × 1800 · 60 Hz · HDR On · Battery 78%",
      toast: "Entertainment active.",
      telemetry: "~5.4 W · Fan Silent",
    },
    balanced: {
      meta: "2880 × 1800 · 60 Hz · HDR Off · Battery 78%",
      toast: "Balanced active.",
      telemetry: "~8.2 W · Full CPU",
    },
    performance: {
      meta: "2880 × 1800 · 120 Hz · HDR On · AC Power 100%",
      toast: "Performance active.",
      telemetry: "Max Boost · 120 Hz",
    },
    off: {
      meta: "2880 × 1800 · Windows Default · Battery 78%",
      toast: "Windows Default active.",
      telemetry: "OS Managed",
    },
  };

  const modeRows = document.querySelectorAll(".mode-row");
  const simMeta = document.getElementById("simMeta");
  const simToast = document.getElementById("simToast");
  const simTelemetry = document.getElementById("simTelemetry");

  modeRows.forEach((row) => {
    row.addEventListener("click", () => {
      const m = row.getAttribute("data-mode");
      const st = SIM_STATES[m];
      if (!st) return;
      modeRows.forEach((r) => r.classList.toggle("active", r === row));
      if (simMeta) simMeta.textContent = st.meta;
      if (simToast) simToast.textContent = st.toast;
      if (simTelemetry) simTelemetry.textContent = st.telemetry;
    });
  });

  // Scroll Reveal & Animated Benchmark Bars
  const observer = new IntersectionObserver(
    (entries) => {
      entries.forEach((entry) => {
        if (!entry.isIntersecting) return;
        const delay = Number(entry.target.getAttribute("data-delay") || 0);
        setTimeout(() => {
          entry.target.classList.add("visible");
          entry.target.querySelectorAll(".bar-fill[data-width]").forEach((bar) => {
            bar.style.width = bar.getAttribute("data-width");
          });
        }, delay);
        observer.unobserve(entry.target);
      });
    },
    { threshold: 0.12 }
  );

  document.querySelectorAll(".reveal").forEach((el) => observer.observe(el));

  // Legal Modals
  const modal = document.getElementById("legalModal");
  const modalTitle = document.getElementById("modalTitle");
  const modalBody = document.getElementById("modalBody");
  const modalClose = document.getElementById("modalClose");

  function openLegal(key) {
    const content = LEGAL[currentLang][key];
    if (!content || !modal) return;
    modalTitle.textContent = content.title;
    modalBody.innerHTML = content.html;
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
