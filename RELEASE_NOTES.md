# Banana Browser — Release Notes & Complete Version History (`v0.1.0` → `v1.0.2`)

![Banana Browser Open-Source Rust Engine](docs/media/banana_brand_banner.png)

[![Watch Full 1080p HD Promotional Video](docs/media/banana_browser_preview.gif)](docs/media/banana_browser_promo.mp4)

---

## `v1.0.2` *(Latest Release — Chrome Tab-Bar Double-Click Maximize/Restore & Webpage `F12` / Right-Click `Inspect` Developer Tools)*

- **Cross-Platform Editions**:
  - **🍎 `BananaBrowser-macOS-Universal.dmg` *(Recommended for all Macs — Apple Silicon M1/M2/M3/M4 & Intel x86_64)***: Drag-and-drop Retina `Banana Browser.app` disk image powered by Apple's OS-shared `WKWebView` engine (`~4.10 MB` download).
  - **🍎 `BananaBrowser-macOS-AppleSilicon-arm64.dmg` *(Ultra-Light M1/M2/M3/M4 Native Edition)***: Pure `arm64` native build (`~2.59 MB`) for Apple Silicon MacBooks, Mac mini, and Mac Studio.
  - **🪟 `BananaBrowser-Setup-x64.exe` (`~3.85 MB` — Recommended for Windows 10/11)**: 1-Click Zero-UAC Windows installer (`< 0.25s`), automatically creates **Desktop** & **Start Menu** shortcuts, registers in *Windows Installed Apps*, and registers **Windows Default Browser** capabilities (`HTTP`, `HTTPS`, `.html`, `.pdf`).
  - **🪟 `BananaBrowser-Portable-x64.exe` (`~3.85 MB`)**: Zero-install standalone Windows executable (`BananaBrowser.exe --mcp` ready out of the box).
- **What's New in `v1.0.2` (🇬🇧 English & 🇻🇳 Tiếng Việt)**:
  1. **Chrome-Style Tab-Bar Double-Click Maximize / Restore (`src/ui_html.rs`)**: Double-click any empty area of the top Tab Bar to maximize or restore the browser window smoothly—using a `4px` drag-movement threshold so Windows drag capture never swallows double-clicks.
  2. **Built-In Webpage Developer Tools (`F12` · `Ctrl+Shift+I` · Right-Click `Inspect`) (`src/main.rs` · `src/shield.rs`)**: Full Chromium / WebKit Element Inspector, Console, and Network DevTools on all website tabs (`0 MB` extra RAM when closed) (`27/27` deterministic self-tests).

---

## `v1.0.1` *(60fps Drag-and-Drop Profile Reordering `⠿`, 1-Click Pin-to-Top `⤒` & Instant 24-Profile Quick Filter)*

- **Cross-Platform Editions**:
  - **🍎 `BananaBrowser-macOS-Universal.dmg` *(Recommended for all Macs — Apple Silicon M1/M2/M3/M4 & Intel x86_64)***: Drag-and-drop Retina `Banana Browser.app` disk image powered by Apple's OS-shared `WKWebView` engine (`~4.36 MB` download).
  - **🍎 `BananaBrowser-macOS-AppleSilicon-arm64.dmg` *(Ultra-Light M1/M2/M3/M4 Native Edition)***: Pure `arm64` native build (`~2.66 MB`) for Apple Silicon MacBooks, Mac mini, and Mac Studio.
  - **🪟 `BananaBrowser-Setup-x64.exe` (`~3.84 MB` — Recommended for Windows 10/11)**: 1-Click Zero-UAC Windows installer (`< 0.25s`), automatically creates **Desktop** & **Start Menu** shortcuts, registers in *Windows Installed Apps*, and registers **Windows Default Browser** capabilities (`HTTP`, `HTTPS`, `.html`, `.pdf`).
  - **🪟 `BananaBrowser-Portable-x64.exe` (`~3.84 MB`)**: Zero-install standalone Windows executable (`BananaBrowser.exe --mcp` ready out of the box).
- **What's New in `v1.0.1` (🇬🇧 English & 🇻🇳 Tiếng Việt)**:
  1. **60fps Drag-and-Drop Profile Reordering (`⠿`) & 1-Click Move-to-Top (`⤒` / `↑` / `↓`) (`src/containers.rs` · `src/ui_html.rs`)**: Grab the `⠿` handle on any profile card to drag it smoothly up or down (auto-scrolling long lists), or click **`⤒`** on hover to jump a profile straight to `#1` at the top of your list—persisted permanently in `profiles.json` while keeping `Private` anchored at the bottom.
  2. **Instant Profile Quick-Filter (`Enter` to Open)**: Automatically displays a `0-ms` search bar whenever you manage 6 or more profiles—type `duong` or `tigi` and press `Enter` to open that isolated profile immediately (`26/26` deterministic self-tests).

---

## `v1.0.0` *(Native Rust `Bab MCP` Server for AI Agents, Profile-Scoped AI Firewall & SmartScreen / Mark-of-the-Web Malware Hardening)*

- **Cross-Platform Editions**:
  - **🍎 `BananaBrowser-macOS-Universal.dmg` *(Recommended for all Macs — Apple Silicon M1/M2/M3/M4 & Intel x86_64)***: Drag-and-drop Retina `Banana Browser.app` disk image powered by Apple's OS-shared `WKWebView` engine (`~4.35 MB` download).
  - **🍎 `BananaBrowser-macOS-AppleSilicon-arm64.dmg` *(Ultra-Light M1/M2/M3/M4 Native Edition)***: Pure `arm64` native build (`~2.65 MB`) for Apple Silicon MacBooks, Mac mini, and Mac Studio.
  - **🪟 `BananaBrowser-Setup-x64.exe` (`~3.83 MB` — Recommended for Windows 10/11)**: 1-Click Zero-UAC Windows installer (`< 0.25s`), automatically creates **Desktop** & **Start Menu** shortcuts, registers in *Windows Installed Apps*, and registers **Windows Default Browser** capabilities (`HTTP`, `HTTPS`, `.html`, `.pdf`).
  - **🪟 `BananaBrowser-Portable-x64.exe` (`~3.83 MB`)**: Zero-install standalone Windows executable (`BananaBrowser.exe --mcp` ready out of the box).
- **What's New in `v1.0.0` (🇬🇧 English & 🇻🇳 Tiếng Việt)**:
  1. **Zero-Node.js Native Rust `Bab MCP` Server (`BananaBrowser.exe --mcp` — `src/mcp.rs` · `src/shield.rs` · `src/main.rs`)**: Built-in Model Context Protocol (`JSON-RPC 2.0` over `stdio`, auto-detecting both line-delimited and `Content-Length` framing) for **Claude Desktop, Cursor, Antigravity & Windsurf**. Exposes 8 token-optimized tools (`bab_list_profiles`, `bab_list_tabs`, `bab_open_url`, `bab_read_page`, `bab_click`, `bab_fill`, `bab_translate_text`, and `bab_hibernate_tabs`), extracting ad-free **Clean Markdown + numbered interactive `[ref=1..N]` targets** (`~85%` fewer LLM tokens vs raw HTML/DOM) and auto-hibernating finished AI tabs to `0 MB` physical RAM.
  2. **Rust Profile-Scoped AI Firewall & 256-bit Loopback Auth (`src/containers.rs` · `src/mcp.rs`)**: Disabled by default (`0%` background socket when OFF). When enabled, `Personal` and `Private` profiles remain **locked at the Rust layer** (`ERR_PROFILE_LOCKED`) so AI agents can ONLY see and control explicitly unlocked workspace profiles (`Work`, `AI Worker`, `Shop 1` + dedicated proxy), protected by a 256-bit `BCryptGenRandom`/`/dev/urandom` bearer token, `HTTP 403` Anti-DNS-Rebinding/CSRF browser rejection, and local `file://` access blocks.
  3. **Evergreen Zero-Day Engine Security + Windows SmartScreen & `Mark-of-the-Web` (`Zone.Identifier`) (`src/dns.rs` · `src/downloader.rs`)**: Inherits automatic OS Evergreen WebView2 / Apple WebKit zero-day engine patches without waiting for browser rebuilds, enables live WebView2 SmartScreen reputation protection, and tags every downloaded file with privacy-sanitized NTFS **`Zone.Identifier` (`Mark-of-the-Web`)** metadata so **Windows Defender SmartScreen** scans executables before launch (`25/25` deterministic self-tests).

