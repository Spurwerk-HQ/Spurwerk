# Projektplan: Modulares Open-Source Modellbahn-CAD, Elektrik-Simulation & JMRI-Bridge

## 1\. Projektvision & Zielsetzung

Ziel des Projekts ist eine moderne, plattformunabhängige Open-Source-Anwendung, die die Kernstärken von **XTrackCAD** (maßstäbliche 2D-Gleisplanung und Hersteller-Bibliotheken), **LiveRail** (Echtzeit-Verkabelungs- und Stromfluss-Simulation sowie 3D-Ansicht) und **JMRI** (Hardware-Anbindung an echte DCC-Zentralen) in einer einzigen, modularen Architektur vereint.

Statt über 20 Jahre gewachsene Hardware-Treiber und Gleisbibliotheken neu zu erfinden, setzt das Projekt auf **offene Schnittstellen**:

* **Gleisbibliotheken:** Direkter Import bestehender XTrackCAD-Parameterdateien (`.xtp`).  
* **Hardware & DCC-Steuerung:** Entkoppelte Anbindung an JMRI über dessen JSON-/WebSocket-API.  
* **Eigenentwicklung (Kernwert):** Moderne 2D/3D-CAD-Engine mit integrierter, physikalisch korrekter **Elektrik- und Stromfluss-Engine**.

---

## 2\. Technologie-Entscheidung (100 % Rust)

Das gesamte Projekt wird in **100 % Rust** umgesetzt, um maximale Speichersicherheit, geringe Angriffsfläche, native Performance und eine optionale WebAssembly-Kompilierung (WASM) aus einer einzigen Codebasis zu erreichen.

### Gewählter UI- & Grafik-Stack: `egui` (`eframe`) \+ `wgpu`

* **`egui` \+ `egui_dock`:** Immediate-Mode-GUI, optimiert für dichte Engineering- und CAD-Oberflächen (Inspektoren, Ebenen, Live-Diagnose, Undo/Redo ohne komplexe UI-Synchronisation).  
* **`wgpu`:** Moderne, plattformübergreifende GPU-API (Vulkan, Metal, DirectX 12, WebGPU).  
* **`lyon`:** Vektor-Tessellierung für gestochen scharfe 2D-Gleisgeometrien (Geraden, Bögen, Klothoiden, Weichen) bei beliebigem Zoomfaktor.  
* **Schlanke 3D-Pipeline:** Direkte `wgpu`\-Render-Pipeline für die 3D-Extrusion von Gleisen, Steigungen und Trassenbrettern – ohne den Abhängigkeits-Ballast und die Breaking Changes einer kompletten Game-Engine.

---

## 3\. Modulare Systemarchitektur & Cargo-Workspace

Die Anwendung ist strikt in fünf entkoppelte Crates unterteilt. Die Kernlogik (`core-*`) bleibt vollständig frei von Grafik-, UI- und Netzwerk-Abhängigkeiten.

```
railcraft/
├── Cargo.toml                 # Workspace-Root, zentrale Dependencies & Security-Lints
├── deny.toml                  # Supply-Chain-, Lizenz- & Advisory-Regeln
├── crates/
│   ├── core-geometry/         # Gleis-Datenmodell, Splines, .xtp-Parser (no unsafe)
│   ├── core-electrical/       # Netlist-Graph, Kurzschluss- & Polaritäts-Solver (no unsafe)
│   ├── core-simulation/       # Zugphysik, Fahrbetrieb auf Splines (no unsafe)
│   ├── bridge-jmri/           # Isolierter JMRI-WebSocket-Client (TLS via rustls)
│   └── app-ui/                # eframe + egui + egui_dock + wgpu/lyon Viewport
└── fuzz/                      # cargo-fuzz Targets für .xtp- & Projekt-Parser
```

### Aufgaben der Module

