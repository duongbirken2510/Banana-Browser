# Changelog

All notable changes to **Banana Browser** are documented in this file.

## [1.0.2] - 2027-01-02

### Fixed & Added
- **Chrome-Style Tab-Bar Double-Click Maximize/Restore (`src/ui_html.rs`)**: Deferred native window drag initiation until the cursor moves `>= 4px` so Win32 `WM_NCLBUTTONDOWN` capture no longer swallows the second click of a double-click, and expanded double-click Maximize/Restore detection across all empty surfaces of `.tab-row` (including `#titlebar-drag`, the top tab-strip margin, and unused `#tabs-strip` background).
- **Webpage `F12` / Right-Click `Inspect` Developer Tools (`src/main.rs` + `src/shield.rs` + `src/ui_html.rs`)**: Enabled native Chromium WebView2 / Apple WebKit Developer Tools (`F12`, `Ctrl+Shift+I` / `⌥⌘I`, Right-Click `Inspect`, and `⋮` Menu → `Developer Tools`) on website tabs at `0 MB` idle RAM while keeping the browser toolbar shell WebView locked (`27/27` deterministic self-tests).

## [1.0.1] - 2026-12-30

### Added
- **60fps Drag-and-Drop Profile Reordering (`⠿`), 1-Click Move-to-Top (`⤒`) & Quick Profile Search (`src/containers.rs` + `src/ui_html.rs` + `src/main.rs`)**: Reorder up to 24 isolated Multi-Account Profiles via a smooth pointer-captured `⠿` drag grip (with automatic scroll-container edge scrolling) or hover `⤒` Move-to-Top / `↑` / `↓` controls, persisted atomically to `profiles.json` while keeping `Private` anchored at the bottom; added an instant profile search filter (`Enter` to open) when 6+ profiles exist and Light-Mode action hover polish (`26/26` deterministic self-tests).

## [1.0.0] - 2026-12-30

### Added
- **Zero-Node.js Native Rust `Bab MCP` Server (`BananaBrowser.exe --mcp`) (`src/mcp.rs` + `src/shield.rs` + `src/main.rs` + `src/ui_html.rs`)**: Embedded a full Model Context Protocol (`JSON-RPC 2.0` stdio, supporting both newline-delimited and `Content-Length` framing) server inside the `3.83 MB` Rust binary for **Claude Desktop, Cursor, Antigravity & Windsurf**, featuring 8 token-optimized tools (`bab_list_profiles`, `bab_list_tabs`, `bab_open_url`, `bab_read_page` Clean Markdown + `[ref=1..N]` cutting ~85% tokens, `bab_click`, `bab_fill`, `bab_translate_text`, and `bab_hibernate_tabs` `0-MB` RAM reclamation) plus a 1-click JSON/CLI config copier in `#pane-mcp`.
- **Profile-Scoped AI Firewall & 256-bit Loopback Security (`src/containers.rs` + `src/mcp.rs`)**: Opt-in MCP bridge (`OFF` by default = `0%` background socket) secured by a 256-bit OS CSPRNG bearer token (`BCryptGenRandom` / `/dev/urandom`), `HTTP 403` Anti-DNS-Rebinding / Anti-CSRF rejection, local `file://` URI blocking, and per-profile `ai_allowed` Rust sandboxing (`Personal` & `Private` locked by default).
- **WebView2 SmartScreen Reputation & NTFS `Mark-of-the-Web` (`Zone.Identifier`) Malware Hardening (`src/dns.rs` + `src/downloader.rs`)**: Re-enabled WebView2 SmartScreen reputation checks on browsing tabs by default and automatically attached privacy-sanitized `Zone.Identifier` (`ZoneId=3`) metadata + `🛡️ SmartScreen` executable indicators to downloaded files (`25/25` deterministic self-tests).

## [0.9.8] - 2026-12-30