---

## `v0.9.8` *(Smart Omnibox Autocomplete `vnex → vnexpress.net`, Zero-Bloat History `Ctrl+H` & Full Bookmark Folder Creation `📁+`)*

- **Cross-Platform Editions**:
  - **🍎 `BananaBrowser-macOS-Universal.dmg` *(Recommended for all Macs — Apple Silicon M1/M2/M3/M4 & Intel x86_64)***: Drag-and-drop Retina `Banana Browser.app` disk image powered by Apple's OS-shared `WKWebView` engine (`~4.15 MB` download).
  - **🍎 `BananaBrowser-macOS-AppleSilicon-arm64.dmg` *(Ultra-Light M1/M2/M3/M4 Native Edition)***: Pure `arm64` native build (`~2.52 MB`) for Apple Silicon MacBooks, Mac mini, and Mac Studio.
  - **🪟 `BananaBrowser-Setup-x64.exe` (`~3.55 MB` — Recommended for Windows 10/11)**: 1-Click Zero-UAC Windows installer (`< 0.25s`), automatically creates **Desktop** & **Start Menu** shortcuts, registers in *Windows Installed Apps*, and registers **Windows Default Browser** capabilities (`HTTP`, `HTTPS`, `.html`, `.pdf`).
  - **🪟 `BananaBrowser-Portable-x64.exe` (`~3.55 MB`)**: Zero-install standalone Windows executable.
- **What's New in `v0.9.8` (🇬🇧 English & 🇻🇳 Tiếng Việt)**:
  1. **Smart Frecency Omnibox Autocomplete & Inline Ghost Completion (`0 MB` Extra RAM — `src/history.rs` · `src/ui_html.rs` · `src/shield.rs`)**: Start typing `vnex`, `face`, `you`, or `sho` in the Omnibox (or New Tab search box) for instant Chrome-style inline domain completion (`vnexpress.net`, `facebook.com`) + a 6-row suggestion dropdown combining **Open Tabs (`Switch Tab`)**, **Profile Bookmarks**, **Frecency History**, **Speed Dial**, and **Popular Sites**, floating cleanly over live webpages via Closed Shadow DOM without any page jump.
  2. **Zero-Bloat Browsing History (`Ctrl+H` / `⌘+Y` — `history.json`)**: Stores up to 1,500 deduplicated visits locally (`~150 KB` RAM, `0%` idle CPU, strict `0`-trace Private tab isolation) with instant search, per-profile filtering, single-item removal, and `Last 1h` / `24h` / `Profile` / `All` clearing.
  3. **Full Bookmark Folder Creation, Nested Subfolders & `★` Folder Picker (`src/bookmarks.rs` · `src/ui_html.rs`)**: Click **`📁+`** on the `28px` Bookmarks Bar (or inside `Bookmarks & Folders`) to create custom folders and nested subfolders (`Work/Shop 1`), rename or safely delete folders (keeping or removing bookmarks inside), and click **`★` (`Ctrl+D`)** to edit bookmark titles or move them between folders in 1 click (`23/23` deterministic self-tests).

---

## `v0.9.7` *(CSP-Immune Native Rust 3-Tier Translator, 1-Request Full-Page Batch Translation & Smart `VI ↔ EN` Direction Ordering)*

- **Cross-Platform Editions**:
  - **🍎 `BananaBrowser-macOS-Universal.dmg` *(Recommended for all Macs — Apple Silicon M1/M2/M3/M4 & Intel x86_64)***: Drag-and-drop Retina `Banana Browser.app` disk image powered by Apple's OS-shared `WKWebView` engine (`~4.1 MB` download).
  - **🍎 `BananaBrowser-macOS-AppleSilicon-arm64.dmg` *(Ultra-Light M1/M2/M3/M4 Native Edition)***: Pure `arm64` native build (`~2.5 MB`) for Apple Silicon MacBooks, Mac mini, and Mac Studio.
  - **🪟 `BananaBrowser-Setup-x64.exe` (`~3.5 MB` — Recommended for Windows 10/11)**: 1-Click Zero-UAC Windows installer (`< 0.25s`), automatically creates **Desktop** & **Start Menu** shortcuts, registers in *Windows Installed Apps*, and registers **Windows Default Browser** capabilities (`HTTP`, `HTTPS`, `.html`, `.pdf`).
  - **🪟 `BananaBrowser-Portable-x64.exe` (`~3.5 MB`)**: Zero-install standalone Windows executable.
- **What's New in `v0.9.7` (🇬🇧 English & 🇻🇳 Tiếng Việt)**:
  1. **100% CSP/CORS-Immune Native Rust Translation Engine (`src/translator.rs`)**: Moved translation networking out of webpage JavaScript into native Rust (`WinHTTP` TLS 1.3 on Windows & `/usr/bin/curl` SecureTransport on macOS) so Right-Click Selection Translate and Full-Page Translate work reliably on **100% of strict-CSP websites** (GitHub, Cloudflare, enterprise portals, local HTML files) while respecting per-profile proxy isolation.
  2. **3-Tier Failover & 1-Request Batch Page Translation (`~100 ms`)**: Uses single-request batch `POST` (`clients5`) to translate up to 22 paragraphs at once without HTTP 429 rate limits, backed by automatic Tier 2 (`gtx`) and Tier 3 (`MyMemory`) failover.
  3. **Smart Target-Language Prioritization (`21/21` Self-Tests)**: Automatically prioritizes **`→ English`** first when highlighting Vietnamese text and **`→ Vietnamese`** first when highlighting foreign text.

---

## `v0.9.6` *(Right-Click Selection & Page Translate `VI / EN`, Zero-Clutter Contextual Omnibox, Chrome SVG Circular Download Ring & `Light / Dark / Auto` Theme)*

- **Cross-Platform Editions**:
  - **🍎 `BananaBrowser-macOS-Universal.dmg` *(Recommended for all Macs — Apple Silicon M1/M2/M3/M4 & Intel x86_64)***: Drag-and-drop Retina `Banana Browser.app` disk image powered by Apple's OS-shared `WKWebView` engine (`~4.05 MB` download).
  - **🍎 `BananaBrowser-macOS-AppleSilicon-arm64.dmg` *(Ultra-Light M1/M2/M3/M4 Native Edition)***: Pure `arm64` native build (`~2.48 MB`) for Apple Silicon MacBooks, Mac mini, and Mac Studio.
  - **🪟 `BananaBrowser-Setup-x64.exe` (`~3.45 MB` — Recommended for Windows 10/11)**: 1-Click Zero-UAC Windows installer (`< 0.25s`), automatically creates **Desktop** & **Start Menu** shortcuts, registers in *Windows Installed Apps*, and registers **Windows Default Browser** capabilities (`HTTP`, `HTTPS`, `.html`, `.pdf`).
  - **🪟 `BananaBrowser-Portable-x64.exe` (`~3.45 MB`)**: Zero-install standalone Windows executable.
- **What's New in `v0.9.6` (🇬🇧 English & 🇻🇳 Tiếng Việt)**:
  1. **Right-Click Selection & Full-Page Translate (`→ Vietnamese / English` — `src/shield.rs` · `src/main.rs`)**: Highlight any text and right-click (or tap the subtle `🍌 → VI | → EN` selection pill) to open an instant floating translation popover with live **`[🇻🇳 Tiếng Việt | 🇺🇸 English]`** switching and 1-click **`📋 Copy`**. Right-clicking anywhere without a text selection offers **`🌐 Translate Page → Vietnamese`** and **`🌐 Translate Page → English`**.
  2. **Clean Contextual Omnibox Translate Pill (`src/ui_html.rs`)**: The Omnibox translate icon now stays completely hidden during normal browsing to keep the URL bar clean, appearing **only when page translation is active** on the current tab so you can restore the original page in 1 click (with quick `→ VI` / `→ EN` triggers also available in the `⋮` Menu and via `Alt+A` / `⌥+A`).
  3. **Chrome-Style Circular Download Progress Ring (`src/ui_html.rs`)**: Upgraded the toolbar Downloads button with an animated `28×28px` SVG radial ring—spinning smoothly while `yt-dlp` extracts streams, filling `0% → 100%` in real time during active downloads, flashing an emerald **`✓`** ring for `3.6s` upon completion, and returning to **`0% CPU/GPU`** when idle.
  4. **Chrome Material You `Light · Dark · Auto` Themes (`src/ui_html.rs` · `src/settings.rs` · `src/bookmarks.rs`)**: Switch effortlessly between **Dark (`🌙`)**, **Light (`☀️`)**, and **System (`Auto`)** right from the `⋮` Menu—synchronizing the tab strip, Pill Omnibox, Speed Dial cards, Win32/macOS native context menus, and website `prefers-color-scheme` (`20/20` deterministic self-tests).

