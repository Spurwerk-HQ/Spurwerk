# Web interface technology for the server variant and the web control panel (O-48)

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/25; kept on a research branch, never merged. Last reviewed: 2026-12-08.

## Question

How can the web control panel and the web interface of the server variant be built while our own code is Rust
only: egui compiled to WebAssembly (and its accessibility in the browser), Rust HTML frameworks (for example
Leptos or Dioxus) or server-rendered HTML; which crate builds and serves each, and how does each meet the design
system, R-UI-23, R-UI-24 and `l10n`?

## Answer

- **egui/eframe on `wasm32` (0.38.0, MIT OR Apache-2.0) reaches no screen reader in the browser today.**
  - eframe draws the whole UI into one `<canvas>`, with a hidden `<input>` for IME and the phone keyboard.
  - On the web it drops egui's AccessKit output: the code reads `accesskit_update: _, // not currently implemented`.
  - AccessKit 0.25.2 has no web adapter. Its README lists "web" only under "Planned adapters".
  - What egui offers instead is the default feature `web_screen_reader`. It is an "experimental" built-in reader
    that speaks text through the browser's speech synthesis and has to be switched on in code.
  - The browser shows no names, roles or states to NVDA, VoiceOver or TalkBack. WCAG 2.2 4.1.2, 1.3.1 and 4.1.3
    cannot be met this way (inference).
  - Built with Trunk 0.22.2 or `wasm-bindgen-cli` 0.2.130, served as static files by any Rust HTTP server.
- **The Rust DOM frameworks render real HTML,** so the browser's own accessibility mapping (HTML-AAM, WAI-ARIA 1.2)
  applies.
  - **Leptos 0.8.23** (MIT) is the most complete for a server: SSR with hydration, streaming, and an `islands`
    feature that sends WebAssembly only for the interactive parts. It integrates with axum (`leptos_axum`
    0.8.10) and builds with `cargo-leptos` 0.3.13.
  - **Dioxus 0.7.10** (MIT OR Apache-2.0) has web, fullstack (axum-based SSR and hydration) and liveview (the UI
    runs on the server over a WebSocket). It builds with `dx` (`dioxus-cli` 0.7.11). Its web renderer applies
    DOM edits through its own JavaScript interpreter crate.
  - **Yew 0.23.0** calls its SSR "currently experimental". **Sycamore 0.9.4** is small, with 0.10 in beta.
  - None needs Node or npm to build. Node appears only for optional Playwright end-to-end tests (inference from
    the docs read).
- **Server-rendered HTML from Rust** needs no WebAssembly at all.
  - Server: axum 0.8.9 (MIT, Server-Sent Events built in, WebSocket behind the `ws` feature) or actix-web 4.22.0
    (MIT OR Apache-2.0).
  - Templates: maud 0.27.0 (markup inside `.rs` files), askama 0.16.1 (compile-time Jinja-like files) or
    minijinja 3.1.0 (Apache-2.0, run-time templates).
  - A throttle with instant reactions and live occupancy needs a script in the browser (inference). That is
    either a third-party library such as htmx 4.0.2 (0BSD, "~16k min.gz'd") or a small module of our own in
    Rust compiled to WebAssembly. Whether htmx's JavaScript is compatible with "our own code is Rust only" is a
    question for @greluc (inference).
- **Design tokens (ADR-0010):**
  - With egui the `theme` crate maps tokens onto egui's style, as on the desktop.
  - With HTML, `theme` could write the resolved tokens as CSS custom properties, served as one stylesheet
    (inference).
  - The browser reports `prefers-color-scheme`, `prefers-contrast`, `prefers-reduced-motion` and `forced-colors`
    (Media Queries 5). eframe 0.38.0 reads only `prefers-color-scheme`.
- **`l10n` (ADR-0006):**
  - On the server, `l10n` runs natively. 04 §8 already puts it in the `headless` set "for the texts of the web
    interface".
  - In a WebAssembly client, `fluent-bundle` 0.16.0 parses `.ftl` text at run time. Its dependencies are plain
    Rust, so `server-web` could serve the packs to the client (inference).
- **Native code in the build chain.**
  - `wasm-opt` (Binaryen, C++, Apache-2.0, `version_134`) is optional for every WebAssembly path.
  - Trunk, `cargo-leptos` and `dx` download it and `wasm-bindgen` as prebuilt binaries unless offline mode or a
    `no_downloads` / `no-downloads` feature is used.
  - Server-rendered HTML has no WebAssembly build chain.