1. **`core-geometry`:** Verwaltet Gleisstücke (Geraden, Bögen, Flexgleise/Klothoiden, Weichen), Anschlusspunkte (Position, Winkel, Höhe $z$), Ebenen sowie den gehärteten `.xtp`\-Importer.  
2. **`core-electrical`:** Bildet jedes Gleisstück auf einen elektrischen Graphen (`petgraph`) ab (linke/rechte Schiene, Herzstück, Isolierverbinder, Einspeisungen, Booster-Grenzen, Weichenschalter). Prüft in Echtzeit auf Kurzschlüsse, Verpolungen, stromlose Abschnitte und Kehrschleifen.  
3. **`core-simulation`:** Berechnet Zugbewegungen entlang der Gleis-Splines und koppelt direkt an `core-electrical` (stromloser Block \= Lok stoppt; Kurzschluss \= virtueller Booster schaltet ab).  
4. **`bridge-jmri`:** Kapselt die optionale bidirektionale Kommunikation mit JMRI (`/json/`) für Weichen, Rückmelder, Signale und Fahrregler.  
5. **`app-ui`:** Rendert den 2D-CAD-Editor (inkl. farblicher Polaritäts- und Fehler-Overlays), die 3D-Ansicht sowie Stücklisten-Exporte.

### Zentrale `Cargo.toml` (Basis-Konfiguration)

```toml
[workspace]
resolver = "2"
members = [
    "crates/core-geometry",
    "crates/core-electrical",
    "crates/core-simulation",
    "crates/bridge-jmri",
    "crates/app-ui",
]

[workspace.package]
edition = "2024"
license = "MIT OR Apache-2.0"

[workspace.lints.rust]
unsafe_code = "forbid"

[workspace.lints.clippy]
unwrap_used = "deny"
expect_used = "deny"
panic = "deny"

[workspace.dependencies]
# Mathematik & Graphen
glam = { version = "0.29", features = ["serde"] }
petgraph = "0.7"

# Serialisierung & Parser (kein unsafe, strenge Typisierung)
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
winnow = "0.7"
thiserror = "2.0"

# UI & Grafik (egui + wgpu + Vektor-Tessellierung)
eframe = { version = "0.31", default-features = false, features = ["wgpu", "default_fonts"] }
egui_dock = "0.16"
lyon = "1.0"

# JMRI-Bridge (reines Rust-TLS ohne OpenSSL-Abhängigkeit)
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
tokio-tungstenite = { version = "0.26", features = ["rustls-tls-webpki-roots"] }
url = "2.5"
```

&nbsp;

---

## 4\. IT-Sicherheit & Datenschutz (Security & Privacy by Design)

### Datenschutz (Zero-Data-Architektur)

* **Strict Local-First:** Keine Cloud-Pflicht, kein Benutzerkonto, keine Telemetrie, keine automatischen Update-Pings ohne explizites Opt-in.  
* **Sauberes Dateiformat:** Offene, lokal gespeicherte Projektdateien (JSON oder SQLite) ohne versteckte Metadaten (keine lokalen Dateipfade, Benutzernamen oder Rechnernamen im Export).

### Parser- & Laufzeit-Härtung

* **Kein `unsafe` in Kern-Crates:** `unsafe_code = "forbid"` sowie Verbot von `unwrap()`, `expect()` und `panic!()` im produktiven Code verhindern Abstürze durch fehlerhafte Eingabedaten.  
* **Ressourcen-Limits:** Strikte Obergrenzen für Dateigröße, Knotenanzahl und Verschachtelungstiefe beim Laden fremder `.xtp`\-Bibliotheken und Projektdateien (Schutz vor Denial-of-Service / Memory Exhaustion).  
* **Kontinuierliches Fuzzing:** Automatisierte Fuzz-Tests (`cargo-fuzz`) gegen den `winnow`\-basierten `.xtp`\-Parser und den Projekt-Deserializer in der CI-Pipeline.

### Absicherung der JMRI-Hardware-Bridge

* **Localhost-Only by Default:** Standardmäßig verbindet sich `bridge-jmri` ausschließlich gegen `127.0.0.1`.  
* **Netzwerk-Betrieb (Homelab / Raspberry Pi):** Verbindungen über das lokale Netzwerk erfordern zwingend **TLS 1.3** (reines Rust via `rustls`, ohne OpenSSL) über einen Reverse Proxy (z. B. Caddy/Nginx), ergänzt durch **mTLS (Client-Zertifikate)** oder Bearer-Token sowie strikte Netzwerksegmentierung (separates Modellbahn-/IoT-VLAN).