---

## `v0.9.5` *(3-Layer Smart Popup & Anti-Click-Hijack Shield, `Smart / Strict / Off` Modes, OAuth Pass-Through & 1-Click `Open Once`)*

- **Cross-Platform Editions**:
  - **🍎 `BananaBrowser-macOS-Universal.dmg` *(Recommended for all Macs — Apple Silicon M1/M2/M3/M4 & Intel x86_64)***: Drag-and-drop Retina `Banana Browser.app` disk image powered by Apple's OS-shared `WKWebView` engine (`~4.0 MB` download).
  - **🍎 `BananaBrowser-macOS-AppleSilicon-arm64.dmg` *(Ultra-Light M1/M2/M3/M4 Native Edition)***: Pure `arm64` native build (`~2.45 MB`) for Apple Silicon MacBooks, Mac mini, and Mac Studio.
  - **🪟 `BananaBrowser-Setup-x64.exe` (`~3.4 MB` — Recommended for Windows 10/11)**: 1-Click Zero-UAC Windows installer (`< 0.25s`), automatically creates **Desktop** & **Start Menu** shortcuts, registers in *Windows Installed Apps*, and registers **Windows Default Browser** capabilities (`HTTP`, `HTTPS`, `.html`, `.pdf`).
  - **🪟 `BananaBrowser-Portable-x64.exe` (`~3.4 MB`)**: Zero-install standalone Windows executable.
- **What's New in `v0.9.5` (🇬🇧 English & 🇻🇳 Tiếng Việt)**:
  1. **3-Layer Anti-Click-Hijack & Popunder Engine (`0 MB` Extra RAM — `src/shield.rs` · `src/main.rs`)**: Eliminates the #1 annoyance on streaming, comic, free-proxy, and file-hosting websites—where clicking a video *Play* button or empty space opens unwanted third-party ad/betting tabs:
     - **Layer 1 (Invisible Click-Trap Remover)**: Detects and strips transparent full-screen `fixed`/`absolute` click-hijack overlays before `click` events fire.
     - **Layer 2 (Synthetic `!e.isTrusted` Anchor Guard)**: Blocks scripted `a.click()` popunders while allowing genuine human clicks (`Ctrl/⌘+Click`, `Middle-Click`, and visible `<a target="_blank">` links).
     - **Layer 3 (`window.open` & Native Popup Firewall + 110+ Ad/Popunder Rules)**: Blocks timer/onload popups, cross-domain click-hijacked `window.open`, and global popunder networks (`Monetag`, `OnClickAds`, `AdMaven`, `AdCash`, `Evadav`, `RichAds`, `RollerAds`, `PopAds`, `Adsterra`...) while seamlessly passing **OAuth / SSO / Payment Checkout** windows (`Google`, `Facebook OAuth`, `Apple`, `Microsoft`, `GitHub`, `Zalo`, `PayPal`, `Stripe`, `VNPAY`, `MoMo`).
  2. **`Smart / Strict / Off` Controls, Per-Site Whitelist & 1-Click `↗ Open Once` (`src/ui_html.rs` · `src/settings.rs`)**: Inside **`Privacy Shield & DNS 🛡️`**, switch live between **Smart** (default), **Strict** (locks all scripted popups), or **Off**; whitelist trusted internal web apps (`+ Allow Site`); or reopen any recently blocked popup in 1 click (`↗ Open`).
  3. **Expanded Deterministic Self-Test Suite (`19/19` Checks)**: Added offline verification for ad-network popunder blocking, cross-domain click-hijack rejection, OAuth & VNPAY checkout pass-through, and per-domain popup whitelisting.

---

## `v0.9.4` *(Per-Profile Customizable Homepage, Custom Home URL, Persistent Pinned Tabs, Native Tab Audio Mute `Ctrl+M` & Right-Click Tab Menu)*

- **Cross-Platform Editions**:
  - **🍎 `BananaBrowser-macOS-Universal.dmg` *(Recommended for all Macs — Apple Silicon M1/M2/M3/M4 & Intel x86_64)***: Drag-and-drop Retina `Banana Browser.app` disk image powered by Apple's OS-shared `WKWebView` engine (`~3.9 MB` download).
  - **🍎 `BananaBrowser-macOS-AppleSilicon-arm64.dmg` *(Ultra-Light M1/M2/M3/M4 Native Edition)***: Pure `arm64` native build (`~2.4 MB`) for Apple Silicon MacBooks, Mac mini, and Mac Studio.
  - **🪟 `BananaBrowser-Setup-x64.exe` (`~3.3 MB` — Recommended for Windows 10/11)**: 1-Click Zero-UAC Windows installer (`< 0.25s`), automatically creates **Desktop** & **Start Menu** shortcuts, registers in *Windows Installed Apps*, and registers **Windows Default Browser** capabilities (`HTTP`, `HTTPS`, `.html`, `.pdf`).
  - **🪟 `BananaBrowser-Portable-x64.exe` (`~3.3 MB`)**: Zero-install standalone Windows executable.
- **What's New in `v0.9.4` (🇬🇧 English & 🇻🇳 Tiếng Việt)**:
  1. **Per-Profile Customizable Homepage (`Speed Dial`) + Custom Home URL (`src/homepage.rs` · `src/ui_html.rs` · `src/settings.rs`)**: Each isolated Multi-Account Profile (`Personal`, `Shop 1`, `Banle`, `Work`, etc.) can now customize up to **16 Homepage shortcuts** (`speed_dial.json`) independently at **`0 MB` extra RAM**. Hover any tile to **Edit (`✎`)**, **Reorder (`‹` / `›`)**, or **Remove (`✕`)**; click **`+ Add Shortcut`** with 1-click quick-picks from that profile's Bookmarks; restore defaults anytime (`↺ Reset Defaults`); and configure the new toolbar **`🏠` Home button (`Alt+Home`)** to open either Banana Speed Dial or a custom Home/Startup URL.
  2. **Persistent `42px` Chrome Pinned Tabs (`pinned_tabs.json`)**: Pin your essential daily workspaces (Shopee Seller, Zalo, Gmail, Dashboards) to compact `42px` favicon pills anchored on the far left of the tab strip. Pinned tabs are protected from accidental `Ctrl+W` / Middle-Click closing and automatically persist across browser restarts at **`0 MB` hibernated startup RAM** until clicked.
  3. **1-Click Speaker `🔊/🔇` Tab Audio Mute (`Ctrl+M`) & Audio-Aware Memory Watchdog (`src/shield.rs` · `src/main.rs`)**: Event-driven live audio playback detection (`IsDocumentPlayingAudioChanged` on Windows WebView2 + HTML5 media listeners on macOS `WKWebView`) illuminates a clickable **`🔊` / `🔇` speaker badge** directly on audible/muted tabs. Clicking the speaker icon or pressing **`Ctrl+M`** silences the tab at the native Chromium `ICoreWebView2_8::SetIsMuted` / HTML5 media engine level, and background tabs actively playing audio are protected from idle auto-hibernation.
  4. **Zero-Clipping Native Dark Right-Click Tab Context Menu & `18/18` Self-Tests**: Right-clicking any tab opens a native OS dark popup menu (**Win32 `TrackPopupMenuEx`** & **macOS `NSMenu`**) with `Pin / Unpin Tab`, `Mute / Unmute Tab (Ctrl+M)`, `Duplicate Tab`, `Sleep Tab (0 MB RAM)`, `Reload Tab`, `Close Tab`, `Close Other Tabs`, and `Close Tabs to the Right`.