| Approach | Builds | Serves | Browser receives | Screen reader | Tokens | `l10n` | Node |
|---|---|---|---|---|---|---|---|
| egui/eframe 0.38.0 on `wasm32` | Trunk 0.22.2 or `wasm-bindgen-cli` 0.2.130 (+ optional `wasm-opt`) | any server (static files) | canvas, generated JS glue, `.wasm` (5.9–8.3 MiB for egui's demo in 2025-04) | no tree; speech synthesis only | `theme` → egui style | `l10n` in the client, packs from the server (inference) | no |
| Leptos 0.8.23 SSR + hydration or islands | `cargo-leptos` 0.3.13 | axum via `leptos_axum` 0.8.10 (or actix) | HTML, CSS, JS glue, `.wasm` (islands: interactive parts only) | browser tree from HTML and ARIA | CSS custom properties from `theme` (inference) | server: `l10n`; client: `fluent-bundle` | no (Playwright optional) |
| Dioxus 0.7.10 web, fullstack or liveview | `dx` 0.7.11 | axum (fullstack, liveview) | HTML, JS interpreter, `.wasm` (liveview: no `.wasm`) | browser tree | as Leptos (inference) | `dioxus-i18n` 0.6.0 (Fluent) or `l10n` | no |
| Server-rendered HTML | `cargo` only | axum 0.8.9 or actix-web 4.22.0 | HTML and CSS; live parts need a script | browser tree | as Leptos (inference) | `l10n` on the server | no |

## Findings

### 1. What the plan asks of the web interface

- The plan already has:
  - R-CTL-13: a web control panel for phones and tablets, priority C.
  - R-NF-9 and R-NF-12: the headless server variant, used through the network services of `server`.
  - ADR-0014 rule 4: the server variant is the `headless` build of `app`.
  - 04 §3.5: a crate `server-web` whose "technology is O-48".
  - 04 §8: puts `l10n` into the `headless` set "for the texts of the web interface".
- ADR-0014 rule 7 and 04 §8 make the stop control "on every page of the web interface" an emergency-stop input.
  Track power waits until one such input is enabled.
- O-48 states the choice as "egui built for WebAssembly, or HTML and JavaScript, which the rule 'Our own code is
  Rust only' in `AGENTS.md` does not allow" (`docs/open-points.md`, read 2026-12-08).

### 2. Standards that apply to a page in a browser

- **WCAG 2.2** (W3C Recommendation, 2024-12-12) is written for web content. These criteria bear on the choice:
  - 1.3.1 Info and Relationships (A): structure "can be programmatically determined".
  - 1.4.4 Resize Text (AA): text resized up to 200 %.
  - 1.4.10 Reflow (AA).
  - 1.4.12 Text Spacing (AA).
  - 2.1.1 Keyboard (A).
  - 2.4.7 Focus Visible (AA).
  - 2.5.8 Target Size (Minimum) (AA): 24 by 24 CSS pixels.
  - 3.1.1 Language of Page (A).
  - 4.1.2 Name, Role, Value (A).
  - 4.1.3 Status Messages (AA): status messages "can be programmatically determined … without receiving focus"
  - Source: w3.org/TR/WCAG22, read 2026-12-08.
- **EN 301 549 V4.1.1** (2026-09) puts WCAG into three clauses: 9 for the web, 10 for documents and 11 for non-web
  software. Earlier research read the Foreword: it "aligns clauses 9, 10 and 11 with WCAG 2.2". A Deque post of
  2026-09-08 calls WCAG 2.2 AA "the baseline for web, documents, and software" (secondary). The title of clause
  9 was not read in the standard itself (see "Not reached").
- The **HTML Standard** (Living Standard, last updated 2026-12-08), canvas element:
  - "Authors should not use the canvas element in a document when a more suitable element is available."
  - The canvas's contents are its "fallback content". Authors "must also provide content that … conveys
    essentially the same function or purpose".
- **HTML-AAM** (W3C Working Draft, 2026-12-04) "defines how user agents map HTML elements and attributes to
  platform" accessibility APIs. **WAI-ARIA 1.2** (Recommendation, 2023-06-06) defines live regions and the `alert`
  role, which can carry the announcements of R-UI-24.
- The **WAI-ARIA Graphics Module** (Recommendation, 2018-10-02) defines `graphics-document`, `graphics-object`
  and `graphics-symbol` for graphics such as an SVG panel diagram.
- **Media Queries Level 5** (Working Draft, 2026-02-19), §12, defines four user-preference features:
  - `prefers-reduced-motion`;
  - `prefers-contrast`;
  - `forced-colors`;
  - `prefers-color-scheme`.
- **CSS Custom Properties Level 1** (Candidate Recommendation Snapshot, 2022-06-16) adds "cascading variables …
  accepted by all CSS properties".
- **CSP Level 3** (Working Draft, 2026-12-08), §4.5.1:
  - Under an enforced `script-src` without `'unsafe-eval'` or `'wasm-unsafe-eval'`, WebAssembly compilation
    throws a `WebAssembly.CompileError`.
  - So every WebAssembly approach needs `'wasm-unsafe-eval'` in its policy (inference).

### 3. egui and eframe on `wasm32`

- **Versions:** `egui`, `eframe`, `egui-wgpu` and `egui_glow` 0.38.0, released 2026-12-01, MIT OR Apache-2.0,
  `rust_version` 1.95 (crates.io API).
  - The `docs.rs` metadata of eframe builds docs for `x86_64-unknown-linux-gnu` and `wasm32-unknown-unknown`.
- **Rendering:** the README says the demo "works in any browser with Wasm and WebGL support". Per eframe's
  `Cargo.toml`:
  - eframe "will prefer WebGPU over WebGL" and can switch to the `glow` renderer.
  - Switching to `glow` "can significantly reduce your binary size (including the .wasm of a web app)".
- **Default features of eframe 0.38.0:**
  - `accesskit`, `clipboard`, `default_fonts`, `links`, `system_fonts`, `wayland`, `web_screen_reader`, `wgpu`,
    `winit/default` and `x11`.
  - `accesskit` routes through `egui-winit`, which is a dependency only for targets other than `wasm32`.
  - `web_screen_reader` pulls in `web-sys` `SpeechSynthesis` and `SpeechSynthesisUtterance`. Its doc comment:
    "requires `ctx.options_mut(|o| o.screen_reader = true);` on web. For other platforms, use the `accesskit`
    feature instead".
- **Accessibility on the web:**
  - `src/web/app_runner.rs` ignores AccessKit output with `accesskit_update: _, // not currently implemented`.
    When the option is on, it calls `screen_reader::speak(&platform_output.events_description())`.
  - `speak` cancels the previous utterance and speaks the text through `window.speechSynthesis`.
  - The README (0.38.0): "For platforms that AccessKit doesn't yet support, including web, there is an
    experimental built-in screen reader".
  - The guide `docs/accessibility.md` says AccessKit is on by default "on native platforms where an adapter is
    available".
  - Nothing reaches the browser's accessibility tree. A user's own screen reader sees one canvas (inference).
- **Text input:** `src/web/text_agent.rs` describes "a hidden `<input>` element used to capture IME and mobile
  keyboard input events". It is transparent and 1 px wide, sits over the canvas and has `font-size` 16 px "to
  prevent auto-zoom on mobile browsers". The file has workarounds for Android Gboard and iOS Korean input.
- **Operating-system preferences:** eframe's web module calls `match_media` only for `prefers-color-scheme`. No
  use of `prefers-reduced-motion`, `prefers-contrast` or `forced-colors` was found in `src/web` at 0.38.0.
- **Other 0.38.0 notes:**
  - The changelog adds `egui::EmbeddedView` "for easier integration of OS widgets". On the web, its runner keeps
    DOM views next to the canvas (`src/web/embedded_views.rs`).
  - The issue tracker has an open issue "accessibility: expose live regions", which also concerns the desktop.
- **Size** (egui issue 5889, 2025-04-08, not re-measured):
  - The egui demo built for the web in release was 5.9 MiB with `glow` and 8.3 MiB with `wgpu`.
  - The issue blames `naga`, which wgpu ships to translate WGSL to GLSL for WebGL.
- **What a canvas UI struggles with under WCAG 2.2** (inference, from §2 and the code above):
  - 4.1.2, 1.3.1 and 4.1.3: no names, roles, states or live regions without a tree in the DOM.
  - 3.1.1: no `lang` on content drawn as pixels.
  - 1.4.12: user stylesheets cannot change spacing on a canvas.
  - Browser find-in-page and the browser's text selection do not see the text.
  - 2.1.1, 2.4.7 and 2.5.8 depend on egui's own focus and sizes.
  - The deviation from the HTML Standard's canvas guidance would need the fallback content written by hand.

### 4. AccessKit and the web

- `accesskit` 0.25.2 (2026-10-25) and `accesskit_consumer` 0.39.3 (2026-12-06), MIT OR Apache-2.0.
- Its `adapters` folder holds `android`, `atspi-common`, `ios`, `macos`, `unix`, `windows` and `winit`.
- The README's "Planned adapters" names "web (for applications that render their own UI elements to a
  canvas)". There is no crate `accesskit_web` on crates.io (HTTP 404), and searches of the repository's issues
  and PRs for a web adapter found none. Read 2026-12-08.