### Added
- **Smart Frecency Omnibox Autocomplete & Inline Ghost Completion (`src/history.rs` + `src/ui_html.rs` + `src/shield.rs`)**: Typing partial domains (`vnex`, `face`, `you`, `sho`) immediately inline-completes the top domain inside the Omnibox (`vnexpress.net`, `facebook.com`, etc.) and displays a 6-row Chrome-style dropdown ranking Open Tabs (`Switch Tab`), Profile Bookmarks, Frecency History, Speed Dial tiles, and Curated Popular Sites—rendered over live webpages via a `0 MB` Closed-Shadow-DOM overlay with `0px` layout shift.
- **Zero-Bloat Persistent Browsing History (`Ctrl+H` / `⌘+Y`) (`src/history.rs` + `src/main.rs` + `src/ui_html.rs`)**: Lightweight local-only `history.json` store (capped at 1,500 deduplicated entries, `~150 KB` RAM, `0%` idle CPU) with strict Private/Incognito `0`-trace protection, per-profile & cross-profile search, individual item deletion, and `1h` / `24h` / `Profile` / `All` quick clearing.
- **Full Bookmark Folder Creation & Management (`📁+ Folder`) (`src/bookmarks.rs` + `src/ui_html.rs`)**: Create top-level & nested subfolders (`Sales/Shopee`) directly from the `28px` Bookmarks Bar (`📁+`), native folder popup menus (`📁+ New Subfolder...`, `✎ Rename`, `🗑 Delete`), or the Bookmarks Panel; clicking `★` (`Ctrl+D`) now opens a Chrome-style **Edit Bookmark & Choose Folder** picker (`23/23` deterministic self-tests).

## [0.9.7] - 2026-12-30

### Fixed
- **CSP-Immune Native Rust 3-Tier Translation Engine (`src/translator.rs` + `src/shield.rs` + `src/main.rs`)**: Eliminated `"Translation unavailable offline"` failures on strict-CSP websites (`Content-Security-Policy: connect-src 'self'`) and HTTP 429 rate-limits by routing both Right-Click Selection Translate and Full-Page Translate over IPC into a native Rust TLS engine (`WinHTTP` on Windows · `/usr/bin/curl` SecureTransport on macOS) with 3-tier failover (`clients5` single-request batch `POST` → `gtx` → `MyMemory`), per-profile proxy support, smart Vietnamese/English target prioritization (`21/21` deterministic self-tests).

## [0.9.6] - 2026-12-30

### Added
- **Right-Click Selection & Full-Page Translation (`→ Vietnamese / English`) (`src/shield.rs` + `src/main.rs`)**: Added native OS WebView2 context menu commands (`ICoreWebView2_11::add_ContextMenuRequested` + `ICoreWebView2Environment9::CreateContextMenuItem`) and a cross-platform floating selection quick-pill (`🍌 → VI | → EN`) + floating result card (`[🇻🇳 Tiếng Việt | 🇺🇸 English]` toggle, `📋 Copy`, and `Esc` dismiss) alongside explicit `VI` / `EN` full-page inline translation.
- **Contextual Zero-Clutter Omnibox Translate Pill (`src/ui_html.rs` + `src/main.rs`)**: Hid the Omnibox translate button by default; it now illuminates only when the active tab has inline page translation enabled (clicking restores the original page in 1 click), paired with quick `→ VI` / `→ EN` action pills in the `⋮` Menu.
- **Chrome-Style Animated SVG Circular Download Progress Ring (`src/ui_html.rs`)**: Upgraded `#dl-toolbar-btn` with a `28×28px` radial SVG progress ring featuring orbital indeterminate spinning during stream extraction, real-time `0%–100%` `stroke-dashoffset` fill during 4-thread / `yt-dlp` downloads, and a `3.6s` emerald `✓` completion ring flash returning to `0% CPU/GPU` when idle.
- **Chrome Material You Light / Dark / System (`Auto`) Theme Engine (`src/ui_html.rs` + `src/settings.rs` + `src/bookmarks.rs` + `src/shield.rs`)**: Added a full crisp Light theme (`body.theme-light`), 3-way `🌙 Dark · ☀️ Light · 💻 Auto` selector in `⋮` Menu (`settings.json`), live `prefers-color-scheme` OS listener, native Win32 `uxtheme.dll` popup menu theme sync (`ForceLight` / `ForceDark` / `AllowDark`), `tao::window::Theme` window frame sync, WebView2 `ICoreWebView2Profile::SetPreferredColorScheme` website sync, and `20/20` deterministic self-tests.

