<div align="center">

<img src="docs/media/banana_brand_banner.png" alt="Banana Browser — Ultra-Lightweight Rust Web Browser" width="100%" />

# Banana Browser (`Bab` · `v1.0.2`)

**The Open-Source Cross-Platform Rust Desktop Browser (`Windows 10/11` & `macOS Universal`) — `3.83 MB` 1-Click Setup, `36.5 MB` Cold-Start Physical RAM, Frameless Chrome Material You `Light / Dark / Auto` UI, Smart Frecency Omnibox (`vnex → vnexpress.net`) & `Ctrl+H` History, `28px` Per-Profile Bookmarks Bar + Multi-Level Folder CRUD (`📁+`) & 1-Click Brave/Chrome Importer, 24 Isolated Multi-Account Profiles with Per-Profile HTTP/SOCKS5 Proxy, Manifest V3-Immune `adblock-rust` + 3-Layer Smart Popup Shield + 1-Click Secure DNS (`DoH + TLS 1.3 ECH`), CSP-Immune Native Rust Right-Click Translator (`EN ↔ VI`), 4-Thread Media Downloader with SmartScreen `Mark-of-the-Web`, and a Built-In Zero-Node.js `Bab MCP` Server (`--mcp`) with Rust Profile-Scoped AI Firewall.**