### 5. Build and serve tools for WebAssembly

- **Trunk 0.22.2** (2026-11-18, `MIT/Apache-2.0`, `rust_version` 1.96.1; trunk-rs organisation):
  - The guide at tag v0.22.2: "Trunk can locate and, when necessary, download the external tools". With
    offline mode "a missing or mismatched tool produces an error instead of a download".
  - The `[tools]` defaults: `sass` 1.104.1, `wasm_bindgen` 0.2.128 (it prefers the version in `Cargo.lock`),
    `wasm_opt` `version_131` and `tailwindcss` 4.3.3.
  - The pre-requisites are Rust and the `wasm32-unknown-unknown` target; Node is not mentioned.
  - The guide names a built-in update check, controlled by `TRUNK_SKIP_VERSION_CHECK`.
  - egui's own template builds for the web with `cargo install --locked trunk` and `trunk build --release`.
- **wasm-bindgen and `wasm-bindgen-cli` 0.2.130** (2026-10-30, MIT OR Apache-2.0) now live in the wasm-bindgen
  organisation.
  - The Rust blog announced on 2025-07-21 that the rustwasm organisation would be archived in September 2025 and
    wasm-bindgen moved "to a new wasm-bindgen organization".
  - wasm-bindgen's `web` target "can natively be included on a web page" without a bundler. Every WebAssembly
    approach ships this generated JavaScript glue next to the `.wasm` (inference).