## [0.9.5] - 2026-12-29

### Added
- **3-Layer Smart Popup, Click-Hijack & Invisible-Overlay Shield (`src/shield.rs` + `src/settings.rs` + `src/main.rs` + `src/ui_html.rs`)**: Neutralizes transparent full-viewport click-trap overlays before click dispatch, blocks synthetic `!e.isTrusted` `<a target="_blank">.click()` popunders, and stops unsolicited cross-domain `window.open` click-hijacks + 110+ popunder/redirect ad networks (`0 MB` extra RAM)—while preserving real user-clicked links and trusted OAuth/SSO/Payment flows (`Google`, `Apple`, `Microsoft`, `GitHub`, `Zalo`, `PayPal`, `Stripe`, `VNPAY`, `MoMo`). Includes `Smart` / `Strict` / `Off` modes, per-site Whitelist, `Recently Blocked Popups` with 1-click `↗ Open Once`, and `19/19` deterministic self-tests.

## [0.9.4] - 2026-12-29

### Added
- **Per-Profile Customizable Homepage (`Speed Dial`) & Custom Home URL (`src/homepage.rs` + `src/settings.rs` + `src/ui_html.rs`)**: Every isolated Multi-Account Profile now owns an independent customizable Speed Dial grid (`speed_dial.json`, up to 16 tiles at `0 MB` extra RAM) with real website favicons, zero-clutter hover controls (`✎` Edit, `‹` / `›` Move, `✕` Remove), 1-click quick-pick from the active profile's Bookmarks, `↺ Reset Defaults`, and a toolbar `🏠` Home button (`Alt+Home`) supporting either Banana Speed Dial or a custom Home / Startup URL.
- **Persistent `42px` Pinned Tabs, Native Engine Tab Audio Mute (`Ctrl+M`) & Right-Click Dark Tab Context Menu (`src/main.rs` + `src/shield.rs` + `src/homepage.rs`)**: Added Chrome-style `42px` left-anchored Pinned Tabs persisted across restarts in `pinned_tabs.json` (restored at `0 MB` hibernated startup RAM until clicked and protected against accidental `Ctrl+W`/Middle-Click closing), 1-click speaker `🔊/🔇` Tab Audio Muting (`Ctrl+M`, powered by `ICoreWebView2_8::SetIsMuted` + `IsDocumentPlayingAudioChanged` on Windows and HTML5 media hooks on macOS `WKWebView`), audio-aware Memory Watchdog protection, and a zero-clipping native dark OS Right-Click Tab Context Menu (`18/18` deterministic self-tests).

## [0.9.3] - 2026-12-28

### Added
- **Elastic Chrome Tab Strip, Mouse-Wheel Horizontal Scroll, All-Tabs Search (`Ctrl+Shift+A`), Persistent Download History & Custom Default Download Folder (`17/17` self-tests)**.

## [0.9.2] - 2026-12-27

### Added
- **Per-Profile Isolated Bookmarks Bar & `1:1` Multi-Profile Brave / Chrome Mapping (`src/bookmarks.rs` + `src/main.rs` + `src/ui_html.rs`)**: Scoped bookmarks to each isolated Multi-Account Container (`container_id`), dynamically switching the `28px` Bookmarks Bar in `0 ms` as you switch tabs across profiles (and auto-collapsing the bar on empty profiles to reclaim `28px` of viewport height). Importing from Brave/Chrome/Edge now maps `Default` and every secondary profile (`Profile 1`, `Profile 2`, ...) `1:1` into their own isolated Banana Containers, automatically splits legacy `v0.9.0`/`v0.9.1` merged profile folders on boot, and adds a **`[This Profile] / [All Profiles]`** cross-profile search toggle opening bookmarks safely inside their owning isolated profile & proxy (`16/16` self-tests).

## [0.9.1] - 2026-12-27