---

## `v0.9.3` *(Chrome Elastic Tab Strip, Mouse-Wheel Scroll, All-Tabs Search `Ctrl+Shift+A`, Persistent Download History & Custom Download Folder)*

- **Cross-Platform Editions**:
  - **🍎 `BananaBrowser-macOS-Universal.dmg` *(Recommended for all Macs — Apple Silicon M1/M2/M3/M4 & Intel x86_64)***: Drag-and-drop Retina `Banana Browser.app` disk image powered by Apple's OS-shared `WKWebView` engine (`~3.8 MB` download).
  - **🍎 `BananaBrowser-macOS-AppleSilicon-arm64.dmg` *(Ultra-Light M1/M2/M3/M4 Native Edition)***: Pure `arm64` native build (`~2.4 MB`) for Apple Silicon MacBooks, Mac mini, and Mac Studio.
  - **🪟 `BananaBrowser-Setup-x64.exe` (`~3.2 MB` — Recommended for Windows 10/11)**: 1-Click Zero-UAC Windows installer (`< 0.25s`), automatically creates **Desktop** & **Start Menu** shortcuts, registers in *Windows Installed Apps*, and registers **Windows Default Browser** capabilities (`HTTP`, `HTTPS`, `.html`, `.pdf`).
  - **🪟 `BananaBrowser-Portable-x64.exe` (`~3.2 MB`)**: Zero-install standalone Windows executable.
- **What's New in `v0.9.3` (🇬🇧 English & 🇻🇳 Tiếng Việt)**:
  1. **Fluid Chrome Tab Strip + Mouse-Wheel Horizontal Scroll + `<` `>` Overflow Arrows (`src/ui_html.rs`)**: Tabs now elastically resize from `210px` down to `76px` (`120px` for the active tab, auto-hiding close `✕` on narrow inactive tabs until hovered to prevent misclicks) so 16–18 tabs fit comfortably on one screen. When 20+ tabs overflow, rolling the **mouse wheel** up/down anywhere over the tab strip glides tabs smoothly left/right without losing scroll position across memory telemetry refreshes, paired with `‹` `›` overflow arrows and automatic smooth scroll to newly opened tabs.
  2. **All Open Tabs Switcher & Instant Tab Search (`⌄` / `Ctrl+Shift+A` / `⌘+Shift+A` + Middle-Click Close + `Ctrl+Tab` / `Ctrl+1..9`)**: Clicking the top-left `⌄` button (or pressing `Ctrl+Shift+A` / `⌘+Shift+A`) opens a dedicated **Open Tabs Search** panel listing every tab with full titles, profile color/proxy badges, `0MB` sleep state, instant search filter, and 1-click background tab closing—plus **Middle-Click** to close any tab and **`Ctrl+Tab` / `Ctrl+Shift+Tab` / `Ctrl+1..9` (`⌘+1..9`)** tab switching across both browser chrome and live webpages.
  3. **Persistent Download History (`downloads_history.json`) & Custom Default Download Folder (`Browse...` — `src/downloader.rs` · `src/settings.rs`)**: Downloaded files now persist across browser restarts (`Ctrl+J` / `⌘+Shift+J`) with file-existence detection, timestamps, instant filename search filter, 1-click **`Open`**, **`Folder`**, single-item removal, and **`Clear History`**—paired with a **Default Download Location** configurator featuring a zero-bloat native OS Folder Picker (**Win32 `IFileOpenDialog`** on Windows 10/11 & **Finder** on macOS), manual path editor, and 1-click reset to OS default `Downloads`.
  4. **Expanded Deterministic Self-Test Suite (`17/17` Checks)**: Added automated verification for persistent `downloads_history.json` serialization, missing-file detection, and runtime custom download directory write-probing.

---

## `v0.9.2` *(Per-Profile Isolated Bookmarks Bar, `1:1` Brave/Chrome Multi-Profile Mapping & Cross-Profile Search)*

- **Cross-Platform Editions**:
  - **🍎 `BananaBrowser-macOS-Universal.dmg` *(Recommended for all Macs — Apple Silicon M1/M2/M3/M4 & Intel x86_64)***: Drag-and-drop Retina `Banana Browser.app` disk image powered by Apple's OS-shared `WKWebView` engine (`~3.8 MB` download).
  - **🍎 `BananaBrowser-macOS-AppleSilicon-arm64.dmg` *(Ultra-Light M1/M2/M3/M4 Native Edition)***: Pure `arm64` native build (`~2.4 MB`) for Apple Silicon MacBooks, Mac mini, and Mac Studio.
  - **🪟 `BananaBrowser-Setup-x64.exe` (`~3.2 MB` — Recommended for Windows 10/11)**: 1-Click Zero-UAC Windows installer (`< 0.25s`), automatically creates **Desktop** & **Start Menu** shortcuts, registers in *Windows Installed Apps*, and registers **Windows Default Browser** capabilities (`HTTP`, `HTTPS`, `.html`, `.pdf`).
  - **🪟 `BananaBrowser-Portable-x64.exe` (`~3.2 MB`)**: Zero-install standalone Windows executable.
- **What's New in `v0.9.2` (🇬🇧 English & 🇻🇳 Tiếng Việt)**:
  1. **Per-Profile Contextual Bookmarks Bar (`0 ms` Tab Switching — `src/bookmarks.rs` · `src/main.rs`)**: Every Multi-Account Container (`Personal`, `Shop 1`, `Shop 2`, `Work`, and custom profiles) now maintains its own dedicated Bookmarks Bar (`container_id`). Switching tabs across profiles updates the `28px` Bookmarks Bar instantaneously, and profiles with `0` bookmarks auto-collapse the bar to reclaim `28px` of vertical screen space.
  2. **`1:1` Multi-Profile Import from Brave / Chrome / Edge + Automatic Legacy Split**: Clicking **`Import`** maps Brave/Chrome's `Default` profile to `Personal` and maps `Profile 1`, `Profile 2`, ... directly into their own isolated Banana Containers (allowing shared sites like Gmail or Seller Center to exist independently in each profile), while automatically splitting legacy `v0.9.0`/`v0.9.1` merged profile folders on startup.
  3. **Cross-Profile Search (`[This Profile] / [All Profiles]`) with Proxy-Safe Profile Routing (`src/ui_html.rs`)**: Switch between searching the active profile's bookmarks or all 24 profiles at once; clicking a bookmark owned by another profile automatically opens it inside **that profile's isolated container & dedicated proxy**.

---

## `v0.9.1` *(Grouped Bookmark Folders, Native Multi-Level Dropdown Menus, Auto `»` Overflow & Compact Icon-Only Bar)*

- **Cross-Platform Editions**:
  - **🍎 `BananaBrowser-macOS-Universal.dmg` *(Recommended for all Macs — Apple Silicon M1/M2/M3/M4 & Intel x86_64)***: Drag-and-drop Retina `Banana Browser.app` disk image powered by Apple's OS-shared `WKWebView` engine (`~3.8 MB` download).
  - **🍎 `BananaBrowser-macOS-AppleSilicon-arm64.dmg` *(Ultra-Light M1/M2/M3/M4 Native Edition)***: Pure `arm64` native build (`~2.4 MB`) for Apple Silicon MacBooks, Mac mini, and Mac Studio.
  - **🪟 `BananaBrowser-Setup-x64.exe` (`~3.2 MB` — Recommended for Windows 10/11)**: 1-Click Zero-UAC Windows installer (`< 0.25s`), automatically creates **Desktop** & **Start Menu** shortcuts, registers in *Windows Installed Apps*, and registers **Windows Default Browser** capabilities (`HTTP`, `HTTPS`, `.html`, `.pdf`).
  - **🪟 `BananaBrowser-Portable-x64.exe` (`~3.2 MB`)**: Zero-install standalone Windows executable.