- **wasm-pack 0.15.1** (2026-10-30, MIT OR Apache-2.0) is maintained in the wasm-bindgen organisation (not
  archived, last push 2026-12-03). The blog post had listed it among the repositories to archive or transfer.
- **Binaryen** (WebAssembly organisation, Apache-2.0):
  - The latest release is `version_134` (2026-12-03). GitHub counts about 9 MB of C++ in it.
  - The crate `wasm-opt` 0.133.0 builds Binaryen from source through `wasm-opt-sys` (`cc`, `cxx`, `cxx-build`).
  - `wasm-opt` is an optional size step in every WebAssembly approach (inference).

### 6. Leptos

- **Versions:**
  - `leptos` 0.8.23 (2026-10-31, MIT, `rust_version` 1.88); 0.9.0-rc2 is a pre-release.
  - `leptos_axum` 0.8.10 (2026-06-25).
  - `cargo-leptos` 0.3.13 (2026-11-30, MIT).
  - The leptos-rs organisation repository had its last commit on 2026-12-07.
- **Features:** `csr`, `hydrate`, `ssr`, `islands`, `islands-router` and `nonce`, among others (crates.io).
  - The README calls Leptos full-stack: "client-side rendering", "server-side rendering" and "server-side
    rendering with hydration", with out-of-order and in-order HTML streaming and server functions.
- **Rendering modes** (Leptos book):
  - Out-of-order streaming is the default.
  - `PartiallyBlocked` renders blocking resources into the first HTML.
  - In islands mode, "only code for what's inside this `<leptos-island>` is compiled to WASM", and "the app is
    now plain HTML by default".
- **`cargo-leptos` 0.3.13:**
  - It compiles SCSS with dart-sass, runs wasm-bindgen and optimises "with *wasm-opt* from Binaryen". It
    downloads Binaryen release archives and a matching `wasm-bindgen-cli` itself.
  - The `no_downloads` feature stops downloads. Installing it may need `openssl-sys`.
  - `end2end-cmd` is typically `npx playwright test`; this is the only Node use found.
- **Size:** the Leptos book gives no app sizes. It says compression shrinks WebAssembly to "less than 50%" and
  offers code splitting (`--split`, `#[lazy]`, `#[lazy_route]`).

### 7. Dioxus

- **Versions:**
  - `dioxus`, `dioxus-web`, `dioxus-fullstack` and `dioxus-liveview` 0.7.10 (2026-07-30 for `dioxus`; MIT OR
    Apache-2.0, `rust_version` 1.83.0).
  - `dioxus-cli` 0.7.11 (2026-11-27).
  - 0.8.0-alpha.4 is a pre-release.
  - The DioxusLabs organisation repository had its last commit on 2026-12-08.