### Added
- **Grouped Bookmark Folders, Native OS Multi-Level Dropdown Menus & Exact-Fit `»` Overflow (`src/bookmarks.rs` + `src/main.rs` + `src/ui_html.rs`)**: Eliminated horizontal Bookmarks Bar overflow when importing hundreds of bookmarks from Brave/Chrome by grouping folder items into clean `📁 Folder ▾` pills, partitioning `Other Bookmarks` (`Dấu trang khác`) into a dedicated right-pinned folder button, dynamically measuring bar width via `ResizeObserver` to tuck excess items into an exact-fit **`»` overflow button**, and rendering zero-clipping native OS multi-level popup menus (**Windows 11 Dark Win32 `TrackPopupMenuEx`** & **macOS AppKit `NSMenu`**) with infinite nested `Subfolder ▶` support, `★ Bookmark Current Tab Here`, and `🔍 Search in Folder...`.
- **1-Click Compact Icon-Only Bookmarks Bar Mode (`src/settings.rs` + `src/ui_html.rs`)**: Added persistent `compact_bookmarks_bar` mode displaying crisp `14×14` website favicons (`26px` pills) so 25–35+ favorite sites fit comfortably on a single row (`15/15` deterministic self-tests).

## [0.9.0] - 2026-12-27

### Added
- **1-Click Windows 10/11 & macOS Default Browser Engine + Single-Instance Tab Forwarding (`src/installer.rs` + `src/main.rs`)**: Registers zero-UAC `HKCU\Software\RegisteredApplications`, `StartMenuInternet\BananaBrowser\Capabilities`, `BananaURL` (`http`, `https`), and `BananaHTML` (`.htm`, `.html`, `.shtml`, `.xhtml`, `.svg`, `.webp`, `.pdf`) on Windows (plus `CFBundleDocumentTypes` on macOS), adds a 1-click **Set as Default Browser** action opening `ms-settings:defaultapps?registeredAppUser=BananaBrowser`, normalizes local file paths (`C:\...\file.html` -> `file:///...`), and forwards external links clicked in Zalo/Office/Messenger directly into a new tab of the active Banana Browser window (`< 5 ms` loopback IPC).
- **Chrome-Style `28px` Bookmarks Bar & Omnibox Star (`Ctrl+D` / `⌘+D`) (`src/bookmarks.rs` + `src/ui_html.rs`)**: Persistent `bookmarks.json` store with instant `Ctrl+D` / `⌘+D` bookmarking, a non-overlapping `28px` Bookmarks Bar beneath the Omnibox, middle-click open in new tab, and a searchable Bookmarks Manager in the right-aligned Side Panel.
- **1-Click Brave / Chrome / Edge / Cốc Cốc & `.HTML` Browser Migration (`src/bookmarks.rs`)**: Auto-detects installed Chromium-family browsers on Windows & macOS plus `bookmarks*.html` exports; migrates **Bookmarks & Folders**, **Extra Multi-Account Profiles** (auto-creating isolated Banana Containers), **Brave Shields Custom Adblock Filter Rules** (live-reloading `adblock-rust`), **Default Search Engine** (`Google` / `Brave Search` / `DuckDuckGo` / `Bing`), and **Secure DNS (DoH)** preferences in one click.
- **Stage 14 Deterministic Self-Test**: End-to-end offline verification of Brave multi-profile JSON & Netscape HTML import, Brave Shields custom filter merging, local file URL normalization, and Single-Instance loopback IPC (`14/14` self-tests).

## [0.8.2] - 2026-12-27

### Fixed
- **macOS `WKWebView` Phantom-Tab Guard & Google Default Search**: Prevented non-main-frame `<iframe>` subframes on macOS from spawning unwanted tabs and set Google Search as the default Omnibox search provider (`13/13` self-tests).

## [0.8.1] - 2026-12-27

### Added
- **1-Click Secure DNS (`DoH + TLS 1.3 ECH`) & Right-Aligned Chrome Popover UI (`src/dns.rs` + `src/ui_html.rs`)**: Added Cloudflare `1.1.1.1`, AdGuard, and Google `8.8.8.8` DoH + ECH presets and redesigned the top drawer into a `368px` right-aligned Chrome Popover / Side Panel.

## [0.8.0] - 2026-12-27