- **What's New in `v0.9.1` (🇬🇧 English & 🇻🇳 Tiếng Việt)**:
  1. **Grouped `📁 Folder ▾` Pills & Right-Pinned `📁 Other Bookmarks` (`src/bookmarks.rs` · `src/ui_html.rs`)**: Imported Brave/Chrome/Edge folders now collapse cleanly into Chrome-style `📁 Folder ▾` buttons on the `28px` Bookmarks Bar (preserving multi-level `Parent / Child / Grandchild` hierarchies), while `Other Bookmarks` (`Dấu trang khác`) are neatly separated into a dedicated right-side folder button.
  2. **Exact-Fit Responsive `»` Overflow Chevron (`ResizeObserver`)**: Dynamically measures available toolbar width so zero bookmark pills are ever clipped mid-word; any items that exceed the current window width automatically tuck into the **`»` overflow menu** and flow back out smoothly as you resize or maximize the window.
  3. **Zero-Clipping Native OS Multi-Level Dropdown Menus (`Win32 Dark PopupMenu` & `macOS NSMenu`)**: Clicking any `📁 Folder ▾`, `»` overflow button, or `📁 Other Bookmarks` opens a `0.1 ms`, `0 MB`-RAM native dark OS popup menu floating cleanly over live `WebView2` / `WKWebView` pages—complete with nested `Subfolder ▶` flyouts, `★ Bookmark Current Tab Here`, `↗ Open All in New Tabs`, and `🔍 Search in Folder...`.
  4. **1-Click Compact Icon-Only Mode**: Toggle Compact Mode right on the Bookmarks Bar to display crisp `14×14` website favicons (`26px` pills) so **25–35+ sites** fit effortlessly on a single row.

---

## `v0.9.0` *(1-Click Brave/Chrome/Edge Bookmarks & Settings Importer, `28px` Bookmarks Bar & Windows/macOS Default Browser Engine)*

- **Cross-Platform Editions**:
  - **🍎 `BananaBrowser-macOS-Universal.dmg` *(Recommended for all Macs — Apple Silicon M1/M2/M3/M4 & Intel x86_64)***: Drag-and-drop Retina `Banana Browser.app` disk image powered by Apple's OS-shared `WKWebView` engine (`~3.7 MB` download).
  - **🍎 `BananaBrowser-macOS-AppleSilicon-arm64.dmg` *(Ultra-Light M1/M2/M3/M4 Native Edition)***: Pure `arm64` native build (`~2.3 MB`) for Apple Silicon MacBooks, Mac mini, and Mac Studio.
  - **🪟 `BananaBrowser-Setup-x64.exe` (`~3.1 MB` — Recommended for Windows 10/11)**: 1-Click Zero-UAC Windows installer (`< 0.25s`), automatically creates **Desktop** & **Start Menu** shortcuts, registers in *Windows Installed Apps*, and registers **Windows Default Browser** capabilities (`HTTP`, `HTTPS`, `.html`, `.pdf`).
  - **🪟 `BananaBrowser-Portable-x64.exe` (`~3.1 MB`)**: Zero-install standalone Windows executable.
- **What's New in `v0.9.0` (🇬🇧 English & 🇻🇳 Tiếng Việt)**:
  1. **1-Click Brave / Chrome / Edge / Cốc Cốc & `.HTML` Importer (`src/bookmarks.rs`)**: Automatically detects installed browsers on Windows & macOS and imports **all Bookmarks & Folders**, **Extra Multi-Account Profiles** (creating matching isolated Banana Containers), **Brave Shields Custom Adblock Rules** (merged directly into `custom_filters.txt` & live-reloaded into `adblock-rust`), **Default Search Engine** (`Google`, `Brave Search`, `DuckDuckGo`, `Bing`), and **Secure DNS (`DoH`)** settings in `< 50 ms`. Also supports importing any exported `bookmarks.html` file.
  2. **Chrome-Style `28px` Bookmarks Bar & `Ctrl+D` / `⌘+D` Omnibox Star (`src/ui_html.rs`)**: Star any webpage directly from the Pill Omnibox (`★`) or via `Ctrl+D` / `⌘+D`. Saved favorites appear immediately on a clean, non-overlapping `28px` Bookmarks Bar (with middle-click new-tab support and an instant searchable Bookmarks Manager).
  3. **Full Windows 10/11 & macOS Default Browser Support + Single-Instance Tab Forwarding (`src/installer.rs` · `src/main.rs`)**: Registers zero-UAC `HKCU\Software\RegisteredApplications` & `StartMenuInternet` protocol/file handlers (`http`, `https`, `.html`, `.htm`, `.pdf`, `.svg`, `.webp`) and adds a 1-click **`Set as Default Browser`** button opening `ms-settings:defaultapps?registeredAppUser=BananaBrowser`. Clicking links in Zalo, Messenger, Telegram, Word, or Explorer `.html` files now forwards directly into a **new tab of your already-open Banana Browser window** in `< 5 ms` without spawning duplicate windows.

---

## `v0.8.2` *(macOS `WKWebView` Phantom-Tab / Iframe Fix & Google Default Search)*

- **Cross-Platform Editions**:
  - **🍎 `BananaBrowser-macOS-Universal.dmg` *(Recommended for all Macs — Apple Silicon M1/M2/M3/M4 & Intel x86_64)***: Drag-and-drop Retina `Banana Browser.app` disk image powered by Apple's OS-shared `WKWebView` engine (`~3.6 MB` download).
  - **🍎 `BananaBrowser-macOS-AppleSilicon-arm64.dmg` *(Ultra-Light M1/M2/M3/M4 Native Edition)***: Pure `arm64` native build (`~2.3 MB`) for Apple Silicon MacBooks, Mac mini, and Mac Studio.
  - **🪟 `BananaBrowser-Setup-x64.exe` (`~3.1 MB` — Recommended for Windows 10/11)**: 1-Click Zero-UAC Windows installer (`< 0.25s`), automatically creates **Desktop** and **Start Menu** shortcuts and registers in *Windows Installed Apps*.
  - **🪟 `BananaBrowser-Portable-x64.exe` (`~3.1 MB`)**: Zero-install standalone Windows executable.
- **What's New in `v0.8.2` (🇬🇧 English & 🇻🇳 Tiếng Việt)**:
  1. **Fixes macOS `WKWebView` Phantom Tab Spawning on Embedded `<iframe>`s (`src/main.rs` · `src/shield.rs`)**: Eliminated an upstream `wry 0.48` `WKNavigationDelegate` behavior on macOS where non-main-frame `<iframe>` subframes (`accounts.google.com`, `about:blank`, widget sandboxes) were routed into `new_window_req_handler` and spawned unwanted background tabs. On macOS, `<iframe>`s now load natively inside their host page undisturbed while genuine user-initiated new-tab actions (`<a target="_blank">`, `⌘ + Click`, Middle-Click, and user-gesture `window.open`) open cleanly via a main-frame-only bridge with burst deduplication and strict `http(s)` URL validation.
  2. **Google Search (`https://www.google.com`) as Default Omnibox & New-Tab Search Engine (`src/main.rs` · `src/ui_html.rs`)**: Typing any search query directly into the top Pill Omnibox or the `New Tab` search box now searches **Google** (`https://www.google.com/search?q=...`) out of the box, with updated Chrome-standard placeholders (`Search Google or type a URL` / `Tìm kiếm trên Google hoặc nhập địa chỉ web`).
  3. **Expanded Deterministic Engine Self-Tests (`13/13` Checks)**: Added automated verification for Google Search query normalization and `about:blank` / `javascript:` phantom-popup rejection across Windows and macOS CI.

---

## `v0.8.1` *(1-Click Secure DNS `DoH + TLS 1.3 ECH`, Chrome Right-Popover UI & Minimalist New Tab)*

- **Cross-Platform Editions**:
  - **🍎 `BananaBrowser-macOS-Universal.dmg` *(Recommended for all Macs — Apple Silicon M1/M2/M3/M4 & Intel x86_64)***: Drag-and-drop Retina `Banana Browser.app` disk image powered by Apple's OS-shared `WKWebView` engine (`~3.6 MB` download).
  - **🍎 `BananaBrowser-macOS-AppleSilicon-arm64.dmg` *(Ultra-Light M1/M2/M3/M4 Native Edition)***: Pure `arm64` native build (`~2.3 MB`) for Apple Silicon MacBooks, Mac mini, and Mac Studio.
  - **🪟 `BananaBrowser-Setup-x64.exe` (`~3.1 MB` — Recommended for Windows 10/11)**: 1-Click Zero-UAC Windows installer (`< 0.25s`), automatically creates **Desktop** and **Start Menu** shortcuts and registers in *Windows Installed Apps*.
  - **🪟 `BananaBrowser-Portable-x64.exe` (`~3.1 MB`)**: Zero-install standalone Windows executable.