[![Microsoft Store](https://img.shields.io/badge/Microsoft%20Store-Official%20Certified-0078D4?style=flat-square&logo=microsoft)](https://apps.microsoft.com/detail/9NZ64GDP0GJP)
[![Version: v1.0.2](https://img.shields.io/badge/Release-v1.0.2-F5C518.svg?style=flat-square)](https://github.com/duongbirken2510/Banana-Browser/releases/tag/v1.0.2)
[![License: MIT](https://img.shields.io/badge/License-MIT-F5C518.svg?style=flat-square)](LICENSE)
[![Built with Rust](https://img.shields.io/badge/Engine-Rust%20%2B%20Evergreen%20WebView2%20%2F%20WKWebView-0B0D11?style=flat-square&logo=rust)](Cargo.toml)
[![AI Agent MCP](https://img.shields.io/badge/AI%20Agent-Native%20Rust%20MCP%20(--mcp)-8B5CF6?style=flat-square)](src/mcp.rs)
[![Adblock Core](https://img.shields.io/badge/Shield-Brave%20adblock--rust%20v0.14%20%2B%20SmartScreen-10B981?style=flat-square)](src/shield.rs)
[![Cold-Start RAM](https://img.shields.io/badge/Cold--Start%20RAM-36.5%20MB-3B82F6?style=flat-square)](docs/benchmarks/BENCHMARK_REPORT_EN.md)

<p align="center">
  <a href="https://apps.microsoft.com/detail/9NZ64GDP0GJP">
    <img src="https://get.microsoft.com/images/en-us%20dark.svg" alt="Get it from Microsoft Store" height="54" />
  </a>
</p>

[**Get it from Microsoft Store (Official)**](https://apps.microsoft.com/detail/9NZ64GDP0GJP) · [**Download Windows 1-Click Setup (`.EXE`)**](https://github.com/duongbirken2510/Banana-Browser/releases/latest/download/BananaBrowser-Setup-x64.exe) · [**Download macOS Universal (`.DMG` — Apple Silicon & Intel)**](https://github.com/duongbirken2510/Banana-Browser/releases/latest/download/BananaBrowser-macOS-Universal.dmg) · [**Windows Portable `.EXE`**](https://github.com/duongbirken2510/Banana-Browser/releases/latest/download/BananaBrowser-Portable-x64.exe) · [**Watch 1080p Promo (English)**](docs/media/banana_browser_promo.mp4) · [**Video Giới Thiệu (Tiếng Việt)**](docs/media/banana_browser_promo_vi.mp4) · [**Technical Whitepaper**](info/Introduce_BananaBrowser.md) · [**Privacy Policy**](PRIVACY.md) · [**Product Page**](https://duongbirken.deta.vn/banana-browser)

</div>

---

## Promotional Video Showcase (`v0.8.1` — English & Vietnamese)

<div align="center">
  <a href="docs/media/banana_browser_promo.mp4">
    <img src="docs/media/banana_browser_preview.gif" alt="Banana Browser v0.8.1 1080p Promotional Showcase" width="100%" />
  </a>
  <p>
    <strong>🎬 Full 1080p HD Narrated Promo Videos (with Voiceover &amp; Audio):</strong><br/>
    <a href="docs/media/banana_browser_promo.mp4"><strong>🇺🇸 Watch / Download English Edition (MP4)</strong></a> &nbsp;·&nbsp;
    <a href="docs/media/banana_browser_promo_vi.mp4"><strong>🇻🇳 Xem / Tải Bản Tiếng Việt (MP4)</strong></a>
  </p>
</div>

---

## Why Banana Browser (`Bab`)?

Modern web browsers have turned into memory-hungry operating systems—bundling 150–300+ MB Chromium copies, running persistent background update/telemetry daemons, displaying sponsored newsfeeds on every New Tab, and crippling extension-based ad blockers through **Manifest V3**. Meanwhile, opening 5 separate work or store accounts in Chrome forces you to launch **5 separate profile windows** burning **3.5 – 4.0 GB of RAM**, and letting AI Agents control Chrome over CDP exposes your entire personal browser (banking, primary Gmail, private cookies) with zero profile sandboxing.

**Banana Browser (`Bab` `v1.0.0`)** rethinks desktop & human+AI browsing from first principles in **Rust**:

1. **`3.83 MB` 1-Click Setup & `36.5 MB` Cold-Start Physical RAM (`src/memory.rs`)**: Pairs a zero-GC Rust native orchestrator with the OS-shared **Evergreen WebView2** (Windows 10/11) and **Apple `WKWebView`** (macOS Universal) runtime—delivering hardware-accelerated 4K60fps video (`AV1`/`VP9`/`HEVC`) at **`7.6×` lower cold-start RAM** than Chrome (`36.5 MB` vs `277.4 MB`) and **`33.2×` lower sleeping-tab RAM** (`89.4 MB` vs `2,968.9 MB` across 13 background tabs).
2. **Built-In Zero-Node.js `Bab MCP` Server & Rust Profile-Scoped AI Firewall (`v1.0.0` · `src/mcp.rs`)**: Ships a native Rust **Model Context Protocol (`JSON-RPC 2.0` over `stdio`)** server inside the `3.83 MB` binary (`BananaBrowser.exe --mcp`) for **Claude Desktop, Cursor, Antigravity, and Windsurf**—requiring **0 Node.js / 0 Python / 0 Chromium downloads**. Cuts LLM token usage by **`~85%`** via ad-free **Clean Markdown + numbered interactive `[ref=1..N]` targets**, auto-hibernates finished AI research tabs to **`0 MB` RAM**, and enforces a **Rust Profile AI Firewall** (`Personal` & `Private` locked by default, 256-bit `BCryptGenRandom` bearer token, `HTTP 403` Anti-CSRF/DNS-Rebinding guard, and `file://` block).
3. **Evergreen OS Zero-Day Security + Windows SmartScreen & `Mark-of-the-Web` (`v1.0.0` · `src/dns.rs` · `src/downloader.rs`)**: Unlike bundled Chromium forks that lag days or weeks behind upstream V8/Blink CVE patches, Bab inherits **automatic OS Evergreen WebView2 & Apple WebKit zero-day security updates** within hours, eliminates third-party extension cookie-stealer attack surfaces, enforces WebView2 SmartScreen reputation checks, and writes privacy-sanitized NTFS **`Zone.Identifier` (`Mark-of-the-Web`)** metadata onto downloaded files so **Windows Defender SmartScreen** verifies executable signatures before launch.
4. **Smart Frecency Omnibox Autocomplete (`vnex → vnexpress.net`) & Zero-Bloat History (`Ctrl+H` / `⌘+Y`) (`v0.9.8` · `src/history.rs`)**: Instant Chrome-style inline ghost domain completion (`vnex[press.net]`, `face[book.com]`) + a **6-row suggestion dropdown** ranking Open Tabs (`Switch Tab`), Profile Bookmarks, Frecency History (`history.json`, capped at 1,500 deduplicated entries, `~150 KB` RAM, strict `0`-trace Private tab guard, and `1h / 24h / Profile / All` clearing), Speed Dial tiles, and Popular Sites—mirrored over live webpages via a `0 MB` Closed Shadow DOM overlay with `0px` page shift.
5. **Per-Profile `28px` Bookmarks Bar (`Ctrl+D`), Full Folder CRUD (`📁+`) & 1-Click Brave / Chrome / Edge Importer (`v0.9.0–v0.9.8` · `src/bookmarks.rs`)**: Create top-level & nested subfolders (`Work/Shop 1`), rename or safely delete folders, edit bookmarks via the Chrome `★` Star Folder Picker, browse zero-clipping native dark OS multi-level dropdown menus (**Win32 `TrackPopupMenuEx`** & **macOS `NSMenu`**) with exact-fit `»` overflow and Compact Icon-Only mode, or migrate **Bookmarks, Folders, Extra Profiles (`1:1` Container mapping), Brave Shields rules, Search Engine & DoH** from Brave, Chrome, Edge, Cốc Cốc, or `.HTML` in 1 click.
6. **CSP-Immune 3-Tier Native Rust Right-Click & Full-Page Translator (`EN ↔ VI`) (`v0.9.6–v0.9.7` · `src/translator.rs`)**: Highlight any text and right-click (or click the floating `🍌 → VI | → EN` pill) for an instant popover card with smart target-language ordering and 1-click `📋 Copy`, or right-click / press `Alt + A` (`⌥ + A`) for 1-request batch inline bilingual paragraph translation—routed natively through Rust TLS 1.3 (`WinHTTP` / `curl` SecureTransport: `clients5` batch `POST` → `gtx` → `MyMemory` with per-profile proxy support), bypassing strict webpage `Content-Security-Policy` blocks 100% of the time.
7. **Chrome Material You `Light / Dark / System (Auto)` Themes & Elastic Tab Strip (`v0.9.3–v0.9.6` · `src/ui_html.rs` · `src/homepage.rs`)**: Switch live between **Dark 🌙**, **Light ☀️**, and **OS System 💻** themes (synced across UI, native OS popup menus, and website `prefers-color-scheme`); scroll 20+ tabs smoothly with your **mouse wheel**, search all open tabs via **`Ctrl+Shift+A`** (`⌘+Shift+A`), lock **`42px` Pinned Tabs** at `0 MB` startup RAM (`pinned_tabs.json`), and mute noisy tabs in 1 click (`🔊/🔇` or **`Ctrl+M`**).
8. **3-Layer Smart Popup & Click-Hijack Blocker + Manifest V3-Immune `adblock-rust` & 1-Click Secure DNS (`v0.8.1–v0.9.5` · `src/shield.rs` · `src/dns.rs`)**: Combines Brave's Zero-Copy FlatBuffers `adblock-rust` (`v0.14`) at the COM/WebKit network boundary with a **3-Layer Smart Popup Shield** (`Smart` / `Strict` / `Off` — strips invisible click-trap overlays, blocks synthetic `!e.isTrusted` popunders & cross-domain `window.open` hijacks while passing Google/Apple/GitHub/Zalo OAuth & VNPAY/PayPal/Stripe checkouts) and **1-Click Encrypted DNS (`Cloudflare 1.1.1.1`, `AdGuard`, `Google 8.8.8.8`) + TLS 1.3 `ECH`** (`0 MB` extra RAM, zero background WARP daemons).
9. **24 Isolated Multi-Account Profiles, 60fps Drag-and-Drop Reordering (`⠿`), Per-Profile HTTP/SOCKS5 Proxy & Custom Homepage (`v0.6.2–v1.0.1` · `src/containers.rs` · `src/proxy.rs` · `src/homepage.rs`)**: Run up to 24 hardware-isolated cookie jars in **one window**—drag `⠿` (or click `⤒` Move-to-Top / `↑` / `↓`) to arrange your primary accounts in any custom order, filter 6+ profiles instantaneously (`Enter` to open), assign each profile its own authenticated `HTTP` or `SOCKS5` proxy (`ip:port:user:pass` / `socks5://...`, WebRTC UDP leak lock, remote DNS & 1-click Exit IP tester), and customize a 16-tile **Speed Dial Homepage** (`speed_dial.json`) per profile.
10. **TikTok / YouTube / HTML5 Media Grabber, 4-Thread Turbo Downloader & Chrome SVG Progress Ring (`v0.4.0–v0.9.6` · `src/downloader.rs`)**: Auto-detects TikTok For-You/Permalink streams, YouTube Watch/Shorts, Reels, and open HTML5 `.mp4`/`.mp3`/`.m3u8` streams (`100%` DRM-respecting) with **4-thread parallel `WinHTTP` byte-range acceleration**, an animated **Chrome-style circular SVG download progress ring**, persistent **`downloads_history.json` (`Ctrl+J`)**, and a native OS **Custom Download Folder Picker**.
11. **True `0-MB` Tab Hibernation, Hard Gaming RAM Cap & `~0% GPU` Audio-Only Video Mode**: Tears down idle background tab renderers to `0 MB`, trims working sets via Win32 `EmptyWorkingSet` + `EcoQoS` / macOS Apple Silicon E-core QoS, enforces `500 MB / 800 MB / 1.2 GB` Hard Gaming RAM Caps, and suspends video frame painting in **Audio-Only Mode** (`~0% GPU` load) alongside 1-click Always-on-Top `PiP`.
12. **1-Click Default Browser (`< 5 ms` Tab Forwarding) & Zero-Daemon Atomic OTA Updater (`src/installer.rs` · `src/updater.rs`)**: Registers as your Windows 10/11 or macOS Default Browser (`http`, `https`, `.html`, `.pdf`, `.svg`, `.webp`) forwarding external links from chat/Office apps into your running window in `< 5 ms`, and self-updates from GitHub Releases with PE64/Mach-O magic-byte verification and 1-second atomic hot-swap (`0` background services).

---

## 🤖 Bab MCP — Profile-Sandboxed AI Agent Bridge (`v1.0.0`)

Banana Browser `v1.0.0` includes a **zero-dependency, native Rust Model Context Protocol (`MCP`) server** built directly into the browser binary (`BananaBrowser.exe --mcp`). Unlike Playwright MCP (`~450 MB` Node.js + Chromium), Chrome DevTools MCP (which exposes your entire personal browser cookies & banking tabs), or custom headless DOM emulators (which break on modern React/Shopee/Facebook SPAs and lack human-in-the-loop 2FA/QR login), **Bab MCP** lets you and your AI Agent co-browse real 100%-compatible web tabs inside **strictly authorized isolated profiles**.

### 3-Step Quick Setup (`Claude Desktop` · `Cursor` · `Antigravity` · `Windsurf`)

1. Open **Banana Browser (`Bab`)** → click **`⋮` Menu** → **`🤖 Bab AI Agent (MCP)`** and toggle the bridge **ON**.
2. Under **🛡️ Profile AI Firewall**, verify which workspace profiles AI may access (e.g. `Work` or click **`+ 🤖 AI Worker`**). **`Personal` and `Private` profiles remain locked in Rust by default.**
3. Click **`📋 Copy MCP JSON`** (or **`📋 Claude CLI`**) and paste into your AI client's MCP configuration:

```json
{
  "mcpServers": {
    "bab-browser": {
      "command": "C:\\Users\\<YOUR_USER>\\AppData\\Local\\Programs\\BananaBrowser\\BananaBrowser.exe",
      "args": ["--mcp"]
    }
  }
}
```

*(macOS path: `"/Applications/Banana Browser.app/Contents/MacOS/banana-browser"` with `"args": ["--mcp"]`, or via CLI: `claude mcp add bab-browser -- "BananaBrowser.exe" --mcp`.)*

### 8 Token-Optimized MCP Tools (`~85%` Lower Token Cost)

| MCP Tool | Purpose & Security Boundary |
| :--- | :--- |
| **`bab_list_profiles`** | Lists isolated profiles with `firewall_status` (`ALLOWED` vs `LOCKED_BY_RUST_FIREWALL`) and masked proxy badges. |
| **`bab_list_tabs`** | Lists open tabs **strictly inside `ai_allowed: true` profiles** (tabs in locked `Personal` / `Private` profiles are invisible). |
| **`bab_open_url`** | Opens or navigates a URL inside an unlocked AI profile (inheriting its isolated login cookies, `adblock-rust`, and dedicated HTTP/SOCKS5 proxy; blocks `file://` and phishing URLs). |
| **`bab_read_page`** | Extracts ad-free **Clean Markdown** + numbered interactive element targets (`[ref=1]`, `[ref=2]`, ...), cutting LLM context consumption by **~85%** vs raw HTML/DOM dumps. |
| **`bab_click`** | Scrolls into view, visually highlights (`#F5C518`), and clicks an element by `ref_id` (from `bab_read_page`) or CSS `selector`. |
| **`bab_fill`** | Fills inputs, textareas, selects, or React/Vue controlled fields by `ref_id` or CSS `selector`, with optional `press_enter: true` form submission. |
| **`bab_translate_text`** | Translates text or paragraphs (`EN ↔ VI` or target language) via Bab's native Rust 3-Tier TLS engine at **`0` LLM token cost**. |
| **`bab_hibernate_tabs`** | Hibernates finished AI research tabs back to **`0 MB` physical RAM** (preserving cookies & URLs) or closes temporary tabs so long AI loops never bloat memory. |

### 5-Layer Browser & AI Security Architecture

1. **OS Evergreen Engine Zero-Day Patching**: Runs directly on Windows **Evergreen WebView2** and macOS **Apple `WKWebView`**, inheriting critical V8/Blink/WebKit zero-day security patches automatically from Microsoft and Apple within hours—without waiting for manual Chromium fork rebuilds.
2. **Memory-Safe Rust Host & Zero Untrusted Extensions**: `100%` Rust browser shell eliminates C/C++ memory-corruption classes in the host layer while removing third-party browser extensions (the #1 vector for session-cookie theft).
3. **Network-Layer Malvertising, Phishing & Click-Hijack Filtering**: Brave `adblock-rust` (`v0.14`) + offline banking/e-wallet Anti-Phishing Shield + 3-Layer Smart Popup Blocker terminate malicious ad scripts and transparent click-traps before execution.
4. **Windows Defender SmartScreen & NTFS `Mark-of-the-Web` (`Zone.Identifier`)**: Enables WebView2 SmartScreen reputation checks and tags every downloaded file with privacy-sanitized `ZoneId=3` metadata so OS antivirus/SmartScreen verifies executable digital signatures prior to launch.
5. **Opt-In 256-bit Authenticated Loopback & Profile Firewall**: `Bab MCP` defaults to **OFF (`0%` socket)**; when enabled, it binds strictly to `127.0.0.1`, requires a per-session **256-bit OS CSPRNG token** (`BCryptGenRandom` / `/dev/urandom` verified in constant time), rejects all browser HTTP/fetch requests with **`HTTP 403 Forbidden`** (defeating DNS Rebinding & localhost CSRF), blocks `file://` URIs, and isolates locked profiles in Rust.

---

## Head-to-Head Comparison

| Benchmark / Capability | **Banana Browser (`v1.0.0`)** | **Google Chrome** | **Microsoft Edge** | **Opera GX** | **Brave** |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **1-Click Installer / Binary Size** | **`3.83 MB`** *(Auto Desktop Icon)* | ~130 MB | ~150 MB (OS) | ~145 MB | ~135 MB |
| **Cold-Start Physical RAM (`Win11`)** | **`36.5 MB`** | `277.4 MB` | ~260 – 340 MB | ~380 – 490 MB | ~270 – 350 MB |
| **5 Profiles + 14 Awake Tabs RAM** | **`1,893.8 MB`** *(1 Window)* | `3,906.5 MB` *(5 Windows)* | ~3.2 – 3.7 GB | ~3.8+ GB | ~3.0 – 3.5 GB |
| **13 Sleeping BG Tabs Total RAM** | **`89.4 MB`** *(True `0-MB` Teardown)* | `2,968.9 MB` | ~1.8 – 2.4 GB | ~2.5+ GB | ~1.9 – 2.5 GB |
| **Built-In AI Agent MCP Server** | **Native Rust `--mcp` + Profile Firewall (`~85%` fewer tokens)** | External Node/CDP (Exposes all tabs) | None | None | None |
| **Multi-Account + Proxy in 1 Window** | **Up to 24 Profiles + Per-Profile HTTP/SOCKS5 Proxy** | Separate Windows (Global OS Proxy) | Separate Windows | Shared Cookies | Separate Windows |
| **Manifest V3-Immune Ad & Popup Shield** | **Brave `adblock-rust` + 3-Layer Smart Popup Shield** | Restricted by MV3 | Restricted by MV3 | Basic Adblock | `adblock-rust` |
| **Right-Click & Inline Translate** | **3-Tier Native Rust TLS (`CSP-Immune`, `EN ↔ VI`)** | Full-Page (Selection needs Ext) | Built-In | Needs Extension | Full-Page Only |
| **Media Sniffer & 4x Turbo Download** | **Built-In (`4-Thread WinHTTP` + SVG Ring + `yt-dlp`)** | Single-Stream Only | Single-Stream Only | None | None |
| **Omnibox & Bookmarks Bar** | **Frecency Ghost Complete + `Ctrl+H` + Folder CRUD (`📁+`)** | Yes | Yes | Yes | Yes |
| **Themes (`Light / Dark / System`)** | **Built-In (`0%` Blur GPU Overhead)** | Built-In | Built-In | Built-In | Built-In |
| **Zero-Day Engine & File Security** | **OS Evergreen + SmartScreen + `Mark-of-the-Web`** | Google Auto-Update + SafeBrowsing | Edge Update + SmartScreen | Chromium Fork Lag | Chromium Fork Lag |
| **Telemetry & Background Daemons** | **Zero (`0` Daemons · `100%` Local-First)** | Heavy Telemetry + `GoogleUpdate` | Heavy MSN/Telemetry + `EdgeUpdate` | Telemetry + Updater | Optional Rewards + Updater |

---

## Real-World Windows 11 Kernel Benchmark (`Banana Browser v0.8.1` vs `Google Chrome`)

> **100% Transparent Process-Tree Methodology**: Recorded in a single **uncut `1920x1080 @ 30fps` One-Take** on `Intel Core i5-11400 · 16 GB RAM · Windows 11 Pro` using [`scripts/run_live_benchmark.ps1`](scripts/run_live_benchmark.ps1). Every `350 ms`, direct Win32 `NtQueryInformationProcess(ProcessVmCounters)` kernel calls sum **100% of `banana-browser.exe` + all descendant `msedgewebview2.exe` processes** against clean `chrome.exe` benchmark process trees (`Hard Gaming RAM Cap = Off` during Stages 1–3 so all 14 tabs run 100% awake and un-hibernated).

<div align="center">
  <a href="docs/benchmarks/banana_vs_chrome_benchmark_en.mp4">
    <img src="docs/benchmarks/banana_vs_chrome_benchmark_chart_en.png" alt="Banana Browser v0.8.1 vs Google Chrome — Real-World Windows 11 Kernel Benchmark Chart" width="100%" />
  </a>
  <p>
    <strong>🎬 Watch the Uncut 1080p Live Screen-Recorded Benchmark (with Timestamped Commentary &amp; Subtitles):</strong><br/>
    <a href="docs/benchmarks/banana_vs_chrome_benchmark_en.mp4"><strong>🇺🇸 English Narrated Benchmark (MP4)</strong></a> &nbsp;·&nbsp;
    <a href="docs/benchmarks/banana_vs_chrome_benchmark_vi.mp4"><strong>🇻🇳 Video Thuyết Minh Tiếng Việt (MP4)</strong></a> &nbsp;·&nbsp;
    <a href="docs/benchmarks/banana_vs_chrome_live.mp4"><strong>🎥 Raw Uncut Capture (MP4)</strong></a><br/>
    <a href="docs/benchmarks/BENCHMARK_REPORT_EN.md">📄 Full English Report</a> &nbsp;·&nbsp;
    <a href="docs/benchmarks/BENCHMARK_REPORT_VI.md">📄 Báo Cáo Tiếng Việt</a> &nbsp;·&nbsp;
    <a href="docs/benchmarks/banana_vs_chrome_facebook_chart.png">📊 Biểu Đồ Tiếng Việt (PNG)</a> &nbsp;·&nbsp;
    <a href="docs/benchmarks/benchmark_raw_samples.csv">📈 Raw 156-Sample Kernel CSV</a>
  </p>
</div>

| Live Benchmark Stage | **Banana (`Private WS`)** | **Chrome (`Private WS`)** | **Physical RAM Saved** | **Banana `Private Commit`** | **Chrome `Private Commit`** | **OS Processes** |
| :--- | ---: | ---: | :--- | ---: | ---: | :---: |
| **1. Cold Start (`New Tab`)** | **`36.5 MB`** | `277.4 MB` | **`-86.8%` (`7.60x` lighter · Frees `241 MB`)** | **`160.9 MB`** | `413.7 MB` | **`7`** vs `14` |
| **2. 5 Heavy Websites (`1 Profile · Cap Off`)** | **`1,069.4 MB`** | `1,512.2 MB` | **`-29.3%` (`1.41x` lighter · Frees `443 MB`)** | **`1,454.5 MB`** | `2,048.1 MB` | **`32`** vs `56` |
| **3. 5 Isolated Profiles (`14 Active Tabs`)** | **`1,893.8 MB`** | `3,906.5 MB` | **`-51.5%` (`2.06x` lighter · Frees `2,013 MB`)** | **`2,699.2 MB`** | `5,619.4 MB` | **`81`** vs `202` |
| **4. 13 BG Tabs Hibernated (`0-MB Sleep`)** | **`89.4 MB`** | `2,968.9 MB` | **`-97.0%` (`33.22x` lighter · Frees `2,880 MB`)** | **`484.6 MB`** | `3,783.6 MB` | **`13`** vs `75` |

| Stage 1 — Cold Start (`36.5 MB` vs `277.4 MB` · `-86.8%`) | Stage 2 — 5 Heavy Websites (`1,069 MB` vs `1,512 MB` · `-29.3%`) |
| :---: | :---: |
| ![Stage 1 Cold Start](docs/benchmarks/stage1_cold_start.png) | ![Stage 2 5 Real Websites](docs/benchmarks/stage2_5_websites.png) |

| Stage 3 — 5 Isolated Profiles · 14 Awake Tabs (`1,894 MB` vs `3,906 MB` · `-51.5%`) | Stage 4 — 1-Click `0-MB` Hibernation (`89.4 MB` vs `2,969 MB` · `-97.0%`) |
| :---: | :---: |
| ![Stage 3 5 Isolated Profiles](docs/benchmarks/stage3_5_profiles_14_tabs.png) | ![Stage 4 0-MB Hibernation](docs/benchmarks/stage4_tab_hibernation.png) |

---

## English Interface Tour

| Zero-Renderer Speed Dial (`71.4 MB` Cold Start) | Single-Window Multi-Account Containers |
| :---: | :---: |
| ![Speed Dial](docs/screenshots/01-speed-dial-en.png) | ![Multi-Account Containers](docs/screenshots/02-multi-containers-en.png) |

| Win32 RAM Trimmer & Hard Gaming RAM Cap | Native `adblock-rust` & Anti-Phishing Shield |
| :---: | :---: |
| ![RAM & Gaming Optimizer](docs/screenshots/03-ram-gaming-cap-en.png) | ![Banana Shield](docs/screenshots/04-banana-shield-en.png) |

<div align="center">
  <p><strong>Smart HTML5 Video/Audio Sniffer, 4-Thread IDM-Style Turbo Downloader &amp; Optional <code>yt-dlp</code> Bridge</strong></p>
  <img src="docs/screenshots/05-media-turbo-downloader-en.png" alt="Banana Browser 4-Thread Media Turbo Downloader" width="100%" />
</div>

---

## Systems Architecture

```mermaid
flowchart LR
    UI["Zero-Blur Light/Dark Shell\n(src/ui_html.rs)"] <-->|"JSON IPC"| Core["Rust Orchestrator\n(src/main.rs)"]
    MCP["AI Agent MCP Client\n(--mcp stdio JSON-RPC)"] <-->|"127.0.0.1 + 256-bit Token\nProfile AI Firewall"| Core
    Core --> Containers["24 Isolated Profiles + Proxy\n(src/containers.rs · src/proxy.rs)"]
    Core --> Shield["adblock-rust v0.14 + 3-Layer Popup Shield\n(src/shield.rs · src/dns.rs)"]
    Core --> NavData["Frecency History + Folder Bookmarks\n(src/history.rs · src/bookmarks.rs)"]
    Core --> Trans["3-Tier Native Rust TLS Translator\n(src/translator.rs)"]
    Core --> Memory["Win32 EmptyWorkingSet + 0-MB Sleep\n(src/memory.rs)"]
    Core --> Media["4x Turbo DL + SmartScreen MotW\n(src/downloader.rs)"]
    Core --> OTA["Silent TLS 1.3 OTA + 1-Click Setup\n(src/updater.rs · src/installer.rs)"]
    Shield -->|"COM / WKContentRuleList"| Tabs["Evergreen OS WebViews\n(Hardware 4K60 GPU Decode)"]
```

- **[`src/main.rs`](src/main.rs)** — Non-overlapping Win32/macOS child WebView layout engine, `< 5 ms` single-instance tab forwarding, `0-MB` tab hibernation state machine, and Profile-Scoped MCP tool dispatcher.
- **[`src/mcp.rs`](src/mcp.rs)** — Zero-Node.js native Rust **Model Context Protocol (`MCP`)** `stdio` server (`--mcp`, auto-detecting line-delimited & `Content-Length` JSON-RPC 2.0), `127.0.0.1` loopback bridge with 256-bit OS CSPRNG bearer token (`BCryptGenRandom` / `/dev/urandom`), `HTTP 403` Anti-CSRF/DNS-Rebinding guard, and 8 token-optimized AI browser tools.
- **[`src/shield.rs`](src/shield.rs)** — Native COM `ICoreWebView2::WebResourceRequested` & macOS `WKContentRuleList` ad/tracker interceptor (`adblock-rust` `v0.14` FlatBuffers), 3-Layer Smart Popup & Click-Hijack Blocker, `fbclid`/`utm_*` URL cleaner, offline anti-phishing guard, Closed-Shadow-DOM live Omnibox suggestion mirror, Right-Click native context menu hooks, and `~85%` token-saving Clean Markdown + `[ref=1..N]` DOM extractor.
- **[`src/translator.rs`](src/translator.rs)** — CSP-immune, zero-dependency **3-Tier Native Rust TLS Translation Engine** (`WinHTTP` TLS 1.3 on Windows & `/usr/bin/curl` SecureTransport on macOS: `clients5` single-request batch `POST` → `gtx` → `MyMemory`) with per-profile proxy routing and smart `VI ↔ EN` direction detection.
- **[`src/history.rs`](src/history.rs)** — Zero-bloat **Frecency Browsing History** engine (`history.json`, capped at 1,500 deduplicated visits, `~150 KB` RAM, `0%` idle CPU, strict `0`-trace Private tab guard, and `1h / 24h / Profile / All` scoped clearing).
- **[`src/memory.rs`](src/memory.rs)** — Real-time Windows (`CreateToolhelp32Snapshot`) & macOS (`proc_pid_rusage` `phys_footprint`) process-tree RAM inspector, instant `EmptyWorkingSet` memory trimmer, `EcoQoS` / Apple Silicon E-core throttling, and Hard Gaming RAM Cap watchdog.
- **[`src/containers.rs`](src/containers.rs)** — Persistent 24-profile multi-account CRUD manager (`profiles.json` — Create, Rename/Recolor, Per-Profile Proxy, **Per-Profile `ai_allowed` MCP Firewall**, Clear Session, Delete with two-phase directory GC) backed by per-profile `wry::WebContext` / 128-bit `WKWebsiteDataStore` cookie isolation.
- **[`src/dns.rs`](src/dns.rs)** — Zero-dependency **1-Click Secure DNS (`DoH + TLS 1.3 ECH`)** engine (`Cloudflare 1.1.1.1`, `AdGuard DNS`, `Google 8.8.8.8`) via literal-IP RFC 8484 templates, WebView2 SmartScreen Reputation configurator, non-destructive `Local State` merger, and 1-click live DoH latency verifier.
- **[`src/proxy.rs`](src/proxy.rs)** — Zero-dependency authenticated HTTP Basic & SOCKS5 (RFC 1929 + `ATYP = 0x03` remote DNS) local loopback relay (`127.0.0.1`), live atomic proxy hot-swapping without cookie loss, WebRTC IP-leak protection, macOS 14+ `Network.framework` proxy binding, and 1-click live exit IP / country / latency tester.
- **[`src/downloader.rs`](src/downloader.rs)** — TikTok / YouTube / Reels / open HTML5 video & audio sniffer (`100%` DRM-respecting), 4-thread parallel `WinHTTP`/Range downloader, HLS `.ts` segment merger, persistent `downloads_history.json` (`Ctrl+J`), native OS Folder Picker, executable risk classifier, privacy-sanitized NTFS **`Mark-of-the-Web` (`Zone.Identifier`)** tagging, and optional external `yt-dlp` bridge.
- **[`src/updater.rs`](src/updater.rs)** — Zero-dependency TLS 1.3 GitHub Releases OTA updater, PE64 & Mach-O magic-byte integrity verifier, 1-second atomic binary hot-swap, and boot-time two-phase update garbage collector.
- **[`src/homepage.rs`](src/homepage.rs)** — Per-profile customizable Speed Dial store (`speed_dial.json`), Custom Home & Startup URL configurator, persistent `0-MB` startup Pinned Tabs (`pinned_tabs.json`), and zero-clipping native OS Right-Click Tab Context Menu model (`Pin`, `Mute`, `Duplicate`, `Sleep 0 MB`, `Reload`, `Close Others`, `Close to Right`).
- **[`src/bookmarks.rs`](src/bookmarks.rs)** — Per-profile isolated `bookmarks.json` & `BookmarkFolderRecord` store, Omnibox `★` star & `28px` Chrome Material Bookmarks Bar (`Ctrl+D` / `⌘+D`), full top-level & nested subfolder CRUD (`📁+`, Rename, Safe Delete), native dark OS multi-level folder dropdowns with exact-fit `»` overflow, and 1-click `1:1` **Brave / Chrome / Edge / Cốc Cốc / `.HTML`** importer.
- **[`src/installer.rs`](src/installer.rs)** — Native Win32 1-Click Setup & Uninstaller (`IShellLinkW` Desktop/Start Menu `.lnk` creation, OneDrive-safe `SHGetKnownFolderPath`, `HKCU` Installed Apps, and Windows 10/11 & macOS Default Browser registration).
- **[`src/settings.rs`](src/settings.rs)** — Persistent JSON user configuration (`settings.json`) for `EN / VI` language, `Dark / Light / System` theme, Gaming RAM Cap, Popup Shield mode & whitelist, Custom Download/Home preferences, SmartScreen Guard, and opt-in `Bab MCP` state.
- **[`src/ui_html.rs`](src/ui_html.rs)** — Zero-blur (`0%` idle GPU) Chrome Material You **Dark & Light** UI shell featuring connected folder tabs with mouse-wheel scroll & `Ctrl+Shift+A` Tab Search, `999px` Pill Omnibox with inline ghost autocomplete, animated SVG circular download ring, `368px` right-docked Chrome Side Panels (including `#pane-mcp` & `#pane-history`), and 5-second auto-hiding tab-close undo.

---

## Quick Start & Building from Source

### 1-Click Install via Official Microsoft Store / WinGet (Windows 10 & 11)
Banana Browser is officially certified and distributed on the [**Microsoft Store (`9NZ64GDP0GJP`)**](https://apps.microsoft.com/detail/9NZ64GDP0GJP) with automatic OS background updates and zero SmartScreen prompts:
```powershell
winget install --id 9NZ64GDP0GJP --source msstore --accept-package-agreements
```

### Prerequisites (Building from Source)
- **Windows 10 / 11 (x64)** with Microsoft Edge WebView2 Runtime *(pre-installed)*, **OR**
- **macOS 12 Monterey → macOS 15 Sequoia (`Apple Silicon M1–M4` & `Intel x86_64`)** using native Apple `WKWebView`
- **Rust Toolchain** (`rustc >= 1.85`)

### Build & Run (Windows & macOS)

```bash
# 1. Clone the repository
git clone https://github.com/duongbirken2510/Banana-Browser.git
cd Banana-Browser

# 2. Run the deterministic 27-stage engine self-test
cargo run -- --self-test

# 3. Compile the LTO-optimized release binary
cargo build --release

# 4. (macOS Optional) Package Retina .app bundle & compressed .DMG installer
bash scripts/package_macos_dmg.sh target/release/banana-browser dist/BananaBrowser-macOS.dmg
```

### Custom Adblock Filter Lists
Add any standard EasyList / uBlock Origin / Adblock Plus filter rules to:
```text
%LOCALAPPDATA%\BananaBrowser\custom_filters.txt
```
Banana Shield automatically compiles your custom rules into its FlatBuffers network filter engine on startup.

---

## Release History & What's New by Version

| Version | Binary Size | Key Engineering Milestones & New Capabilities |
| :--- | :---: | :--- |
| **[`v1.0.2`](https://github.com/duongbirken2510/Banana-Browser/releases/tag/v1.0.2)** *(Latest)* | **`~3.85 MB` (Win) / `~4.36 MB` (Mac)** | **Chrome-Style Tab-Bar Double-Click Maximize/Restore & Webpage `F12` Developer Tools (`src/ui_html.rs` · `src/main.rs` · `src/shield.rs`)**: Fixed Win32 `WM_NCLBUTTONDOWN` drag-capture conflict by introducing a `4px` pointer-movement drag threshold across all empty tab-bar surfaces so double-clicking anywhere on open tab-strip space instantaneously toggles Maximize / Restore just like Google Chrome; unlocked **`F12` / `Ctrl+Shift+I` / Right-Click `Inspect` Developer Tools** on live website tabs (`0 MB` idle RAM when closed, while keeping the internal browser shell UI locked) (`27/27` deterministic CI self-tests). |
| **[`v1.0.1`](https://github.com/duongbirken2510/Banana-Browser/releases/tag/v1.0.1)** | **`~3.84 MB` (Win) / `~4.36 MB` (Mac)** | **60fps Drag-and-Drop Profile Reordering (`⠿`), 1-Click Move-to-Top (`⤒` / `↑` / `↓`) & Instant Profile Quick-Search (`src/containers.rs` · `src/ui_html.rs` · `src/main.rs`)**: Added pointer-captured 60fps Drag-and-Drop profile reordering with smooth auto-scroll, hover `⤒` Move-to-Top / `↑` / `↓` step controls (`Shift+Click ↑` jumps straight to `#1`, persisted to `profiles.json` while keeping `Private` anchored last), an auto-appearing **Quick Profile Filter** (`Enter` opens the top match in `< 1 ms`) for power users running 6–24 profiles, and Light-Theme hover polish (`26/26` deterministic CI self-tests). |
| **[`v1.0.0`](https://github.com/duongbirken2510/Banana-Browser/releases/tag/v1.0.0)** | **`~3.83 MB` (Win) / `~4.35 MB` (Mac)** | **Native Rust `Bab MCP` Server (`--mcp`), Profile-Scoped AI Firewall, 256-bit Loopback Auth & SmartScreen / Mark-of-the-Web Security Hardening (`src/mcp.rs` · `src/containers.rs` · `src/downloader.rs` · `src/dns.rs` · `src/shield.rs` · `src/ui_html.rs`)**: Embedded a zero-Node.js native Rust **Model Context Protocol (`MCP`)** server (`BananaBrowser.exe --mcp`, supporting both newline-delimited and `Content-Length` JSON-RPC 2.0 stdio framing for **Claude Desktop, Cursor, Antigravity & Windsurf**) with 8 token-optimized tools (`bab_list_profiles`, `bab_list_tabs`, `bab_open_url`, `bab_read_page` Clean Markdown + interactive `[ref=1..N]` cutting ~85% tokens, `bab_click`, `bab_fill`, `bab_translate_text`, and `bab_hibernate_tabs` `0-MB` reclamation); enforced a **Rust Profile AI Firewall** (`Personal` & `Private` profiles locked by default, 256-bit `BCryptGenRandom`/`/dev/urandom` bearer token, `HTTP 403` Anti-DNS-Rebinding/CSRF rejection, and `file://` block); and enabled **WebView2 SmartScreen Reputation + NTFS `Mark-of-the-Web` (`Zone.Identifier`)** malware scanning on downloaded files (`25/25` deterministic CI self-tests). |
| **[`v0.9.8`](https://github.com/duongbirken2510/Banana-Browser/releases/tag/v0.9.8)** | **`~3.55 MB` (Win) / `~4.15 MB` (Mac)** | **Frecency Omnibox Autocomplete (`vnex → vnexpress.net`, `face → facebook.com`), Zero-Bloat Browsing History (`Ctrl+H` / `⌘+Y`) & Full Bookmark Folder CRUD (`src/history.rs` · `src/bookmarks.rs` · `src/shield.rs` · `src/ui_html.rs`)**: Added a `~150 KB`-RAM Frecency Browsing History store (`history.json`, capped at 1,500 deduplicated entries, strict 0-trace Private/Incognito guard, `1h / 24h / Profile / All` clearing, and `Ctrl+H` / `⌘+Y` History Panel); instant **Chrome-style Inline Ghost Domain Completion** + **6-row Omnibox Suggestion Dropdown** (ranking Open Tabs, Bookmarks, Frecency History, Speed Dial & Curated Popular Sites—rendered via a zero-RAM Closed-Shadow-DOM mirror over live webpages with `0px` page shift); and full **Bookmark Folder Creation, Nested Subfolders (`/`), Rename, Safe Delete & Chrome `★` Star Folder Picker** (`23/23` deterministic CI self-tests). |
| **[`v0.9.7`](https://github.com/duongbirken2510/Banana-Browser/releases/tag/v0.9.7)** | **`~3.5 MB` (Win) / `~4.1 MB` (Mac)** | **CSP-Immune Native Rust Multi-Tier Translation Engine (`src/translator.rs` · `src/shield.rs` · `src/main.rs`)**: Replaced webpage-side cross-origin `fetch()` calls (which were blocked by strict `Content-Security-Policy: connect-src 'self'` headers and `gtx` HTTP 429 limits) with a zero-dependency **3-Tier Native Rust TLS Translation Engine** (`WinHTTP` TLS 1.3 on Windows + `/usr/bin/curl` SecureTransport on macOS: Tier 1 single-request batch `POST` via `clients5.google.com`, Tier 2 `gtx`, Tier 3 `MyMemory`, with automatic per-container proxy routing), plus smart source-language ordering (`VI → EN` prioritized first when highlighting Vietnamese text) and **21-stage** deterministic CI self-tests. |
| **[`v0.9.6`](https://github.com/duongbirken2510/Banana-Browser/releases/tag/v0.9.6)** | **`~3.45 MB` (Win) / `~4.05 MB` (Mac)** | **Right-Click Context Translate (`Selection & Page → VI / EN`), Contextual Omnibox Translate Pill, Chrome SVG Circular Download Ring & `Light / Dark / System` Theme (`src/shield.rs` · `src/ui_html.rs` · `src/bookmarks.rs` · `src/main.rs`)**: Added native WebView2 Right-Click Context Menu actions (`Translate Selection → Vietnamese / English` & `Translate Page → Vietnamese / English`) + cross-platform floating selection pill (`🍌 → VI | → EN`) and interactive floating translation card (`[🇻🇳 Tiếng Việt | 🇺🇸 English]` toggle & `📋 Copy`); hid the Omnibox translate button unless page translation is active (1-click restore original); upgraded the toolbar Download button with a **Chrome-style animated SVG circular progress ring** (orbital indeterminate spinner, determinate `0%–100%` radial stroke, and `3.6s` emerald `✓` completion flash at `0%` idle GPU); added persistent **Chrome Material You Light / Dark / System (`Auto`) themes** synced across browser UI, native Win32/macOS popup menus, and WebView2 `SetPreferredColorScheme`; and expanded deterministic CI to **20 self-tests**. |
| **[`v0.9.5`](https://github.com/duongbirken2510/Banana-Browser/releases/tag/v0.9.5)** | **`~3.4 MB` (Win) / `~4.0 MB` (Mac)** | **3-Layer Smart Popup & Anti-Click-Hijack Shield (`src/shield.rs` · `src/settings.rs` · `src/main.rs` · `src/ui_html.rs`)**: Neutralizes transparent full-viewport click-trap overlays (`pointerdown` capture), blocks synthetic `!e.isTrusted` `<a target="_blank">.click()` popunders, and filters cross-domain `window.open` click-hijacks + 110+ ad/popunder networks (`Monetag`, `OnClickAds`, `AdMaven`, `Adsterra`, `PopAds`...) at `0 MB` extra RAM—while automatically allowing real user-clicked links and trusted **OAuth / SSO / Payment Checkout** flows (`Google`, `Apple`, `Microsoft`, `GitHub`, `Zalo`, `PayPal`, `Stripe`, `VNPAY`, `MoMo`); adds `Smart` / `Strict` / `Off` modes, per-site **Allow Site** whitelist, **Recently Blocked Popups (`↗ Open Once`)**, and **19-stage** deterministic CI self-tests. |
| **[`v0.9.4`](https://github.com/duongbirken2510/Banana-Browser/releases/tag/v0.9.4)** | **`~3.3 MB` (Win) / `~3.9 MB` (Mac)** | **Per-Profile Customizable Homepage (`Speed Dial`), Custom Home URL, Persistent Pinned Tabs, Native Tab Audio Mute (`Ctrl+M`) & Right-Click Dark Tab Menu (`src/homepage.rs` · `src/shield.rs` · `src/ui_html.rs`)**: Customize up to 16 Homepage shortcuts independently per Multi-Account Profile (`speed_dial.json` — live favicons, hover `✎` Edit / `‹` `›` Reorder / `✕` Remove, 1-click pick from Profile Bookmarks, `↺ Reset Defaults`, and optional **Custom Home & Startup URL** via toolbar `🏠` / `Alt+Home` at `0 MB` extra RAM); **Chrome-style `42px` Pinned Tabs** persisted across restarts (`pinned_tabs.json`) at `0 MB` hibernated startup RAM and protected from accidental close; **1-Click Speaker `🔊/🔇` Tab Audio Mute (`Ctrl+M`)** powered by native WebView2 `ICoreWebView2_8::SetIsMuted` + `IsDocumentPlayingAudioChanged` on Windows and HTML5 media/audio hooks on macOS `WKWebView`; zero-clipping **Right-Click Native Dark Tab Context Menu** (**Win32 `TrackPopupMenuEx`** & **macOS `NSMenu`**); and **18-stage** deterministic CI self-tests. |
| **[`v0.9.3`](https://github.com/duongbirken2510/Banana-Browser/releases/tag/v0.9.3)** | **`~3.2 MB` (Win) / `~3.8 MB` (Mac)** | **Chrome Elastic Tab Strip, Mouse-Wheel Scroll, All-Tabs Search (`Ctrl+Shift+A`), Persistent Download History & Custom Download Folder (`src/ui_html.rs` · `src/downloader.rs` · `src/settings.rs`)**: Elastic Chrome tab sizing (`210px → 76px`, active `120px`, misclick-proof `✕` hiding on compact inactive tabs) + smooth **mouse-wheel horizontal scrolling** with persistent `scrollLeft`, `‹` `›` overflow arrows, and auto-reveal on new tabs; top-left `⌄` **All Open Tabs Search** (`Ctrl+Shift+A` / `⌘+Shift+A`), Middle-Click tab close, and `Ctrl+Tab` / `Ctrl+1..9` (`⌘+1..9`) hotkeys; persistent **`downloads_history.json`** (`Ctrl+J` / `⌘+Shift+J`) with `Open` / `Folder` / search / clear + **Custom Default Download Folder** via zero-bloat native OS Folder Picker (**Win32 `IFileOpenDialog`** & **macOS Finder**); and **17-stage** deterministic CI self-tests. |
| **[`v0.9.2`](https://github.com/duongbirken2510/Banana-Browser/releases/tag/v0.9.2)** | **`~3.2 MB` (Win) / `~3.8 MB` (Mac)** | **Per-Profile Isolated Bookmarks Bar, `1:1` Brave/Chrome Multi-Profile Mapping & Cross-Profile Search (`src/bookmarks.rs` · `src/main.rs` · `src/ui_html.rs`)**: Scoped bookmarks to each isolated Multi-Account Container (`container_id`), dynamically switching the `28px` Bookmarks Bar in `0 ms` per active tab (and auto-collapsing on empty profiles); mapped `Default` + secondary Brave/Chrome profiles (`Profile 1`, `Profile 2`, ...) `1:1` into their own isolated Banana Containers with automatic boot-time splitting of legacy merged folders; added `[This Profile] / [All Profiles]` search routing cross-profile bookmarks directly into their owning container & proxy; and expanded deterministic CI to **16 self-tests**. |
| **[`v0.9.1`](https://github.com/duongbirken2510/Banana-Browser/releases/tag/v0.9.1)** | **`~3.2 MB` (Win) / `~3.8 MB` (Mac)** | **Grouped Bookmark Folders, Native Multi-Level Dropdown Menus, Auto `»` Overflow & Compact Icon-Only Bar (`src/bookmarks.rs` · `src/ui_html.rs`)**: Grouped imported folders into clean `📁 Folder ▾` pills while preserving multi-level `Parent/Subfolder` hierarchies; partitioned `Other Bookmarks` (`Dấu trang khác`) into a right-pinned folder button; added `ResizeObserver` exact-fit measurement with a dynamic **`»` overflow button** (zero clipped pills); built `0.1 ms` zero-clipping native OS multi-level popup menus (**Win32 Dark `TrackPopupMenuEx`** & **macOS `NSMenu`**) with nested `Subfolder ▶` flyouts & `★ Bookmark Current Tab Here`; added **Compact Icon-Only Mode** fitting 25–35+ sites per row; and expanded deterministic CI to **15 self-tests**. |
| **[`v0.9.0`](https://github.com/duongbirken2510/Banana-Browser/releases/tag/v0.9.0)** | **`~3.2 MB` (Win) / `~3.7 MB` (Mac)** | **1-Click Brave / Chrome / Edge Bookmarks & Settings Importer, `28px` Bookmarks Bar (`Ctrl+D`) & Default Browser Engine (`src/bookmarks.rs` · `src/installer.rs` · `src/main.rs`)**: Added persistent `bookmarks.json`, Omnibox `★` star (`Ctrl+D` / `⌘+D`), non-overlapping `28px` Chrome Bookmarks Bar, and searchable Bookmarks Manager; 1-click auto-detection & migration from **Brave, Google Chrome, Microsoft Edge, Cốc Cốc & `.HTML`** (importing Bookmarks, Folders, Multi-Account Profiles, Brave Shields Custom Adblock Rules, Default Search Engine `Google`/`Brave`/`DuckDuckGo`/`Bing`, and `DoH`); zero-UAC Windows 10/11 & macOS Default Browser registration (`http`, `https`, `.html`, `.pdf`, `.svg`, `.webp`) + 1-click `ms-settings:defaultapps` shortcut; `< 5 ms` **Single-Instance Tab Forwarding** (`instance.lock` loopback IPC) so external app links open as tabs in your existing window; and **14-stage** deterministic CI self-tests. |
| **[`v0.8.2`](https://github.com/duongbirken2510/Banana-Browser/releases/tag/v0.8.2)** | **`~3.1 MB` (Win) / `~3.6 MB` (Mac)** | **macOS `WKWebView` Iframe Phantom-Tab Fix & Google Default Search (`src/main.rs` · `src/shield.rs`)**: Fixed upstream `wry 0.48` macOS `WKNavigationDelegate` subframe routing so embedded `<iframe>`s (`accounts.google.com`, `about:blank`, embeds) load undisturbed inside the page without spawning unwanted tabs, while genuine user `<a target="_blank">`, `⌘ + Click`, Middle-Click, and user-gesture `window.open` open cleanly with burst deduplication; switched default Omnibox & `New Tab` search engine to **Google (`https://www.google.com`)**; and expanded deterministic CI verification to **13 self-tests**. |
| **[`v0.8.1`](https://github.com/duongbirken2510/Banana-Browser/releases/tag/v0.8.1)** | **`~3.1 MB` (Win) / `~3.6 MB` (Mac)** | **1-Click Secure DNS (`DoH + TLS 1.3 ECH`) & Chrome Right-Popover UI Overhaul (`src/dns.rs` · `src/ui_html.rs`)**: Added zero-RAM 1-Click Encrypted DNS (`Cloudflare 1.1.1.1`, `AdGuard DNS`, `Google 8.8.8.8`) + TLS 1.3 `EncryptedClientHello` (`ECH`) & `UseDnsHttpsSvcb` with literal-IP RFC 8484 bootstrap and live millisecond DoH verifier; replaced the full-width horizontal drawer with a **right-aligned `368px` Chrome Popover / Side Panel** + authentic `⋮` Chrome vertical menu (zero dead horizontal space, zero vertical page jump); added global `color-scheme: dark` `5px` slim scrollbars; redesigned `banana://newtab` into a clean minimalist Chrome layout with interactive micro-pills; and expanded the deterministic test suite to **12 self-tests**. |
| **[`v0.8.0`](https://github.com/duongbirken2510/Banana-Browser/releases/tag/v0.8.0)** | **`~3.0 MB` (Win) / `~3.6 MB` (Mac)** | **Per-Profile HTTP & SOCKS5 Authenticated Proxy Isolation (`src/proxy.rs`)**: Assign each isolated container profile its own `HTTP` or `SOCKS5` proxy (`ip:port:user:pass`, `socks5:ip:port:user:pass`, `http://user:pass@ip:port`, `socks5://user:pass@ip:port`, or `ip:port`); zero-popup local loopback Rust relay (`0 KB` crate bloat) handling HTTP Basic Auth & RFC 1929 SOCKS5 Auth + remote DNS (`ATYP = 0x03`); live atomic proxy hot-swapping without wiping profile cookies; WebRTC UDP IP-leak guard (`disable_non_proxied_udp`); macOS 14+ dynamic `Network.framework` `WKWebsiteDataStore` proxy binding; masked UI proxy pills (`IP`) + **1-Click Live Exit IP Tester**; and **11-stage** deterministic engine self-tests. |
| **[`v0.7.0`](https://github.com/duongbirken2510/Banana-Browser/releases/tag/v0.7.0)** | **`~2.9 MB` (Win) / `~3.2 MB` (Mac)** | **Native macOS Universal (`Apple Silicon arm64` + `Intel x86_64`) & Cross-Platform Engine**: Full macOS `.DMG` & Retina `.app` bundle powered by Apple `WKWebView`; Brave `adblock-rust` `content-blocking` compiler generating native WebKit C++ bytecode `WKContentRuleList` blockers; per-tab 128-bit `WKWebsiteDataStore` Multi-Account Cookie Isolation (`macOS 14+`); XNU `proc_pid_rusage` `phys_footprint` RAM inspector + `0-MB` `WebContent` tab teardown; native AppKit Traffic Lights inset (`🔴 🟡 🟢`) & Menu Bar (`⌘C`/`⌘V`/`⌘T`/`⌘W`/`⌘L`/`⌥A`); 4-thread HTTP Range Turbo Downloader + `yt-dlp_macos` + Homebrew `ffmpeg`/`node` bridge; and 1-second Mach-O atomic OTA self-updater. |
| **[`v0.6.2`](https://github.com/duongbirken2510/Banana-Browser/releases/tag/v0.6.2)** | **`2.96 MB`** | **Full Multi-Account Profile CRUD Manager & Frameless Chrome Material UI**: Create up to 24 custom isolated profiles (`profiles.json`), rename/recolor live, 2-step cookie wipe & profile deletion, connected Material You folder tabs with real favicons, and 100% monochrome SVG vector UI. |
| **[`v0.4.0`](https://github.com/duongbirken2510/Banana-Browser/releases/tag/v0.4.0)** | **`2.83 MB`** | **2-Tier Smart Media Sniffer & 4-Thread Turbo Downloader (`src/downloader.rs`)**: Zero-overhead (`< 0.001 ms`) COM + HTML5 `<video>`/`<audio>` detection for open `.mp4`, `.webm`, `.mp3`, `.m4a`, `.wav`, and non-DRM `.m3u8` HLS streams (`100%` DRM/EME-respecting); IDM-style **4-thread parallel `WinHTTP` `HTTP 206` byte-range acceleration**; automatic open HLS `.ts` segment merger; direct URL turbo input; and an optional 1-click external **`yt-dlp.exe`** plugin bridge (`100%` DMCA-clean core repo). Expanded deterministic engine suite to **9 self-tests**. |
| **[`v0.3.0`](https://github.com/duongbirken2510/Banana-Browser/releases/tag/v0.3.0)** | **`2.75 MB`** | **1-Click Zero-UAC Windows Setup & Retina `.ICO` (`src/installer.rs` + `build.rs`)**: Dual-edition distribution (`BananaBrowser-Setup-x64.exe` & `BananaBrowser-Portable-x64.exe`); sub-second (`0.25s`) user-space installation to `%LOCALAPPDATA%\Programs\BananaBrowser\`; automatic **Desktop & Start Menu `.lnk` shortcut creation** via COM `IShellLinkW` + `SHGetKnownFolderPath` (compatible with OneDrive-redirected Desktops); 6-layer Retina `.ICO` (`16px → 256px`) compiled into PE resources + live taskbar icon; Windows *Installed Apps* 1-click uninstaller; and in-app `📌 Create Desktop Icon` action. |
| **[`v0.2.0`](https://github.com/duongbirken2510/Banana-Browser/releases/tag/v0.2.0)** | **`2.66 MB`** | **Silent `WinHTTP` TLS 1.3 GitHub OTA Self-Updater & English-Default Persistent UI (`src/updater.rs` + `src/settings.rs`)**: Zero-dependency background GitHub Releases checker (`0 KB` HTTP crate bloat, zero 24/7 background Windows services); pre-staged `%TEMP%` download with **PE64 `MZ` + `PE\0\0` magic-byte integrity verification**; non-intrusive golden `⬆️ Update` toolbar pill; **1-second atomic binary hot-swap & auto-restart** with two-phase boot garbage collection; **100% English-default international UI** out of the box; and persistent disk preferences (`settings.json` for `EN / VI` language, Gaming RAM Cap, default Container, and auto-update). |
| **[`v0.1.0`](https://github.com/duongbirken2510/Banana-Browser/releases/tag/v0.1.0)** | **`2.55 MB`** | **Initial Open-Source Rust Browser Core**: Zero-GC Rust native host + shared OS WebView2 hardware `AV1`/`VP9`/`HEVC` 4K60 engine (`71.42 MB` cold-start Working Set); Manifest V3-immune **Brave `adblock-rust` (`v0.14` FlatBuffers)** hooked at COM `ICoreWebView2::WebResourceRequested`; **5 hardware-isolated Multi-Account Containers** in one window (`Personal`, `Shop 1`, `Shop 2`, `Work`, `Private`); true **`0-MB` background tab hibernation**, Win32 `EmptyWorkingSet` trimmer, `EcoQoS` E-core scheduling & Hard Gaming RAM Caps (`500 MB / 800 MB / 1.2 GB`); **`~0% GPU` Audio-Only Video Mode** & 1-click `PiP`; `Alt + A` inline bilingual translator, instant offline article digest, `fbclid`/`utm_*` URL tracker stripper, and `< 0.01 ms` offline anti-phishing shield. |

---

## Documentation

- [**Live Windows 11 Kernel Benchmark Report (`EN` / `VI` + Raw CSV)**](docs/benchmarks/BENCHMARK_REPORT_EN.md)
- [**10-Chapter Product & Technical Whitepaper**](info/Introduce_BananaBrowser.md)
- [**Full Release Notes & Version History (`v0.1.0` – `v1.0.2`)**](RELEASE_NOTES.md)
- [**Changelog (`CHANGELOG.md`)**](CHANGELOG.md)

---

## Open-Source License & Author

<div align="center">
  <img src="docs/media/banana_cta_banner.png" alt="Banana Browser Open-Source Project by Duong Birken" width="100%" />
</div>

Released under the [**MIT License**](LICENSE).  
Created and maintained by **Duong Birken** ([https://duongbirken.deta.vn](https://duongbirken.deta.vn)). Contributions, issues, and filter-list improvements are warmly welcome!