### Added
- **Per-Profile HTTP & SOCKS5 Authenticated Proxy Isolation (`src/proxy.rs` + `src/containers.rs` + `src/main.rs`)**: Every Multi-Account Container profile can now route traffic through an independent `HTTP` or `SOCKS5` proxy while keeping other profiles in the same window on Direct or distinct exit IPs.
- **Universal Commercial Proxy String Parser**: Accepts `ip:port:user:pass`, `socks5:ip:port:user:pass`, `http://user:pass@ip:port`, `socks5://user:pass@ip:port`, `user:pass@ip:port`, and `ip:port` (or empty string for Direct connection), persisting cleanly to `profiles.json` while masking credentials in UI badges (`proxy_badge`).
- **Zero-Popup Local Authenticated Proxy Relay (`127.0.0.1`)**: Pure Rust `0 KB`-dependency loopback relay translating `HTTP CONNECT` and plain HTTP forward requests into upstream **HTTP Basic Auth** or **SOCKS5 RFC 1929 Username/Password Auth** with remote SOCKS5 hostname resolution (`ATYP = 0x03`, zero local DNS leaks) and live atomic `RwLock` proxy hot-swapping without clearing profile cookies.
- **WebRTC UDP IP-Leak Guard & macOS 14+ Dynamic `Network.framework` Proxy Binding**: Replaces global WebView2 env flags with per-container `WebViewBuilderExtWindows::with_additional_browser_args` (`--proxy-server=http://127.0.0.1:<port> --webrtc-ip-handling-policy=disable_non_proxied_udp`) on Windows, and dynamically binds `nw_proxy_config_create_http_connect` via `libc::dlsym` onto `WKWebsiteDataStore` on macOS 14+ while preserving macOS 12/13 binary compatibility.
- **1-Click Live Exit IP Tester & Proxy UI Indicators (`src/ui_html.rs`)**: Added inline `Proxy` input + **`Test IP`** probe (`ipinfo.io` / `ip-api.com` exit IP, country code, and round-trip latency in `ms`) inside `Profiles & Containers`, plus emerald `IP` badges on proxied tabs and profile cards.
- **Stage 11 Deterministic Proxy Tunnel Self-Test**: Offline end-to-end verification of proxy string formats, mock RFC 1929 Authenticated SOCKS5 server negotiation, and `HTTP CONNECT` payload forwarding (`11/11` self-tests).

## [0.7.0] - 2026-12-26

### Added
- **Native macOS Universal (`Apple Silicon arm64` + `Intel x86_64`) Support & `.DMG` Packaging (`scripts/package_macos_dmg.sh` + `assets/BananaBrowser.icns`)**: Full cross-platform architecture targeting both Windows (`WebView2`) and macOS (`Apple WKWebView`), shipping Universal `.DMG`, Apple Silicon `.DMG`, and `.app.zip` bundles with 7-layer Retina `.ICNS` (`16px → 1024px`) and deep ad-hoc Apple Silicon codesigning.
- **Native Apple WebKit `WKContentRuleList` Bytecode Adblocker (`src/shield.rs`)**: Compiles Brave `adblock-rust` (`content-blocking`) filter lists into Apple WebKit's C++ `WKContentRuleListStore` rules attached directly to `WKUserContentController`, paired with YouTube instream ad skipping, `fbclid`/`utm_*` stripping, and anti-phishing protection.
- **macOS `WKWebsiteDataStore` Multi-Account Cookie Isolation (`src/containers.rs`)**: Deterministic RFC-4122 128-bit UUID per profile (`with_data_store_identifier` on macOS 14+) with instant `store_nonce` rotation & `WKWebsiteDataStore` wipe on profile logout.
- **XNU `proc_pid_rusage` Memory Telemetry & True `0-MB` WebKit Hibernation (`src/memory.rs`)**: Tracks Banana's exact `ri_phys_footprint` + live `WKWebView` XPC `WebContent` PIDs, invokes Libsystem `malloc_zone_pressure_relief`, applies `PRIO_PROCESS` E-core background QoS, and tears down sleeping `WKWebView` instances to `0 MB`.
- **macOS 4-Thread Turbo Downloader, `yt-dlp_macos` & Native AppKit UX (`src/downloader.rs`, `src/updater.rs`, `src/main.rs`, `src/ui_html.rs`)**: 4-thread parallel HTTP 206 byte-range downloading over macOS native TLS 1.3, auto-managed `yt-dlp_macos` with `/opt/homebrew/bin` `ffmpeg`/`node` discovery, Finder `open -R` file reveal, Mach-O magic-byte verified 1-second OTA hot-swap, native macOS Traffic Lights (`🔴 🟡 🟢`) inset inside the 38px tab strip, and AppKit Menu Bar accelerators (`⌘C`, `⌘V`, `⌘X`, `⌘A`, `⌘T`, `⌘W`, `⌘L`, `⌥A`, `⌘Q`).