- **What's New in `v0.8.1` (🇬🇧 English & 🇻🇳 Tiếng Việt)**:
  1. **1-Click Secure DNS (`DoH + TLS 1.3 ECH`) with `0 MB` Extra RAM (`src/dns.rs`)**: Switch instantly between **System DNS**, **Cloudflare `1.1.1.1`**, **AdGuard DNS** (DNS-level ad/tracker filtering), and **Google `8.8.8.8`** inside the Shield popover. Uses literal-IP RFC 8484 bootstrap endpoints (`https://1.1.1.1/dns-query`, `https://94.140.14.14/dns-query`, `https://8.8.8.8/dns-query`) paired with Chromium's native C++ **TLS 1.3 `EncryptedClientHello` (`ECH`) + `UseDnsHttpsSvcb`** on Windows and an encrypted TTL-cached DoH resolver on macOS—bypassing ISP DNS poisoning & SNI filtering without running heavy background WARP/VPN services. Includes a **1-Click `Verify DoH`** latency probe.
  2. **Right-Aligned `368px` Chrome Popover / Side Panel & Authentic `⋮` Chrome Menu (`src/ui_html.rs` · `src/main.rs`)**: Replaced the full-width `1920px` horizontal top drawer with a focused **`368px` right-aligned Chrome Popover / Side Panel**—eliminating empty horizontal dead space, stretched input fields, clipped profile cards, and vertical webpage jumps. Clicking `(P)`, `(⬇️)`, `(Memory)`, `(Shield)`, or `(⋮)` opens its dedicated vertical card directly.
  3. **Zero White Scrollbars & Minimalist Chrome-Grade `New Tab`**: Enabled global `color-scheme: dark` with `5px` translucent slim scrollbars across all views, simplified the `New Tab` search box, and replaced the 4 bulky telemetry tiles (and misleading negative saved-RAM prefix) with a sleek interactive 1-row status bar (`Profile · Blocked · DNS · RAM`).

---

## `v0.8.0` *(Per-Profile HTTP & SOCKS5 Authenticated Proxy Isolation, WebRTC Leak Guard & 1-Click Exit IP Tester)*

- **Cross-Platform Editions**:
  - **🍎 `BananaBrowser-macOS-Universal.dmg` *(Recommended for all Macs — Apple Silicon M1/M2/M3/M4 & Intel x86_64)***: Drag-and-drop Retina `Banana Browser.app` disk image powered by Apple's OS-shared `WKWebView` engine (`~3.6 MB` download).
  - **🍎 `BananaBrowser-macOS-AppleSilicon-arm64.dmg` *(Ultra-Light M1/M2/M3/M4 Native Edition)***: Pure `arm64` native build (`~2.3 MB`) for Apple Silicon MacBooks, Mac mini, and Mac Studio.
  - **🪟 `BananaBrowser-Setup-x64.exe` (`~3.0 MB` — Recommended for Windows 10/11)**: 1-Click Zero-UAC Windows installer (`< 0.25s`), automatically creates **Desktop** and **Start Menu** shortcuts and registers in *Windows Installed Apps*.
  - **🪟 `BananaBrowser-Portable-x64.exe` (`~3.0 MB`)**: Zero-install standalone Windows executable.
- **What's New in `v0.8.0` (🇬🇧 English & 🇻🇳 Tiếng Việt)**:
  1. **Per-Profile Independent HTTP & SOCKS5 Proxy in One Window (`src/proxy.rs`)**: Assign each Multi-Account Container (`Personal`, `Shop 1`, `Shop 2`, `Work`, or up to 24 custom seller/creator profiles) its own dedicated exit IP—or leave any profile blank for Direct internet—all side-by-side inside a single browser window.
  2. **Supports All Commercial Proxy Formats (`ip:port:user:pass` & `socks5://`) with Zero Auth Popups**: Paste `ip:port:user:pass`, `socks5:ip:port:user:pass`, `http://user:pass@ip:port`, `socks5://user:pass@ip:port`, or `ip:port` directly into any profile. Banana Browser's pure-Rust local loopback relay (`127.0.0.1`, `0 KB` external crate bloat) handles **HTTP Basic Auth** and **SOCKS5 RFC 1929 Username/Password Auth + remote DNS (`ATYP = 0x03`)** silently without browser login popups, while supporting **live atomic IP hot-swapping** without logging out your cookies.
  3. **WebRTC UDP IP-Leak Protection & Cross-Platform Windows + macOS 14+ Routing**: Isolates per-container WebView2 instances on Windows with `--webrtc-ip-handling-policy=disable_non_proxied_udp` (eliminating global env-var collisions and real-IP WebRTC UDP leaks), and dynamically attaches `Network.framework` `nw_proxy_config_create_http_connect` to `WKWebsiteDataStore` on macOS 14+ while maintaining macOS 12/13 binary compatibility.
  4. **1-Click Live Exit IP & Latency Tester + Masked Proxy Badges (`src/ui_html.rs`)**: Click **`Test IP` / `Kiểm tra IP`** inside the Profile Editor to verify your proxy's live exit IP, country code, and round-trip latency (`ms`) before opening tabs. Active proxied profiles and tabs display clean masked `🌐 SOCKS5 · host:port (Auth)` and `IP` badges without ever exposing passwords on screen.

---

## `v0.7.0` *(Official macOS Universal `Apple Silicon + Intel` `.DMG` & Cross-Platform Engine)*

- **Cross-Platform Editions**:
  - **🍎 `BananaBrowser-macOS-Universal.dmg` *(Recommended for all Macs — Apple Silicon M1/M2/M3/M4 & Intel x86_64)***: Drag-and-drop Retina `Banana Browser.app` disk image powered by Apple's OS-shared `WKWebView` engine (`~3.5 MB` download, maximum MacBook battery life).
  - **🍎 `BananaBrowser-macOS-AppleSilicon-arm64.dmg` *(Ultra-Light M1/M2/M3/M4 Native Edition)***: Pure `arm64` native build (`~2.7 MB`) for Apple Silicon MacBooks, Mac mini, and Mac Studio.
  - **🪟 `BananaBrowser-Setup-x64.exe` (`~2.96 MB` — Recommended for Windows 10/11)**: 1-Click Zero-UAC Windows installer (`< 0.25s`), automatically creates **Desktop** and **Start Menu** shortcuts and registers in *Windows Installed Apps*.
  - **🪟 `BananaBrowser-Portable-x64.exe` (`~2.96 MB`)**: Zero-install standalone Windows executable.
- **What's New in `v0.7.0` (🇬🇧 English & 🇻🇳 Tiếng Việt)**:
  1. **Native macOS `WKWebView` Engine + Native Traffic Lights (`🔴 🟡 🟢`) & AppKit Menu Bar**: Integrates native macOS window traffic lights directly into the `38px` Chrome Material tab strip, supports two-finger trackpad Back/Forward swipe gestures, and installs standard AppKit Menu Bar responders (`⌘C`, `⌘V`, `⌘X`, `⌘A`, `⌘Z`, `⌘H`, `⌘Q`) alongside `⌘T`, `⌘W`, `⌘L`, and **`⌥A` (`Option + A`)** inline bilingual translation.
  2. **Zero-Cost Apple WebKit `WKContentRuleList` C++ Bytecode Adblocking**: Uses Brave `adblock-rust` (`content-blocking`) to compile EasyList + ABPVN + custom filter rules directly into Apple WebKit's native `WKContentRuleListStore` bytecode—delivering built-in ad & tracker blocking on macOS without purchasing paid Mac App Store extensions.
  3. **Hardware-Isolated Multi-Account Containers on macOS (`WKWebsiteDataStore` UUIDs)**: Assigns each container (`Personal`, `Shop 1`, `Shop 2`, `Work`, plus up to 24 custom profiles) a dedicated RFC-4122 128-bit `WKWebsiteDataStore` identifier on macOS 14+, keeping 5+ seller/creator accounts isolated side-by-side in a single Mac window.
  4. **Fixes MacBook `WebContent` RAM Bloat (`0-MB` Tab Hibernation + XNU `phys_footprint` Cap)**: Tracks Banana Browser's exact XNU kernel `ri_phys_footprint` + child `WKWebView` XPC processes, invokes Libsystem `malloc_zone_pressure_relief`, and completely tears down idle background `WKWebView` tabs to **`0 MB` RAM** when exceeding your configured RAM Cap—ideal for `8 GB / 16 GB` MacBooks.
  5. **IDM-Style 4-Thread Turbo Media Downloader on macOS (`yt-dlp_macos` + `4x HTTP 206`)**: Brings 1-click TikTok, YouTube 1080p MP4/Audio, open HLS `.m3u8`, and 4-connection byte-range accelerated downloading natively to macOS (automatically detecting Homebrew `/opt/homebrew/bin/ffmpeg` & `node` and revealing completed files in Finder via `open -R`).