### Supply-Chain-Sicherheit & Zukunftssicherheit

* **Dependency-Hygiene:** Automatisierte Prüfung auf bekannte Schwachstellen (RustSec) und Lizenzkonformität über `cargo-deny` bei jedem Build.  
* **Transparenz & Integrität:** Automatische Generierung einer **SBOM** (CycloneDX via `cargo-cyclonedx`), Reproducible Builds und kryptografisch signierte Releases (Sigstore/Cosign).  
* **Sandboxing für zukünftige Automatisierung:** Spätere Benutzer-Skripte (z. B. für Fahrstraßen-Logik) werden ausschließlich in einer isolierten **WebAssembly-Sandbox** ohne Dateisystem- oder Netzwerkzugriff ausgeführt.

---

## 5\. Umsetzungsplan (5 Phasen)

### Phase 1: Fundament, Datenmodell & `.xtp`\-Importer

* **Ziel:** Lauffähiger, getesteter Kern ohne UI, der echte Hersteller-Gleise sicher einlesen und validieren kann.  
* **Lieferobjekte:**  
  * Cargo-Workspace-Setup inkl. CI-Pipeline (`clippy`, Unit-Tests, `cargo-deny`, `cargo-cyclonedx`).  
  * Rust-Datenmodell für Gleisgeometrie und elektrische Kontakte (`core-geometry`).  
  * Gehärteter `.xtp`\-Parser mit `winnow` inkl. `cargo-fuzz`\-Target und erster Test-Bibliothek (H0 oder N).

### Phase 2: Elektrik-Solver (Der LiveRail-Kern)

* **Ziel:** Vollständige, echtzeitfähige Stromfluss- und Kurzschluss-Simulation.  
* **Lieferobjekte:**  
  * Graph-Modell (`petgraph`) für Schienen, Weichen (inkl. Herzstückpolarisierung), Kreuzungen, Isolierverbinder, Einspeisungen und Booster.  
  * Echtzeit-Solver für Polarität (DCC A/B bzw. DC \+/-), stromlose Blöcke, Kurzschlüsse und Kehrschleifen.  
  * Umfangreiche Test-Suite mit typischen Modellbahn-Schaltfehlern.

### Phase 3: 2D-CAD-Editor mit Live-Elektrik-Overlay

* **Ziel:** Produktiv nutzbares Planungs- und Prüfwerkzeug.  
* **Lieferobjekte:**  
  * `eframe` \+ `egui_dock` Benutzeroberfläche mit `wgpu`/`lyon`\-2D-Viewport (Zoom, Pan, Snapping an Gleis-Endpunkten, Flexgleis-Werkzeug, Ebenen).  
  * Echtzeit-Einfärbung der Schienen nach Polarität, stromlosen Abschnitten und Kurzschluss-Markierung.  
  * Stücklisten-Export (CSV/JSON) für Gleise, Verbinder und Einspeisungen.

### Phase 4: 2D-Fahrbetrieb & JMRI-Bridge

* **Ziel:** Virtueller Fahrtest und Kopplung an echte DCC-Hardware.  
* **Lieferobjekte:**  
  * Zugphysik auf Gleis-Splines (`core-simulation`), gekoppelt an die Elektrik-Engine.  
  * Abgesicherter WebSocket-Client (`bridge-jmri`) zur Synchronisation von Weichen, Rückmeldern und Fahrreglern mit JMRI.

### Phase 5: 3D-Ansicht, Gelände & Release

* **Ziel:** Räumliche Kontrolle von Steigungen, Durchfahrtshöhen und Unterbau.  
* **Lieferobjekte:**  
  * Schlanke `wgpu`\-3D-Pipeline für extrudierte Gleise ($z$\-Höhenprofile), Trassenbretter und Lichtraumprofil-Prüfung.  
  * Signierte Release-Pakete für Windows, Linux und macOS (inkl. SBOM).

---

## 6\. Lokales Setup & Quality Gates

Einmalige Installation der Sicherheits- und Audit-Werkzeuge für die lokale Entwicklung:

```sh
cargo install cargo-deny cargo-fuzz cargo-cyclonedx
cargo deny init
```

Standard-Prüfungen vor jedem Commit:

```sh
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
```

&nbsp;