- **Web renderer:** `dioxus-web` ("Web-sys renderer") depends on `dioxus-interpreter-js` ("JS Interpreter for
  Dioxus").
- **Fullstack** (Dioxus docs 0.7):
  - It "deeply integrates with the popular Axum framework".
  - It sends "a fully-formed HTML document to the client" and hydrates it.
  - It has server functions and streaming over WebSockets and SSE.
- **Liveview:** `dioxus-liveview` runs the VirtualDom on the server "over a WebSocket connection". Its
  `interpreter_glue` script "gets injected into your app", and Axum is the only integration listed.
- **`dx`:** at tag v0.7.11, `dx doctor` reports "Web: wasm-bindgen, wasm-opt, and TailwindCSS are downloaded
  automatically". `wasm_opt.rs` pins Binaryen 129 and downloads release archives. A `no-downloads` feature exists.
  The getting-started guide names no Node prerequisite.

### 8. Yew and Sycamore

- **Yew 0.23.0** (2026-03-10, MIT OR Apache-2.0, `rust_version` 1.84.0; last commit 2026-11-22):
  - Features `csr`, `ssr` and `hydration`.
  - Its docs recommend Trunk and name no Node. They say "Server-side rendering is currently experimental".
  - Hydration needs the client's virtual DOM to "exactly match" the server output.
- **Sycamore 0.9.4** (2026-10-06, MIT, `rust_version` 1.94; 0.10.0-beta.1 is a pre-release):
  - It has the features `web` and `hydrate`, and `render_to_string` for SSR.
  - Its repository is smaller than the others (25 open issues and PRs; last commit 2026-12-01).

### 9. Server-rendered HTML from Rust

- **axum 0.8.9** (2026-04-14, MIT, tokio-rs organisation):
  - `axum::response::sse` provides "Server-Sent Events (SSE) responses".
  - WebSocket is the non-default `ws` feature, built on `tokio-tungstenite` ^0.29.0.
  - axum states "Runtime and transport layer independence is not a goal".
- **actix-web 4.22.0** (released 2026-12-08, MIT OR Apache-2.0, actix organisation) runs on `actix-rt` and
  `actix-server` over tokio.
- **Templates:**
  - `maud` 0.27.0 (2025-02-02, MIT OR Apache-2.0): "Compile-time HTML templates", written in Rust source, with
    `axum` and `actix-web` features. Its repository is maintained (last commit 2026-11-14).
  - `askama` 0.16.1 (2026-09-04, MIT OR Apache-2.0, askama-rs organisation): "Type-safe, compiled Jinja-like
    templates".
  - `minijinja` 3.1.0 (2026-11-07, Apache-2.0): run-time templates.
  - `hypertext` 0.12.1 (MIT) is a further compile-time option.
- **Static files:** `tower-http` 0.7.1 (MIT) serves them for axum; axum's optional `tower-http` requirement is
  ^0.6.8.
- **Live updates without our own JavaScript** need one of these (inference):
  - a third-party library: htmx 4.0.2 (2026-11-18, Zero-Clause BSD; the site says "small (~16k min.gz'd)" and
    "dependency-free", with "WebSockets and Server Sent Events directly in HTML"), or Datastar (MIT, Rust SDK
    `datastar` 0.4.3);
  - a small client of our own in Rust compiled to WebAssembly (`web-sys` 0.3.107);
  - Leptos islands, which is the same idea with a framework.
- Without any script, a page cannot keep an `EventSource` or WebSocket open (inference).

### 10. Design system and tokens (ADR-0010, R-UI-14, R-UI-23)

- **egui on the web:** `ui-kit` and `theme` would map tokens onto egui's style, as on the desktop. One component
  library would serve both (inference).
- **HTML approaches** (inference):
  - `theme` writes the resolved tokens as CSS custom properties, one stylesheet per theme. Switching a theme
    swaps the stylesheet.
  - The contrast checks of ADR-0010 rule 7 stay in `theme`.
  - The design system's components need an HTML form with their keyboard and ARIA behaviour. That is a second
    implementation of each component next to `ui-kit`.
- **`xtask` literal check:** ADR-0010 rule 1 rejects colour, size and font literals outside `theme`. For HTML,
  that check would have to cover CSS and templates too (inference).

### 11. `l10n` and Fluent (ADR-0006, R-L10N-1)

- `fluent-bundle` 0.16.0 (Apache-2.0 OR MIT) creates a `FluentResource` from a `String` at run time
  (`FluentResource::try_new`, `add_resource`). Its dependencies are plain Rust crates: `fluent-langneg`,
  `fluent-syntax`, `intl-memoizer`, `intl_pluralrules`, `rustc-hash`, `self_cell`, `smallvec`, `unic-langid`.
- **Framework crates:**
  - `leptos-fluent` 0.3.1 (MIT, 2025-12-29) uses `fluent-templates`, sets the language from `Accept-Language` in
    SSR, and depends on `leptos` ">=0.7, <0.9".
  - `dioxus-i18n` 0.6.0 (MIT) is "based on Fluent Project".
  - `leptos_i18n` 0.6.4 uses ICU4X crates, not Fluent.
  - Whether these load packs from the data root at run time (ADR-0006 rule 3) was not established.
- **Server-rendered pages** use `l10n` unchanged and can set `<html lang>` for 3.1.1 (inference). The browser
  shapes the text, so right-to-left and complex scripts do not depend on egui's text layout (O-28) (inference).

### 12. Phones: size and start-up

- egui's demo was 5.9 to 8.3 MiB uncompressed in 2025-04 (§3).
- No primary figures were found for Leptos or Dioxus apps. Leptos claims "smaller WASM binary sizes" for itself.
- Server-rendered HTML downloads no WebAssembly (inference).
- On a LAN served by a single-board computer, a few MiB is a one-off load per browser cache, but parse and
  compile time on a low-end phone was not measured (inference; see "Not reached").

### 13. Fit with `server`, pairing and the emergency stop (inference)

- 04 §3.5 says each `server` listener recognises a client's stop message "on its own thread before any parsing
  queue or rate limit".
- axum and actix-web parse HTTP in hyper or actix-http on the shared tokio runtime.
- So the stop control on a web page (ADR-0014 rule 7) needs its own design under ADR-0011 with any of these
  servers, for example a dedicated WebSocket listener (inference).
- Pairing (R-SEC-5) for browsers needs a token or cookie scheme. No framework above supplies it (inference).

## Differences from the plan

| Plan (document, section) | Source says | Effect |
|---|---|---|
| `docs/open-points.md` O-48: the options are "egui built for WebAssembly, or HTML and JavaScript" | Leptos, Dioxus and Yew render HTML from Rust code; maud and askama produce HTML from Rust. JavaScript then comes only as generated wasm-bindgen glue, a framework's interpreter (Dioxus) or a third-party library (htmx) | The options are wider than two. @greluc decides whether HTML and CSS templates and generated or third-party JavaScript count as "our own code" (inference) |
| 03 R-UI-24, O-36, ADR-0012 rule 3: default target WCAG 2.2 AA "as applied to software by … WCAG2ICT" and clause 11 "Non-web software" | A page in a browser is web content: WCAG 2.2 applies directly, and EN 301 549 puts the web in clause 9 (earlier research; secondary) | `server-web` needs its own line in the conformance target (inference) |
| 03 R-UI-4, ADR-0012 rule 5, 04 §7.8: AccessKit is the accessibility layer | AccessKit has no web adapter, only a planned one; eframe 0.38.0 ignores `accesskit_update` on the web, and its web "screen reader" is speech synthesis | egui on the web cannot meet R-UI-4 or R-UI-24 through AccessKit today. HTML approaches rely on the browser's mapping instead |
| 03 R-UI-26, R-UI-10, O-34: follow the OS's light or dark, high-contrast, reduced-motion and text-scaling settings | Browsers expose `prefers-color-scheme`, `prefers-contrast`, `prefers-reduced-motion` and `forced-colors` (MQ5 WD); eframe 0.38.0 web reads only `prefers-color-scheme` | With egui on the web, three of the four settings are not followed |
| 04 §10 UI row: eframe defaults "`wgpu`, `wayland`, `x11`, `accesskit`, `clipboard`, `default_fonts`" | eframe 0.38.0 defaults also include `links`, `system_fonts`, `web_screen_reader` and `winit/default` | The explicit list is incomplete for 0.38.0 |
| 04 §10: WebSocket `tokio-tungstenite` 0.30.0; "HTTP and WebSocket server: chosen … in M0" | axum 0.8.9's `ws` feature requires `tokio-tungstenite` ^0.29.0 | axum with `ws` next to the JMRI backend would build two `tokio-tungstenite` versions (inference) |
| 04 §3.1, §12, O-8: layers 0–2 compile for `wasm32-unknown-unknown` | `theme` and `l10n` are layer 3 (§3.5), yet a WebAssembly client (egui or a DOM framework) would use them | CI's `wasm32` build would have to cover them, or their pure parts split out (inference) |
| `AGENTS.md` "Supply chain", O-12 (minimal tool set), 04 §11 (native-code register) | Trunk, `cargo-leptos` and `dx` download `wasm-bindgen-cli` and Binaryen's C++ `wasm-opt` as prebuilt binaries by default; offline or `no_downloads` switches exist | Any WebAssembly path adds build tools outside O-12. `wasm-opt` is native code, needing approval and a row, or it is left out (inference) |
| 04 §3.5 `server`: the stop message is recognised on the listener's own thread before any parsing queue | axum and actix-web parse HTTP on the shared tokio runtime | The web page's stop control needs a dedicated design under ADR-0011 (inference) |
| ADR-0006 Consequences, O-28: right-to-left and complex scripts depend on egui's text layout | In an HTML page the browser shapes the text | O-28 then applies only to the egui path (inference) |

## Not reached or uncertain

- **trunkrs.dev** answered 403. The guide was read from the trunk-rs repository at tag v0.22.2 instead.
- **EN 301 549 clause 9:**
  - The title and wording of clause 9 in V4.1.1 were not read in the standard. The ETSI PDF was not opened:
    https://www.etsi.org/deliver/etsi_en/301500_301599/301549/04.01.01_60/en_301549v040101p.pdf
  - accessible.canada.ca answered 403.
  - Whether V4.1.1 was cited in the Official Journal around 2026-11-30 was not checked.
- **Sizes and start-up** were not measured.
  - egui's figures come from a 2025-04 issue.
  - A HEAD request to egui.rs's demo `.wasm` returned no `Content-Length`.
  - No primary size figures were found for Leptos or Dioxus apps.
  - Phone parse and start-up time is unknown.
- **No approach was built or tested with a screen reader;** nothing was installed or run.
- **Fluent on `wasm32`:** that `fluent-bundle` compiles there is inferred from its plain-Rust dependencies and
  from `dioxus-i18n` and `leptos-fluent`, not built. Whether `leptos-fluent` embeds translations at build time
  was not confirmed.
- **Text scaling:** how eframe on the web reacts to browser zoom and text-size settings (1.4.4) was not verified.
- **`EmbeddedView`:** whether eframe's DOM views could carry an accessible alternative was not examined.
- **htmx:** whether its SSE and WebSocket support is core or an extension in 4.x was not confirmed. The home page
  still loads 2.0.11 in its quick start.
- **Native code in the server trees:** the trees of axum and actix-web (system bindings, the TLS provider of
  O-14) were not walked.
- **Default-branch searches:** the code searches ran on default branches. The findings used were re-read at tags:
  eframe 0.38.0 and Dioxus v0.7.11.

## Sources

- crates.io API, `https://crates.io/api/v1/crates/<name>` and `/<version>`, `/<version>/dependencies`. These gave
  versions, dates, licences, `rust_version`, features and dependencies. Read 2026-12-08 for:
  - egui, eframe, egui-wgpu, egui_glow, accesskit, accesskit_consumer, accesskit_web (404);
  - trunk, wasm-bindgen, wasm-bindgen-cli, wasm-pack, wasm-opt, wasm-opt-sys;
  - leptos, leptos_axum, leptos_meta, leptos_router, cargo-leptos;
  - dioxus, dioxus-web, dioxus-fullstack, dioxus-liveview, dioxus-cli, dioxus-interpreter-js;
  - yew, yew-router, sycamore;
  - axum, actix-web, maud, askama, minijinja, hypertext, tower-http, hyper, tokio, tokio-tungstenite;
  - fluent-bundle, fluent, leptos-fluent, leptos_i18n, dioxus-i18n, datastar, web-sys, js-sys.
- https://docs.rs/crate/egui/0.38.0 — README: accessibility section, the "experimental built-in screen reader"
  on the web; released 2026-12-01.
- https://docs.rs/crate/eframe/0.38.0/source/Cargo.toml — default features, `web_screen_reader`, web-only
  dependencies, renderer notes.
- https://docs.rs/crate/eframe/0.38.0/source/src/web/app_runner.rs — `accesskit_update` "not currently
  implemented"; the `speak` call.
- https://docs.rs/crate/eframe/0.38.0/source/src/web/screen_reader.rs — speech synthesis.
- https://docs.rs/crate/eframe/0.38.0/source/src/web/text_agent.rs — the hidden `<input>` for IME and the phone
  keyboard.
- https://docs.rs/crate/eframe/0.38.0/source/src/web/mod.rs — only `prefers-color-scheme` read.
- https://docs.rs/crate/eframe/0.38.0/source/src/web/embedded_views.rs — DOM views next to the canvas.
- The egui repository (under a personal account, named in words), all read 2026-12-08:
  - `docs/accessibility.md` and `crates/eframe/CHANGELOG.md` at tag 0.38.0;
  - issue 5889: wasm sizes, 2025-04-08;
  - the open issue "accessibility: expose live regions";
  - the README of egui's eframe template: Trunk commands.
- https://github.com/AccessKit/accesskit — README "Planned adapters: web", the `adapters` folder, issue and PR
  search; read 2026-12-08.
- https://github.com/trunk-rs/trunk — `guide/src/configuration/index.md` and `getting-started/pre-reqs.md` at
  v0.22.2: tool downloads, defaults, offline mode, update check. Releases v0.22.2 (2026-11-18).
- https://blog.rust-lang.org/inside-rust/2025/07/21/sunsetting-the-rustwasm-github-org — the rustwasm archival
  and the wasm-bindgen move.
- https://github.com/wasm-bindgen/wasm-pack and https://github.com/wasm-bindgen/wasm-bindgen — releases and
  activity (2026-12-08).
- https://wasm-bindgen.github.io/wasm-bindgen/reference/deployment.html — the targets; `web` works without a
  bundler.
- https://github.com/WebAssembly/binaryen — licence, languages, release `version_134` (2026-12-03).
- https://github.com/leptos-rs/leptos — README (rendering modes, server functions), tags up to v0.9.0-rc2.
- https://github.com/leptos-rs/cargo-leptos — README and `Cargo.toml` at v0.3.13: dart-sass, wasm-opt,
  `no_downloads`, Playwright, `openssl-sys`. Code search: the Binaryen download URLs.
- https://book.leptos.dev/ssr/23_ssr_modes.html, https://book.leptos.dev/islands.html,
  https://book.leptos.dev/deployment/binary_size.html — the modes, islands and size advice; undated.
- https://dioxuslabs.com/learn/0.7/getting_started/ and https://dioxuslabs.com/learn/0.7/essentials/fullstack/
  — the CLI, prerequisites, fullstack on axum; undated.
- https://github.com/DioxusLabs/dioxus — `packages/cli/Cargo.toml`, `src/cli/doctor.rs` and `src/wasm_opt.rs`
  at v0.7.11.
- https://docs.rs/dioxus-liveview/0.7.10/dioxus_liveview/ — liveview over a WebSocket, `interpreter_glue`, axum.
- https://yew.rs/docs/advanced-topics/server-side-rendering and
  https://yew.rs/docs/getting-started/introduction — Yew 0.23: SSR "experimental", Trunk.
- https://sycamore.dev/book/introduction and https://sycamore.dev/book/server-side-rendering —
  `render_to_string`, the `hydrate` feature; the development docs.
- https://docs.rs/axum/0.8.9/axum/index.html and https://docs.rs/axum/0.8.9/axum/response/sse/index.html —
  features, `ws`, SSE.
- https://github.com/tokio-rs/axum, https://github.com/actix/actix-web, https://github.com/askama-rs/askama —
  activity (2026-12-08). The maud and minijinja repositories (personal accounts, named in words): last commits.
- https://docs.rs/fluent-bundle/0.16.0/fluent_bundle/ — run-time `FluentResource`.
- https://docs.rs/leptos-fluent/0.3.1/leptos_fluent/ — SSR, `Accept-Language`, fluent-templates.
- https://github.com/bigskysoftware/htmx — `LICENSE` (Zero-Clause BSD), releases v4.0.2 (2026-11-18).
- https://htmx.org/ — size, "dependency-free", WebSockets and SSE; read 2026-12-08.
- https://github.com/starfederation/datastar — licence MIT, activity.
- https://www.w3.org/TR/WCAG22/ — success criteria texts; Recommendation 2024-12-12.
- https://html.spec.whatwg.org/multipage/canvas.html — canvas authoring guidance; last updated 2026-12-08.
- https://www.w3.org/TR/html-aam-1.0/ — Working Draft, 2026-12-04.
- https://www.w3.org/TR/wai-aria/ — WAI-ARIA 1.2, Recommendation 2023-06-06.
- https://www.w3.org/TR/graphics-aria-1.0/ — Recommendation 2018-10-02.
- https://www.w3.org/TR/mediaqueries-5/ — Working Draft 2026-02-19, §12.
- https://www.w3.org/TR/css-variables-1/ — Candidate Recommendation Snapshot 2022-06-16.
- https://www.w3.org/TR/CSP3/ — Working Draft 2026-12-08, §4.5.1 `wasm-unsafe-eval`.
- https://www.deque.com/blog/en-301-549-v4-1-1-is-final-what-changed-what-it-means-and-what-you-should-do/ —
  secondary, 2026-09-08: WCAG 2.2 AA is the baseline "for web, documents, and software".
- Earlier findings: `research/accessibility-standards-and-laws:docs/research/accessibility-standards-and-laws.md`
  (EN 301 549 V4.1.1 aligns clauses 9, 10 and 11 with WCAG 2.2).
- Repository documents read 2026-12-08: `AGENTS.md`; `docs/open-points.md` (O-8, O-12, O-14, O-20, O-28, O-33,
  O-34, O-36, O-37, O-48, O-53, O-75); `docs/plan/03-requirements.md`; `docs/plan/04-architecture.md` §3.5, §3.6,
  §7.6–§7.8, §8, §9.3, §10–§12; ADR-0006, ADR-0010, ADR-0012, ADR-0014.