---

## `v0.6.2` *(Full Chrome-Style Multi-Account Profile CRUD Manager: Create, Edit, Clear & Delete)*

- **Editions**:
  - **`BananaBrowser-Setup-x64.exe` (`~2.90 MB` — Recommended)**: 1-Click Zero-UAC Windows installer (`< 0.25s`), automatically creates **Desktop** and **Start Menu** shortcuts and registers in *Windows Installed Apps*.
  - **`BananaBrowser-Portable-x64.exe` (`~2.90 MB`)**: Zero-install standalone executable for USB drives and portable workspaces.
- **What's New in `v0.6.2`**:
  1. **Create Unlimited Custom Isolated Profiles (`+ Add Profile` -> `profiles.json`)**: Users can now create up to 24 custom hardware-isolated profiles (e.g. multiple storefronts, client workspaces, creator accounts) with custom names, auto-generated 2-letter Chrome Avatar Ring monograms, and 8 Material accent colors—persisted automatically to `%LOCALAPPDATA%\BananaBrowser\profiles.json`.
  2. **Inline Profile Renaming & Recoloring (`✎ Edit`)**: Rename or recolor any profile directly inside the `Profiles & Containers` drawer without interrupting or logging out existing cookie sessions.
  3. **2-Step Safe Profile Deletion (`🗑️ Delete`) & Session Wipe (`↺ Clear Data`) with Two-Phase Storage GC**: Safely log out/clear cookies of any profile or permanently delete unneeded profiles with a 2-click inline confirmation guard; automatically closes associated child `WebView` instances to release Windows file locks and executes two-phase directory garbage collection on `%LOCALAPPDATA%\BananaBrowser\containers\<id>` while protecting core `Personal` and `Private` profiles from accidental deletion.

---

## `v0.6.1` *(Windows GUI `Stdio` Fix & 100% Reliable YouTube 1080p MP4 / Audio Extraction)*

- **Editions**:
  - **`BananaBrowser-Setup-x64.exe` (`2.88 MB` — Recommended)**: 1-Click Zero-UAC Windows installer (`< 0.25s`), automatically creates **Desktop** and **Start Menu** shortcuts and registers in *Windows Installed Apps*.
  - **`BananaBrowser-Portable-x64.exe` (`2.88 MB`)**: Zero-install standalone executable for USB drives and portable workspaces.
- **What's New in `v0.6.1`**:
  1. **Eliminated Windows GUI Subsystem `OSError: [Errno 22] Invalid argument`**: Configured explicit `Stdio::null()` standard input + `PYTHONIOENCODING=utf-8` / `PYTHONUTF8=1` and `--windows-filenames` on child media extractors spawned from the `windows_subsystem = "windows"` GUI executable, preventing Python 3.12 / PyInstaller `EINVAL` handle crashes when no console is attached.
  2. **Managed Standalone `yt-dlp.exe` Isolation & Anti-403 1080p MP4 Selector**: Prioritizes Banana Browser's self-managed standalone `yt-dlp.exe` (`%LOCALAPPDATA%\BananaBrowser\tools\`) over outdated global `pip` wrapper scripts on `PATH`, strips YouTube Radio/Mix playlist noise (`&list=RD...&start_radio=1`), merges 1080p `MP4 + M4A` cleanly (`--merge-output-format mp4`), and streams live `MiB` progress directly into the Download Queue.
  3. **Live YouTube Watch/Shorts Title & Resolution Auto-Refresh**: Automatically updates detected `[YOUTUBE MP4 1080p]` entries in place as YouTube's `ytd-watch-metadata` DOM heading and `<video>` frame height finish hydrating after SPA navigation.

---

## `v0.6.0` *(Frameless Chrome Material UI, Connected Folder Tabs, Real Favicons & 100% SVG Vector Icons)*

- **Editions**:
  - **`BananaBrowser-Setup-x64.exe` (`2.88 MB` — Recommended)**: 1-Click Zero-UAC Windows installer (`< 0.25s`), automatically creates **Desktop** and **Start Menu** shortcuts and registers in *Windows Installed Apps*.
  - **`BananaBrowser-Portable-x64.exe` (`2.88 MB`)**: Zero-install standalone executable for USB drives and portable workspaces.
- **What's New in `v0.6.0`**:
  1. **Frameless Win32 Tab-Titlebar (`-30px` Vertical Overhead)**: Eliminated the redundant OS window titlebar by merging native Win32 caption dragging, double-click maximize/restore, edge resize hit-strips, and flush Windows 11 Minimize / Maximize / Close (`— ▢ ✕`) SVG controls directly into the top tab strip—matching Google Chrome's native window geometry.
  2. **Connected Material You Folder Tabs & Live Website Favicons**: Active tabs now feature Google Chrome's signature `#2B2D31` seamless toolbar flow with `8px` inverted bottom corner fillets, borderless inactive tabs with `16px` vertical dividers, real `16×16` website favicons extracted directly from page `<link rel="icon">` metadata (with deterministic offline vector brand fallbacks), and subtle profile accent dots for multi-account tabs.
  3. **100% Monochrome `1.65px` SVG Vector Iconography & `999px` Pill Omnibox**: Replaced 100% of Windows system emojis across the entire browser chrome, drawer, and Speed Dial with crisp monochrome SVG vector icons; upgraded the address bar to a recessed `#1E1F23` `999px` full-pill Omnibox free of distracting counters, featuring contextual inline vector buttons (`Download`, `0% GPU Audio`, `PiP`, `Translate`).
  4. **Right-Side Chrome Profile Avatar Ring & Circular Toolbar Controls**: Relocated the Multi-Account Container switcher (`Personal`, `Shop 1`, `Shop 2`, `Work`, `Private`) to a Chrome-style color-ringed circular Profile Avatar on the right side of the Omnibox alongside circular `Downloads`, `Memory Saver`, and `⋮` menu icons.

---

## `v0.5.0` *(TikTok & YouTube SPA Video Grabber, Clean Zen UI & Bidirectional `Alt+A`)*

- **Editions**:
  - **`BananaBrowser-Setup-x64.exe` (`2.86 MB` — Recommended)**: 1-Click Zero-UAC Windows installer (`< 0.25s`), automatically creates **Desktop** and **Start Menu** shortcuts and registers in *Windows Installed Apps*.
  - **`BananaBrowser-Portable-x64.exe` (`2.86 MB`)**: Zero-install standalone executable for USB drives and portable workspaces.