## [0.6.2] - 2026-12-26

### Added
- **Full Multi-Account Profile CRUD Manager (`src/containers.rs` + `src/ui_html.rs` + `src/main.rs`)**: Persistent `%LOCALAPPDATA%\BananaBrowser\profiles.json` store supporting custom profile creation (`+ Add Profile` with 8 Chrome Avatar Ring colors and smart 2-letter monograms), live renaming/recoloring (`✎`), 2-step confirmed cookie/session clearing (`↺`), 2-step confirmed profile deletion (`🗑️`) with WebView handle teardown + two-phase directory garbage collection, and Stage 10 automated CRUD self-testing.

## [0.6.1] - 2026-12-26

### Fixed
- **Windows GUI `Stdio::null()` & YouTube 1080p MP4 Extraction (`src/downloader.rs` + `src/shield.rs`)**: Fixed `OSError: [Errno 22] Invalid argument` when spawning Python-based `yt-dlp.exe` from the `windows_subsystem = "windows"` GUI host, isolated Banana's managed standalone `yt-dlp.exe` from stale system `pip` scripts, normalized YouTube Radio/Mix URLs (`&list=RD...&start_radio=1`), added anti-403 `<=1080p` MP4 merging + live `MiB` progress parsing, and added live YouTube DOM `h1` title & resolution updating.

## [0.6.0] - 2026-12-26

### Added
- **Frameless Win32 Tab-Titlebar (`src/main.rs` + `src/ui_html.rs`)**: Merged native Win32 window dragging (`drag_window`), double-click maximize/restore, multi-edge resize hit-strips (`drag_resize_window`), and flush Windows 11 `— ▢ ✕` caption controls directly into Row 1, reclaiming `30px` of vertical screen height.
- **Connected Chrome Material You Folder Tabs & Live Website Favicons**: Seamless `#2B2D31` active-tab-to-toolbar continuity with `8px` radial inverted corner fillets, borderless inactive tabs with auto-hiding `16px` dividers, and live DOM `<link rel="icon">` favicon extraction (`favicon_detected` IPC) with crisp SVG vector fallbacks.
- **100% Monochrome Vector SVG System & `999px` Pill Omnibox**: Replaced all system emojis with `1.65px`-stroke monochrome SVG icons, introduced a counter-free `#1E1F23` `999px` Pill Omnibox with contextual inline vector actions, and moved Multi-Account Container selection to a right-side Chrome-style circular Profile Avatar Ring (`[⬇️]`, `[Memory Saver]`, `[Profile Ring]`, `[⋮]`).

## [0.5.0] - 2026-12-26

### Added
- **TikTok & YouTube SPA Video Grabber (`src/shield.rs` + `src/downloader.rs`)**: Real-time `history.pushState`/`replaceState` SPA URL synchronization, viewport-centered TikTok `/foryou` `xgwrapper` permalink & `v16-webapp-prime` CDN MP4 stream detection, authenticated in-session Blob MP4 saving (`__bananaFetchDownload`), and 1-click YouTube Watch/Shorts `MP4` & `Audio` extraction with automatic `yt-dlp.exe` bootstrap + Node.js EJS runtime flags.
- **Clean Zen Minimalist Omnibox (`src/ui_html.rs`)**: Reduced top chrome to `80px`, embedded `🛡️` Shield and contextual `⬇️` Media / `🎧 0% GPU` / `📺 PiP` smart chips inside the URL bar (auto-hidden when no media is present), placed `+` adjacent to the last tab, and anchored non-overlapping toast pills in the Row 1 spacer.
- **Smart Bidirectional `Alt + A` Inline Translation**: Auto-detects paragraph language to translate foreign/English articles to Vietnamese and Vietnamese articles to English regardless of UI language setting.