- **What's New in `v0.5.0`**:
  1. **Authenticated TikTok Feed & Direct CDN `.MP4` Grabber**: Captures TikTok video streams (`v16-webapp-prime.tiktok.com/video/tos/...` and `tiktokcdn`) across `/foryou`, creator profiles, and `/video/ID` pages via both COM `WebResourceRequested` and viewport-centered active `<video>`/`xgwrapper` inspection—downloading directly through the authenticated WebView2 session (`tt_chain_token` cookie preserved) into `Downloads` with automatic `yt-dlp` permalink fallback.
  2. **Real-Time YouTube & SPA URL Synchronization + Zero-Friction `yt-dlp` Auto-Setup**: Hooks `history.pushState`, `history.replaceState`, and `popstate` so SPA navigation on YouTube (`/watch`, `/shorts/`), TikTok, and social Reels immediately updates the address bar and registers 1-click `🎬 MP4` and `🎵 Audio` rows (auto-installing `yt-dlp.exe` on first click and passing `--js-runtimes node --remote-components ejs:github` when Node.js is available).
  3. **Clean Zen Minimalist UI (`80px` Two-Row Chrome + Contextual Omnibox)**: Removed 7 redundant toolbar text pills; embedded `🛡️` Shield and contextual `⬇️` Media, `🎧 0% GPU`, and `📺 PiP` smart chips directly inside the unified Omnibox (hidden automatically on plain text pages, illuminating only when video/audio is detected), positioned `+` adjacent to the last open tab, and moved toast notifications to the top-right tab strip spacer so controls are never obscured.
  4. **Smart Bidirectional `Alt + A` Bilingual Translation**: Automatically detects paragraph language (Vietnamese diacritics vs. English/foreign prose) to translate `EN → VI` or `VI → EN` inline regardless of whether the browser UI language is set to English or Vietnamese.

---

## `v0.4.0` *(Smart Media Sniffer & 4-Thread Turbo Downloader)*

- **Editions**:
  - **`BananaBrowser-Setup-x64.exe` (`2.83 MB` — Recommended)**: 1-Click Zero-UAC Windows installer (`< 0.25s`), automatically creates **Desktop** and **Start Menu** shortcuts and registers in *Windows Installed Apps*.
  - **`BananaBrowser-Portable-x64.exe` (`2.83 MB`)**: Zero-install standalone executable for USB drives and portable workspaces.
- **What's New in `v0.4.0`**:
  1. **Zero-Overhead Open HTML5 Video/Audio/HLS Sniffer (`100% DRM-Respecting`)**: Automatically detects open `.mp4`, `.webm`, `.mkv`, `.mp3`, `.m4a`, `.aac`, `.wav`, `.ogg`, and non-DRM `.m3u8` streams directly inside our COM `WebResourceRequested` hook and HTML5 `<video>`/`<audio>` metadata listeners (`< 0.001 ms` CPU, `< 30 KB` RAM, zero layout-breaking floating overlays). Strictly skips EME (`mediaKeys`) and DRM-encrypted streams (`Widevine`, `PlayReady`, `FairPlay`, `#EXT-X-KEY`).
  2. **4-Thread Parallel `WinHTTP` Turbo Downloader (`src/downloader.rs`)**: Probes remote servers for `HTTP 206 Partial Content` support and accelerates downloads (`>= 512 KB`) across **4 concurrent Rust worker threads** over native Windows TLS 1.3 (`WinHTTP`), merging chunks seamlessly into your Windows `Downloads` folder (`SHGetKnownFolderPath(FOLDERID_Downloads)`). Includes an automatic open HLS `.m3u8` `.ts` segment merger and a direct URL Turbo input box.
  3. **Optional External `yt-dlp` Extraction Bridge (`100% DMCA-Clean Repo`)**: Keeps the core MIT codebase free of third-party site-decryption scripts while allowing power users to link or 1-click install official `yt-dlp.exe` into `%LOCALAPPDATA%\BananaBrowser\tools\` for `🎬 Page Video (MP4)` and `🎵 Audio (MP3/M4A)` extraction with live progress bars.
  4. **9-Stage Deterministic Engine Self-Test**: Added Stage 9 verification for MP4/MP3/HLS stream classification, DRM stream rejection, and safe filename sanitization.

---

## `v0.3.0` *(1-Click Windows Setup Installer & 6-Layer Retina Desktop Icon)*

- **Binary Size**: `2.75 MB`
- **What's New in `v0.3.0`**:
  1. **1-Click Zero-UAC Native Win32 Setup & Uninstaller (`src/installer.rs`)**: Installs cleanly to `%LOCALAPPDATA%\Programs\BananaBrowser\BananaBrowser.exe` in under `0.25 seconds` without administrator UAC prompts.
  2. **Automatic Desktop & Start Menu Shortcut Creation**: Uses native COM `IShellLinkW` + `IPersistFile` and `SHGetKnownFolderPath(FOLDERID_Desktop / FOLDERID_Programs)`—fully compatible with OneDrive-redirected Windows 10/11 Desktops—and registers 1-click uninstallation (`BananaBrowser.exe --uninstall`) in *Windows Settings → Installed Apps*.
  3. **6-Resolution Retina `.ICO` Resource & Live Taskbar Emblem (`assets/banana.ico` + `build.rs`)**: Embeds `16×16`, `32×32`, `48×48`, `64×64`, `128×128`, and `256×256` RGBA PNG-in-ICO icons directly into the PE binary via Windows SDK `rc.exe`, paired with a live `64×64` RGBA window/taskbar icon and an in-app `📌 Create Desktop Icon` button for Portable users.

---

## `v0.2.0` *(Silent `WinHTTP` TLS 1.3 OTA Self-Updater & English-Default Persistent UI)*

- **Binary Size**: `2.66 MB`
- **What's New in `v0.2.0`**:
  1. **Zero-Bloat Silent GitHub OTA Self-Updater (`src/updater.rs`)**: Queries `api.github.com/repos/duongbirken2510/Banana-Browser/releases/latest` 5 seconds after startup using OS-native `WinHTTP` TLS 1.3 (`0 KB` third-party HTTP crate bloat and zero 24/7 background Windows update services).
  2. **PE64 Magic-Byte Integrity Verification & 1-Second Atomic Hot-Swap**: Pre-downloads new releases to `%TEMP%\BananaBrowser_Updates\`, validates `MZ` + `PE\0\0` headers (`>= 500 KB`), illuminates a non-intrusive golden `⬆️ Update` toolbar pill, hot-swaps the running `.exe` in 1 second with automatic restart, and cleans up old `.old.exe` backups on next boot (**Two-Phase Garbage Collection**).
  3. **100% English-Default International UI & Persistent Configuration (`src/settings.rs`)**: Defaults to 100% English (`🇬🇧 EN`) across all toolbars, Speed-Dial cards, Command Deck tabs, Rust host toasts, and Anti-Phishing warning pages, while persisting `EN / VI` language, Hard Gaming RAM Cap, default Container, and auto-update preferences to `%LOCALAPPDATA%\BananaBrowser\settings.json`.

---

## `v0.1.0` *(Initial Open-Source Rust Browser Core)*

- **Binary Size**: `2.55 MB` · **Cold-Start Working Set**: `71.42 MB` (`2.40 MB` Rust Shell Core)
- **Foundational Capabilities**:
  1. **Disjoint Win32 Multi-WebView Architecture (`src/main.rs`)**: Non-overlapping child `HWND` viewport geometry with zero Chromium telemetry flags and full hardware `AV1`/`VP9`/`HEVC` 4K60fps GPU video decoding.
  2. **Manifest V3-Immune Native `adblock-rust` Shield (`src/shield.rs`)**: Brave's `adblock-rust` (`v0.14` Zero-Copy FlatBuffers) hooked directly at COM `ICoreWebView2::WebResourceRequested` (`HTTP 204` pre-DOM blocking), plus automatic `fbclid`/`gclid`/`ttclid`/`utm_*` URL tracker stripping and `< 0.01 ms` offline anti-phishing defense.
  3. **5 Hardware-Isolated Multi-Account Containers in One Window (`src/containers.rs`)**: Side-by-side isolated `WebContext` partitions (`Personal`, `Shop 1`, `Shop 2`, `Work`, `Private`).
  4. **Win32 RAM Trimmer, `0-MB` Tab Hibernation & Gamer Controls (`src/memory.rs`)**: True `0-MB` background tab renderer teardown, `EmptyWorkingSet`, Windows 11 `EcoQoS` efficiency-core scheduling, Hard Gaming RAM Caps (`500 MB / 800 MB / 1.2 GB`), **`~0% GPU` Audio-Only Video Mode**, 1-click `PiP`, `Alt + A` inline bilingual translation, and instant offline page digest.

---

## Author & Open-Source License

- **Author**: **Duong Birken** — [https://duongbirken.deta.vn](https://duongbirken.deta.vn)
- **Official Product Page**: [https://duongbirken.deta.vn/banana-browser](https://duongbirken.deta.vn/banana-browser)
- **License**: [MIT License](LICENSE)