## [0.4.0] - 2026-12-26

### Added
- **2-Tier Smart Media Sniffer (`src/downloader.rs` + `src/shield.rs`)**: Dual COM `WebResourceRequested` and HTML5 `<video>`/`<audio>` stream detection (`< 0.001 ms` overhead) for open `.mp4`, `.webm`, `.mkv`, `.mp3`, `.m4a`, `.aac`, `.wav`, `.ogg`, and non-DRM `.m3u8` HLS streams while strictly respecting EME/DRM copyright locks.
- **4-Thread Parallel `WinHTTP` Turbo Downloader**: IDM-style 4-connection `HTTP 206` byte-range chunked download engine over native Windows TLS 1.3 (`WinHTTP`), open HLS `.m3u8` `.ts` segment merger, direct URL turbo input, and adaptive `450 ms` live UI progress bar polling.
- **Optional External `yt-dlp` Extraction Bridge**: 1-click on-demand linkage/installation of official `yt-dlp.exe` into `%LOCALAPPDATA%\BananaBrowser\tools\` for `Page Video (MP4)` and `Audio (MP3/M4A)` extraction without bundling site-decryption scripts inside the MIT repository.
- **Stage 9 Engine Self-Test**: Deterministic verification of MP4/MP3/HLS classification, DRM exclusion, and filename sanitization.

## [0.3.0] - 2026-12-26

### Added
- **1-Click Zero-UAC Windows Setup Installer (`src/installer.rs`)**: Installs to `%LOCALAPPDATA%\Programs\BananaBrowser\BananaBrowser.exe` in `< 0.25s`, creates OneDrive-safe Desktop & Start Menu `.lnk` shortcuts via COM `IShellLinkW`, and registers 1-click uninstallation in *Windows Settings → Installed Apps*.
- **6-Resolution Retina `.ICO` PE Resource (`assets/banana.ico` + `build.rs`)**: Embedded `16px → 256px` RGBA PNG-in-ICO executable icon compiled via Windows SDK `rc.exe`, paired with a live `64×64` RGBA window/taskbar icon and an in-app `📌 Create Desktop Icon` button for Portable users.
- **Dual Release Artifacts**: Published both `BananaBrowser-Setup-x64.exe` and `BananaBrowser-Portable-x64.exe`.

## [0.2.0] - 2026-12-26

### Added
- **Silent `WinHTTP` TLS 1.3 GitHub OTA Self-Updater (`src/updater.rs`)**: Background release check 5 seconds after boot (`0 KB` HTTP crate bloat, zero background daemons), PE64 `MZ`/`PE\0\0` integrity verification, non-intrusive `⬆️ Update` toolbar badge, 1-second atomic binary hot-swap & auto-restart, and boot-time two-phase update garbage collection.
- **100% English-Default International UI & Persistent Settings (`src/settings.rs`)**: Full English default across UI, Speed Dial, Rust host toasts, and Anti-Phishing pages, with persistent `%LOCALAPPDATA%\BananaBrowser\settings.json` storage for `EN / VI` language, Gaming RAM Cap, default Container, and auto-update preferences.

## [0.1.0] - 2026-12-26

### Added
- Initial open-source release (`2.55 MB` Rust host + shared Windows WebView2 4K60 engine, `71.42 MB` cold-start Working Set).
- Native pre-DOM **Brave `adblock-rust` (`v0.14` FlatBuffers)** network blocker at COM `ICoreWebView2::WebResourceRequested`, automatic `fbclid`/`utm_*` URL tracker cleaner, and `< 0.01 ms` offline anti-phishing shield.
- **5 Hardware-Isolated Multi-Account Containers** (`Personal`, `Shop 1`, `Shop 2`, `Work`, `Private`) in a single window.
- True **`0-MB` background tab hibernation**, Win32 `EmptyWorkingSet` trimmer, `EcoQoS` E-core scheduling, Hard Gaming RAM Caps (`500 MB / 800 MB / 1.2 GB`), `~0% GPU` Audio-Only Video Mode, 1-click `PiP`, `Alt + A` inline bilingual translation, and instant offline page digest.
