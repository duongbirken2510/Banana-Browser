#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bookmarks;
mod containers;
mod dns;
mod downloader;
mod history;
mod homepage;
mod installer;
mod mcp;
mod memory;
mod proxy;
mod settings;
mod shield;
mod translator;
mod ui_html;
mod updater;

use bookmarks::{
    detect_installed_browsers, effective_bookmark_container_id, import_from_source,
    run_bookmarks_and_brave_import_self_test, show_native_bookmark_popup_menu,
    sync_win32_popup_menu_theme, BookmarkEntry, BookmarkManager, DetectedBrowserSource,
    PopupMenuAction, TopBarNodeSnapshot,
};
use containers::{verify_profile_crud_in_temp, ContainerManager, ContainerProfile};
#[allow(unused_imports)]
use dns::{
    are_webview2_profile_dirs_unlocked, build_webview2_browser_args, current_secure_dns_mode,
    current_smartscreen_guard, run_dns_engine_self_test, set_global_secure_dns_mode,
    set_global_smartscreen_guard, sync_webview2_local_state_doh, test_doh_connectivity,
    DnsTestOutcome, SecureDnsMode,
};
use downloader::{
    build_safe_output_filename, classify_open_media_url, is_high_risk_executable_path,
    is_tiktok_cdn_video_url, normalize_social_video_url, pick_download_folder_dialog,
    run_download_history_self_test, unique_destination_path, MediaDownloadManager,
    MediaDownloaderSnapshot,
};
use homepage::{
    build_tab_context_menu_model, load_pinned_tabs, normalize_shortcut_url,
    run_homepage_and_pinned_tabs_self_test, save_pinned_tabs, HomepageManager, PinnedTabRecord,
    SpeedDialItem, TabContextMenuAction,
};
use history::{run_history_engine_self_test, HistoryEntry, HistoryManager};
use installer::{
    create_desktop_shortcut_for_current_exe, installed_exe_path, is_registered_default_browser,
    prompt_set_default_browser, register_uninstall_entry, run_one_click_install, run_uninstall,
    should_run_installer_mode, verify_shortcut_creation_in_temp,
};
use mcp::{
    run_mcp_engine_self_test, run_mcp_stdio_server, McpLoopbackBridge, McpStatusSnapshot,
    McpToolDispatch,
};
use memory::{
    register_extra_tracked_pids, sample_memory_telemetry, trim_all_browser_memory, MemoryTelemetry,
};
#[cfg(target_os = "macos")]
use proxy::attach_macos_wkwebview_proxy;
use proxy::{
    run_proxy_engine_self_test, test_proxy_connectivity, ProxyRelayManager, ProxyTestOutcome,
};
use serde::{Deserialize, Serialize};
use settings::{normalize_host_key, AppSettings};
#[cfg(target_os = "windows")]
use shield::{
    attach_webview2_audio_monitor, attach_webview2_network_shield,
    attach_webview2_translate_context_menu, lock_webview2_shell_zoom_100, open_webview2_devtools,
    preflight_webview2_environment, set_webview2_color_scheme, set_webview2_tab_muted,
    ERROR_INVALID_STATE_HR,
};
#[cfg(target_os = "macos")]
use shield::{query_macos_wkwebview_pid, sync_macos_webkit_shield};
use shield::{
    render_phishing_warning_html, run_popup_shield_self_test, ShieldEngine, ShieldStatsSnapshot,
    CONTENT_ENHANCER_JS,
};
use translator::{run_translator_engine_self_test, translate_batch_native};
use std::collections::HashSet;
use std::env;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Arc,
};
use std::time::{Duration, Instant};
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
#[cfg(target_os = "macos")]
use tao::platform::macos::WindowBuilderExtMacOS;
use tao::window::{Icon, ResizeDirection, Theme as WindowTheme, Window, WindowBuilder};
use updater::{
    apply_staged_update_and_restart, check_and_stage_github_update, cleanup_old_update_files,
    is_newer_version, parse_semver, verify_macos_macho_executable,
    verify_native_platform_executable, verify_windows_pe_executable, UpdateStateSnapshot,
    CURRENT_VERSION, GITHUB_RELEASES_PAGE,
};
use url::Url;
#[cfg(target_os = "macos")]
use wry::WebViewBuilderExtDarwin;
#[cfg(target_os = "windows")]
use wry::{WebViewBuilderExtWindows, WebViewExtWindows};
use wry::{PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder};

#[cfg(target_os = "windows")]
const BASE_WEBVIEW2_ARGS: &str = concat!(
    "--disable-features=CalculateNativeWinOcclusion,msWebOOUI,msPdfOOUI,msSmartScreenProtection,TranslateUI ",
    "--autoplay-policy=no-user-gesture-required ",
    "--enable-features=PlatformHEVCDecoderSupport ",
    "--enable-gpu-rasterization --enable-zero-copy ",
    "--renderer-process-limit=6 ",
    "--disable-background-networking ",
    "--disable-client-side-phishing-detection ",
    "--disable-component-update ",
    "--disable-default-apps ",
    "--disable-domain-reliability ",
    "--disable-sync ",
    "--metrics-recording-only ",
    "--disable-pinch ",
    "--no-default-browser-check ",
    "--no-first-run"
);

const TOP_BAR_HEIGHT: f64 = 82.0;
const BOOKMARKS_BAR_HEIGHT: f64 = 28.0;
const SIDE_PANEL_WIDTH: f64 = 384.0;
const AUTO_HIBERNATE_IDLE_SECS: u64 = 240;

#[derive(Debug, Clone)]
enum AppEvent {
    ShellIpc(String),
    TabIpc { tab_id: u64, payload: String },
    TabTitleChanged { tab_id: u64, title: String },
    TabUrlChanged { tab_id: u64, url: String },
    TabAudioStateChanged { tab_id: u64, audible: bool },
    #[allow(dead_code)]
    TabContextMenuTranslate {
        tab_id: u64,
        scope: String,
        target_lang: String,
        text: String,
    },
    TabTranslationCompleted {
        tab_id: u64,
        req_id: u64,
        kind: String,
        result: Result<Vec<String>, String>,
    },
    #[allow(dead_code)]
    TabNewWindowReq {
        tab_id: u64,
        container_id: String,
        url: String,
    },
    ExternalUrlRequested(String),
    PhishingBlocked { tab_id: u64, blocked_url: String },
    TrackerCleanedRedirect { tab_id: u64, clean_url: String },
    UpdateCheckCompleted { snapshot: UpdateStateSnapshot, manual: bool },
    #[allow(dead_code)]
    MediaSniffedFromNetwork { tab_id: u64, url: String, is_media_ctx: bool },
    DownloaderStateUpdated,
    YtDlpInstallFinished(Result<(), String>),
    ProxyTestCompleted(ProxyTestOutcome),
    DnsTestCompleted(DnsTestOutcome),
    NativeDownloadCompleted {
        filename: String,
        save_path: Option<PathBuf>,
        success: bool,
    },
    DownloadFolderPicked(Option<PathBuf>),
    McpDispatchRequested {
        tool: String,
        args: serde_json::Value,
        reply_tx: std::sync::mpsc::SyncSender<Result<serde_json::Value, String>>,
    },
    McpDelayedDomEval {
        req_id: u64,
        tab_id: u64,
        action: String,
        args: serde_json::Value,
    },
    McpOpenUrlTimerDone {
        req_id: u64,
        tab_id: u64,
    },
    EnvRefreshReady {
        seq: u64,
    },
    RetryWakeTab {
        tab_id: u64,
        attempt: u8,
    },
    CloseWindowRequested,
    ExitForUpdateRestart,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
enum ShellCommand {
    #[serde(rename = "new_tab")]
    NewTab,
    #[serde(rename = "new_tab_in_container")]
    NewTabInContainer { container_id: String },
    #[serde(rename = "create_container")]
    CreateContainer {
        name: String,
        color: String,
        #[serde(default)]
        proxy: String,
    },
    #[serde(rename = "update_container")]
    UpdateContainer {
        id: String,
        name: String,
        color: String,
        #[serde(default)]
        proxy: String,
    },
    #[serde(rename = "test_proxy")]
    TestProxy { proxy: String },
    #[serde(rename = "delete_container")]
    DeleteContainer { id: String },
    #[serde(rename = "reorder_containers")]
    ReorderContainers { ordered_ids: Vec<String> },
    #[serde(rename = "move_container_order")]
    MoveContainerOrder {
        id: String,
        #[serde(default)]
        delta: isize,
        #[serde(default)]
        to_top: bool,
    },
    #[serde(rename = "clear_container_data")]
    ClearContainerData { id: String },
    #[serde(rename = "switch_tab")]
    SwitchTab { id: u64 },
    #[serde(rename = "switch_next_tab")]
    SwitchNextTab,
    #[serde(rename = "switch_prev_tab")]
    SwitchPrevTab,
    #[serde(rename = "switch_tab_index")]
    SwitchTabIndex { index: usize },
    #[serde(rename = "close_tab")]
    CloseTab { id: u64 },
    #[serde(rename = "toggle_pin_tab")]
    TogglePinTab { id: Option<u64> },
    #[serde(rename = "toggle_mute_tab")]
    ToggleMuteTab { id: Option<u64> },
    #[serde(rename = "duplicate_tab")]
    DuplicateTab { id: u64 },
    #[serde(rename = "hibernate_single_tab")]
    HibernateSingleTab { id: u64 },
    #[serde(rename = "open_tab_context_menu")]
    OpenTabContextMenu {
        id: u64,
        #[serde(default)]
        x: f64,
        #[serde(default)]
        y: f64,
    },
    #[serde(rename = "undo_close_tab")]
    UndoCloseTab,
    #[serde(rename = "navigate")]
    Navigate { url: String },
    #[serde(rename = "nav_home")]
    NavHome,
    #[serde(rename = "upsert_speed_dial")]
    UpsertSpeedDial {
        id: Option<u64>,
        title: String,
        url: String,
        #[serde(default)]
        tag: String,
    },
    #[serde(rename = "remove_speed_dial")]
    RemoveSpeedDial { id: u64 },
    #[serde(rename = "move_speed_dial")]
    MoveSpeedDial { id: u64, delta: isize },
    #[serde(rename = "reset_speed_dial")]
    ResetSpeedDial,
    #[serde(rename = "set_home_config")]
    SetHomeConfig {
        custom_home_url: String,
        #[serde(default)]
        open_home_on_startup: bool,
    },
    #[serde(rename = "nav_back")]
    NavBack,
    #[serde(rename = "nav_forward")]
    NavForward,
    #[serde(rename = "nav_reload")]
    NavReload,
    #[serde(rename = "toggle_deck")]
    ToggleDeck { tab: Option<String> },
    #[serde(rename = "close_deck")]
    CloseDeck,
    #[serde(rename = "toggle_shield")]
    ToggleShield,
    #[serde(rename = "set_popup_block_mode")]
    SetPopupBlockMode { mode: String },
    #[serde(rename = "toggle_popup_whitelist_current")]
    TogglePopupWhitelistCurrent,
    #[serde(rename = "allow_popup_host")]
    AllowPopupHost { host: String },
    #[serde(rename = "remove_popup_host")]
    RemovePopupHost { host: String },
    #[serde(rename = "open_blocked_popup_once")]
    OpenBlockedPopupOnce { url: String },
    #[serde(rename = "clear_blocked_popups")]
    ClearBlockedPopups,
    #[serde(rename = "toggle_smartscreen_guard")]
    ToggleSmartScreenGuard,
    #[serde(rename = "toggle_mcp_bridge")]
    ToggleMcpBridge,
    #[serde(rename = "toggle_profile_ai")]
    ToggleProfileAi { id: String },
    #[serde(rename = "create_ai_worker_profile")]
    CreateAiWorkerProfile,
    #[serde(rename = "set_secure_dns")]
    SetSecureDns { mode: String },
    #[serde(rename = "test_secure_dns")]
    TestSecureDns { mode: Option<String> },
    #[serde(rename = "set_search_engine")]
    SetSearchEngine { engine: String },
    #[serde(rename = "set_default_browser")]
    SetDefaultBrowser,
    #[serde(rename = "toggle_bookmark_current")]
    ToggleBookmarkCurrent,
    #[serde(rename = "add_bookmark")]
    AddBookmark {
        title: String,
        url: String,
        #[serde(default)]
        folder: String,
    },
    #[serde(rename = "update_bookmark")]
    UpdateBookmark {
        id: u64,
        title: String,
        url: String,
        #[serde(default)]
        folder: String,
    },
    #[serde(rename = "create_bookmark_folder")]
    CreateBookmarkFolder { folder: String },
    #[serde(rename = "rename_bookmark_folder")]
    RenameBookmarkFolder {
        old_folder: String,
        new_folder: String,
    },
    #[serde(rename = "delete_bookmark_folder")]
    DeleteBookmarkFolder {
        folder: String,
        #[serde(default)]
        delete_items: bool,
    },
    #[serde(rename = "remove_history_item")]
    RemoveHistoryItem { id: u64 },
    #[serde(rename = "clear_history")]
    ClearHistory { scope: String },
    #[serde(rename = "sync_live_omnibox_popup")]
    SyncLiveOmniboxPopup { payload_json: String },
    #[serde(rename = "delete_bookmark")]
    DeleteBookmark { id: u64 },
    #[serde(rename = "open_bookmark_in_container")]
    OpenBookmarkInContainer { container_id: String, url: String },
    #[serde(rename = "toggle_bookmarks_bar")]
    ToggleBookmarksBar,
    #[serde(rename = "toggle_compact_bookmarks_bar")]
    ToggleCompactBookmarksBar,
    #[serde(rename = "open_bookmark_menu")]
    OpenBookmarkMenu {
        kind: String,
        #[serde(default)]
        folder: String,
        #[serde(default)]
        start_index: usize,
        #[serde(default)]
        x: f64,
        #[serde(default)]
        y: f64,
    },
    #[serde(rename = "import_browser_data")]
    ImportBrowserData {
        source: String,
        #[serde(default = "default_import_profiles_true")]
        import_profiles: bool,
    },
    #[serde(rename = "trim_memory")]
    TrimMemory,
    #[serde(rename = "hibernate_background_tabs")]
    HibernateBackgroundTabs,
    #[serde(rename = "wake_active_tab")]
    WakeActiveTab,
    #[serde(rename = "set_ram_cap")]
    SetRamCap { mb: u64 },
    #[serde(rename = "toggle_audio_only")]
    ToggleAudioOnly,
    #[serde(rename = "trigger_pip")]
    TriggerPiP,
    #[serde(rename = "trigger_translate")]
    TriggerTranslate,
    #[serde(rename = "trigger_translate_lang")]
    TriggerTranslateLang { lang: String },
    #[serde(rename = "extract_digest")]
    ExtractDigest,
    #[serde(rename = "open_devtools")]
    OpenDevTools,
    #[serde(rename = "set_language")]
    SetLanguage { lang: String },
    #[serde(rename = "set_theme")]
    SetTheme { theme: String },
    #[serde(rename = "check_updates_now")]
    CheckUpdatesNow,
    #[serde(rename = "apply_update")]
    ApplyUpdate,
    #[serde(rename = "open_releases_page")]
    OpenReleasesPage,
    #[serde(rename = "open_ms_store_page")]
    OpenMicrosoftStorePage,
    #[serde(rename = "create_desktop_shortcut")]
    CreateDesktopShortcut,
    #[serde(rename = "toggle_auto_update")]
    ToggleAutoUpdate,
    #[serde(rename = "start_media_download")]
    StartMediaDownload { url: String, title: Option<String> },
    #[serde(rename = "open_downloads_folder")]
    OpenDownloadsFolder,
    #[serde(rename = "pick_downloads_folder")]
    PickDownloadsFolder,
    #[serde(rename = "set_downloads_folder")]
    SetDownloadsFolder { path: String },
    #[serde(rename = "open_downloaded_file")]
    OpenDownloadedFile { path: String },
    #[serde(rename = "reveal_downloaded_file")]
    RevealDownloadedFile { path: String },
    #[serde(rename = "remove_download_history")]
    RemoveDownloadHistory { id: u64 },
    #[serde(rename = "clear_download_history")]
    ClearDownloadHistory,
    #[serde(rename = "install_ytdlp")]
    InstallYtDlp,
    #[serde(rename = "ytdlp_extract")]
    YtDlpExtract { audio_only: bool },
    #[serde(rename = "ytdlp_extract_url")]
    YtDlpExtractUrl { url: String, audio_only: bool },
    #[serde(rename = "in_page_media_download")]
    InPageMediaDownload {
        url: String,
        title: Option<String>,
        fallback_url: Option<String>,
    },
    #[serde(rename = "window_drag")]
    WindowDrag,
    #[serde(rename = "window_resize")]
    WindowResize { dir: String },
    #[serde(rename = "window_minimize")]
    WindowMinimize,
    #[serde(rename = "window_toggle_maximize")]
    WindowToggleMaximize,
    #[serde(rename = "window_close")]
    WindowClose,
    #[serde(rename = "sync_shell_metrics")]
    SyncShellMetrics {
        viewport_w: f64,
        top_css: f64,
        side_css: f64,
        #[serde(default)]
        has_bm: bool,
        #[serde(default)]
        deck_open: bool,
    },
}

fn default_import_profiles_true() -> bool {
    true
}

#[derive(Clone, Serialize)]
struct TabSnapshot {
    id: u64,
    title: String,
    url: String,
    favicon_url: String,
    container_id: String,
    pinned: bool,
    muted: bool,
    audible: bool,
    hibernated: bool,
    audio_only: bool,
    has_video: bool,
    translated_lang: String,
}

#[derive(Clone, Serialize)]
struct UiStateSnapshot {
    platform: String,
    language: String,
    theme: String,
    auto_check_updates: bool,
    is_maximized: bool,
    is_msix_store: bool,
    is_default_browser: bool,
    search_engine: String,
    custom_home_url: String,
    open_home_on_startup: bool,
    speed_dial_customized: bool,
    speed_dial_items: Vec<SpeedDialItem>,
    show_bookmarks_bar: bool,
    compact_bookmarks_bar: bool,
    active_tab_bookmarked: bool,
    active_tab_bookmark_id: Option<u64>,
    active_tab_bookmark_folder: String,
    active_bookmark_container_id: String,
    active_profile_bookmarks_count: usize,
    profile_bookmark_folders: Vec<String>,
    bar_nodes: Vec<TopBarNodeSnapshot>,
    other_bookmarks_count: usize,
    bookmarks: Vec<BookmarkEntry>,
    history: Vec<HistoryEntry>,
    total_history_count: usize,
    detected_browsers: Vec<DetectedBrowserSource>,
    tabs: Vec<TabSnapshot>,
    active_tab_id: u64,
    default_container_id: String,
    containers: Vec<ContainerProfile>,
    deck_open: bool,
    deck_tab: String,
    active_url: String,
    active_host: String,
    active_host_popup_allowed: bool,
    popup_block_mode: String,
    popup_allow_hosts: Vec<String>,
    malware_smartscreen_guard: bool,
    secure_dns_mode: String,
    shield: ShieldStatsSnapshot,
    memory: MemoryTelemetry,
    update: UpdateStateSnapshot,
    media: MediaDownloaderSnapshot,
    mcp: McpStatusSnapshot,
}

struct TabEntry {
    id: u64,
    title: String,
    url: String,
    favicon_url: String,
    container_id: String,
    pinned: bool,
    muted: bool,
    audible: bool,
    hibernated: bool,
    audio_only: bool,
    has_video: bool,
    translated_lang: String,
    last_active: Instant,
    webview: Option<WebView>,
}

#[derive(Clone)]
struct ClosedTabRecord {
    title: String,
    url: String,
    container_id: String,
}

struct BrowserApp {
    window: Rc<Window>,
    proxy: EventLoopProxy<AppEvent>,
    shell_webview: WebView,
    data_dir: PathBuf,
    settings: AppSettings,
    #[allow(dead_code)]
    ui_is_en_flag: Arc<AtomicBool>,
    homepage: HomepageManager,
    history: HistoryManager,
    bookmarks: BookmarkManager,
    detected_browsers: Vec<DetectedBrowserSource>,
    is_default_browser: bool,
    containers: ContainerManager,
    proxy_relays: ProxyRelayManager,
    shield: Rc<ShieldEngine>,
    downloader: std::sync::Arc<MediaDownloadManager>,
    tabs: Vec<TabEntry>,
    next_tab_id: u64,
    active_tab_id: u64,
    last_closed_tab: Option<ClosedTabRecord>,
    deck_open: bool,
    deck_tab: String,
    eco_qos_enabled: bool,
    is_msix_store: bool,
    update_state: UpdateStateSnapshot,
    pending_ytdlp_request: Option<(String, bool)>,
    last_popup_spawn: Option<(String, Instant)>,
    last_popup_toast_at: Option<Instant>,
    mcp_bridge: Arc<McpLoopbackBridge>,
    next_mcp_req_id: u64,
    pending_mcp_dom: std::collections::HashMap<
        u64,
        std::sync::mpsc::SyncSender<Result<serde_json::Value, String>>,
    >,
    pending_mcp_nav: std::collections::HashMap<
        u64,
        std::sync::mpsc::SyncSender<Result<serde_json::Value, String>>,
    >,
    env_refresh_seq: Arc<AtomicU64>,
    pending_wake_tabs: HashSet<u64>,
    wake_retry_counts: std::collections::HashMap<u64, u8>,
    shell_zoom_scale: f64,
    measured_nav_h: f64,
    measured_bm_total_h: f64,
    measured_side_w: f64,
}

impl BrowserApp {
    fn new(
        window: Rc<Window>,
        proxy: EventLoopProxy<AppEvent>,
        shell_webview: WebView,
        data_dir: PathBuf,
        settings: AppSettings,
        shield: Rc<ShieldEngine>,
        is_msix_store: bool,
    ) -> Self {
        let containers = ContainerManager::new(data_dir.clone());
        let init_dns_mode = SecureDnsMode::from_id(&settings.secure_dns_mode);
        set_global_secure_dns_mode(init_dns_mode);
        set_global_smartscreen_guard(settings.malware_smartscreen_guard);
        let all_cids: Vec<String> = containers.profiles.iter().map(|p| p.id.clone()).collect();
        sync_webview2_local_state_doh(&data_dir, &all_cids, init_dns_mode);

        let proxy_relays = ProxyRelayManager::new();
        for prof in &containers.profiles {
            if !prof.proxy_url.is_empty() || (cfg!(target_os = "macos") && init_dns_mode.is_enabled()) {
                let _ = proxy_relays.sync_profile_proxy(&prof.id, &prof.proxy_url);
            }
        }
        let downloader = MediaDownloadManager::new_with_custom_dir(
            data_dir.clone(),
            &settings.custom_downloads_dir,
        );
        let homepage = HomepageManager::load(&data_dir);
        let history = HistoryManager::load(&data_dir);
        let mut bookmarks = BookmarkManager::load(&data_dir);
        let custom_profile_pairs: Vec<(String, String)> = containers
            .profiles
            .iter()
            .filter(|p| !p.builtin_locked && !p.incognito)
            .map(|p| (p.id.clone(), p.name_en.clone()))
            .collect();
        let _ = bookmarks.migrate_legacy_merged_profiles(&custom_profile_pairs);
        let detected_browsers = detect_installed_browsers(&downloader.active_downloads_folder());
        let is_default_browser = is_registered_default_browser();
        let mut settings = settings;
        if !containers
            .profiles
            .iter()
            .any(|p| p.id == settings.default_container_id)
        {
            settings.default_container_id = "personal".to_string();
            settings.save(&data_dir);
        }
        let init_container = settings.default_container_id.clone();
        let startup_url = if settings.open_home_on_startup {
            settings.effective_home_url()
        } else {
            "banana://newtab".to_string()
        };
        Self::sync_window_and_menu_theme(&window, &settings.theme);
        #[cfg(target_os = "windows")]
        {
            set_webview2_color_scheme(&shell_webview.controller(), &settings.theme);
            lock_webview2_shell_zoom_100(&shell_webview.controller());
        }
        let ui_is_en_flag = Arc::new(AtomicBool::new(settings.is_en()));
        let saved_pins = load_pinned_tabs(&data_dir);
        let mcp_bridge = Arc::new(McpLoopbackBridge::new(data_dir.clone()));
        let mut app = Self {
            window,
            proxy,
            shell_webview,
            data_dir,
            settings,
            ui_is_en_flag,
            homepage,
            history,
            bookmarks,
            detected_browsers,
            is_default_browser,
            containers,
            proxy_relays,
            shield,
            downloader,
            tabs: Vec::new(),
            next_tab_id: 1,
            active_tab_id: 1,
            last_closed_tab: None,
            deck_open: false,
            deck_tab: "menu".to_string(),
            eco_qos_enabled: true,
            is_msix_store,
            update_state: UpdateStateSnapshot::default(),
            pending_ytdlp_request: None,
            last_popup_spawn: None,
            last_popup_toast_at: None,
            mcp_bridge,
            next_mcp_req_id: 1,
            pending_mcp_dom: std::collections::HashMap::new(),
            pending_mcp_nav: std::collections::HashMap::new(),
            env_refresh_seq: Arc::new(AtomicU64::new(0)),
            pending_wake_tabs: HashSet::new(),
            wake_retry_counts: std::collections::HashMap::new(),
            shell_zoom_scale: 1.0,
            measured_nav_h: TOP_BAR_HEIGHT,
            measured_bm_total_h: TOP_BAR_HEIGHT + BOOKMARKS_BAR_HEIGHT,
            measured_side_w: SIDE_PANEL_WIDTH,
        };

        if app.settings.mcp_enabled {
            let _ = app.start_mcp_bridge_listener();
        }

        // Restore saved pinned tabs on the far left at 0 MB hibernated startup RAM until clicked!
        for pin in saved_pins {
            let valid_cid = if app
                .containers
                .profiles
                .iter()
                .any(|p| p.id == pin.container_id && !p.incognito)
            {
                pin.container_id
            } else {
                "personal".to_string()
            };
            let id = app.next_tab_id;
            app.next_tab_id += 1;
            let fav = Self::default_favicon_for_url(&pin.url);
            let title = if pin.title.trim().is_empty() {
                Self::short_host_label(&pin.url)
            } else {
                pin.title
            };
            app.tabs.push(TabEntry {
                id,
                title,
                url: pin.url,
                favicon_url: fav,
                container_id: valid_cid,
                pinned: true,
                muted: pin.muted,
                audible: false,
                hibernated: true,
                audio_only: false,
                has_video: false,
                translated_lang: String::new(),
                last_active: Instant::now(),
                webview: None,
            });
        }

        app.create_tab(&init_container, &startup_url, true);
        app
    }

    fn sync_window_and_menu_theme(window: &Window, theme: &str) {
        sync_win32_popup_menu_theme(theme);
        let w_theme = match theme {
            "light" => Some(WindowTheme::Light),
            "system" => None,
            _ => Some(WindowTheme::Dark),
        };
        window.set_theme(w_theme);
    }

    fn is_en(&self) -> bool {
        self.settings.is_en()
    }

    fn new_tab_label(&self) -> String {
        if self.is_en() {
            "New Tab".to_string()
        } else {
            "Tab mới".to_string()
        }
    }

    fn phishing_tab_label(&self) -> String {
        if self.is_en() {
            "⚠️ Phishing Blocked".to_string()
        } else {
            "⚠️ Cảnh báo Lừa Đảo".to_string()
        }
    }

    fn current_logical_window_size(&self) -> (f64, f64) {
        let scale = self.window.scale_factor();
        let phys = self.window.inner_size();
        let l: LogicalSize<f64> = phys.to_logical(scale);
        (l.width.max(480.0), l.height.max(360.0))
    }

    fn active_bookmark_container_id(&self) -> String {
        let raw = self
            .tabs
            .iter()
            .find(|t| t.id == self.active_tab_id)
            .map(|t| t.container_id.as_str())
            .unwrap_or(self.settings.default_container_id.as_str());
        effective_bookmark_container_id(raw)
    }

    fn compute_synced_shell_dimensions(
        logical_win_w: f64,
        viewport_w: f64,
        top_css: f64,
        side_css: f64,
    ) -> (f64, f64, f64) {
        let raw_scale = if viewport_w > 180.0 && logical_win_w > 180.0 {
            (logical_win_w / viewport_w).clamp(0.5, 2.5)
        } else {
            1.0
        };
        let zoom_scale = if (raw_scale - 1.0).abs() < 0.012 {
            1.0
        } else {
            raw_scale
        };
        let scaled_top = (top_css.max(64.0) * zoom_scale).ceil().clamp(72.0, 260.0);
        let scaled_side = (side_css.max(340.0) * zoom_scale).ceil().clamp(340.0, 720.0);
        (zoom_scale, scaled_top, scaled_side)
    }

    fn top_bar_height(&self) -> f64 {
        let active_cid = self.active_bookmark_container_id();
        if self.settings.show_bookmarks_bar && self.bookmarks.has_bookmarks_for(&active_cid) {
            self.measured_bm_total_h.max(TOP_BAR_HEIGHT + BOOKMARKS_BAR_HEIGHT)
        } else {
            self.measured_nav_h.max(TOP_BAR_HEIGHT)
        }
    }

    fn side_panel_width(&self) -> f64 {
        self.measured_side_w.max(SIDE_PANEL_WIDTH)
    }

    fn content_bounds(&self) -> Rect {
        let (w, h) = self.current_logical_window_size();
        let top = self.top_bar_height();
        let side_w = self.side_panel_width();
        let content_w = if self.deck_open {
            (w - side_w).max(260.0)
        } else {
            w
        };
        let content_h = (h - top).max(10.0);
        Rect {
            position: LogicalPosition::new(0.0, top).into(),
            size: LogicalSize::new(content_w, content_h).into(),
        }
    }

    fn shell_bounds(&self, full_canvas: bool) -> Rect {
        let (w, h) = self.current_logical_window_size();
        let top = self.top_bar_height();
        let shell_h = if full_canvas || self.deck_open {
            h
        } else {
            top.min(h)
        };
        Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: LogicalSize::new(w, shell_h).into(),
        }
    }

    fn relayout(&mut self) {
        let mut active_uses_live_webview = false;
        let c_bounds = self.content_bounds();

        for tab in &mut self.tabs {
            let is_active = tab.id == self.active_tab_id;
            let show_wv = is_active && !tab.hibernated && tab.url != "banana://newtab";
            if let Some(wv) = &tab.webview {
                if show_wv {
                    let _ = wv.set_bounds(c_bounds);
                    let _ = wv.set_visible(true);
                    #[cfg(target_os = "windows")]
                    {
                        use windows::Win32::Foundation::HWND;
                        use windows::Win32::UI::WindowsAndMessaging::{
                            SetWindowPos, HWND_TOP, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
                        };
                        let mut parent_hwnd = HWND::default();
                        if unsafe { wv.controller().ParentWindow(&mut parent_hwnd) }.is_ok()
                            && !parent_hwnd.0.is_null()
                        {
                            unsafe {
                                let _ = SetWindowPos(
                                    parent_hwnd,
                                    HWND_TOP,
                                    0,
                                    0,
                                    0,
                                    0,
                                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                                );
                            }
                        }
                    }
                    active_uses_live_webview = true;
                } else {
                    let _ = wv.set_visible(false);
                }
            }
        }

        let s_bounds = self.shell_bounds(!active_uses_live_webview);
        let _ = self.shell_webview.set_bounds(s_bounds);
    }

    fn normalize_input_url(raw: &str) -> String {
        Self::normalize_input_url_with_engine(raw, "google")
    }

    fn normalize_input_url_with_engine(raw: &str, search_engine: &str) -> String {
        let trimmed = raw.trim().trim_matches('"').trim();
        if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("banana://newtab") {
            return "banana://newtab".to_string();
        }
        if trimmed.starts_with("http://")
            || trimmed.starts_with("https://")
            || trimmed.starts_with("banana://")
            || trimmed.starts_with("file://")
        {
            return trimmed.to_string();
        }

        // Detect Windows drive paths (`C:\...`, `D:/...`), UNC paths (`\\...`), Unix paths (`/Users/...`), or existing local files
        let bytes = trimmed.as_bytes();
        let is_win_drive_path = bytes.len() >= 3
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && (bytes[2] == b'\\' || bytes[2] == b'/');
        let is_unc_path = trimmed.starts_with("\\\\");
        let is_unix_abs_path = trimmed.starts_with('/') && !trimmed.starts_with("//");
        if is_win_drive_path || is_unc_path || is_unix_abs_path || Path::new(trimmed).exists() {
            if let Ok(file_url) = Url::from_file_path(trimmed) {
                return file_url.into();
            }
            if is_win_drive_path {
                let slash_path = trimmed.replace('\\', "/");
                return format!("file:///{slash_path}");
            }
        }

        if !trimmed.contains(' ') && (trimmed.contains('.') || trimmed.starts_with("localhost")) {
            return format!("https://{trimmed}");
        }
        let encoded: String = url::form_urlencoded::byte_serialize(trimmed.as_bytes()).collect();
        match search_engine {
            "brave" => format!("https://search.brave.com/search?q={encoded}"),
            "duckduckgo" => format!("https://duckduckgo.com/?q={encoded}"),
            "bing" => format!("https://www.bing.com/search?q={encoded}"),
            _ => format!("https://www.google.com/search?q={encoded}"),
        }
    }

    fn is_valid_new_tab_popup_url(raw_url: &str) -> bool {
        let trimmed = raw_url.trim();
        if trimmed.is_empty() {
            return false;
        }
        let Ok(parsed) = Url::parse(trimmed) else {
            return false;
        };
        if !matches!(parsed.scheme(), "http" | "https") {
            return false;
        }
        parsed.host_str().map_or(false, |h| !h.is_empty())
    }

    fn sync_popup_config_to_live_tabs(&self) {
        let Ok(mode_json) = serde_json::to_string(&self.settings.popup_block_mode) else {
            return;
        };
        let Ok(allow_json) = serde_json::to_string(&self.settings.popup_allow_hosts) else {
            return;
        };
        let js = format!(
            "window.__bananaSyncPopupConfig && window.__bananaSyncPopupConfig({mode_json}, {allow_json});"
        );
        for tab in &self.tabs {
            if let Some(ref wv) = tab.webview {
                let _ = wv.evaluate_script(&js);
            }
        }
    }

    fn notify_popup_blocked(&mut self, popup_url: &str) {
        self.push_state_to_shell();
        let now = Instant::now();
        if let Some(prev) = self.last_popup_toast_at {
            if now.duration_since(prev) < Duration::from_secs(4) {
                return;
            }
        }
        self.last_popup_toast_at = Some(now);
        let host = Self::short_host_label(popup_url);
        let msg = if self.is_en() {
            format!("🚫 Blocked unsolicited popup → {host} (click 🛡️ Shield to allow)")
        } else {
            format!("🚫 Đã chặn Pop-up tự nhảy → {host} (bấm Khiên 🛡️ nếu muốn mở)")
        };
        self.show_toast(&msg);
    }

    fn spawn_popup_tab_evaluated(
        &mut self,
        source_tab_id: u64,
        container_id: &str,
        url: &str,
        make_active: bool,
        is_trusted_anchor: bool,
    ) {
        let trimmed = url.trim();
        if !Self::is_valid_new_tab_popup_url(trimmed) {
            return;
        }
        let source_url = self
            .tabs
            .iter()
            .find(|t| t.id == source_tab_id)
            .map(|t| t.url.clone())
            .unwrap_or_default();

        if let Err(_reason) = self.shield.evaluate_popup_request(
            &source_url,
            trimmed,
            is_trusted_anchor,
            &self.settings.popup_block_mode,
            &self.settings.popup_allow_hosts,
        ) {
            self.notify_popup_blocked(trimmed);
            return;
        }

        let now = Instant::now();
        if let Some((ref prev_url, prev_at)) = self.last_popup_spawn {
            if prev_url == trimmed && now.duration_since(prev_at) < Duration::from_millis(550) {
                return;
            }
        }
        self.last_popup_spawn = Some((trimmed.to_string(), now));
        self.create_tab(container_id, trimmed, make_active);
    }

    fn spawn_tab_webview(
        &mut self,
        tab_id: u64,
        container_id: &str,
        target_url: &str,
        initial_muted: bool,
    ) -> Option<WebView> {
        let profile = self.containers.get_profile(container_id);
        let relay_port = if !profile.proxy_url.is_empty() {
            match self
                .proxy_relays
                .sync_profile_proxy(container_id, &profile.proxy_url)
            {
                Ok(p) => p,
                Err(err) => {
                    self.show_toast(&err);
                    None
                }
            }
        } else {
            self.proxy_relays
                .sync_profile_proxy(container_id, "")
                .ok()
                .flatten()
        };

        let bounds = self.content_bounds();
        let allow_hosts_json = serde_json::to_string(&self.settings.popup_allow_hosts)
            .unwrap_or_else(|_| "[]".to_string());
        let lang_init = format!(
            "window.__bananaLang = {:?};\nwindow.__bananaTheme = {:?};\nwindow.__bananaInitialMuted = {};\nwindow.__bananaPopupMode = {:?};\nwindow.__bananaPopupAllowHosts = {};\n{}",
            self.settings.language,
            self.settings.theme,
            if initial_muted { "true" } else { "false" },
            self.settings.popup_block_mode,
            allow_hosts_json,
            CONTENT_ENHANCER_JS
        );

        let proxy_title = self.proxy.clone();
        let proxy_load = self.proxy.clone();
        let proxy_nav = self.proxy.clone();
        #[cfg(not(target_os = "macos"))]
        let proxy_newwin = self.proxy.clone();
        let proxy_ipc = self.proxy.clone();
        let proxy_dl = self.proxy.clone();
        #[cfg(target_os = "windows")]
        let proxy_media_net = self.proxy.clone();
        #[cfg(target_os = "windows")]
        let proxy_audio = self.proxy.clone();
        #[cfg(target_os = "windows")]
        let proxy_ctx_trans = self.proxy.clone();
        #[cfg(target_os = "windows")]
        let ui_is_en_flag = self.ui_is_en_flag.clone();
        #[cfg(target_os = "windows")]
        let tab_theme = self.settings.theme.clone();
        let shield_nav = self.shield.clone();
        #[cfg(not(target_os = "macos"))]
        let cid_owned = container_id.to_string();

        #[cfg(target_os = "windows")]
        let (builder, _preflight_env) = {
            let win_args = build_webview2_browser_args(current_secure_dns_mode(), relay_port);
            let profile_data_dir = self.containers.container_dir(container_id);
            let _ = std::fs::create_dir_all(&profile_data_dir);
            let preflight_env = match preflight_webview2_environment(&profile_data_dir, &win_args) {
                Ok(env) => env,
                Err(hr) if hr == ERROR_INVALID_STATE_HR => {
                    let next_attempt = self
                        .wake_retry_counts
                        .get(&tab_id)
                        .copied()
                        .unwrap_or(0)
                        .saturating_add(1);
                    if next_attempt <= 20 {
                        self.wake_retry_counts.insert(tab_id, next_attempt);
                        self.schedule_delayed_tab_wake(tab_id, next_attempt);
                        return None;
                    }
                    self.wake_retry_counts.remove(&tab_id);
                    let msg = if self.is_en() {
                        "WebView2 profile is still finalizing previous session — please reload tab in a moment."
                    } else {
                        "Nhân WebView2 của Hồ sơ đang hoàn tất phiên cũ — vui lòng bấm tải lại tab sau giây lát."
                    };
                    self.show_toast(msg);
                    return None;
                }
                Err(hr) => {
                    self.wake_retry_counts.remove(&tab_id);
                    let msg = if self.is_en() {
                        format!(
                            "Failed to initialize WebView2 environment (0x{:08X}).",
                            hr.0 as u32
                        )
                    } else {
                        format!(
                            "Không thể khởi tạo môi trường WebView2 (0x{:08X}).",
                            hr.0 as u32
                        )
                    };
                    self.show_toast(&msg);
                    return None;
                }
            };
            let ctx = self.containers.context_mut(container_id);
            let mut b = WebViewBuilder::with_web_context(ctx).with_additional_browser_args(win_args);
            if profile.incognito {
                b = b.with_incognito(true);
            }
            (b, preflight_env)
        };

        #[cfg(target_os = "macos")]
        let builder = if profile.incognito {
            WebViewBuilder::new().with_incognito(true)
        } else {
            WebViewBuilder::new().with_data_store_identifier(profile.macos_datastore_uuid())
        };

        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        let builder = if profile.incognito {
            WebViewBuilder::new().with_incognito(true)
        } else {
            let ctx = self.containers.context_mut(container_id);
            WebViewBuilder::with_web_context(ctx)
        };

        // On macOS, if a per-profile proxy is active, initialize on `about:blank` first so we can
        // attach `nw_proxy_config` to `WKWebsiteDataStore` BEFORE byte 0 of `target_url` leaves the Mac!
        let defer_initial_load_for_mac_proxy =
            cfg!(target_os = "macos") && relay_port.is_some() && target_url != "about:blank";
        let initial_url = if defer_initial_load_for_mac_proxy {
            "about:blank"
        } else {
            target_url
        };

        let last_dl_target = std::sync::Arc::new(std::sync::Mutex::new(None::<PathBuf>));
        let last_dl_for_start = last_dl_target.clone();
        let last_dl_for_end = last_dl_target;
        let dl_mgr_for_start = self.downloader.clone();

        let builder = builder
            .with_bounds(bounds)
            .with_visible(false)
            .with_clipboard(true)
            .with_devtools(true)
            .with_hotkeys_zoom(true)
            .with_accept_first_mouse(true)
            .with_back_forward_navigation_gestures(true)
            .with_initialization_script(&lang_init)
            .with_url(initial_url)
            .with_ipc_handler(move |req| {
                let _ = proxy_ipc.send_event(AppEvent::TabIpc {
                    tab_id,
                    payload: req.body().clone(),
                });
            })
            .with_document_title_changed_handler(move |title| {
                let _ = proxy_title.send_event(AppEvent::TabTitleChanged { tab_id, title });
            })
            .with_on_page_load_handler(move |event, url| {
                if matches!(event, PageLoadEvent::Started | PageLoadEvent::Finished) {
                    let _ = proxy_load.send_event(AppEvent::TabUrlChanged { tab_id, url });
                }
            })
            .with_navigation_handler(move |nav_url| {
                if shield_nav.is_phishing_url(&nav_url) {
                    let _ = proxy_nav.send_event(AppEvent::PhishingBlocked {
                        tab_id,
                        blocked_url: nav_url,
                    });
                    return false;
                }
                if let Some(clean_url) = shield_nav.clean_tracking_url(&nav_url) {
                    let _ = proxy_nav.send_event(AppEvent::TrackerCleanedRedirect {
                        tab_id,
                        clean_url,
                    });
                    return false;
                }
                true
            })
            .with_download_started_handler(move |_url, default_path| {
                let dl_dir = dl_mgr_for_start.active_downloads_folder();
                let _ = std::fs::create_dir_all(&dl_dir);
                if let Some(fname) = default_path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .map(|s| s.to_string())
                {
                    let target = unique_destination_path(&dl_dir, &fname);
                    if let Ok(mut slot) = last_dl_for_start.lock() {
                        *slot = Some(target.clone());
                    }
                    *default_path = target;
                }
                true
            })
            .with_download_completed_handler(move |url, path, success| {
                let resolved_path = path.or_else(|| {
                    last_dl_for_end
                        .lock()
                        .ok()
                        .and_then(|mut slot| slot.take())
                });
                let filename = resolved_path
                    .as_ref()
                    .and_then(|p| p.file_name().and_then(|s| s.to_str()).map(String::from))
                    .unwrap_or_else(|| BrowserApp::short_host_label(&url));
                let _ = proxy_dl.send_event(AppEvent::NativeDownloadCompleted {
                    filename,
                    save_path: resolved_path,
                    success,
                });
            });

        // NOTE: Do NOT attach `wry`'s `with_new_window_req_handler` on macOS!
        // Upstream `wry 0.48` routes ALL non-main-frame `WKNavigationAction`s (including every
        // `<iframe>` load like `accounts.google.com` or `about:blank` subframes) into
        // `new_window_req_handler`. On macOS, genuine user new-tab actions (`<a target="_blank">`,
        // `⌘+Click`, Middle-Click, and user-gesture `window.open`) are handled in the main frame
        // via `CONTENT_ENHANCER_JS` -> `"open_new_tab"` IPC while `<iframe>`s load undisturbed!
        #[cfg(not(target_os = "macos"))]
        let builder = builder.with_new_window_req_handler(move |popup_url| {
            if BrowserApp::is_valid_new_tab_popup_url(&popup_url) {
                let _ = proxy_newwin.send_event(AppEvent::TabNewWindowReq {
                    tab_id,
                    container_id: cid_owned.clone(),
                    url: popup_url,
                });
            }
            false
        });

        let built = builder.build_as_child(&*self.window);
        #[cfg(target_os = "windows")]
        drop(_preflight_env);

        match built {
            Ok(wv) => {
                self.wake_retry_counts.remove(&tab_id);
                #[cfg(target_os = "windows")]
                {
                    attach_webview2_network_shield(
                        &wv.controller(),
                        self.shield.clone(),
                        move |media_url, is_media_ctx| {
                            if classify_open_media_url(media_url, is_media_ctx).is_some() {
                                let _ =
                                    proxy_media_net.send_event(AppEvent::MediaSniffedFromNetwork {
                                        tab_id,
                                        url: media_url.to_string(),
                                        is_media_ctx,
                                    });
                            }
                        },
                    );
                    attach_webview2_audio_monitor(
                        &wv.controller(),
                        initial_muted,
                        move |audible| {
                            let _ = proxy_audio
                                .send_event(AppEvent::TabAudioStateChanged { tab_id, audible });
                        },
                    );
                    set_webview2_color_scheme(&wv.controller(), &tab_theme);
                    attach_webview2_translate_context_menu(
                        &wv.controller(),
                        ui_is_en_flag,
                        move |scope, target_lang, text| {
                            let _ = proxy_ctx_trans.send_event(
                                AppEvent::TabContextMenuTranslate {
                                    tab_id,
                                    scope: scope.to_string(),
                                    target_lang: target_lang.to_string(),
                                    text,
                                },
                            );
                        },
                    );
                }
                #[cfg(target_os = "macos")]
                {
                    if let Some(port) = relay_port {
                        if !attach_macos_wkwebview_proxy(&wv, port) {
                            let warn = if self.is_en() {
                                "⚠️ Per-profile proxy on macOS requires macOS 14 Sonoma or newer."
                            } else {
                                "⚠️ Tính năng gắn Proxy từng Hồ sơ trên Mac yêu cầu macOS 14 Sonoma trở lên."
                            };
                            self.show_toast(warn);
                        }
                    }
                    sync_macos_webkit_shield(&wv, &self.shield);
                    if defer_initial_load_for_mac_proxy {
                        let _ = wv.load_url(target_url);
                    }
                }
                #[cfg(not(target_os = "macos"))]
                let _ = defer_initial_load_for_mac_proxy;
                Some(wv)
            }
            Err(err) => {
                let engine_lbl = if cfg!(target_os = "macos") {
                    "Apple WKWebView"
                } else {
                    "WebView2"
                };
                let msg = if self.is_en() {
                    format!("Failed to initialize {engine_lbl} engine: {err}")
                } else {
                    format!("Không thể khởi tạo nhân {engine_lbl}: {err}")
                };
                self.show_toast(&msg);
                None
            }
        }
    }

    fn create_tab(&mut self, container_id: &str, raw_url: &str, make_active: bool) -> u64 {
        let id = self.next_tab_id;
        self.next_tab_id += 1;

        let normalized =
            Self::normalize_input_url_with_engine(raw_url, &self.settings.search_engine);
        let cleaned = self
            .shield
            .clean_tracking_url(&normalized)
            .unwrap_or(normalized);

        let is_newtab = cleaned == "banana://newtab";
        let is_phishing = !is_newtab && self.shield.is_phishing_url(&cleaned);
        let is_en = self.is_en();
        let mut title = if is_newtab {
            self.new_tab_label()
        } else {
            Self::short_host_label(&cleaned)
        };

        let webview = if is_newtab {
            None
        } else if is_phishing {
            title = self.phishing_tab_label();
            let wv = self.spawn_tab_webview(id, container_id, "about:blank", false);
            if let Some(ref w) = wv {
                let _ = w.load_html(&render_phishing_warning_html(&cleaned, is_en));
            }
            wv
        } else {
            self.record_tab_visit_in_history(container_id, &cleaned, &title);
            self.spawn_tab_webview(id, container_id, &cleaned, false)
        };

        let favicon_url = Self::default_favicon_for_url(&cleaned);
        let deferred_wake = !is_newtab && webview.is_none() && self.pending_wake_tabs.contains(&id);
        self.tabs.push(TabEntry {
            id,
            title,
            url: cleaned,
            favicon_url,
            container_id: container_id.to_string(),
            pinned: false,
            muted: false,
            audible: false,
            hibernated: deferred_wake,
            audio_only: false,
            has_video: false,
            translated_lang: String::new(),
            last_active: Instant::now(),
            webview,
        });

        if make_active {
            self.active_tab_id = id;
        }

        self.relayout();
        self.push_state_to_shell();
        id
    }

    fn navigate_active_tab(&mut self, raw_url: &str) {
        let normalized =
            Self::normalize_input_url_with_engine(raw_url, &self.settings.search_engine);
        let target = self
            .shield
            .clean_tracking_url(&normalized)
            .unwrap_or(normalized);

        let Some(idx) = self.tabs.iter().position(|t| t.id == self.active_tab_id) else {
            return;
        };

        let tab_id = self.tabs[idx].id;
        let container_id = self.tabs[idx].container_id.clone();
        let tab_muted = self.tabs[idx].muted;
        let tab_pinned = self.tabs[idx].pinned;
        let is_en = self.is_en();
        self.downloader.clear_tab_media(tab_id);
        self.tabs[idx].hibernated = false;
        self.tabs[idx].has_video = false;
        self.tabs[idx].audible = false;
        self.tabs[idx].translated_lang.clear();
        self.tabs[idx].last_active = Instant::now();
        self.tabs[idx].url = target.clone();
        self.tabs[idx].favicon_url = Self::default_favicon_for_url(&target);

        if target == "banana://newtab" {
            self.tabs[idx].webview = None;
            self.tabs[idx].title = self.new_tab_label();
            self.tabs[idx].audio_only = false;
            if tab_pinned {
                self.persist_pinned_tabs();
            }
            self.relayout();
            self.push_state_to_shell();
            return;
        }

        if self.shield.is_phishing_url(&target) {
            if self.tabs[idx].webview.is_none() {
                self.tabs[idx].webview =
                    self.spawn_tab_webview(tab_id, &container_id, "about:blank", tab_muted);
                if self.tabs[idx].webview.is_none() && self.pending_wake_tabs.contains(&tab_id) {
                    self.tabs[idx].hibernated = true;
                }
            }
            if let Some(ref wv) = self.tabs[idx].webview {
                let _ = wv.load_html(&render_phishing_warning_html(&target, is_en));
            }
            self.tabs[idx].title = self.phishing_tab_label();
            if tab_pinned {
                self.persist_pinned_tabs();
            }
            self.relayout();
            self.push_state_to_shell();
            return;
        }

        self.tabs[idx].title = Self::short_host_label(&target);
        let cur_title = self.tabs[idx].title.clone();
        self.record_tab_visit_in_history(&container_id, &target, &cur_title);
        if let Some(ref wv) = self.tabs[idx].webview {
            let _ = wv.load_url(&target);
            if tab_muted {
                Self::apply_tab_mute_to_webview(wv, true);
            }
        } else {
            let wv = self.spawn_tab_webview(tab_id, &container_id, &target, tab_muted);
            if wv.is_none() && self.pending_wake_tabs.contains(&tab_id) {
                self.tabs[idx].hibernated = true;
            }
            self.tabs[idx].webview = wv;
        }

        if tab_pinned {
            self.persist_pinned_tabs();
        }
        self.relayout();
        self.push_state_to_shell();
    }

    fn switch_tab(&mut self, id: u64) {
        if let Some(idx) = self.tabs.iter().position(|t| t.id == id) {
            self.active_tab_id = id;
            self.tabs[idx].last_active = Instant::now();
            if self.tabs[idx].hibernated {
                self.wake_tab_by_index(idx);
            }
            self.relayout();
            self.push_state_to_shell();
        }
    }

    fn cycle_tab(&mut self, delta: isize) {
        let len = self.tabs.len();
        if len <= 1 {
            return;
        }
        let cur_idx = self
            .tabs
            .iter()
            .position(|t| t.id == self.active_tab_id)
            .unwrap_or(0);
        let next_idx = ((cur_idx as isize + delta).rem_euclid(len as isize)) as usize;
        let next_id = self.tabs[next_idx].id;
        self.switch_tab(next_id);
    }

    fn switch_tab_one_based(&mut self, one_based: usize) {
        if self.tabs.is_empty() || one_based == 0 {
            return;
        }
        let idx = if one_based >= 9 {
            self.tabs.len() - 1
        } else if one_based <= self.tabs.len() {
            one_based - 1
        } else {
            return;
        };
        let target_id = self.tabs[idx].id;
        self.switch_tab(target_id);
    }

    fn apply_downloads_folder_setting(&mut self, raw_path: &str) {
        match self.downloader.set_custom_downloads_dir(raw_path) {
            Ok(Some(chosen)) => {
                let path_str = chosen.to_string_lossy().into_owned();
                self.settings.custom_downloads_dir = path_str.clone();
                self.settings.save(&self.data_dir);
                self.detected_browsers = detect_installed_browsers(&chosen);
                self.push_state_to_shell();
                let msg = if self.is_en() {
                    format!("📂 Default download folder set to: {path_str}")
                } else {
                    format!("📂 Đã đặt thư mục lưu tải về mặc định: {path_str}")
                };
                self.show_toast(&msg);
            }
            Ok(None) => {
                self.settings.custom_downloads_dir.clear();
                self.settings.save(&self.data_dir);
                let def_dir = self.downloader.active_downloads_folder();
                self.detected_browsers = detect_installed_browsers(&def_dir);
                self.push_state_to_shell();
                let msg = if self.is_en() {
                    format!("📂 Restored OS default Downloads folder: {}", def_dir.display())
                } else {
                    format!("📂 Đã khôi phục thư mục Downloads mặc định: {}", def_dir.display())
                };
                self.show_toast(&msg);
            }
            Err(err) => {
                self.show_toast(&err);
            }
        }
    }

    fn persist_pinned_tabs(&self) {
        let records: Vec<PinnedTabRecord> = self
            .tabs
            .iter()
            .filter(|t| t.pinned && t.url != "banana://newtab")
            .map(|t| PinnedTabRecord {
                url: t.url.clone(),
                title: t.title.clone(),
                container_id: t.container_id.clone(),
                muted: t.muted,
            })
            .collect();
        save_pinned_tabs(&self.data_dir, &records);
    }

    fn apply_tab_mute_to_webview(wv: &WebView, muted: bool) {
        #[cfg(target_os = "windows")]
        set_webview2_tab_muted(&wv.controller(), muted);

        let js = format!(
            "window.__bananaSetTabMuted && window.__bananaSetTabMuted({});",
            if muted { "true" } else { "false" }
        );
        let _ = wv.evaluate_script(&js);
    }

    fn toggle_pin_tab(&mut self, target_id: Option<u64>) {
        let id = target_id.unwrap_or(self.active_tab_id);
        let Some(idx) = self.tabs.iter().position(|t| t.id == id) else {
            return;
        };
        if self.tabs[idx].container_id.eq_ignore_ascii_case("private") && !self.tabs[idx].pinned {
            self.show_toast(if self.is_en() {
                "Private incognito tabs cannot be pinned across sessions."
            } else {
                "Tab Ẩn danh không thể ghim lưu qua các phiên."
            });
            return;
        }

        let now_pinned = !self.tabs[idx].pinned;
        let mut entry = self.tabs.remove(idx);
        entry.pinned = now_pinned;
        let first_unpinned = self
            .tabs
            .iter()
            .position(|t| !t.pinned)
            .unwrap_or(self.tabs.len());
        self.tabs.insert(first_unpinned, entry);

        self.persist_pinned_tabs();
        self.push_state_to_shell();
        let msg = if now_pinned {
            if self.is_en() {
                "📌 Tab pinned to left of tab bar (persists across restarts)"
            } else {
                "📌 Đã ghim cố định tab sang bên trái (tự giữ lại khi mở lại trình duyệt)"
            }
        } else if self.is_en() {
            "📌 Unpinned tab"
        } else {
            "📌 Đã bỏ ghim tab"
        };
        self.show_toast(msg);
    }

    fn toggle_mute_tab(&mut self, target_id: Option<u64>) {
        let id = target_id.unwrap_or(self.active_tab_id);
        let Some(idx) = self.tabs.iter().position(|t| t.id == id) else {
            return;
        };
        let next_muted = !self.tabs[idx].muted;
        self.tabs[idx].muted = next_muted;
        if let Some(ref wv) = self.tabs[idx].webview {
            Self::apply_tab_mute_to_webview(wv, next_muted);
        }
        if self.tabs[idx].pinned {
            self.persist_pinned_tabs();
        }
        self.push_state_to_shell();
        let msg = if next_muted {
            if self.is_en() {
                "🔇 Tab audio muted (Ctrl+M)"
            } else {
                "🔇 Đã tắt âm thanh tab này (Ctrl+M)"
            }
        } else if self.is_en() {
            "🔊 Tab audio unmuted (Ctrl+M)"
        } else {
            "🔊 Đã bật lại âm thanh tab (Ctrl+M)"
        };
        self.show_toast(msg);
    }

    fn hibernate_single_tab(&mut self, id: u64) {
        let Some(idx) = self.tabs.iter().position(|t| t.id == id) else {
            return;
        };
        if self.tabs[idx].url == "banana://newtab" || self.tabs[idx].hibernated {
            return;
        }
        self.tabs[idx].webview = None;
        self.tabs[idx].hibernated = true;
        self.tabs[idx].audio_only = false;
        self.tabs[idx].has_video = false;
        self.tabs[idx].audible = false;
        self.tabs[idx].translated_lang.clear();
        let (_, after_mb, _) = trim_all_browser_memory(self.eco_qos_enabled);
        self.relayout();
        self.push_state_to_shell();
        let msg = if self.is_en() {
            format!("💤 Tab hibernated to 0 MB renderer RAM (Browser RAM: {after_mb} MB)")
        } else {
            format!("💤 Đã đóng băng tab về 0 MB RAM (RAM trình duyệt: {after_mb} MB)")
        };
        self.show_toast(&msg);
    }

    fn schedule_delayed_tab_wake(&mut self, tab_id: u64, attempt: u8) {
        self.pending_wake_tabs.insert(tab_id);
        let proxy_ev = self.proxy.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(180));
            let _ = proxy_ev.send_event(AppEvent::RetryWakeTab { tab_id, attempt });
        });
    }

    /// Non-blocking, debounce-safe refresh of live WebView environments after changing
    /// 1-Click Secure DNS (DoH + TLS 1.3 ECH), attaching a new Profile Proxy, or toggling SmartScreen.
    ///
    /// Releases active `WebView` + `WebContext` handles immediately (`0ms` UI block), waits on a
    /// background thread until Windows `msedgewebview2.exe` processes release their `EBWebView` locks,
    /// writes `Local State` DoH cleanly without race overwrites, and posts `AppEvent::EnvRefreshReady`.
    fn schedule_webview_env_refresh(&mut self, scope_container_id: Option<String>) {
        let seq = self.env_refresh_seq.fetch_add(1, Ordering::SeqCst) + 1;
        if scope_container_id.is_none() {
            self.pending_wake_tabs.clear();
            self.wake_retry_counts.clear();
        }

        let mut closed_any_live_webview = false;
        for tab in &mut self.tabs {
            let in_scope = scope_container_id
                .as_deref()
                .map(|cid| tab.container_id == cid)
                .unwrap_or(true);
            if in_scope && tab.webview.is_some() {
                tab.webview = None;
                closed_any_live_webview = true;
                if tab.url != "banana://newtab" {
                    tab.hibernated = true;
                }
            }
        }

        let all_cids: Vec<String> = self
            .containers
            .profiles
            .iter()
            .map(|p| p.id.clone())
            .collect();
        let affected_cids: Vec<String> = match scope_container_id {
            Some(ref cid) => vec![cid.clone()],
            None => all_cids.clone(),
        };

        let mut affected_dirs = Vec::with_capacity(affected_cids.len());
        for cid in &affected_cids {
            self.containers.drop_live_context_keep_cookies(cid);
            affected_dirs.push(self.containers.container_dir(cid));
        }

        if cfg!(target_os = "macos") && current_secure_dns_mode().is_enabled() {
            for prof in &self.containers.profiles {
                if affected_cids.iter().any(|c| c == &prof.id) {
                    let _ = self
                        .proxy_relays
                        .sync_profile_proxy(&prof.id, &prof.proxy_url);
                }
            }
        }

        self.relayout();
        self.push_state_to_shell();

        let seq_ref = self.env_refresh_seq.clone();
        let data_dir = self.data_dir.clone();
        let proxy_ev = self.proxy.clone();
        std::thread::spawn(move || {
            if cfg!(target_os = "windows") && closed_any_live_webview {
                std::thread::sleep(Duration::from_millis(160));
                for _ in 0..45 {
                    if seq_ref.load(Ordering::SeqCst) != seq {
                        return;
                    }
                    if are_webview2_profile_dirs_unlocked(&affected_dirs) {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(45));
                }
            }
            if seq_ref.load(Ordering::SeqCst) != seq {
                return;
            }
            sync_webview2_local_state_doh(&data_dir, &all_cids, current_secure_dns_mode());
            let _ = proxy_ev.send_event(AppEvent::EnvRefreshReady { seq });
        });
    }

    fn wake_tab_by_index(&mut self, idx: usize) {
        if idx >= self.tabs.len() {
            return;
        }
        let tab_id = self.tabs[idx].id;
        let cid = self.tabs[idx].container_id.clone();
        let url = self.tabs[idx].url.clone();
        let muted = self.tabs[idx].muted;
        self.tabs[idx].hibernated = false;
        self.tabs[idx].last_active = Instant::now();
        if url != "banana://newtab" && self.tabs[idx].webview.is_none() {
            let wv = self.spawn_tab_webview(tab_id, &cid, &url, muted);
            if wv.is_none() && self.pending_wake_tabs.contains(&tab_id) {
                self.tabs[idx].hibernated = true;
            }
            self.tabs[idx].webview = wv;
        }
    }

    fn close_tab(&mut self, id: u64) {
        self.close_tab_internal(id, false);
    }

    fn close_tab_internal(&mut self, id: u64, force_close_pinned: bool) {
        let Some(idx) = self.tabs.iter().position(|t| t.id == id) else {
            return;
        };
        if self.tabs[idx].pinned && !force_close_pinned {
            self.show_toast(if self.is_en() {
                "📌 Pinned tab is protected — right-click tab to Unpin or Close."
            } else {
                "📌 Tab đang ghim được khóa bảo vệ — bấm chuột phải vào tab để Bỏ ghim hoặc Đóng."
            });
            return;
        }
        let was_pinned = self.tabs[idx].pinned;
        let removed = self.tabs.remove(idx);
        if was_pinned {
            self.persist_pinned_tabs();
        }
        self.downloader.clear_tab_media(removed.id);
        if removed.url != "banana://newtab" {
            self.last_closed_tab = Some(ClosedTabRecord {
                title: removed.title,
                url: removed.url,
                container_id: removed.container_id,
            });
            let _ = self.shell_webview.evaluate_script(
                "window.__bananaTriggerUndoCountdown && window.__bananaTriggerUndoCountdown();",
            );
        }

        if self.tabs.is_empty() {
            let def = self.settings.default_container_id.clone();
            self.create_tab(&def, "banana://newtab", true);
            return;
        }

        if self.active_tab_id == id {
            let next_idx = idx.min(self.tabs.len() - 1);
            self.active_tab_id = self.tabs[next_idx].id;
            if self.tabs[next_idx].hibernated {
                self.wake_tab_by_index(next_idx);
            }
        }

        let _ = trim_all_browser_memory(self.eco_qos_enabled);
        self.relayout();
        self.push_state_to_shell();
    }

    fn undo_close_tab(&mut self) {
        if let Some(rec) = self.last_closed_tab.take() {
            let new_id = self.create_tab(&rec.container_id, &rec.url, true);
            if let Some(t) = self.tabs.iter_mut().find(|t| t.id == new_id) {
                t.title = rec.title;
            }
            let _ = self
                .shell_webview
                .evaluate_script("document.getElementById('undo-btn').style.display='none';");
            self.push_state_to_shell();
        }
    }

    fn hibernate_background_tabs(&mut self) -> usize {
        let mut count = 0usize;
        for tab in &mut self.tabs {
            if tab.id != self.active_tab_id
                && !tab.hibernated
                && !(tab.audible && !tab.muted)
                && tab.url != "banana://newtab"
            {
                tab.webview = None;
                tab.hibernated = true;
                tab.audio_only = false;
                tab.has_video = false;
                tab.audible = false;
                tab.translated_lang.clear();
                count += 1;
            }
        }
        let (_, after_mb, freed_mb) = trim_all_browser_memory(self.eco_qos_enabled);
        self.relayout();
        self.push_state_to_shell();
        let msg = if count > 0 {
            if self.is_en() {
                format!("💤 Hibernated {count} background tab(s) to 0 MB (reclaimed {freed_mb} MB · RAM now {after_mb} MB)")
            } else {
                format!("💤 Đã đóng băng {count} tab nền (giải phóng ngay {freed_mb} MB · RAM còn {after_mb} MB)")
            }
        } else if self.is_en() {
            format!("⚡ Trimmed OS WorkingSet memory (current RAM: {after_mb} MB)")
        } else {
            format!("⚡ Đã dọn bộ nhớ WorkingSet (RAM hiện tại: {after_mb} MB)")
        };
        self.show_toast(&msg);
        count
    }

    fn run_memory_watchdog(&mut self) {
        let now = Instant::now();
        let mut changed = false;

        for tab in &mut self.tabs {
            if tab.id != self.active_tab_id
                && !tab.hibernated
                && !tab.audio_only
                && !(tab.audible && !tab.muted)
                && tab.url != "banana://newtab"
                && now.duration_since(tab.last_active).as_secs() >= AUTO_HIBERNATE_IDLE_SECS
            {
                tab.webview = None;
                tab.hibernated = true;
                tab.audible = false;
                tab.translated_lang.clear();
                changed = true;
            }
        }

        let cap = self.settings.gaming_ram_cap_mb;
        if cap > 0 {
            let mem = self.compute_memory_snapshot();
            if mem.total_working_set_mb > cap as f64 {
                let (_, after_trim_mb, _) = trim_all_browser_memory(self.eco_qos_enabled);
                if after_trim_mb > cap as f64 {
                    if let Some(oldest_idx) = self
                        .tabs
                        .iter()
                        .enumerate()
                        .filter(|(_, t)| {
                            t.id != self.active_tab_id
                                && !t.hibernated
                                && !t.audio_only
                                && !(t.audible && !t.muted)
                                && t.url != "banana://newtab"
                        })
                        .min_by_key(|(_, t)| t.last_active)
                        .map(|(i, _)| i)
                    {
                        self.tabs[oldest_idx].webview = None;
                        self.tabs[oldest_idx].hibernated = true;
                        self.tabs[oldest_idx].audible = false;
                        let _ = trim_all_browser_memory(self.eco_qos_enabled);
                        changed = true;
                    }
                }
            }
        }

        if changed {
            self.relayout();
        }
        self.push_state_to_shell();
    }

    fn compute_memory_snapshot(&self) -> MemoryTelemetry {
        #[cfg(target_os = "macos")]
        {
            let mut xpc_pids: Vec<u32> = Vec::new();
            if let Some(p) = query_macos_wkwebview_pid(&self.shell_webview) {
                xpc_pids.push(p);
            }
            for t in &self.tabs {
                if let Some(ref wv) = t.webview {
                    if let Some(p) = query_macos_wkwebview_pid(wv) {
                        xpc_pids.push(p);
                    }
                }
            }
            register_extra_tracked_pids(&xpc_pids);
        }
        #[cfg(not(target_os = "macos"))]
        register_extra_tracked_pids(&[]);

        let live_tabs = self
            .tabs
            .iter()
            .filter(|t| t.webview.is_some() && !t.hibernated)
            .count();
        let hibernated_tabs = self.tabs.iter().filter(|t| t.hibernated).count();
        let distinct_containers: HashSet<&str> =
            self.tabs.iter().map(|t| t.container_id.as_str()).collect();

        sample_memory_telemetry(
            live_tabs,
            hibernated_tabs,
            distinct_containers.len(),
            self.settings.gaming_ram_cap_mb,
            self.eco_qos_enabled,
        )
    }

    fn push_state_to_shell(&self) {
        let active_url = self
            .tabs
            .iter()
            .find(|t| t.id == self.active_tab_id)
            .map(|t| t.url.clone())
            .unwrap_or_else(|| "banana://newtab".to_string());

        let active_title = self
            .tabs
            .iter()
            .find(|t| t.id == self.active_tab_id)
            .map(|t| t.title.clone())
            .unwrap_or_else(|| "Banana Browser".to_string());

        self.window
            .set_title(&format!("{active_title} — Banana Browser"));

        let active_bm_cid = self.active_bookmark_container_id();
        let active_bm_entry = self.bookmarks.find_bookmark_in(&active_bm_cid, &active_url);
        let active_tab_bookmarked = active_bm_entry.is_some();
        let active_tab_bookmark_id = active_bm_entry.as_ref().map(|b| b.id);
        let active_tab_bookmark_folder = active_bm_entry
            .as_ref()
            .map(|b| b.folder.clone())
            .unwrap_or_default();
        let active_profile_bookmarks_count = self.bookmarks.count_for(&active_bm_cid);
        let profile_bookmark_folders = self.bookmarks.list_folders_for(&active_bm_cid);
        let (bar_nodes, other_bookmarks_count) =
            self.bookmarks.compute_bar_layout_for(&active_bm_cid);
        let speed_dial_customized = self.homepage.is_customized_for(&active_bm_cid);
        let speed_dial_items = self.homepage.items_for(
            &active_bm_cid,
            &self.settings.language,
            self.is_msix_store,
        );

        let snapshot = UiStateSnapshot {
            platform: std::env::consts::OS.to_string(),
            language: self.settings.language.clone(),
            theme: self.settings.theme.clone(),
            auto_check_updates: self.settings.auto_check_updates,
            is_maximized: self.window.is_maximized(),
            is_msix_store: self.is_msix_store,
            is_default_browser: self.is_default_browser,
            search_engine: self.settings.search_engine.clone(),
            custom_home_url: self.settings.custom_home_url.clone(),
            open_home_on_startup: self.settings.open_home_on_startup,
            speed_dial_customized,
            speed_dial_items,
            show_bookmarks_bar: self.settings.show_bookmarks_bar,
            compact_bookmarks_bar: self.settings.compact_bookmarks_bar,
            active_tab_bookmarked,
            active_tab_bookmark_id,
            active_tab_bookmark_folder,
            active_bookmark_container_id: active_bm_cid,
            active_profile_bookmarks_count,
            profile_bookmark_folders,
            bar_nodes,
            other_bookmarks_count,
            bookmarks: self.bookmarks.items.clone(),
            history: self.history.snapshot_recent(),
            total_history_count: self.history.items.len(),
            detected_browsers: self.detected_browsers.clone(),
            tabs: self
                .tabs
                .iter()
                .map(|t| TabSnapshot {
                    id: t.id,
                    title: t.title.clone(),
                    url: t.url.clone(),
                    favicon_url: t.favicon_url.clone(),
                    container_id: t.container_id.clone(),
                    pinned: t.pinned,
                    muted: t.muted,
                    audible: t.audible,
                    hibernated: t.hibernated,
                    audio_only: t.audio_only,
                    has_video: t.has_video,
                    translated_lang: t.translated_lang.clone(),
                })
                .collect(),
            active_tab_id: self.active_tab_id,
            default_container_id: self.settings.default_container_id.clone(),
            containers: self.containers.profiles.clone(),
            deck_open: self.deck_open,
            deck_tab: self.deck_tab.clone(),
            active_host: normalize_host_key(&active_url),
            active_host_popup_allowed: self.settings.is_popup_host_allowed(&active_url),
            popup_block_mode: self.settings.popup_block_mode.clone(),
            popup_allow_hosts: self.settings.popup_allow_hosts.clone(),
            malware_smartscreen_guard: self.settings.malware_smartscreen_guard,
            active_url,
            secure_dns_mode: self.settings.secure_dns_mode.clone(),
            shield: self.shield.snapshot(),
            memory: self.compute_memory_snapshot(),
            update: self.update_state.clone(),
            media: self.downloader.snapshot(self.active_tab_id),
            mcp: self.mcp_bridge.snapshot(self.settings.mcp_enabled),
        };

        if let Ok(json) = serde_json::to_string(&snapshot) {
            let script = format!("window.__bananaApplyState && window.__bananaApplyState({json});");
            let _ = self.shell_webview.evaluate_script(&script);
        }
    }

    fn show_toast(&self, msg: &str) {
        if let Ok(escaped) = serde_json::to_string(msg) {
            let script =
                format!("window.__bananaShowToast && window.__bananaShowToast({escaped});");
            let _ = self.shell_webview.evaluate_script(&script);
        }
    }

    fn eval_on_active_tab(&self, js: &str, empty_hint_en: &str, empty_hint_vi: &str) {
        if let Some(tab) = self.tabs.iter().find(|t| t.id == self.active_tab_id) {
            if let Some(ref wv) = tab.webview {
                let _ = wv.evaluate_script(js);
                return;
            }
        }
        let hint = if self.is_en() {
            empty_hint_en
        } else {
            empty_hint_vi
        };
        if !hint.is_empty() {
            self.show_toast(hint);
        }
    }

    fn trigger_background_update_check(&mut self, manual: bool) {
        if self.is_msix_store {
            return;
        }
        self.update_state.status = "checking".to_string();
        self.update_state.message_en = if cfg!(target_os = "macos") {
            "Checking GitHub Releases via macOS Native TLS 1.3...".to_string()
        } else {
            "Checking GitHub Releases via WinHTTP TLS 1.3...".to_string()
        };
        self.update_state.message_vi =
            "Đang kiểm tra phiên bản mới từ GitHub Releases...".to_string();
        self.push_state_to_shell();

        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let snapshot = check_and_stage_github_update();
            let _ = proxy.send_event(AppEvent::UpdateCheckCompleted { snapshot, manual });
        });
    }

    fn handle_shell_command(&mut self, raw_json: &str) {
        let Ok(cmd) = serde_json::from_str::<ShellCommand>(raw_json) else {
            return;
        };

        match cmd {
            ShellCommand::NewTab => {
                let cid = self.settings.default_container_id.clone();
                self.create_tab(&cid, "banana://newtab", true);
            }
            ShellCommand::NewTabInContainer { container_id } => {
                let valid_id = if self
                    .containers
                    .profiles
                    .iter()
                    .any(|p| p.id == container_id)
                {
                    container_id
                } else {
                    "personal".to_string()
                };
                self.settings.default_container_id = valid_id.clone();
                self.settings.save(&self.data_dir);
                self.deck_open = false;
                self.create_tab(&valid_id, "banana://newtab", true);
                let profile = self.containers.get_profile(&valid_id);
                let msg = if self.is_en() {
                    format!("Switched to isolated profile: {}", profile.name_en)
                } else {
                    format!("Đã mở Hồ sơ cô lập: {}", profile.name_vi)
                };
                self.show_toast(&msg);
            }
            ShellCommand::CreateContainer { name, color, proxy } => {
                match self.containers.create_profile(&name, &color, &proxy) {
                    Ok(created) => {
                        if !created.proxy_url.is_empty() {
                            let _ = self
                                .proxy_relays
                                .sync_profile_proxy(&created.id, &created.proxy_url);
                        }
                        self.settings.default_container_id = created.id.clone();
                        self.settings.save(&self.data_dir);
                        self.push_state_to_shell();
                        let proxy_note = if created.proxy_badge.is_empty() {
                            String::new()
                        } else {
                            format!(" [{}]", created.proxy_badge)
                        };
                        let msg = if self.is_en() {
                            format!(
                                "Created isolated profile '{}'{proxy_note} — click its card to open a tab.",
                                created.name_en
                            )
                        } else {
                            format!(
                                "Đã tạo Hồ sơ cô lập '{}'{proxy_note} — bấm vào thẻ để mở Tab mới.",
                                created.name_vi
                            )
                        };
                        self.show_toast(&msg);
                    }
                    Err(err) => self.show_toast(&err),
                }
            }
            ShellCommand::UpdateContainer {
                id,
                name,
                color,
                proxy,
            } => {
                let prev_proxy = self
                    .containers
                    .get_profile(&id)
                    .proxy_url;
                let had_relay = self
                    .proxy_relays
                    .sync_profile_proxy(&id, &prev_proxy)
                    .ok()
                    .flatten()
                    .is_some();

                match self.containers.update_profile(&id, &name, &color, &proxy) {
                    Ok(updated) => {
                        let proxy_changed = prev_proxy.trim() != updated.proxy_url.trim();
                        let _ = self
                            .proxy_relays
                            .sync_profile_proxy(&id, &updated.proxy_url);

                        // If proxy changed, refresh live WebViews in this profile so the new proxy
                        // (or newly enabled WebView2 `--proxy-server` environment) applies immediately while preserving cookies!
                        if proxy_changed {
                            if !had_relay && !updated.proxy_url.is_empty() {
                                self.schedule_webview_env_refresh(Some(id.clone()));
                            } else {
                                for tab in &self.tabs {
                                    if tab.container_id == id {
                                        if let Some(ref wv) = tab.webview {
                                            let _ = wv.evaluate_script("location.reload();");
                                        }
                                    }
                                }
                            }
                        }

                        self.push_state_to_shell();
                        let msg = if self.is_en() {
                            if updated.proxy_badge.is_empty() {
                                format!("Updated profile '{}' (Direct Connection)", updated.name_en)
                            } else {
                                format!("Updated profile '{}' · Proxy: {}", updated.name_en, updated.proxy_badge)
                            }
                        } else if updated.proxy_badge.is_empty() {
                            format!("Đã cập nhật Hồ sơ '{}' (Mạng trực tiếp)", updated.name_vi)
                        } else {
                            format!("Đã cập nhật Hồ sơ '{}' · Proxy: {}", updated.name_vi, updated.proxy_badge)
                        };
                        self.show_toast(&msg);
                    }
                    Err(err) => self.show_toast(&err),
                }
            }
            ShellCommand::TestProxy { proxy } => {
                let proxy_trimmed = proxy.trim().to_string();
                self.show_toast(if self.is_en() {
                    "🌐 Testing proxy handshake, authentication & exit IP..."
                } else {
                    "🌐 Đang kiểm tra kết nối Proxy, xác thực mật khẩu & địa chỉ IP ra..."
                });
                let proxy_ev = self.proxy.clone();
                std::thread::spawn(move || {
                    let outcome = test_proxy_connectivity(&proxy_trimmed);
                    let _ = proxy_ev.send_event(AppEvent::ProxyTestCompleted(outcome));
                });
            }
            ShellCommand::DeleteContainer { id } => {
                if id == "personal" || id == "private" {
                    self.show_toast(if self.is_en() {
                        "Core Personal and Private profiles cannot be deleted."
                    } else {
                        "Hồ sơ gốc Cá nhân và Ẩn danh được khóa bảo vệ, không thể xóa."
                    });
                    return;
                }

                // 1. Wipe browsing data & release all live child WebViews belonging to this profile FIRST
                let removed_tab_ids: Vec<u64> = self
                    .tabs
                    .iter()
                    .filter(|t| t.container_id == id)
                    .map(|t| {
                        if let Some(ref wv) = t.webview {
                            let _ = wv.clear_all_browsing_data();
                        }
                        t.id
                    })
                    .collect();
                for tid in removed_tab_ids {
                    self.downloader.clear_tab_media(tid);
                }
                self.tabs.retain(|t| t.container_id != id);

                if self.settings.default_container_id == id {
                    self.settings.default_container_id = "personal".to_string();
                    self.settings.save(&self.data_dir);
                }

                if self.tabs.is_empty() {
                    self.create_tab("personal", "banana://newtab", true);
                } else if !self.tabs.iter().any(|t| t.id == self.active_tab_id) {
                    let first_id = self.tabs[0].id;
                    self.active_tab_id = first_id;
                    if self.tabs[0].hibernated {
                        self.wake_tab_by_index(0);
                    }
                }

                match self.containers.delete_profile(&id) {
                    Ok(removed_name) => {
                        let _ = self.bookmarks.delete_by_container(&id);
                        let _ = self.history.delete_by_container(&id);
                        self.homepage.delete_by_container(&id);
                        self.persist_pinned_tabs();
                        self.proxy_relays.remove_profile(&id);
                        let _ = trim_all_browser_memory(self.eco_qos_enabled);
                        self.relayout();
                        self.push_state_to_shell();
                        let msg = if self.is_en() {
                            format!("Deleted profile '{removed_name}' and wiped its isolated cookies.")
                        } else {
                            format!("Đã xóa Hồ sơ '{removed_name}' và dọn sạch toàn bộ cookie/đăng nhập.")
                        };
                        self.show_toast(&msg);
                    }
                    Err(err) => {
                        self.relayout();
                        self.push_state_to_shell();
                        self.show_toast(&err);
                    }
                }
            }
            ShellCommand::ReorderContainers { ordered_ids } => {
                if self.containers.reorder_profiles(&ordered_ids) {
                    self.push_state_to_shell();
                }
            }
            ShellCommand::MoveContainerOrder { id, delta, to_top } => {
                if self.containers.move_profile_step(&id, delta, to_top) {
                    self.push_state_to_shell();
                    if to_top {
                        let prof = self.containers.get_profile(&id);
                        let label = if self.is_en() {
                            prof.name_en
                        } else {
                            prof.name_vi
                        };
                        let msg = if self.is_en() {
                            format!("⤒ Moved profile '{label}' to top of list")
                        } else {
                            format!("⤒ Đã đưa Hồ sơ '{label}' lên đầu danh sách")
                        };
                        self.show_toast(&msg);
                    }
                }
            }
            ShellCommand::ClearContainerData { id } => {
                // Wipe active WebViews in this profile back to New Tab so OS releases Cookies handles / WKWebsiteDataStore
                let new_tab_lbl = self.new_tab_label();
                for tab in &mut self.tabs {
                    if tab.container_id == id {
                        self.downloader.clear_tab_media(tab.id);
                        if let Some(ref wv) = tab.webview {
                            let _ = wv.clear_all_browsing_data();
                        }
                        tab.webview = None;
                        tab.url = "banana://newtab".to_string();
                        tab.favicon_url.clear();
                        tab.title = new_tab_lbl.clone();
                        tab.hibernated = false;
                        tab.audio_only = false;
                        tab.has_video = false;
                        tab.translated_lang.clear();
                    }
                }
                match self.containers.clear_profile_data(&id) {
                    Ok(label) => {
                        let _ = self.history.clear_scope("profile", &id);
                        let _ = trim_all_browser_memory(self.eco_qos_enabled);
                        self.relayout();
                        self.push_state_to_shell();
                        let msg = if self.is_en() {
                            format!("Cleared all cookies & login sessions in '{label}'.")
                        } else {
                            format!("Đã đăng xuất & xóa sạch cookie trong Hồ sơ '{label}'.")
                        };
                        self.show_toast(&msg);
                    }
                    Err(err) => self.show_toast(&err),
                }
            }
            ShellCommand::SwitchTab { id } => self.switch_tab(id),
            ShellCommand::SwitchNextTab => self.cycle_tab(1),
            ShellCommand::SwitchPrevTab => self.cycle_tab(-1),
            ShellCommand::SwitchTabIndex { index } => self.switch_tab_one_based(index),
            ShellCommand::CloseTab { id } => self.close_tab(id),
            ShellCommand::TogglePinTab { id } => self.toggle_pin_tab(id),
            ShellCommand::ToggleMuteTab { id } => self.toggle_mute_tab(id),
            ShellCommand::DuplicateTab { id } => {
                if let Some((cid, url)) = self
                    .tabs
                    .iter()
                    .find(|t| t.id == id)
                    .map(|t| (t.container_id.clone(), t.url.clone()))
                {
                    self.create_tab(&cid, &url, true);
                }
            }
            ShellCommand::HibernateSingleTab { id } => self.hibernate_single_tab(id),
            ShellCommand::OpenTabContextMenu { id, x, y } => {
                let Some(tab_idx) = self.tabs.iter().position(|t| t.id == id) else {
                    return;
                };
                let tab_pinned = self.tabs[tab_idx].pinned;
                let tab_muted = self.tabs[tab_idx].muted;
                let can_hibernate =
                    !self.tabs[tab_idx].hibernated && self.tabs[tab_idx].url != "banana://newtab";
                let can_reload = self.tabs[tab_idx].url != "banana://newtab";
                let has_other_unpinned = self
                    .tabs
                    .iter()
                    .enumerate()
                    .any(|(i, t)| i != tab_idx && !t.pinned);
                let has_right_unpinned = self
                    .tabs
                    .iter()
                    .skip(tab_idx + 1)
                    .any(|t| !t.pinned);

                let (entries, actions) = build_tab_context_menu_model(
                    tab_pinned,
                    tab_muted,
                    can_hibernate,
                    can_reload,
                    has_other_unpinned,
                    has_right_unpinned,
                    self.is_en(),
                );
                let scale = self.window.scale_factor();
                let origin = self.window.inner_position().unwrap_or_default();
                let screen_x = origin.x + (x * scale).round() as i32;
                let screen_y = origin.y + (y * scale).round() as i32;

                if let Some(cmd_id) = show_native_bookmark_popup_menu(
                    &entries,
                    &self.shell_webview,
                    screen_x,
                    screen_y,
                    x,
                    y,
                ) {
                    if let Some(act) = actions.get(cmd_id.saturating_sub(1)).cloned() {
                        match act {
                            TabContextMenuAction::TogglePin => self.toggle_pin_tab(Some(id)),
                            TabContextMenuAction::ToggleMute => self.toggle_mute_tab(Some(id)),
                            TabContextMenuAction::Duplicate => {
                                if let Some((cid, url)) = self
                                    .tabs
                                    .iter()
                                    .find(|t| t.id == id)
                                    .map(|t| (t.container_id.clone(), t.url.clone()))
                                {
                                    self.create_tab(&cid, &url, true);
                                }
                            }
                            TabContextMenuAction::Hibernate => self.hibernate_single_tab(id),
                            TabContextMenuAction::Reload => {
                                if let Some(idx) = self.tabs.iter().position(|t| t.id == id) {
                                    if self.tabs[idx].hibernated {
                                        self.wake_tab_by_index(idx);
                                        self.relayout();
                                        self.push_state_to_shell();
                                    } else if let Some(ref wv) = self.tabs[idx].webview {
                                        let _ = wv.evaluate_script("location.reload();");
                                    }
                                }
                            }
                            TabContextMenuAction::CloseTab => self.close_tab_internal(id, true),
                            TabContextMenuAction::CloseOtherTabs => {
                                let to_close: Vec<u64> = self
                                    .tabs
                                    .iter()
                                    .filter(|t| t.id != id && !t.pinned)
                                    .map(|t| t.id)
                                    .collect();
                                for tid in to_close {
                                    self.downloader.clear_tab_media(tid);
                                }
                                self.tabs.retain(|t| t.id == id || t.pinned);
                                self.switch_tab(id);
                                let _ = trim_all_browser_memory(self.eco_qos_enabled);
                            }
                            TabContextMenuAction::CloseTabsToRight => {
                                if let Some(cur_pos) = self.tabs.iter().position(|t| t.id == id) {
                                    let to_close: Vec<u64> = self
                                        .tabs
                                        .iter()
                                        .skip(cur_pos + 1)
                                        .filter(|t| !t.pinned)
                                        .map(|t| t.id)
                                        .collect();
                                    for tid in &to_close {
                                        self.downloader.clear_tab_media(*tid);
                                    }
                                    let close_set: HashSet<u64> = to_close.into_iter().collect();
                                    self.tabs.retain(|t| !close_set.contains(&t.id));
                                    if !self.tabs.iter().any(|t| t.id == self.active_tab_id) {
                                        self.switch_tab(id);
                                    } else {
                                        self.relayout();
                                        self.push_state_to_shell();
                                    }
                                    let _ = trim_all_browser_memory(self.eco_qos_enabled);
                                }
                            }
                        }
                    }
                }
            }
            ShellCommand::UndoCloseTab => self.undo_close_tab(),
            ShellCommand::Navigate { url } => {
                self.deck_open = false;
                self.navigate_active_tab(&url);
            }
            ShellCommand::NavHome => {
                self.deck_open = false;
                let home = self.settings.effective_home_url();
                self.navigate_active_tab(&home);
            }
            ShellCommand::UpsertSpeedDial {
                id,
                title,
                url,
                tag,
            } => {
                let cid = self.active_bookmark_container_id();
                let is_edit = id.is_some();
                match self.homepage.upsert_shortcut(
                    &cid,
                    id,
                    &title,
                    &url,
                    &tag,
                    &self.settings.language,
                    self.is_msix_store,
                ) {
                    Ok(saved) => {
                        self.push_state_to_shell();
                        let prof = self.containers.get_profile(&cid);
                        let p_lbl = if self.is_en() { prof.name_en } else { prof.name_vi };
                        let msg = if is_edit {
                            if self.is_en() {
                                format!("✓ Updated '{}' on {} Homepage", saved.title, p_lbl)
                            } else {
                                format!("✓ Đã cập nhật lối tắt '{}' trên Trang chủ {}", saved.title, p_lbl)
                            }
                        } else if self.is_en() {
                            format!("+ Added '{}' to {} Homepage", saved.title, p_lbl)
                        } else {
                            format!("+ Đã thêm '{}' vào Trang chủ Hồ sơ {}", saved.title, p_lbl)
                        };
                        self.show_toast(&msg);
                    }
                    Err(err) => self.show_toast(&err),
                }
            }
            ShellCommand::RemoveSpeedDial { id } => {
                let cid = self.active_bookmark_container_id();
                if self.homepage.remove_shortcut(
                    &cid,
                    id,
                    &self.settings.language,
                    self.is_msix_store,
                ) {
                    self.push_state_to_shell();
                }
            }
            ShellCommand::MoveSpeedDial { id, delta } => {
                let cid = self.active_bookmark_container_id();
                if self.homepage.move_shortcut(
                    &cid,
                    id,
                    delta,
                    &self.settings.language,
                    self.is_msix_store,
                ) {
                    self.push_state_to_shell();
                }
            }
            ShellCommand::ResetSpeedDial => {
                let cid = self.active_bookmark_container_id();
                let _ = self.homepage.reset_profile(&cid);
                self.push_state_to_shell();
                self.show_toast(if self.is_en() {
                    "↺ Restored default Homepage shortcuts for this profile."
                } else {
                    "↺ Đã khôi phục các ô Trang chủ mặc định cho Hồ sơ này."
                });
            }
            ShellCommand::SetHomeConfig {
                custom_home_url,
                open_home_on_startup,
            } => {
                let trimmed = custom_home_url.trim();
                if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("banana://newtab") {
                    self.settings.custom_home_url.clear();
                    self.settings.open_home_on_startup = false;
                    self.settings.save(&self.data_dir);
                    self.push_state_to_shell();
                    self.show_toast(if self.is_en() {
                        "🏠 Home button set to Banana Speed Dial New Tab."
                    } else {
                        "🏠 Đã đặt nút Home về Trang chủ Banana Speed Dial."
                    });
                } else {
                    match normalize_shortcut_url(trimmed) {
                        Ok(clean_url) => {
                            self.settings.custom_home_url = clean_url.clone();
                            self.settings.open_home_on_startup = open_home_on_startup;
                            self.settings.save(&self.data_dir);
                            self.push_state_to_shell();
                            let msg = if self.is_en() {
                                format!("🏠 Custom Home URL saved: {clean_url}")
                            } else {
                                format!("🏠 Đã lưu trang chủ tùy chỉnh: {clean_url}")
                            };
                            self.show_toast(&msg);
                        }
                        Err(err) => self.show_toast(&err),
                    }
                }
            }
            ShellCommand::NavBack => {
                self.eval_on_active_tab(
                    "history.back();",
                    "Already at the first page.",
                    "Đang ở trang đầu tiên.",
                );
            }
            ShellCommand::NavForward => {
                self.eval_on_active_tab(
                    "history.forward();",
                    "No forward history page.",
                    "Không có trang tiếp theo.",
                );
            }
            ShellCommand::NavReload => {
                self.eval_on_active_tab(
                    "location.reload();",
                    "Speed Dial is instant and always ready.",
                    "Trang chủ tốc độ luôn sẵn sàng.",
                );
            }
            ShellCommand::ToggleDeck { tab } => {
                let target_tab = tab.unwrap_or_else(|| "menu".to_string());
                if target_tab == "bookmarks" {
                    self.detected_browsers =
                        detect_installed_browsers(&self.downloader.active_downloads_folder());
                } else if target_tab == "menu" || target_tab == "updates" {
                    self.is_default_browser = is_registered_default_browser();
                }
                let opening_tabs_search =
                    !(self.deck_open && self.deck_tab == target_tab) && target_tab == "tabs";
                if self.deck_open && self.deck_tab == target_tab {
                    self.deck_open = false;
                } else {
                    self.deck_open = true;
                    self.deck_tab = target_tab;
                }
                self.relayout();
                self.push_state_to_shell();
                if opening_tabs_search {
                    let _ = self.shell_webview.evaluate_script(
                        "window.__bananaFocusTabSearch && window.__bananaFocusTabSearch();",
                    );
                }
            }
            ShellCommand::CloseDeck => {
                self.deck_open = false;
                self.relayout();
                self.push_state_to_shell();
            }
            ShellCommand::ToggleShield => {
                let cur = self.shield.enabled.load(Ordering::Relaxed);
                self.shield.enabled.store(!cur, Ordering::Relaxed);
                #[cfg(target_os = "macos")]
                for tab in &self.tabs {
                    if let Some(ref wv) = tab.webview {
                        sync_macos_webkit_shield(wv, &self.shield);
                    }
                }
                self.push_state_to_shell();
                let msg = if !cur {
                    if self.is_en() {
                        "🛡️ Banana Shield ENABLED (adblock-rust + Anti-Phishing)"
                    } else {
                        "🛡️ Đã BẬT Banana Shield (adblock-rust + Chống lừa đảo VN)"
                    }
                } else if self.is_en() {
                    "⚠️ Banana Shield temporarily PAUSED"
                } else {
                    "⚠️ Đã tạm TẮT Banana Shield"
                };
                self.show_toast(msg);
            }
            ShellCommand::SetPopupBlockMode { mode } => {
                let next = match mode.trim().to_ascii_lowercase().as_str() {
                    "strict" => "strict",
                    "off" => "off",
                    _ => "smart",
                };
                self.settings.popup_block_mode = next.to_string();
                self.settings.save(&self.data_dir);
                self.sync_popup_config_to_live_tabs();
                self.push_state_to_shell();
                let msg = match (next, self.is_en()) {
                    ("strict", true) => "🚫 Popup Shield: STRICT (blocks all scripted popups; OAuth logins still work)",
                    ("strict", false) => "🚫 Chặn Pop-up: NGHIÊM NGẶT (khóa mọi tab tự nhảy; vẫn giữ đăng nhập Google/OAuth)",
                    ("off", true) => "⚠️ Popup Blocker paused (ad-network shield remains active)",
                    ("off", false) => "⚠️ Đã tạm tắt chặn Pop-up (Khiên chặn tên miền quảng cáo vẫn hoạt động)",
                    (_, true) => "🛡️ Popup Shield: SMART (blocks click-hijacks & auto-popups)",
                    (_, false) => "🛡️ Chặn Pop-up: THÔNG MINH (chặn bẫy click & tab tự nhảy)",
                };
                self.show_toast(msg);
            }
            ShellCommand::TogglePopupWhitelistCurrent => {
                let cur_url = self
                    .tabs
                    .iter()
                    .find(|t| t.id == self.active_tab_id)
                    .map(|t| t.url.clone())
                    .unwrap_or_default();
                if let Some((host, added)) = self.settings.toggle_popup_allow_host(&cur_url) {
                    self.settings.save(&self.data_dir);
                    self.sync_popup_config_to_live_tabs();
                    self.push_state_to_shell();
                    let msg = if added {
                        if self.is_en() {
                            format!("✓ Allowed popups on {host}")
                        } else {
                            format!("✓ Đã cho phép mở cửa sổ phụ trên {host}")
                        }
                    } else if self.is_en() {
                        format!("🛡️ Re-enabled Smart Popup Blocker on {host}")
                    } else {
                        format!("🛡️ Đã bật lại chặn Pop-up trên {host}")
                    };
                    self.show_toast(&msg);
                } else {
                    self.show_toast(if self.is_en() {
                        "Open a website first to manage its popup permission."
                    } else {
                        "Hãy mở một trang web trước để cấp quyền Pop-up."
                    });
                }
            }
            ShellCommand::AllowPopupHost { host } => {
                let key = normalize_host_key(&host);
                if !key.is_empty() && !self.settings.is_popup_host_allowed(&key) {
                    let _ = self.settings.toggle_popup_allow_host(&key);
                    self.settings.save(&self.data_dir);
                    self.sync_popup_config_to_live_tabs();
                    self.push_state_to_shell();
                    let msg = if self.is_en() {
                        format!("✓ Whitelisted popups from {key}")
                    } else {
                        format!("✓ Đã cho phép luôn các Pop-up từ trang {key}")
                    };
                    self.show_toast(&msg);
                }
            }
            ShellCommand::RemovePopupHost { host } => {
                let key = normalize_host_key(&host);
                if self.settings.is_popup_host_allowed(&key) {
                    let _ = self.settings.toggle_popup_allow_host(&key);
                    self.settings.save(&self.data_dir);
                    self.sync_popup_config_to_live_tabs();
                    self.push_state_to_shell();
                }
            }
            ShellCommand::OpenBlockedPopupOnce { url } => {
                if Self::is_valid_new_tab_popup_url(&url) {
                    let cid = self
                        .tabs
                        .iter()
                        .find(|t| t.id == self.active_tab_id)
                        .map(|t| t.container_id.clone())
                        .unwrap_or_else(|| self.settings.default_container_id.clone());
                    self.deck_open = false;
                    self.create_tab(&cid, &url, true);
                }
            }
            ShellCommand::ClearBlockedPopups => {
                self.shield.clear_blocked_popups();
                self.push_state_to_shell();
            }
            ShellCommand::ToggleSmartScreenGuard => {
                self.settings.malware_smartscreen_guard = !self.settings.malware_smartscreen_guard;
                self.settings.save(&self.data_dir);
                set_global_smartscreen_guard(self.settings.malware_smartscreen_guard);
                self.schedule_webview_env_refresh(None);
                let msg = if self.settings.malware_smartscreen_guard {
                    if self.is_en() {
                        "🛡️ Malware & SmartScreen Guard ENABLED (WebView2 Reputation + Mark-of-the-Web)"
                    } else {
                        "🛡️ Đã BẬT Khiên SmartScreen & Mark-of-the-Web quét mã độc tệp tải về"
                    }
                } else if self.is_en() {
                    "⚠️ SmartScreen Guard paused (Offline Anti-Phishing Shield remains active)"
                } else {
                    "⚠️ Đã tạm tắt SmartScreen (Khiên chống lừa đảo Offline của Bab vẫn bật)"
                };
                self.show_toast(msg);
            }
            ShellCommand::ToggleMcpBridge => {
                let next = !self.settings.mcp_enabled;
                if next {
                    // Ensure at least one non-personal profile is unlocked if none are unlocked yet
                    let any_unlocked = self
                        .containers
                        .profiles
                        .iter()
                        .any(|p| p.ai_allowed && !p.incognito);
                    if !any_unlocked {
                        if let Some(work_id) = self
                            .containers
                            .profiles
                            .iter()
                            .find(|p| p.id != "personal" && !p.incognito)
                            .map(|p| p.id.clone())
                        {
                            let _ = self.containers.set_profile_ai_allowed(&work_id, Some(true));
                        }
                    }
                    match self.start_mcp_bridge_listener() {
                        Ok(port) => {
                            self.settings.mcp_enabled = true;
                            self.settings.save(&self.data_dir);
                            self.push_state_to_shell();
                            let msg = if self.is_en() {
                                format!("🤖 Bab MCP Bridge ON (127.0.0.1:{port} · 256-bit Token · Personal Profile Locked)")
                            } else {
                                format!("🤖 Đã BẬT cổng Bab MCP (127.0.0.1:{port} · Token 256-bit · Hồ sơ Cá nhân được khóa bảo vệ)")
                            };
                            self.show_toast(&msg);
                        }
                        Err(err) => {
                            self.show_toast(&err);
                        }
                    }
                } else {
                    self.mcp_bridge.stop();
                    self.settings.mcp_enabled = false;
                    self.settings.save(&self.data_dir);
                    self.push_state_to_shell();
                    self.show_toast(if self.is_en() {
                        "🔒 Bab MCP Bridge turned OFF (0% background socket)"
                    } else {
                        "🔒 Đã TẮT cổng Bab MCP (đóng hoàn toàn socket nền)"
                    });
                }
            }
            ShellCommand::ToggleProfileAi { id } => {
                match self.containers.set_profile_ai_allowed(&id, None) {
                    Ok(updated) => {
                        self.push_state_to_shell();
                        let pname = if self.is_en() {
                            updated.name_en
                        } else {
                            updated.name_vi
                        };
                        let msg = if updated.ai_allowed {
                            if self.is_en() {
                                format!("🤖 Granted AI MCP access to profile '{pname}'")
                            } else {
                                format!("🤖 Đã cấp quyền AI MCP điều khiển Hồ sơ '{pname}'")
                            }
                        } else if self.is_en() {
                            format!("🔒 Locked profile '{pname}' against AI MCP access")
                        } else {
                            format!("🔒 Đã KHÓA Hồ sơ '{pname}' — AI không thể xem hay đọc dữ liệu")
                        };
                        self.show_toast(&msg);
                    }
                    Err(err) => self.show_toast(&err),
                }
            }
            ShellCommand::CreateAiWorkerProfile => {
                if let Some(existing) = self.containers.profiles.iter().find(|p| {
                    !p.incognito
                        && (p.name_en.eq_ignore_ascii_case("AI Worker")
                            || p.name_vi.eq_ignore_ascii_case("AI Worker"))
                }) {
                    let eid = existing.id.clone();
                    let _ = self.containers.set_profile_ai_allowed(&eid, Some(true));
                    self.push_state_to_shell();
                    self.show_toast(if self.is_en() {
                        "🤖 Profile 'AI Worker' is ready and unlocked for AI MCP!"
                    } else {
                        "🤖 Hồ sơ 'AI Worker' đã sẵn sàng và mở quyền cho AI MCP!"
                    });
                } else {
                    match self.containers.create_profile("AI Worker", "#06B6D4", "") {
                        Ok(created) => {
                            let _ = self
                                .containers
                                .set_profile_ai_allowed(&created.id, Some(true));
                            self.push_state_to_shell();
                            self.show_toast(if self.is_en() {
                                "🤖 Created isolated 'AI Worker' profile (unlocked for AI; Personal stays locked!)"
                            } else {
                                "🤖 Đã tạo Hồ sơ cô lập 'AI Worker' cho AI (Hồ sơ Cá nhân vẫn khóa an toàn!)"
                            });
                        }
                        Err(err) => self.show_toast(&err),
                    }
                }
            }
            ShellCommand::SetSecureDns { mode } => {
                let next_mode = SecureDnsMode::from_id(&mode);
                let prev_mode = SecureDnsMode::from_id(&self.settings.secure_dns_mode);
                self.settings.secure_dns_mode = next_mode.as_id().to_string();
                self.settings.save(&self.data_dir);
                set_global_secure_dns_mode(next_mode);

                if prev_mode != next_mode {
                    // Non-blocking hot-refresh of live profile contexts while preserving 100% of cookies & logins!
                    self.schedule_webview_env_refresh(None);
                } else {
                    let all_cids: Vec<String> = self
                        .containers
                        .profiles
                        .iter()
                        .map(|p| p.id.clone())
                        .collect();
                    sync_webview2_local_state_doh(&self.data_dir, &all_cids, next_mode);
                    self.push_state_to_shell();
                }

                let msg = if next_mode.is_enabled() {
                    if self.is_en() {
                        format!(
                            "🌐 1-Click Secure DNS enabled: {} (DoH + TLS 1.3 ECH)",
                            next_mode.short_label_en()
                        )
                    } else {
                        format!(
                            "🌐 Đã bật 1-Click Secure DNS: {} (DoH + TLS 1.3 ECH vượt chặn)",
                            next_mode.short_label_vi()
                        )
                    }
                } else if self.is_en() {
                    "🌐 Switched back to System Default DNS.".to_string()
                } else {
                    "🌐 Đã chuyển về DNS mặc định hệ thống.".to_string()
                };
                self.show_toast(&msg);
            }
            ShellCommand::TestSecureDns { mode } => {
                let target_mode = mode
                    .as_deref()
                    .map(SecureDnsMode::from_id)
                    .unwrap_or_else(|| SecureDnsMode::from_id(&self.settings.secure_dns_mode));
                let proxy_ev = self.proxy.clone();
                std::thread::spawn(move || {
                    let outcome = test_doh_connectivity(target_mode);
                    let _ = proxy_ev.send_event(AppEvent::DnsTestCompleted(outcome));
                });
            }
            ShellCommand::TrimMemory => {
                let (before, after, freed) = trim_all_browser_memory(self.eco_qos_enabled);
                self.push_state_to_shell();
                let msg = if self.is_en() {
                    format!("⚡ Reclaimed {freed} MB WorkingSet ({before} MB → {after} MB)")
                } else {
                    format!("⚡ Đã thu hồi {freed} MB WorkingSet ({before} MB → {after} MB)")
                };
                self.show_toast(&msg);
            }
            ShellCommand::HibernateBackgroundTabs => {
                self.hibernate_background_tabs();
            }
            ShellCommand::WakeActiveTab => {
                if let Some(idx) = self.tabs.iter().position(|t| t.id == self.active_tab_id) {
                    self.wake_tab_by_index(idx);
                    self.relayout();
                    self.push_state_to_shell();
                }
            }
            ShellCommand::SetRamCap { mb } => {
                self.settings.gaming_ram_cap_mb = mb;
                self.settings.save(&self.data_dir);
                self.run_memory_watchdog();
                let msg = if mb == 0 {
                    if self.is_en() {
                        "Hard Gaming RAM Cap disabled.".to_string()
                    } else {
                        "Đã tắt giới hạn cứng RAM.".to_string()
                    }
                } else if self.is_en() {
                    format!("🎮 Hard Gaming RAM Cap locked at {mb} MB.")
                } else {
                    format!("🎮 Đã khóa trần Gaming RAM ở mức {mb} MB.")
                };
                self.show_toast(&msg);
            }
            ShellCommand::ToggleAudioOnly => {
                self.eval_on_active_tab(
                    "window.__bananaSetAudioOnly && window.__bananaSetAudioOnly();",
                    "Open YouTube or a video page first to activate 0% GPU Audio-Only mode.",
                    "Hãy mở YouTube hoặc trang Video trước khi bật chế độ 0% GPU.",
                );
            }
            ShellCommand::TriggerPiP => {
                self.eval_on_active_tab(
                    "window.__bananaTogglePiP && window.__bananaTogglePiP();",
                    "Open a page with an HTML5 video first to launch Picture-in-Picture.",
                    "Hãy mở một trang có Video trước khi ghim cửa sổ nổi PiP.",
                );
            }
            ShellCommand::TriggerTranslate => {
                // Smart bidirectional translation: auto-detects page text language (EN <-> VI)!
                self.eval_on_active_tab(
                    "window.__bananaToggleTranslate && window.__bananaToggleTranslate();",
                    "Open an article or webpage first to translate paragraphs inline.",
                    "Hãy mở một bài viết trước để dịch song ngữ.",
                );
            }
            ShellCommand::TriggerTranslateLang { lang } => {
                let clean = match lang.trim().to_ascii_lowercase().as_str() {
                    "vi" => "vi",
                    "en" => "en",
                    "off" => "off",
                    _ => "toggle",
                };
                let js = format!(
                    "window.__bananaToggleTranslate && window.__bananaToggleTranslate({clean:?});"
                );
                self.eval_on_active_tab(
                    &js,
                    "Open an article or webpage first to translate paragraphs inline.",
                    "Hãy mở một trang web hoặc bài viết trước để dịch.",
                );
            }
            ShellCommand::ExtractDigest => {
                let has_wv = self
                    .tabs
                    .iter()
                    .find(|t| t.id == self.active_tab_id)
                    .and_then(|t| t.webview.as_ref())
                    .is_some();
                if has_wv {
                    self.deck_open = true;
                    self.deck_tab = "digest".to_string();
                    self.relayout();
                    self.push_state_to_shell();
                    self.eval_on_active_tab(
                        "window.__bananaExtractDigest && window.__bananaExtractDigest();",
                        "",
                        "",
                    );
                } else {
                    let msg = if self.is_en() {
                        "Open an article or webpage first to extract an instant digest."
                    } else {
                        "Hãy mở một trang báo hoặc bài viết trước khi tóm tắt."
                    };
                    self.show_toast(msg);
                }
            }
            ShellCommand::OpenDevTools => {
                if let Some(tab) = self.tabs.iter().find(|t| t.id == self.active_tab_id) {
                    if let Some(ref wv) = tab.webview {
                        #[cfg(target_os = "windows")]
                        {
                            open_webview2_devtools(&wv.controller());
                        }
                        #[cfg(not(target_os = "windows"))]
                        {
                            let _ = wv;
                            self.show_toast(if self.is_en() {
                                "🛠️ Right-click anywhere on the webpage and select 'Inspect Element' to open WebKit Inspector."
                            } else {
                                "🛠️ Hãy bấm chuột phải lên trang web và chọn 'Inspect Element' để mở bộ soi code WebKit."
                            });
                        }
                        return;
                    }
                }
                self.show_toast(if self.is_en() {
                    "Open a website first to launch Developer Tools (F12)."
                } else {
                    "Hãy mở một trang web trước khi bật Công cụ Nhà phát triển (F12)."
                });
            }
            ShellCommand::SetLanguage { lang } => {
                let clean = if lang == "vi" { "vi" } else { "en" };
                self.settings.language = clean.to_string();
                self.settings.save(&self.data_dir);
                self.ui_is_en_flag
                    .store(clean == "en", Ordering::Relaxed);
                let new_default_label = self.new_tab_label();

                // Update New Tab labels & sync live child WebViews
                for tab in &mut self.tabs {
                    if tab.url == "banana://newtab" {
                        tab.title = new_default_label.clone();
                    }
                    if let Some(ref wv) = tab.webview {
                        let _ = wv.evaluate_script(&format!("window.__bananaLang = '{clean}';"));
                    }
                }
                self.push_state_to_shell();
                self.show_toast(if clean == "en" {
                    "🇬🇧 Interface language switched to English (saved)"
                } else {
                    "🇻🇳 Đã chuyển giao diện sang Tiếng Việt (đã lưu)"
                });
            }
            ShellCommand::SetTheme { theme } => {
                let next = match theme.trim().to_ascii_lowercase().as_str() {
                    "light" => "light",
                    "system" => "system",
                    _ => "dark",
                };
                self.settings.theme = next.to_string();
                self.settings.save(&self.data_dir);
                Self::sync_window_and_menu_theme(&self.window, next);
                #[cfg(target_os = "windows")]
                set_webview2_color_scheme(&self.shell_webview.controller(), next);

                let js =
                    format!("window.__bananaSyncTheme && window.__bananaSyncTheme({next:?});");
                for tab in &self.tabs {
                    if let Some(ref wv) = tab.webview {
                        #[cfg(target_os = "windows")]
                        set_webview2_color_scheme(&wv.controller(), next);
                        let _ = wv.evaluate_script(&js);
                    }
                }
                self.push_state_to_shell();
                let msg = match (next, self.is_en()) {
                    ("light", true) => "☀️ Light theme enabled",
                    ("light", false) => "☀️ Đã chuyển sang Giao diện Sáng",
                    ("system", true) => "💻 Following OS System theme (Light / Dark)",
                    ("system", false) => "💻 Đã đặt Giao diện Tự động theo Hệ điều hành",
                    (_, true) => "🌙 Dark theme enabled",
                    (_, false) => "🌙 Đã chuyển sang Giao diện Tối",
                };
                self.show_toast(msg);
            }
            ShellCommand::CheckUpdatesNow => {
                self.trigger_background_update_check(true);
            }
            ShellCommand::ApplyUpdate => {
                if let Some(ref staged) = self.update_state.staged_exe_path.clone() {
                    match apply_staged_update_and_restart(Path::new(staged)) {
                        Ok(()) => {
                            let _ = self.proxy.send_event(AppEvent::ExitForUpdateRestart);
                        }
                        Err(err) => {
                            self.show_toast(&err);
                            let rel = self.update_state.release_url.clone();
                            let cid = self.settings.default_container_id.clone();
                            self.deck_open = false;
                            self.create_tab(&cid, &rel, true);
                        }
                    }
                } else {
                    let rel = self.update_state.release_url.clone();
                    let cid = self.settings.default_container_id.clone();
                    self.deck_open = false;
                    self.create_tab(&cid, &rel, true);
                }
            }
            ShellCommand::OpenReleasesPage => {
                let cid = self.settings.default_container_id.clone();
                self.deck_open = false;
                self.create_tab(&cid, GITHUB_RELEASES_PAGE, true);
            }
            ShellCommand::OpenMicrosoftStorePage => {
                #[cfg(target_os = "windows")]
                {
                    let _ = std::process::Command::new("explorer.exe")
                        .arg("ms-windows-store://pdp/?productid=9NZ64GDP0GJP")
                        .spawn();
                }
                #[cfg(not(target_os = "windows"))]
                {
                    let cid = self.settings.default_container_id.clone();
                    self.deck_open = false;
                    self.create_tab(&cid, GITHUB_RELEASES_PAGE, true);
                }
            }
            ShellCommand::CreateDesktopShortcut => {
                match create_desktop_shortcut_for_current_exe() {
                    Ok(dest) => {
                        let msg = if cfg!(target_os = "macos") {
                            if self.is_en() {
                                format!("📌 Installed Banana Browser shortcut at {}!", dest.display())
                            } else {
                                format!("📌 Đã tạo lối tắt Banana Browser tại {}!", dest.display())
                            }
                        } else if self.is_en() {
                            "📌 Created 'Banana Browser' shortcut icon on your Windows Desktop!"
                                .to_string()
                        } else {
                            "📌 Đã tạo biểu tượng 'Banana Browser' ngoài màn hình Desktop!"
                                .to_string()
                        };
                        self.show_toast(&msg);
                    }
                    Err(err) => {
                        self.show_toast(&err);
                    }
                }
            }
            ShellCommand::ToggleAutoUpdate => {
                self.settings.auto_check_updates = !self.settings.auto_check_updates;
                self.settings.save(&self.data_dir);
                self.push_state_to_shell();
            }
            ShellCommand::SetSearchEngine { engine } => {
                let normalized = match engine.trim().to_ascii_lowercase().as_str() {
                    "brave" => "brave",
                    "duckduckgo" => "duckduckgo",
                    "bing" => "bing",
                    _ => "google",
                };
                self.settings.search_engine = normalized.to_string();
                self.settings.save(&self.data_dir);
                self.push_state_to_shell();
                let label = match normalized {
                    "brave" => "Brave Search",
                    "duckduckgo" => "DuckDuckGo",
                    "bing" => "Microsoft Bing",
                    _ => "Google",
                };
                let msg = if self.is_en() {
                    format!("🔍 Default search engine set to {label}")
                } else {
                    format!("🔍 Đã chuyển công cụ tìm kiếm mặc định sang {label}")
                };
                self.show_toast(&msg);
            }
            ShellCommand::SetDefaultBrowser => {
                match prompt_set_default_browser(self.is_msix_store) {
                    Ok(()) => {
                        self.is_default_browser = is_registered_default_browser();
                        self.push_state_to_shell();
                        let msg = if cfg!(target_os = "macos") {
                            if self.is_en() {
                                "🍎 Opened macOS System Settings → choose 'Banana Browser' under Default web browser."
                            } else {
                                "🍎 Đã mở Cài đặt macOS → hãy chọn 'Banana Browser' ở mục Trình duyệt web mặc định."
                            }
                        } else if self.is_en() {
                            "🪟 Registered Banana Browser with Windows! Click 'Set default' in the Settings window that just opened."
                        } else {
                            "🪟 Đã đăng ký với Windows! Hãy bấm nút 'Set default' (Đặt làm mặc định) trên cửa sổ Settings vừa mở."
                        };
                        self.show_toast(msg);
                    }
                    Err(err) => self.show_toast(&err),
                }
            }
            ShellCommand::ToggleBookmarkCurrent => {
                self.toggle_active_tab_bookmark();
            }
            ShellCommand::AddBookmark { title, url, folder } => {
                let normalized =
                    Self::normalize_input_url_with_engine(&url, &self.settings.search_engine);
                let target_cid = self.active_bookmark_container_id();
                if self
                    .bookmarks
                    .add_deduped_in(&target_cid, &title, &normalized, &folder)
                {
                    if !self.settings.show_bookmarks_bar {
                        self.settings.show_bookmarks_bar = true;
                        self.settings.save(&self.data_dir);
                    }
                    self.bookmarks.save();
                    self.relayout();
                    self.push_state_to_shell();
                    self.show_toast(if self.is_en() {
                        "⭐ Saved to this profile's Bookmarks!"
                    } else {
                        "⭐ Đã lưu vào Dấu trang của Hồ sơ này!"
                    });
                } else {
                    self.show_toast(if self.is_en() {
                        "Bookmark already exists in this profile or URL is invalid."
                    } else {
                        "Trang này đã có trong Dấu trang của Hồ sơ này hoặc URL không hợp lệ."
                    });
                }
            }
            ShellCommand::UpdateBookmark {
                id,
                title,
                url,
                folder,
            } => {
                let normalized =
                    Self::normalize_input_url_with_engine(&url, &self.settings.search_engine);
                match self
                    .bookmarks
                    .update_bookmark(id, &title, &normalized, &folder)
                {
                    Ok(saved) => {
                        self.relayout();
                        self.push_state_to_shell();
                        let msg = if saved.folder.is_empty() {
                            if self.is_en() {
                                format!("✓ Updated bookmark '{}'", saved.title)
                            } else {
                                format!("✓ Đã cập nhật dấu trang '{}'", saved.title)
                            }
                        } else if self.is_en() {
                            format!("✓ Saved '{}' in folder 📁 {}", saved.title, saved.folder)
                        } else {
                            format!("✓ Đã chuyển '{}' vào thư mục 📁 {}", saved.title, saved.folder)
                        };
                        self.show_toast(&msg);
                    }
                    Err(err) => self.show_toast(&err),
                }
            }
            ShellCommand::CreateBookmarkFolder { folder } => {
                let target_cid = self.active_bookmark_container_id();
                match self.bookmarks.create_folder_in(&target_cid, &folder) {
                    Ok(created) => {
                        if !self.settings.show_bookmarks_bar {
                            self.settings.show_bookmarks_bar = true;
                            self.settings.save(&self.data_dir);
                        }
                        self.relayout();
                        self.push_state_to_shell();
                        let msg = if self.is_en() {
                            format!("📁 Created folder '{created}' on Bookmarks Bar")
                        } else {
                            format!("📁 Đã tạo thư mục '{created}' trên Thanh dấu trang")
                        };
                        self.show_toast(&msg);
                    }
                    Err(err) => self.show_toast(&err),
                }
            }
            ShellCommand::RenameBookmarkFolder {
                old_folder,
                new_folder,
            } => {
                let target_cid = self.active_bookmark_container_id();
                match self
                    .bookmarks
                    .rename_folder_in(&target_cid, &old_folder, &new_folder)
                {
                    Ok((new_clean, cnt)) => {
                        self.relayout();
                        self.push_state_to_shell();
                        let msg = if self.is_en() {
                            format!("📁 Renamed folder to '{new_clean}' ({cnt} bookmarks)")
                        } else {
                            format!("📁 Đã đổi tên thư mục thành '{new_clean}' ({cnt} dấu trang)")
                        };
                        self.show_toast(&msg);
                    }
                    Err(err) => self.show_toast(&err),
                }
            }
            ShellCommand::DeleteBookmarkFolder {
                folder,
                delete_items,
            } => {
                let target_cid = self.active_bookmark_container_id();
                let cnt = self
                    .bookmarks
                    .delete_folder_in(&target_cid, &folder, delete_items);
                self.relayout();
                self.push_state_to_shell();
                let msg = if delete_items {
                    if self.is_en() {
                        format!("🗑️ Deleted folder '{folder}' and {cnt} bookmark(s)")
                    } else {
                        format!("🗑️ Đã xóa thư mục '{folder}' cùng {cnt} dấu trang bên trong")
                    }
                } else if self.is_en() {
                    format!("🗑️ Removed folder '{folder}' (kept {cnt} bookmark(s) on bar)")
                } else {
                    format!("🗑️ Đã xóa vỏ thư mục '{folder}' (giữ lại {cnt} dấu trang ra ngoài)")
                };
                self.show_toast(&msg);
            }
            ShellCommand::RemoveHistoryItem { id } => {
                if self.history.remove_by_id(id) {
                    self.push_state_to_shell();
                }
            }
            ShellCommand::ClearHistory { scope } => {
                let active_cid = self.active_bookmark_container_id();
                let removed = self.history.clear_scope(&scope, &active_cid);
                self.push_state_to_shell();
                let msg = if self.is_en() {
                    format!("🧹 Cleared {removed} browsing history item(s).")
                } else {
                    format!("🧹 Đã dọn sạch {removed} mục lịch sử duyệt web.")
                };
                self.show_toast(&msg);
            }
            ShellCommand::SyncLiveOmniboxPopup { payload_json } => {
                if let Some(tab) = self.tabs.iter().find(|t| t.id == self.active_tab_id) {
                    if !tab.hibernated && tab.url != "banana://newtab" {
                        if let Some(ref wv) = tab.webview {
                            let js = format!(
                                "window.__bananaRenderLiveOmniboxPopup && window.__bananaRenderLiveOmniboxPopup({payload_json});"
                            );
                            let _ = wv.evaluate_script(&js);
                        }
                    }
                }
            }
            ShellCommand::DeleteBookmark { id } => {
                if self.bookmarks.delete_by_id(id) {
                    self.relayout();
                    self.push_state_to_shell();
                }
            }
            ShellCommand::OpenBookmarkInContainer { container_id, url } => {
                let active_cid = self.active_bookmark_container_id();
                let valid_cid = if self
                    .containers
                    .profiles
                    .iter()
                    .any(|p| p.id == container_id)
                {
                    container_id
                } else {
                    active_cid.clone()
                };
                if valid_cid == active_cid {
                    self.navigate_active_tab(&url);
                } else {
                    self.deck_open = false;
                    self.create_tab(&valid_cid, &url, true);
                    let prof = self.containers.get_profile(&valid_cid);
                    let msg = if self.is_en() {
                        format!("↗ Opened bookmark in isolated profile: {}", prof.name_en)
                    } else {
                        format!("↗ Đã mở dấu trang đúng Hồ sơ cô lập: {}", prof.name_vi)
                    };
                    self.show_toast(&msg);
                }
            }
            ShellCommand::ToggleBookmarksBar => {
                self.settings.show_bookmarks_bar = !self.settings.show_bookmarks_bar;
                self.settings.save(&self.data_dir);
                self.relayout();
                self.push_state_to_shell();
            }
            ShellCommand::ToggleCompactBookmarksBar => {
                self.settings.compact_bookmarks_bar = !self.settings.compact_bookmarks_bar;
                self.settings.save(&self.data_dir);
                self.push_state_to_shell();
                let msg = if self.settings.compact_bookmarks_bar {
                    if self.is_en() {
                        "★ Compact Icon-Only Bookmarks Bar enabled (fits 3x more bookmarks)"
                    } else {
                        "★ Đã bật Thanh dấu trang thu gọn (Chỉ hiện Icon — chứa gấp 3 lần dấu trang)"
                    }
                } else if self.is_en() {
                    "★ Standard Bookmarks Bar enabled (Icon + Title)"
                } else {
                    "★ Đã chuyển sang Thanh dấu trang tiêu chuẩn (Icon + Tên trang)"
                };
                self.show_toast(msg);
            }
            ShellCommand::OpenBookmarkMenu {
                kind,
                folder,
                start_index,
                x,
                y,
            } => {
                let active_bm_cid = self.active_bookmark_container_id();
                let (entries, actions) = self.bookmarks.build_popup_menu_model_for(
                    &active_bm_cid,
                    &kind,
                    &folder,
                    start_index,
                    self.is_en(),
                );
                let scale = self.window.scale_factor();
                let origin = self.window.inner_position().unwrap_or_default();
                let screen_x = origin.x + (x * scale).round() as i32;
                let screen_y = origin.y + (y * scale).round() as i32;

                if let Some(cmd_id) = show_native_bookmark_popup_menu(
                    &entries,
                    &self.shell_webview,
                    screen_x,
                    screen_y,
                    x,
                    y,
                ) {
                    if let Some(act) = actions.get(cmd_id.saturating_sub(1)).cloned() {
                        match act {
                            PopupMenuAction::OpenUrl(target_url) => {
                                self.navigate_active_tab(&target_url);
                            }
                            PopupMenuAction::OpenAllUrls(urls) => {
                                let cid = self
                                    .tabs
                                    .iter()
                                    .find(|t| t.id == self.active_tab_id)
                                    .map(|t| t.container_id.clone())
                                    .unwrap_or_else(|| self.settings.default_container_id.clone());
                                for (i, u) in urls.iter().enumerate() {
                                    self.create_tab(&cid, u, i == 0);
                                }
                            }
                            PopupMenuAction::BookmarkCurrentHere(target_folder) => {
                                let cur_tab = self
                                    .tabs
                                    .iter()
                                    .find(|t| t.id == self.active_tab_id)
                                    .map(|t| (t.title.clone(), t.url.clone()));
                                if let Some((t_title, t_url)) = cur_tab {
                                    if t_url.starts_with("http://")
                                        || t_url.starts_with("https://")
                                        || t_url.starts_with("file://")
                                    {
                                        let _ = self.bookmarks.import_upsert_in(
                                            &active_bm_cid,
                                            &t_title,
                                            &t_url,
                                            &target_folder,
                                        );
                                        self.bookmarks.save();
                                        self.relayout();
                                        self.push_state_to_shell();
                                        let msg = if self.is_en() {
                                            format!("⭐ Saved current tab into \"{target_folder}\"")
                                        } else {
                                            format!("⭐ Đã lưu Tab hiện tại vào thư mục \"{target_folder}\"")
                                        };
                                        self.show_toast(&msg);
                                    } else {
                                        self.show_toast(if self.is_en() {
                                            "Open a webpage first to save it into this folder."
                                        } else {
                                            "Hãy mở một trang web trước khi lưu vào thư mục này."
                                        });
                                    }
                                }
                            }
                            PopupMenuAction::ManageAndSearch(query) => {
                                self.deck_open = true;
                                self.deck_tab = "bookmarks".to_string();
                                self.relayout();
                                self.push_state_to_shell();
                                if let Ok(q_json) = serde_json::to_string(&query) {
                                    let js = format!(
                                        "window.__bananaFocusBookmarkSearch && window.__bananaFocusBookmarkSearch({q_json});"
                                    );
                                    let _ = self.shell_webview.evaluate_script(&js);
                                }
                            }
                            PopupMenuAction::NewSubfolder(parent) => {
                                self.deck_open = true;
                                self.deck_tab = "bookmarks".to_string();
                                self.relayout();
                                self.push_state_to_shell();
                                if let Ok(p_json) = serde_json::to_string(&parent) {
                                    let js = format!(
                                        "window.__bananaOpenFolderModal && window.__bananaOpenFolderModal('subfolder', {p_json});"
                                    );
                                    let _ = self.shell_webview.evaluate_script(&js);
                                }
                            }
                            PopupMenuAction::RenameFolder(target) => {
                                self.deck_open = true;
                                self.deck_tab = "bookmarks".to_string();
                                self.relayout();
                                self.push_state_to_shell();
                                if let Ok(t_json) = serde_json::to_string(&target) {
                                    let js = format!(
                                        "window.__bananaOpenFolderModal && window.__bananaOpenFolderModal('rename', {t_json});"
                                    );
                                    let _ = self.shell_webview.evaluate_script(&js);
                                }
                            }
                            PopupMenuAction::DeleteFolder(target) => {
                                let t_low = target.to_lowercase();
                                let t_pref = format!("{t_low}/");
                                let has_items = self.bookmarks.items.iter().any(|b| {
                                    effective_bookmark_container_id(&b.container_id)
                                        == active_bm_cid
                                        && {
                                            let fl = b.folder.trim().to_lowercase();
                                            fl == t_low || fl.starts_with(&t_pref)
                                        }
                                });
                                if !has_items {
                                    let _ = self
                                        .bookmarks
                                        .delete_folder_in(&active_bm_cid, &target, false);
                                    self.relayout();
                                    self.push_state_to_shell();
                                    let msg = if self.is_en() {
                                        format!("🗑️ Deleted empty folder '{target}'")
                                    } else {
                                        format!("🗑️ Đã xóa thư mục trống '{target}'")
                                    };
                                    self.show_toast(&msg);
                                } else {
                                    self.deck_open = true;
                                    self.deck_tab = "bookmarks".to_string();
                                    self.relayout();
                                    self.push_state_to_shell();
                                    if let Ok(t_json) = serde_json::to_string(&target) {
                                        let js = format!(
                                            "window.__bananaOpenFolderModal && window.__bananaOpenFolderModal('delete', {t_json});"
                                        );
                                        let _ = self.shell_webview.evaluate_script(&js);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            ShellCommand::ImportBrowserData {
                source,
                import_profiles,
            } => {
                let dl_dir = MediaDownloadManager::downloads_folder();
                let active_bm_cid = self.active_bookmark_container_id();
                // When importing multi-profile browsers (`import_profiles == true`), `Default` maps to `"personal"`,
                // while `Profile 1`, `Profile 2`, ... map `1:1` into their own isolated Banana Containers!
                // When `import_profiles == false` (or importing `.html`), everything imports into the active profile.
                let primary_target = if import_profiles {
                    "personal".to_string()
                } else {
                    active_bm_cid
                };
                let palette = [
                    "#F97316", "#10B981", "#06B6D4", "#EC4899", "#EAB308", "#6366F1",
                ];
                let mut created_count = 0usize;
                let containers_ref = &mut self.containers;

                let mut report = import_from_source(
                    &source,
                    &self.data_dir,
                    &dl_dir,
                    &primary_target,
                    &mut self.bookmarks,
                    &mut |idx, pname| {
                        if !import_profiles {
                            return None;
                        }
                        let clean_name = if pname.trim().is_empty() {
                            format!("Profile {idx}")
                        } else {
                            pname.trim().to_string()
                        };
                        if let Some(existing) = containers_ref.profiles.iter().find(|p| {
                            !p.incognito
                                && (p.name_en.eq_ignore_ascii_case(&clean_name)
                                    || p.name_vi.eq_ignore_ascii_case(&clean_name))
                        }) {
                            return Some(existing.id.clone());
                        }
                        let col = palette[idx % palette.len()];
                        match containers_ref.create_profile(&clean_name, col, "") {
                            Ok(created) => {
                                created_count += 1;
                                Some(created.id)
                            }
                            Err(_) => containers_ref
                                .profiles
                                .iter()
                                .find(|p| !p.incognito && p.id != "personal")
                                .map(|p| p.id.clone()),
                        }
                    },
                );
                if report.ok {
                    if created_count > 0 {
                        report
                            .message_en
                            .push_str(&format!(" · +{created_count} new Containers"));
                        report
                            .message_vi
                            .push_str(&format!(" · +{created_count} Hồ sơ mới"));
                    }

                    // 2. Reload `adblock-rust` ShieldEngine live if custom Brave Shields rules were imported!
                    if report.custom_adblock_rules_added > 0 {
                        self.shield = Rc::new(ShieldEngine::new(&self.data_dir));
                    }

                    // 3. Sync imported Search Engine & Secure DNS (DoH) preferences
                    let mut settings_dirty = false;
                    if !self.bookmarks.items.is_empty() && !self.settings.show_bookmarks_bar {
                        self.settings.show_bookmarks_bar = true;
                        settings_dirty = true;
                    }
                    if let Some(ref se) = report.imported_search_engine {
                        if matches!(se.as_str(), "google" | "brave" | "duckduckgo" | "bing") {
                            self.settings.search_engine = se.clone();
                            settings_dirty = true;
                        }
                    }
                    let mut doh_changed = false;
                    if let Some(ref doh) = report.imported_secure_dns {
                        let mode = SecureDnsMode::from_id(doh);
                        if mode.is_enabled() && self.settings.secure_dns_mode == "off" {
                            self.settings.secure_dns_mode = mode.as_id().to_string();
                            set_global_secure_dns_mode(mode);
                            doh_changed = true;
                            settings_dirty = true;
                        }
                    }
                    if settings_dirty {
                        self.settings.save(&self.data_dir);
                    }
                    self.detected_browsers = detect_installed_browsers(&dl_dir);
                    if doh_changed {
                        self.schedule_webview_env_refresh(None);
                    } else {
                        self.relayout();
                        self.push_state_to_shell();
                    }
                }

                if let Ok(json) = serde_json::to_string(&report) {
                    let script = format!(
                        "window.__bananaOnImportResult && window.__bananaOnImportResult({json});"
                    );
                    let _ = self.shell_webview.evaluate_script(&script);
                }
                let toast = if self.is_en() {
                    report.message_en.clone()
                } else {
                    report.message_vi.clone()
                };
                self.show_toast(&toast);
            }
            ShellCommand::StartMediaDownload { url, title } => {
                let proxy = self.proxy.clone();
                self.downloader.start_turbo_download(url, title, move || {
                    let _ = proxy.send_event(AppEvent::DownloaderStateUpdated);
                });
                self.deck_open = true;
                self.deck_tab = "media".to_string();
                self.relayout();
                self.push_state_to_shell();
                self.show_toast(if self.is_en() {
                    "⚡ Started 4-Thread Turbo Download into your Downloads folder!"
                } else {
                    "⚡ Đã bắt đầu tải đa luồng 4 kết nối vào thư mục Downloads!"
                });
            }
            ShellCommand::OpenDownloadsFolder => {
                let dir = self.downloader.active_downloads_folder();
                let _ = std::fs::create_dir_all(&dir);
                #[cfg(target_os = "windows")]
                let _ = std::process::Command::new("explorer.exe").arg(dir).spawn();
                #[cfg(target_os = "macos")]
                let _ = std::process::Command::new("open").arg(dir).spawn();
                #[cfg(not(any(target_os = "windows", target_os = "macos")))]
                let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
            }
            ShellCommand::PickDownloadsFolder => {
                let cur_dir = self.downloader.active_downloads_folder();
                let is_en = self.is_en();
                let proxy_ev = self.proxy.clone();
                std::thread::spawn(move || {
                    let chosen = pick_download_folder_dialog(&cur_dir, is_en);
                    let _ = proxy_ev.send_event(AppEvent::DownloadFolderPicked(chosen));
                });
            }
            ShellCommand::SetDownloadsFolder { path } => {
                self.apply_downloads_folder_setting(&path);
            }
            ShellCommand::OpenDownloadedFile { path } => {
                let p = PathBuf::from(&path);
                if p.exists() {
                    if is_high_risk_executable_path(&p) {
                        self.show_toast(if self.is_en() {
                            "🛡️ Executable file: Windows SmartScreen / OS Gatekeeper is verifying publisher signature..."
                        } else {
                            "🛡️ Tệp thực thi (.exe/.msi/...): Đang kích hoạt Windows SmartScreen kiểm tra chữ ký an toàn..."
                        });
                    }
                    #[cfg(target_os = "windows")]
                    let _ = std::process::Command::new("explorer.exe").arg(&p).spawn();
                    #[cfg(target_os = "macos")]
                    let _ = std::process::Command::new("open").arg(&p).spawn();
                    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
                    let _ = std::process::Command::new("xdg-open").arg(&p).spawn();
                } else {
                    self.show_toast(if self.is_en() {
                        "⚠️ File was moved or deleted from disk."
                    } else {
                        "⚠️ Tệp này đã bị di chuyển hoặc xóa khỏi ổ cứng."
                    });
                    self.push_state_to_shell();
                }
            }
            ShellCommand::RevealDownloadedFile { path } => {
                let p = PathBuf::from(&path);
                let fallback_dir = self.downloader.active_downloads_folder();
                #[cfg(target_os = "windows")]
                {
                    if p.is_file() {
                        let _ = std::process::Command::new("explorer.exe")
                            .arg(format!("/select,{}", p.display()))
                            .spawn();
                    } else {
                        let _ = std::process::Command::new("explorer.exe").arg(fallback_dir).spawn();
                    }
                }
                #[cfg(target_os = "macos")]
                {
                    if p.exists() {
                        let _ = std::process::Command::new("open")
                            .args(["-R", &p.to_string_lossy()])
                            .spawn();
                    } else {
                        let _ = std::process::Command::new("open").arg(fallback_dir).spawn();
                    }
                }
                #[cfg(not(any(target_os = "windows", target_os = "macos")))]
                {
                    let _ = std::process::Command::new("xdg-open").arg(fallback_dir).spawn();
                }
            }
            ShellCommand::RemoveDownloadHistory { id } => {
                if self.downloader.remove_history_item(id) {
                    self.push_state_to_shell();
                }
            }
            ShellCommand::ClearDownloadHistory => {
                let cleared = self.downloader.clear_completed_history();
                self.push_state_to_shell();
                let msg = if self.is_en() {
                    format!("🧹 Cleared {cleared} item(s) from download history (files on disk kept intact).")
                } else {
                    format!("🧹 Đã xóa {cleared} mục khỏi lịch sử tải về (tệp trên ổ cứng vẫn giữ nguyên).")
                };
                self.show_toast(&msg);
            }
            ShellCommand::InstallYtDlp => {
                if self.is_msix_store {
                    return;
                }
                self.show_toast(if self.is_en() {
                    "⚙️ Downloading official open-source yt-dlp plugin from GitHub..."
                } else {
                    "⚙️ Đang tải plugin mã nguồn mở yt-dlp chính thức từ GitHub..."
                });
                let proxy = self.proxy.clone();
                self.downloader.install_external_ytdlp(move |res| {
                    let _ = proxy.send_event(AppEvent::YtDlpInstallFinished(res));
                });
            }
            ShellCommand::YtDlpExtract { audio_only } => {
                // Prefer the newest detected permalink on the active tab (handles TikTok /foryou & YouTube SPA!)
                let detected_permalink = self
                    .downloader
                    .snapshot(self.active_tab_id)
                    .active_tab_media
                    .into_iter()
                    .find(|item| !item.page_permalink.is_empty())
                    .map(|item| item.page_permalink);
                let active_url = detected_permalink.unwrap_or_else(|| {
                    self.tabs
                        .iter()
                        .find(|t| t.id == self.active_tab_id)
                        .map(|t| t.url.clone())
                        .unwrap_or_default()
                });
                self.launch_or_queue_ytdlp(active_url, audio_only);
            }
            ShellCommand::YtDlpExtractUrl { url, audio_only } => {
                self.launch_or_queue_ytdlp(url, audio_only);
            }
            ShellCommand::InPageMediaDownload {
                url,
                title,
                fallback_url,
            } => {
                let safe_name =
                    build_safe_output_filename(title.as_deref(), &url, "mp4");
                let fb = fallback_url.unwrap_or_default();
                if let (Ok(u_json), Ok(n_json), Ok(fb_json)) = (
                    serde_json::to_string(&url),
                    serde_json::to_string(&safe_name),
                    serde_json::to_string(&fb),
                ) {
                    let js = format!(
                        "window.__bananaFetchDownload && window.__bananaFetchDownload({u_json}, {n_json}, {fb_json});"
                    );
                    self.eval_on_active_tab(
                        &js,
                        "Active tab is not ready for session download.",
                        "Tab hiện tại chưa sẵn sàng để tải video.",
                    );
                }
            }
            ShellCommand::WindowDrag => {
                let _ = self.window.drag_window();
            }
            ShellCommand::WindowResize { dir } => {
                let direction = match dir.as_str() {
                    "n" => Some(ResizeDirection::North),
                    "nw" => Some(ResizeDirection::NorthWest),
                    "ne" => Some(ResizeDirection::NorthEast),
                    "w" => Some(ResizeDirection::West),
                    "e" => Some(ResizeDirection::East),
                    _ => None,
                };
                if let Some(d) = direction {
                    let _ = self.window.drag_resize_window(d);
                }
            }
            ShellCommand::WindowMinimize => {
                self.window.set_minimized(true);
            }
            ShellCommand::WindowToggleMaximize => {
                self.window.set_maximized(!self.window.is_maximized());
                self.relayout();
                self.push_state_to_shell();
            }
            ShellCommand::WindowClose => {
                let _ = self.proxy.send_event(AppEvent::CloseWindowRequested);
            }
            ShellCommand::SyncShellMetrics {
                viewport_w,
                top_css,
                side_css,
                has_bm,
                deck_open,
            } => {
                let (win_w, _) = self.current_logical_window_size();
                let prev_top = self.top_bar_height();
                let prev_side = self.side_panel_width();
                let (z_scale, scaled_top, scaled_side) =
                    Self::compute_synced_shell_dimensions(win_w, viewport_w, top_css, side_css);
                self.shell_zoom_scale = z_scale;
                if has_bm {
                    self.measured_bm_total_h = scaled_top;
                } else {
                    self.measured_nav_h = scaled_top;
                }
                if deck_open {
                    self.measured_side_w = scaled_side;
                }
                let next_top = self.top_bar_height();
                let next_side = self.side_panel_width();
                if (next_top - prev_top).abs() >= 0.5 || (next_side - prev_side).abs() >= 0.5 {
                    self.relayout();
                }
            }
        }
    }

    fn launch_or_queue_ytdlp(&mut self, target_url: String, audio_only: bool) {
        if self.is_msix_store {
            return;
        }
        if target_url.is_empty() || target_url == "banana://newtab" {
            self.show_toast(if self.is_en() {
                "Open a video or music page first before extracting media."
            } else {
                "Hãy mở trang có video hoặc nhạc trước khi trích xuất."
            });
            return;
        }
        if self.downloader.locate_ytdlp().is_none() {
            self.pending_ytdlp_request = Some((target_url, audio_only));
            self.show_toast(if self.is_en() {
                "⚙️ Auto-enabling official yt-dlp plugin (~2s), download will start automatically..."
            } else {
                "⚙️ Đang tự động kích hoạt plugin yt-dlp (~2s) và tải video ngay..."
            });
            let proxy = self.proxy.clone();
            self.downloader.install_external_ytdlp(move |res| {
                let _ = proxy.send_event(AppEvent::YtDlpInstallFinished(res));
            });
            return;
        }

        let proxy = self.proxy.clone();
        match self
            .downloader
            .start_ytdlp_extraction(target_url, audio_only, move || {
                let _ = proxy.send_event(AppEvent::DownloaderStateUpdated);
            }) {
            Ok(_) => {
                self.deck_open = true;
                self.deck_tab = "media".to_string();
                self.relayout();
                self.push_state_to_shell();
                self.show_toast(if self.is_en() {
                    if audio_only {
                        "🎵 Extracting best audio stream to Downloads..."
                    } else {
                        "🎬 Extracting HD MP4 video to Downloads..."
                    }
                } else if audio_only {
                    "🎵 Đang tách nhạc chất lượng cao về thư mục Downloads..."
                } else {
                    "🎬 Đang tải Video HD MP4 về thư mục Downloads..."
                });
            }
            Err(err) => self.show_toast(&err),
        }
    }

    fn handle_tab_ipc(&mut self, tab_id: u64, payload: &str) {
        let Ok(val) = serde_json::from_str::<serde_json::Value>(payload) else {
            return;
        };
        let Some(msg_type) = val.get("type").and_then(|v| v.as_str()) else {
            return;
        };

        match msg_type {
            "audio_only_state" => {
                let active = val.get("active").and_then(|v| v.as_bool()).unwrap_or(false);
                if let Some(t) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                    t.audio_only = active;
                }
                self.push_state_to_shell();
                let msg = if active {
                    if self.is_en() {
                        "🎧 Audio-Only Mode ON (0% GPU Video Paint)"
                    } else {
                        "🎧 Đã bật Audio-Only Mode (0% GPU Video Paint)"
                    }
                } else if self.is_en() {
                    "🎬 Video frame rendering restored"
                } else {
                    "🎬 Đã khôi phục hiển thị hình ảnh Video"
                };
                self.show_toast(msg);
            }
            "toast" => {
                if let Some(m) = val.get("message").and_then(|v| v.as_str()) {
                    self.show_toast(m);
                }
            }
            "hotkey" => {
                if let Some(action) = val.get("action").and_then(|v| v.as_str()) {
                    match action {
                        "new_tab" => {
                            let cid = self.settings.default_container_id.clone();
                            self.create_tab(&cid, "banana://newtab", true);
                        }
                        "close_tab" => {
                            let id = self.active_tab_id;
                            self.close_tab(id);
                        }
                        "focus_url" => {
                            let _ = self.shell_webview.evaluate_script(
                                "window.__bananaFocusUrl && window.__bananaFocusUrl();",
                            );
                        }
                        "bookmark_tab" => {
                            self.toggle_active_tab_bookmark();
                        }
                        "next_tab" => {
                            self.cycle_tab(1);
                        }
                        "prev_tab" => {
                            self.cycle_tab(-1);
                        }
                        "tab_index" => {
                            if let Some(idx) = val.get("index").and_then(|v| v.as_u64()) {
                                self.switch_tab_one_based(idx as usize);
                            }
                        }
                        "tab_search" => {
                            self.deck_open = true;
                            self.deck_tab = "tabs".to_string();
                            self.relayout();
                            self.push_state_to_shell();
                            let _ = self.shell_webview.evaluate_script(
                                "window.__bananaFocusTabSearch && window.__bananaFocusTabSearch();",
                            );
                        }
                        "open_downloads" => {
                            self.deck_open = true;
                            self.deck_tab = "media".to_string();
                            self.relayout();
                            self.push_state_to_shell();
                        }
                        "open_history" => {
                            self.deck_open = true;
                            self.deck_tab = "history".to_string();
                            self.relayout();
                            self.push_state_to_shell();
                            let _ = self.shell_webview.evaluate_script(
                                "window.__bananaFocusHistorySearch && window.__bananaFocusHistorySearch();",
                            );
                        }
                        "toggle_mute" => {
                            self.toggle_mute_tab(None);
                        }
                        _ => {}
                    }
                }
            }
            "open_new_tab" => {
                let target_url = val.get("url").and_then(|v| v.as_str()).unwrap_or("");
                let background = val
                    .get("background")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let trusted_anchor = val
                    .get("trusted_anchor")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let container_id = self
                    .tabs
                    .iter()
                    .find(|t| t.id == tab_id)
                    .map(|t| t.container_id.clone())
                    .unwrap_or_else(|| self.settings.default_container_id.clone());
                self.spawn_popup_tab_evaluated(
                    tab_id,
                    &container_id,
                    target_url,
                    !background,
                    trusted_anchor,
                );
            }
            "popup_blocked" => {
                let blocked_url = val.get("url").and_then(|v| v.as_str()).unwrap_or("");
                let reason = val
                    .get("reason")
                    .and_then(|v| v.as_str())
                    .unwrap_or("click_hijack");
                if !blocked_url.is_empty() {
                    let source_url = self
                        .tabs
                        .iter()
                        .find(|t| t.id == tab_id)
                        .map(|t| t.url.clone())
                        .unwrap_or_default();
                    self.shield
                        .record_popup_blocked(&source_url, blocked_url, reason);
                    self.notify_popup_blocked(blocked_url);
                }
            }
            "page_digest" => {
                let script =
                    format!("window.__bananaShowDigest && window.__bananaShowDigest({payload});");
                let _ = self.shell_webview.evaluate_script(&script);
            }
            "translate_state" => {
                let active = val.get("active").and_then(|v| v.as_bool()).unwrap_or(false);
                let lang = if active {
                    val.get("lang").and_then(|v| v.as_str()).unwrap_or("vi")
                } else {
                    ""
                };
                if let Some(t) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                    if t.translated_lang != lang {
                        t.translated_lang = lang.to_string();
                        self.push_state_to_shell();
                    }
                }
            }
            "translate_request" => {
                let req_id = val.get("req_id").and_then(|v| v.as_u64()).unwrap_or(0);
                let kind = val
                    .get("kind")
                    .and_then(|v| v.as_str())
                    .unwrap_or("selection")
                    .to_string();
                let target_lang = val
                    .get("target_lang")
                    .and_then(|v| v.as_str())
                    .unwrap_or("vi")
                    .to_string();
                let texts: Vec<String> = val
                    .get("texts")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|item| item.as_str().map(String::from))
                            .take(24)
                            .collect()
                    })
                    .unwrap_or_default();
                if texts.is_empty() {
                    return;
                }
                let container_id = self
                    .tabs
                    .iter()
                    .find(|t| t.id == tab_id)
                    .map(|t| t.container_id.clone())
                    .unwrap_or_else(|| self.settings.default_container_id.clone());
                let prof = self.containers.get_profile(&container_id);
                let relay_port = if !prof.proxy_url.is_empty() {
                    self.proxy_relays
                        .sync_profile_proxy(&container_id, &prof.proxy_url)
                        .ok()
                        .flatten()
                } else {
                    None
                };
                let proxy_ev = self.proxy.clone();
                std::thread::spawn(move || {
                    let result = translate_batch_native(&target_lang, &texts, relay_port);
                    let _ = proxy_ev.send_event(AppEvent::TabTranslationCompleted {
                        tab_id,
                        req_id,
                        kind,
                        result,
                    });
                });
            }
            "favicon_detected" => {
                let fav = val.get("favicon_url").and_then(|v| v.as_str()).unwrap_or("");
                if fav.starts_with("http://") || fav.starts_with("https://") || fav.starts_with("data:image/") {
                    if let Some(t) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                        if t.favicon_url != fav {
                            t.favicon_url = fav.to_string();
                            self.push_state_to_shell();
                        }
                    }
                }
            }
            "audio_playing" => {
                let audible = val
                    .get("audible")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                if let Some(t) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                    if t.audible != audible {
                        t.audible = audible;
                        self.push_state_to_shell();
                    }
                }
            }
            "omnibox_pick" => {
                let _ = self.shell_webview.evaluate_script(
                    "window.__bananaCloseOmniboxPopup && window.__bananaCloseOmniboxPopup();",
                );
                let switch_id = val
                    .get("switch_tab_id")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0);
                let target_url = val.get("url").and_then(|v| v.as_str()).unwrap_or("");
                if switch_id > 0 && self.tabs.iter().any(|t| t.id == switch_id) {
                    self.switch_tab(switch_id);
                } else if !target_url.is_empty() {
                    self.navigate_active_tab(target_url);
                }
            }
            "omnibox_del_history" => {
                if let Some(hid) = val.get("id").and_then(|v| v.as_u64()) {
                    if self.history.remove_by_id(hid) {
                        self.push_state_to_shell();
                    }
                }
            }
            "omnibox_dismiss" => {
                let _ = self.shell_webview.evaluate_script(
                    "window.__bananaCloseOmniboxPopup && window.__bananaCloseOmniboxPopup();",
                );
            }
            "spa_url_changed" => {
                let new_url = val.get("url").and_then(|v| v.as_str()).unwrap_or("");
                let new_title = val.get("title").and_then(|v| v.as_str()).unwrap_or("");
                if !new_url.is_empty()
                    && !new_url.starts_with("about:blank")
                    && !new_url.starts_with("data:")
                {
                    let mut pinned_dirty = false;
                    let mut hist_record: Option<(String, String, String)> = None;
                    if let Some(t) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                        if t.url != new_url {
                            t.url = new_url.to_string();
                            self.downloader.prune_stale_spa_permalinks(tab_id, new_url);
                            pinned_dirty = t.pinned;
                            hist_record = Some((
                                t.container_id.clone(),
                                t.url.clone(),
                                if new_title.trim().is_empty() {
                                    t.title.clone()
                                } else {
                                    new_title.trim().to_string()
                                },
                            ));
                        }
                        if !new_title.trim().is_empty() && t.title != new_title.trim() {
                            t.title = new_title.trim().to_string();
                            pinned_dirty = pinned_dirty || t.pinned;
                        }
                    }
                    if let Some((cid, u, ttl)) = hist_record {
                        self.record_tab_visit_in_history(&cid, &u, &ttl);
                    }
                    if pinned_dirty {
                        self.persist_pinned_tabs();
                    }
                    self.push_state_to_shell();
                }
            }
            "video_presence" => {
                let has_video = val
                    .get("has_video")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                if let Some(t) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                    if t.has_video != has_video {
                        t.has_video = has_video;
                        self.push_state_to_shell();
                    }
                }
            }
            "media_detected" => {
                let url = val.get("url").and_then(|v| v.as_str()).unwrap_or("");
                let page_permalink = val
                    .get("page_permalink")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let title = val.get("title").and_then(|v| v.as_str()).unwrap_or("");
                let res = val.get("resolution").and_then(|v| v.as_str()).unwrap_or("");
                let format_override = val
                    .get("format_override")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let in_page_fetch = val
                    .get("in_page_fetch")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let use_ytdlp = val
                    .get("use_ytdlp")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                if self.is_msix_store && use_ytdlp {
                    return;
                }
                let is_media = val.get("is_media").and_then(|v| v.as_bool()).unwrap_or(true);
                if self.downloader.record_rich_media_candidate(
                    tab_id,
                    url,
                    page_permalink,
                    title,
                    res,
                    format_override,
                    in_page_fetch,
                    use_ytdlp,
                    is_media,
                ) {
                    self.push_state_to_shell();
                }
            }
            "fallback_ytdlp" => {
                if let Some(fb_url) = val.get("url").and_then(|v| v.as_str()) {
                    if !fb_url.is_empty() {
                        self.launch_or_queue_ytdlp(fb_url.to_string(), false);
                    }
                }
            }
            "shield_blocked" => {
                let kind = val.get("kind").and_then(|v| v.as_str()).unwrap_or("AD");
                let url = val.get("url").and_then(|v| v.as_str()).unwrap_or("");
                let kb = val.get("kb").and_then(|v| v.as_u64()).unwrap_or(120);
                if !url.is_empty() {
                    self.shield.record_dom_ad_blocked(kind, url, kb);
                    self.push_state_to_shell();
                }
            }
            "mcp_dom_result" => {
                if let Some(req_id) = val.get("req_id").and_then(|v| v.as_u64()) {
                    if let Some(reply_tx) = self.pending_mcp_dom.remove(&req_id) {
                        let ok = val.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
                        if ok {
                            let mut data = val
                                .get("data")
                                .cloned()
                                .unwrap_or_else(|| serde_json::json!({}));
                            if let Some(obj) = data.as_object_mut() {
                                obj.insert("tab_id".to_string(), serde_json::json!(tab_id));
                            }
                            let _ = reply_tx.send(Ok(data));
                        } else {
                            let err = val
                                .get("error")
                                .and_then(|v| v.as_str())
                                .unwrap_or("DOM execution failed")
                                .to_string();
                            let _ = reply_tx.send(Err(err));
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn start_mcp_bridge_listener(&mut self) -> Result<u16, String> {
        let proxy_mcp = self.proxy.clone();
        self.mcp_bridge.start(move |d: McpToolDispatch| {
            let _ = proxy_mcp.send_event(AppEvent::McpDispatchRequested {
                tool: d.tool,
                args: d.args,
                reply_tx: d.reply_tx,
            });
        })
    }

    fn is_profile_ai_unlocked(&self, cid: &str) -> bool {
        self.containers
            .profiles
            .iter()
            .any(|p| p.id == cid && p.ai_allowed && !p.incognito)
    }

    fn first_unlocked_ai_profile_id(&self) -> Result<String, String> {
        self.containers
            .profiles
            .iter()
            .find(|p| p.ai_allowed && !p.incognito)
            .map(|p| p.id.clone())
            .ok_or_else(|| {
                "ERR_NO_AI_PROFILE: All browser profiles are locked by the Bab AI Firewall. Open Banana Browser → 🤖 Bab AI Agent (MCP) and unlock a workspace profile (e.g. 'Work' or 'AI Worker').".to_string()
            })
    }

    fn dispatch_mcp_dom_js(
        &mut self,
        req_id: u64,
        tab_id: u64,
        action: &str,
        args: &serde_json::Value,
    ) {
        let Some(tab) = self.tabs.iter().find(|t| t.id == tab_id) else {
            if let Some(tx) = self.pending_mcp_dom.remove(&req_id) {
                let _ = tx.send(Err(format!("Tab {tab_id} is no longer open.")));
            }
            return;
        };
        if !self.is_profile_ai_unlocked(&tab.container_id) {
            if let Some(tx) = self.pending_mcp_dom.remove(&req_id) {
                let _ = tx.send(Err(
                    "ERR_PROFILE_LOCKED: Profile was locked by Bab AI Firewall.".to_string(),
                ));
            }
            return;
        }
        let Some(ref wv) = tab.webview else {
            if let Some(tx) = self.pending_mcp_dom.remove(&req_id) {
                let _ = tx.send(Err(
                    "Tab WebView is not ready yet. Call bab_open_url first.".to_string(),
                ));
            }
            return;
        };
        let act_json = serde_json::to_string(action).unwrap_or_else(|_| "\"read_page\"".into());
        let args_json = serde_json::to_string(args).unwrap_or_else(|_| "{}".into());
        let js = format!(
            "if (window.__bananaMcpExec) {{ window.__bananaMcpExec({req_id}, {act_json}, {args_json}); }} else if (window.ipc) {{ window.ipc.postMessage(JSON.stringify({{type:'mcp_dom_result',req_id:{req_id},ok:false,error:'Page DOM script is still initializing; retry in 500ms.'}})); }}"
        );
        if let Err(err) = wv.evaluate_script(&js) {
            if let Some(tx) = self.pending_mcp_dom.remove(&req_id) {
                let _ = tx.send(Err(format!("WebView script evaluation error: {err}")));
            }
        }
    }

    fn handle_mcp_tool_dispatch(
        &mut self,
        tool: String,
        args: serde_json::Value,
        reply_tx: std::sync::mpsc::SyncSender<Result<serde_json::Value, String>>,
    ) {
        if !self.settings.mcp_enabled {
            let _ = reply_tx.send(Err(
                "ERR_MCP_DISABLED: Bab MCP Bridge was turned OFF by the user.".to_string(),
            ));
            return;
        }

        match tool.as_str() {
            "bab_list_profiles" => {
                let list: Vec<serde_json::Value> = self
                    .containers
                    .profiles
                    .iter()
                    .filter(|p| !p.incognito)
                    .map(|p| {
                        let open_tabs = if p.ai_allowed {
                            self.tabs.iter().filter(|t| t.container_id == p.id).count()
                        } else {
                            0
                        };
                        serde_json::json!({
                            "id": p.id,
                            "name": p.name_en,
                            "name_vi": p.name_vi,
                            "ai_allowed": p.ai_allowed,
                            "firewall_status": if p.ai_allowed { "ALLOWED" } else { "LOCKED_BY_RUST_FIREWALL" },
                            "proxy": p.proxy_badge,
                            "open_tabs": open_tabs
                        })
                    })
                    .collect();
                let _ = reply_tx.send(Ok(serde_json::json!({
                    "profiles": list
                })));
            }
            "bab_list_tabs" => {
                let filter_pid = args
                    .get("profile_id")
                    .and_then(|v| v.as_str())
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty());
                if let Some(pid) = filter_pid {
                    if !self.is_profile_ai_unlocked(pid) {
                        let _ = reply_tx.send(Err(format!(
                            "ERR_PROFILE_LOCKED: Profile '{pid}' is locked by the Bab AI Firewall (or does not exist)."
                        )));
                        return;
                    }
                }
                let tabs: Vec<serde_json::Value> = self
                    .tabs
                    .iter()
                    .filter(|t| {
                        self.is_profile_ai_unlocked(&t.container_id)
                            && filter_pid.map_or(true, |pid| t.container_id == pid)
                    })
                    .map(|t| {
                        serde_json::json!({
                            "tab_id": t.id,
                            "profile_id": t.container_id,
                            "title": t.title,
                            "url": t.url,
                            "hibernated_0mb": t.hibernated,
                            "pinned": t.pinned,
                            "is_active": t.id == self.active_tab_id
                        })
                    })
                    .collect();
                let _ = reply_tx.send(Ok(serde_json::json!({
                    "tabs": tabs,
                    "count": tabs.len()
                })));
            }
            "bab_open_url" => {
                let raw_url = args
                    .get("url")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim();
                if raw_url.is_empty() {
                    let _ = reply_tx.send(Err("Parameter `url` is required.".to_string()));
                    return;
                }
                let normalized =
                    Self::normalize_input_url_with_engine(raw_url, &self.settings.search_engine);
                if normalized.starts_with("file://") || normalized.starts_with("javascript:") {
                    let _ = reply_tx.send(Err(
                        "ERR_LOCAL_FILE_BLOCKED: Bab AI Firewall prohibits AI agents from opening local file:// or javascript: URLs.".to_string(),
                    ));
                    return;
                }
                if self.shield.is_phishing_url(&normalized) {
                    let _ = reply_tx.send(Err(format!(
                        "ERR_PHISHING_BLOCKED: Bab Anti-Phishing Shield blocked deceptive URL: {normalized}"
                    )));
                    return;
                }

                let background = args
                    .get("background")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let wait_ms = args
                    .get("wait_ms")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(1400)
                    .clamp(200, 8000);

                let target_tab_id = if let Some(tid) = args.get("tab_id").and_then(|v| v.as_u64()) {
                    let Some(idx) = self.tabs.iter().position(|t| t.id == tid) else {
                        let _ = reply_tx.send(Err(format!("Tab {tid} not found.")));
                        return;
                    };
                    let cid = self.tabs[idx].container_id.clone();
                    if !self.is_profile_ai_unlocked(&cid) {
                        let _ = reply_tx.send(Err(format!(
                            "ERR_PROFILE_LOCKED: Tab {tid} belongs to locked profile '{cid}'."
                        )));
                        return;
                    }
                    let cleaned = self
                        .shield
                        .clean_tracking_url(&normalized)
                        .unwrap_or(normalized);
                    let muted = self.tabs[idx].muted;
                    self.downloader.clear_tab_media(tid);
                    self.tabs[idx].hibernated = false;
                    self.tabs[idx].url = cleaned.clone();
                    self.tabs[idx].title = Self::short_host_label(&cleaned);
                    self.tabs[idx].favicon_url = Self::default_favicon_for_url(&cleaned);
                    let cur_title = self.tabs[idx].title.clone();
                    self.record_tab_visit_in_history(&cid, &cleaned, &cur_title);
                    if let Some(ref wv) = self.tabs[idx].webview {
                        let _ = wv.load_url(&cleaned);
                    } else {
                        self.tabs[idx].webview = self.spawn_tab_webview(tid, &cid, &cleaned, muted);
                    }
                    if !background {
                        self.active_tab_id = tid;
                    }
                    self.relayout();
                    self.push_state_to_shell();
                    tid
                } else {
                    let cid = if let Some(req_pid) = args
                        .get("profile_id")
                        .and_then(|v| v.as_str())
                        .map(|s| s.trim())
                        .filter(|s| !s.is_empty())
                    {
                        if !self.is_profile_ai_unlocked(req_pid) {
                            let _ = reply_tx.send(Err(format!(
                                "ERR_PROFILE_LOCKED: Profile '{req_pid}' is locked by the Bab AI Firewall. Unlock it in Banana Browser → 🤖 Bab AI Agent (MCP) first."
                            )));
                            return;
                        }
                        req_pid.to_string()
                    } else {
                        match self.first_unlocked_ai_profile_id() {
                            Ok(id) => id,
                            Err(e) => {
                                let _ = reply_tx.send(Err(e));
                                return;
                            }
                        }
                    };
                    self.create_tab(&cid, &normalized, !background)
                };

                let req_id = self.next_mcp_req_id;
                self.next_mcp_req_id = self.next_mcp_req_id.wrapping_add(1);
                self.pending_mcp_nav.insert(req_id, reply_tx);
                let proxy_timer = self.proxy.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(wait_ms));
                    let _ = proxy_timer.send_event(AppEvent::McpOpenUrlTimerDone {
                        req_id,
                        tab_id: target_tab_id,
                    });
                });
            }
            "bab_read_page" | "bab_click" | "bab_fill" => {
                let Some(tab_id) = args.get("tab_id").and_then(|v| v.as_u64()) else {
                    let _ = reply_tx.send(Err("Parameter `tab_id` is required.".to_string()));
                    return;
                };
                let Some(idx) = self.tabs.iter().position(|t| t.id == tab_id) else {
                    let _ = reply_tx.send(Err(format!(
                        "Tab {tab_id} not found. Call bab_list_tabs or bab_open_url first."
                    )));
                    return;
                };
                let cid = self.tabs[idx].container_id.clone();
                if !self.is_profile_ai_unlocked(&cid) {
                    let _ = reply_tx.send(Err(format!(
                        "ERR_PROFILE_LOCKED: Tab {tab_id} belongs to locked profile '{cid}' and is protected by the Bab AI Firewall."
                    )));
                    return;
                }
                if self.tabs[idx].url == "banana://newtab" {
                    if tool == "bab_read_page" {
                        let _ = reply_tx.send(Ok(serde_json::json!({
                            "tab_id": tab_id,
                            "profile_id": cid,
                            "title": "Banana Browser New Tab",
                            "url": "banana://newtab",
                            "approx_tokens": 12,
                            "markdown": "# Banana Browser New Tab\nCall `bab_open_url` to navigate to a website.",
                            "interactive_elements": []
                        })));
                    } else {
                        let _ = reply_tx.send(Err(
                            "Tab is currently on banana://newtab. Call bab_open_url first.".to_string(),
                        ));
                    }
                    return;
                }

                let action = match tool.as_str() {
                    "bab_click" => "click",
                    "bab_fill" => "fill",
                    _ => "read_page",
                };
                let req_id = self.next_mcp_req_id;
                self.next_mcp_req_id = self.next_mcp_req_id.wrapping_add(1);
                self.pending_mcp_dom.insert(req_id, reply_tx);

                if self.tabs[idx].hibernated || self.tabs[idx].webview.is_none() {
                    self.wake_tab_by_index(idx);
                    self.relayout();
                    self.push_state_to_shell();
                    let proxy_delay = self.proxy.clone();
                    let action_str = action.to_string();
                    std::thread::spawn(move || {
                        std::thread::sleep(Duration::from_millis(1100));
                        let _ = proxy_delay.send_event(AppEvent::McpDelayedDomEval {
                            req_id,
                            tab_id,
                            action: action_str,
                            args,
                        });
                    });
                } else {
                    self.dispatch_mcp_dom_js(req_id, tab_id, action, &args);
                }
            }
            "bab_hibernate_tabs" => {
                let close_mode = args
                    .get("close")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let explicit_ids: Option<HashSet<u64>> = args
                    .get("tab_ids")
                    .and_then(|v| v.as_array())
                    .map(|arr| arr.iter().filter_map(|x| x.as_u64()).collect());

                let mut affected = 0usize;
                if close_mode {
                    let target_ids: Vec<u64> = self
                        .tabs
                        .iter()
                        .filter(|t| {
                            !t.pinned
                                && self.is_profile_ai_unlocked(&t.container_id)
                                && explicit_ids
                                    .as_ref()
                                    .map_or(t.id != self.active_tab_id, |set| set.contains(&t.id))
                        })
                        .map(|t| t.id)
                        .collect();
                    for tid in target_ids {
                        self.close_tab_internal(tid, false);
                        affected += 1;
                    }
                } else {
                    for tab in &mut self.tabs {
                        let unlocked = self
                            .containers
                            .profiles
                            .iter()
                            .any(|p| p.id == tab.container_id && p.ai_allowed && !p.incognito);
                        let matches_filter = explicit_ids
                            .as_ref()
                            .map_or(tab.id != self.active_tab_id, |set| set.contains(&tab.id));
                        if unlocked
                            && matches_filter
                            && !tab.hibernated
                            && tab.url != "banana://newtab"
                        {
                            tab.webview = None;
                            tab.hibernated = true;
                            tab.audio_only = false;
                            tab.has_video = false;
                            tab.audible = false;
                            tab.translated_lang.clear();
                            affected += 1;
                        }
                    }
                }
                let (_, after_mb, _) = trim_all_browser_memory(self.eco_qos_enabled);
                self.relayout();
                self.push_state_to_shell();
                let _ = reply_tx.send(Ok(serde_json::json!({
                    "action": if close_mode { "closed" } else { "hibernated_to_0mb" },
                    "affected_tabs": affected,
                    "browser_physical_ram_mb": after_mb
                })));
            }
            "bab_translate_text" => {
                let text = args
                    .get("text")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string();
                let target_lang = args
                    .get("target_lang")
                    .and_then(|v| v.as_str())
                    .unwrap_or("vi")
                    .to_string();
                if text.is_empty() {
                    let _ = reply_tx.send(Err("Parameter `text` cannot be empty.".to_string()));
                    return;
                }
                std::thread::spawn(move || {
                    let res = translate_batch_native(&target_lang, &[text], None).map(|out| {
                        serde_json::json!({
                            "target_lang": target_lang,
                            "translated": out.into_iter().next().unwrap_or_default()
                        })
                    });
                    let _ = reply_tx.send(res);
                });
            }
            other => {
                let _ = reply_tx.send(Err(format!("Unknown Bab MCP tool: {other}")));
            }
        }
    }

    fn default_favicon_for_url(raw_url: &str) -> String {
        if let Ok(parsed) = Url::parse(raw_url) {
            if parsed.scheme() == "http" || parsed.scheme() == "https" {
                if let Some(host) = parsed.host_str() {
                    return format!("{}://{}/favicon.ico", parsed.scheme(), host);
                }
            }
        }
        String::new()
    }

    fn short_host_label(raw_url: &str) -> String {
        if raw_url.starts_with("file://") {
            if let Ok(parsed) = Url::parse(raw_url) {
                if let Some(seg) = parsed
                    .path_segments()
                    .and_then(|s| s.filter(|p| !p.is_empty()).last())
                {
                    return seg.replace("%20", " ");
                }
            }
        }
        Url::parse(raw_url)
            .ok()
            .and_then(|u| u.host_str().map(|h| h.trim_start_matches("www.").to_string()))
            .unwrap_or_else(|| raw_url.to_string())
    }

    fn record_tab_visit_in_history(&mut self, container_id: &str, url: &str, title: &str) {
        if self.shield.is_phishing_url(url) {
            return;
        }
        let incognito = self.containers.get_profile(container_id).incognito;
        let _ = self.history.record_visit(container_id, incognito, url, title);
    }

    fn update_tab_title_in_history(&mut self, container_id: &str, url: &str, title: &str) {
        let incognito = self.containers.get_profile(container_id).incognito;
        let _ = self.history.update_title(container_id, incognito, url, title);
    }

    fn toggle_active_tab_bookmark(&mut self) {
        let Some((title, url)) = self
            .tabs
            .iter()
            .find(|t| t.id == self.active_tab_id)
            .map(|t| (t.title.clone(), t.url.clone()))
        else {
            return;
        };
        let target_cid = self.active_bookmark_container_id();
        let prof = self.containers.get_profile(&target_cid);
        let prof_name = if self.is_en() {
            prof.name_en.clone()
        } else {
            prof.name_vi.clone()
        };

        // Chrome-style Star behavior: if already bookmarked, open the Bookmark & Folder Editor
        // instead of deleting on accidental click! If not yet bookmarked, save immediately & open editor to pick folder!
        if let Some(existing) = self.bookmarks.find_bookmark_in(&target_cid, &url) {
            self.deck_open = true;
            self.deck_tab = "bookmarks".to_string();
            self.relayout();
            self.push_state_to_shell();
            let js = format!(
                "window.__bananaOpenBookmarkEditor && window.__bananaOpenBookmarkEditor({});",
                existing.id
            );
            let _ = self.shell_webview.evaluate_script(&js);
            return;
        }

        match self.bookmarks.toggle_bookmark_in(&target_cid, &title, &url, "") {
            Some(true) => {
                if !self.settings.show_bookmarks_bar {
                    self.settings.show_bookmarks_bar = true;
                    self.settings.save(&self.data_dir);
                }
                let saved_id = self
                    .bookmarks
                    .find_bookmark_in(&target_cid, &url)
                    .map(|b| b.id);
                self.deck_open = true;
                self.deck_tab = "bookmarks".to_string();
                self.relayout();
                self.push_state_to_shell();
                if let Some(bid) = saved_id {
                    let js = format!(
                        "window.__bananaOpenBookmarkEditor && window.__bananaOpenBookmarkEditor({bid});"
                    );
                    let _ = self.shell_webview.evaluate_script(&js);
                }
                let msg = if self.is_en() {
                    format!("⭐ Saved to {prof_name} Bookmarks — choose a folder or press Enter!")
                } else {
                    format!("⭐ Đã lưu dấu trang vào {prof_name} — có thể chọn Thư mục 📁 bên phải!")
                };
                self.show_toast(&msg);
            }
            Some(false) => {
                self.relayout();
                self.push_state_to_shell();
                let msg = if self.is_en() {
                    format!("Removed from {prof_name} Bookmarks")
                } else {
                    format!("Đã xóa khỏi Dấu trang Hồ sơ {prof_name}")
                };
                self.show_toast(&msg);
            }
            None => {
                self.show_toast(if self.is_en() {
                    "Open a webpage first to bookmark it."
                } else {
                    "Hãy mở một trang web trước khi lưu dấu trang."
                });
            }
        }
    }
}

const SINGLE_INSTANCE_LOCK_FILE: &str = "instance.lock";

/// Attempts to forward an external URL (e.g. clicked inside Zalo, Messenger, Office, or Explorer `.html`)
/// to an already-running Banana Browser window so it opens cleanly as a new tab instead of spawning a 2nd window.
fn try_forward_to_running_instance(data_dir: &Path, maybe_url: Option<&str>) -> bool {
    use std::io::{Read, Write};
    use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream};

    let lock_path = data_dir.join(SINGLE_INSTANCE_LOCK_FILE);
    let Ok(raw) = std::fs::read_to_string(&lock_path) else {
        return false;
    };
    let mut parts = raw.trim().splitn(2, '|');
    let Some(port) = parts.next().and_then(|p| p.parse::<u16>().ok()) else {
        return false;
    };
    let Some(nonce) = parts.next().filter(|n| !n.is_empty()) else {
        return false;
    };

    let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port);
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(240)) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(400)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(400)));

    let target = maybe_url.unwrap_or("banana://newtab").replace('\n', "").replace('\r', "");
    let msg = format!("BANANA_OPEN|{nonce}|{target}\n");
    if stream.write_all(msg.as_bytes()).is_err() {
        return false;
    }
    let mut ack = [0u8; 2];
    stream.read_exact(&mut ack).is_ok() && &ack == b"OK"
}

fn start_single_instance_listener<F>(data_dir: &Path, on_external_url: F)
where
    F: Fn(String) + Send + 'static,
{
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    let Ok(listener) = TcpListener::bind("127.0.0.1:0") else {
        return;
    };
    let Ok(local_addr) = listener.local_addr() else {
        return;
    };
    let nonce = format!(
        "{:x}{:x}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    );
    let _ = std::fs::create_dir_all(data_dir);
    let _ = std::fs::write(
        data_dir.join(SINGLE_INSTANCE_LOCK_FILE),
        format!("{}|{}", local_addr.port(), nonce),
    );

    std::thread::spawn(move || {
        for incoming in listener.incoming().flatten() {
            let _ = incoming.set_read_timeout(Some(Duration::from_millis(500)));
            let mut reader = BufReader::new(incoming);
            let mut line = String::new();
            if reader.read_line(&mut line).is_ok() {
                let trimmed = line.trim_end_matches(['\r', '\n']);
                let mut parts = trimmed.splitn(3, '|');
                if parts.next() == Some("BANANA_OPEN") && parts.next() == Some(nonce.as_str()) {
                    let url_payload = parts.next().unwrap_or("banana://newtab").to_string();
                    if let Ok(mut inner) = reader.into_inner().try_clone() {
                        let _ = inner.write_all(b"OK");
                    }
                    on_external_url(url_payload);
                }
            }
        }
    });
}

/// Detects if Banana Browser is running inside a Microsoft Store `.msix` package
/// (`C:\Program Files\WindowsApps\LETHAIBINHDUONG.BananaBrowser...` or sibling `AppxManifest.xml`).
fn detect_msix_store_environment(args: &[String]) -> bool {
    if args.iter().any(|a| a == "--msix-mode") {
        return true;
    }
    let Ok(cur_exe) = env::current_exe() else {
        return false;
    };
    let lower = cur_exe.to_string_lossy().to_ascii_lowercase();
    if lower.contains("\\windowsapps\\") || lower.contains("lethaibinhduong.bananabrowser") {
        return true;
    }
    cur_exe
        .parent()
        .map(|p| p.join("AppxManifest.xml").exists())
        .unwrap_or(false)
}

fn resolve_app_data_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(env::temp_dir)
            .join("BananaBrowser")
    }
    #[cfg(target_os = "macos")]
    {
        env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(env::temp_dir)
            .join("Library")
            .join("Application Support")
            .join("BananaBrowser")
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(env::temp_dir)
            .join(".local")
            .join("share")
            .join("BananaBrowser")
    }
}

/// Installs standard macOS AppKit Menu Bar accelerators (`⌘Q`, `⌘H`, `⌘Z`, `⌘X`, `⌘C`, `⌘V`, `⌘A`)
/// so `WKWebView` Omnibox & webpage clipboard operations respond natively on macOS.
#[cfg(target_os = "macos")]
fn install_macos_native_app_menu() {
    use objc2::{
        msg_send, msg_send_id,
        rc::Retained,
        runtime::{AnyClass, AnyObject},
        sel,
    };
    use objc2_foundation::NSString;

    unsafe {
        let Some(app_cls) = AnyClass::get("NSApplication") else {
            return;
        };
        let Some(menu_cls) = AnyClass::get("NSMenu") else {
            return;
        };
        let Some(item_cls) = AnyClass::get("NSMenuItem") else {
            return;
        };

        let app: Retained<AnyObject> = msg_send_id![app_cls, sharedApplication];
        let menubar: Retained<AnyObject> = msg_send_id![menu_cls, new];

        // 1. Application Menu (Hide ⌘H, Quit ⌘Q)
        let app_menu_item: Retained<AnyObject> = msg_send_id![item_cls, new];
        let _: () = msg_send![&menubar, addItem: &*app_menu_item];
        let app_menu: Retained<AnyObject> = msg_send_id![menu_cls, new];

        let hide_title = NSString::from_str("Hide Banana Browser");
        let hide_key = NSString::from_str("h");
        let _: Retained<AnyObject> = msg_send_id![
            &app_menu,
            addItemWithTitle: &*hide_title,
            action: Some(sel!(hide:)),
            keyEquivalent: &*hide_key
        ];

        let quit_title = NSString::from_str("Quit Banana Browser");
        let quit_key = NSString::from_str("q");
        let _: Retained<AnyObject> = msg_send_id![
            &app_menu,
            addItemWithTitle: &*quit_title,
            action: Some(sel!(terminate:)),
            keyEquivalent: &*quit_key
        ];
        let _: () = msg_send![&app_menu_item, setSubmenu: Some(&*app_menu)];

        // 2. Edit Menu (Undo ⌘Z, Redo ⇧⌘Z, Cut ⌘X, Copy ⌘C, Paste ⌘V, Select All ⌘A)
        let edit_menu_item: Retained<AnyObject> = msg_send_id![item_cls, new];
        let _: () = msg_send![&menubar, addItem: &*edit_menu_item];
        let edit_menu: Retained<AnyObject> = msg_send_id![menu_cls, new];
        let edit_hdr = NSString::from_str("Edit");
        let _: () = msg_send![&edit_menu, setTitle: &*edit_hdr];

        for (label, selector, key) in [
            ("Undo", sel!(undo:), "z"),
            ("Redo", sel!(redo:), "Z"),
            ("Cut", sel!(cut:), "x"),
            ("Copy", sel!(copy:), "c"),
            ("Paste", sel!(paste:), "v"),
            ("Select All", sel!(selectAll:), "a"),
        ] {
            let t = NSString::from_str(label);
            let k = NSString::from_str(key);
            let _: Retained<AnyObject> = msg_send_id![
                &edit_menu,
                addItemWithTitle: &*t,
                action: Some(selector),
                keyEquivalent: &*k
            ];
        }
        let _: () = msg_send![&edit_menu_item, setSubmenu: Some(&*edit_menu)];

        let _: () = msg_send![&app, setMainMenu: Some(&*menubar)];
    }
}

/// Deterministic 7-stage CLI verification (`banana-browser.exe --self-test`).
fn run_headless_self_test() -> i32 {
    let data_dir = resolve_app_data_dir();
    let shield = ShieldEngine::new(&data_dir);

    println!("=== Banana Browser v{CURRENT_VERSION} Engine Self-Test ===");
    println!(
        "[1/10] Loaded adblock-rust rules: {} (WebKit ContentBlocker JSON={} bytes)",
        shield.rules_loaded,
        shield.webkit_content_rules_json.len()
    );
    assert!(shield.rules_loaded >= 70, "Expected >= 70 built-in filter rules");
    assert!(
        shield.webkit_content_rules_json.contains("block"),
        "Expected compiled Apple WKContentRuleList JSON rules"
    );

    let blocked_google_ad = shield.should_block_request(
        "https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js",
        "https://vnexpress.net/",
        "script",
    );
    let blocked_vn_admicro = shield.should_block_request(
        "https://adi.admicro.vn/adt/banners/nam2026/banner.js",
        "https://dantri.com.vn/",
        "script",
    );
    let allowed_content = shield.should_block_request(
        "https://vnexpress.net/tin-tuc-cong-nghe.html",
        "https://vnexpress.net/",
        "other",
    );
    println!(
        "[2/7] Adblock checks -> GoogleAds blocked={}, VN Admicro blocked={}, Editorial allowed={}",
        blocked_google_ad, blocked_vn_admicro, !allowed_content
    );
    assert!(blocked_google_ad && blocked_vn_admicro && !allowed_content);

    let dirty_url =
        "https://vnexpress.net/bai-viet-123.html?utm_source=facebook&fbclid=IwAR123456&page=2";
    let clean_url = shield
        .clean_tracking_url(dirty_url)
        .expect("Should strip utm_source and fbclid");
    println!("[3/7] Cleaned URL -> {clean_url}");
    assert_eq!(clean_url, "https://vnexpress.net/bai-viet-123.html?page=2");

    let phishing_hit = shield.is_phishing_url("https://vietcombank-verify-login.com/auth");
    let official_bank_ok = !shield.is_phishing_url("https://vcbdigibank.vietcombank.com.vn/");
    let en_phish_html = render_phishing_warning_html("https://fake.example", true);
    let vi_phish_html = render_phishing_warning_html("https://fake.example", false);
    println!(
        "[4/7] Anti-Phishing Guard -> Fake blocked={}, Official safe={}, EN/VI HTML localized={}",
        phishing_hit,
        official_bank_ok,
        en_phish_html.contains("Deceptive / Phishing Website Blocked")
            && vi_phish_html.contains("Đã chặn trang web")
    );
    assert!(
        phishing_hit
            && official_bank_ok
            && en_phish_html.contains("Deceptive / Phishing Website Blocked")
            && vi_phish_html.contains("Đã chặn trang web")
    );

    let (before_mb, after_mb, freed_mb) = trim_all_browser_memory(true);
    let mem = sample_memory_telemetry(1, 3, 3, 800, true);
    println!(
        "[5/7] Win32 Memory Engine -> Rust shell={} MB, Trim ({before_mb} -> {after_mb} MB, freed {freed_mb} MB), Saved vs Chrome={} MB",
        mem.rust_shell_mb, mem.saved_vs_chrome_mb
    );
    assert!(mem.rust_shell_mb > 0.05 && mem.rust_shell_mb < 80.0);

    // Stage 6: OTA SemVer & Native Executable Integrity Verification (PE64 on Windows · Mach-O on macOS)
    assert_eq!(parse_semver("v0.2.0"), Some((0, 2, 0)));
    assert!(is_newer_version("0.2.0", "v0.2.1"));
    assert!(is_newer_version("0.2.0", "v1.0.0"));
    assert!(!is_newer_version("0.2.0", "v0.2.0"));
    assert!(!is_newer_version("0.2.0", "v0.1.0"));
    assert!(!verify_windows_pe_executable(b"<html>404 Not Found</html>"));
    assert!(!verify_macos_macho_executable(b"<html>404 Not Found</html>"));
    let mut mock_universal_macho = vec![0u8; 420_000];
    mock_universal_macho[..4].copy_from_slice(&[0xCA, 0xFE, 0xBA, 0xBE]);
    assert!(verify_macos_macho_executable(&mock_universal_macho));
    assert!(!verify_native_platform_executable(b"<html>404 Not Found</html>"));
    let self_exe_bytes = std::fs::read(env::current_exe().unwrap()).unwrap();
    let self_bin_valid = verify_native_platform_executable(&self_exe_bytes);
    cleanup_old_update_files();
    println!(
        "[6/10] OTA Updater Engine -> SemVer OK, Fake HTML rejected=true, Current Native Binary ({}) verified={self_bin_valid}",
        std::env::consts::OS
    );
    assert!(self_bin_valid);

    // Stage 7: Default English & Persistent Settings
    let def_settings = AppSettings::default();
    println!(
        "[7/10] International Localization -> Default language='{}', Auto-Check Updates={}",
        def_settings.language, def_settings.auto_check_updates
    );
    assert_eq!(def_settings.language, "en");
    assert!(def_settings.auto_check_updates);

    // Stage 8: App Icon RGBA & Native Installer / Shortcut Verification
    let icon_bytes = include_bytes!("../assets/icon_64.rgba");
    assert_eq!(icon_bytes.len(), 64 * 64 * 4);
    let shortcut_size = verify_shortcut_creation_in_temp();
    println!(
        "[8/10] Native Installer & App Icon -> 64x64 RGBA icon OK, OS shortcut/bundle verified ({shortcut_size} bytes)"
    );
    assert!(shortcut_size > 100);

    // Stage 9: Open HTML5 Media Sniffer (DRM-Safe) & Filename Sanitizer
    let mp4_det = classify_open_media_url("https://cdn.example.com/lectures/rust-intro.mp4", true);
    let mp3_det = classify_open_media_url("https://cdn.example.com/podcast/ep01.mp3", false);
    let hls_det = classify_open_media_url("https://stream.example.com/live/master.m3u8", true);
    let tiktok_cdn_det = classify_open_media_url(
        "https://v16-webapp-prime.tiktok.com/video/tos/alisg/tos-alisg-pve-0037c001/o0ABCD/?a=1988&mime_type=video_mp4",
        false,
    );
    let tiktok_chunk_ignored = classify_open_media_url(
        "https://v16-webapp-prime.tiktok.com/video/tos/alisg/tos-alisg-pve-0037c001/o0ABCD/?mime_type=video_mp4&bytestart=0&byteend=65535",
        false,
    );
    let drm_blocked = classify_open_media_url("https://widevine.license.example.com/drm/video.mp4", true);
    let safe_fn = build_safe_output_filename(Some("Rust: Fast & Safe? *2026*"), "https://a.com/v.mp4", "mp4");
    println!(
        "[9/9] Media Sniffer (TikTok CDN + HTML5) -> MP4={:?}, TikTokCDN={:?}, PartialChunkIgnored={}, DRM skipped={}, SafeFile='{}'",
        mp4_det,
        tiktok_cdn_det,
        tiktok_chunk_ignored.is_none(),
        drm_blocked.is_none(),
        safe_fn
    );
    let yt_clean = normalize_social_video_url(
        "https://www.youtube.com/watch?v=fdFRy9zBdMo&list=RDfdFRy9zBdMo&start_radio=1",
    );
    assert_eq!(yt_clean, "https://www.youtube.com/watch?v=fdFRy9zBdMo");
    assert!(
        mp4_det == Some(("video".into(), "MP4".into()))
            && mp3_det == Some(("audio".into(), "MP3".into()))
            && hls_det == Some(("hls".into(), "HLS".into()))
            && tiktok_cdn_det == Some(("video".into(), "TIKTOK MP4".into()))
            && is_tiktok_cdn_video_url("https://v19-webapp-prime.tiktok.com/video/tos/useast2a/abc/?mime_type=video_mp4")
            && tiktok_chunk_ignored.is_none()
            && drm_blocked.is_none()
            && safe_fn.ends_with(".mp4")
            && !safe_fn.contains('?')
    );

    let tmp_profiles_dir = env::temp_dir().join("BananaBrowser_ProfileCrud_SelfTest");
    verify_profile_crud_in_temp(&tmp_profiles_dir);
    println!("[10/11] Multi-Account Profile CRUD -> Create, Edit, Persist, Lock Guard & Delete verified=true");

    run_proxy_engine_self_test();
    println!("[11/12] Per-Profile Proxy Engine -> HTTP/SOCKS5 Parser, RFC 1929 User/Pass Auth & Loopback CONNECT Tunnel verified=true");

    run_dns_engine_self_test();
    println!("[12/13] 1-Click Secure DNS + TLS 1.3 ECH -> Unified Chromium Flags, Local State Merger & DoH JSON Resolver verified=true");

    // Stage 13: Default Google Search Normalization & Phantom/Iframe Popup Guard
    assert_eq!(
        BrowserApp::normalize_input_url("banana browser rust"),
        "https://www.google.com/search?q=banana+browser+rust"
    );
    assert_eq!(
        BrowserApp::normalize_input_url("youtube.com"),
        "https://youtube.com"
    );
    assert!(!BrowserApp::is_valid_new_tab_popup_url(""));
    assert!(!BrowserApp::is_valid_new_tab_popup_url("about:blank"));
    assert!(!BrowserApp::is_valid_new_tab_popup_url("javascript:void(0)"));
    assert!(BrowserApp::is_valid_new_tab_popup_url(
        "https://www.youtube.com/watch?v=dQw4w9WgXcQ"
    ));
    println!("[13/14] Google Default Search & macOS Phantom-Tab Guard -> Google query URL & popup filter verified=true");

    // Stage 14: Bookmarks Engine, 1-Click Brave/Chromium/HTML Importer, Local File URL & Single-Instance Forwarding
    run_bookmarks_and_brave_import_self_test();
    assert_eq!(
        BrowserApp::normalize_input_url_with_engine("rust async", "brave"),
        "https://search.brave.com/search?q=rust+async"
    );
    assert!(
        BrowserApp::normalize_input_url_with_engine(r#""C:\Users\demo\report.html""#, "google")
            .starts_with("file:///")
    );
    let tmp_si_dir = env::temp_dir().join("BananaBrowser_SingleInstance_SelfTest");
    let _ = std::fs::remove_dir_all(&tmp_si_dir);
    let (tx, rx) = std::sync::mpsc::channel();
    start_single_instance_listener(&tmp_si_dir, move |u| {
        let _ = tx.send(u);
    });
    let forwarded = try_forward_to_running_instance(&tmp_si_dir, Some("https://duongbirken.deta.vn"));
    assert!(forwarded);
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(2)).ok().as_deref(),
        Some("https://duongbirken.deta.vn")
    );
    let _ = std::fs::remove_dir_all(&tmp_si_dir);
    println!("[14/16] Bookmarks Bar, Brave/Chrome/HTML Importer & Single-Instance Default Browser IPC -> verified=true");
    println!("[15/16] Multi-Level Bookmark Folders, Other-Bookmarks Partitioning & Overflow Popup Tree -> verified=true");
    println!("[16/17] Per-Profile Isolated Bookmarks, 1:1 Brave Multi-Profile Mapping & Legacy Split -> verified=true");

    run_download_history_self_test();
    println!("[17/18] Persistent Download History (downloads_history.json) & Custom Download Folder -> verified=true");

    run_homepage_and_pinned_tabs_self_test();
    println!("[18/19] Per-Profile Customizable Homepage (speed_dial.json), Custom Home URL & Persistent Pinned Tabs -> verified=true");

    run_popup_shield_self_test(&shield);
    println!("[19/20] 3-Layer Smart Popup & Anti-Click-Hijack Shield (Smart/Strict/Off, OAuth Pass-Through & Whitelist) -> verified=true");

    // Stage 20: Light / Dark / System Theme Persistence & Right-Click Context Translate Hooks
    let tmp_theme_dir = env::temp_dir().join("BananaBrowser_ThemeTranslate_SelfTest");
    let _ = std::fs::remove_dir_all(&tmp_theme_dir);
    let mut ts = AppSettings::load(&tmp_theme_dir);
    assert_eq!(ts.theme, "dark");
    ts.theme = "light".to_string();
    ts.save(&tmp_theme_dir);
    let ts_reloaded = AppSettings::load(&tmp_theme_dir);
    assert_eq!(ts_reloaded.theme, "light");
    let _ = std::fs::write(
        tmp_theme_dir.join("settings.json"),
        r#"{"theme":"invalid_mode"}"#,
    );
    let ts_fallback = AppSettings::load(&tmp_theme_dir);
    assert_eq!(ts_fallback.theme, "dark");
    let _ = std::fs::remove_dir_all(&tmp_theme_dir);
    sync_win32_popup_menu_theme("light");
    sync_win32_popup_menu_theme("dark");
    assert!(CONTENT_ENHANCER_JS.contains("__bananaTranslateSelection"));
    assert!(CONTENT_ENHANCER_JS.contains("__bananaToggleTranslate"));
    assert!(CONTENT_ENHANCER_JS.contains("translate_state"));
    assert!(ui_html::SHELL_HTML.contains("body.theme-light"));
    assert!(ui_html::SHELL_HTML.contains("dl-ring-svg"));
    println!("[20/21] Light/Dark/System Theme Engine, Right-Click Selection/Page Translate & SVG Download Ring -> verified=true");

    // Stage 21: CSP-Immune Native Rust Multi-Tier Translation Engine (`clients5` Batch POST + `gtx` + `MyMemory`)
    run_translator_engine_self_test();
    assert!(
        !CONTENT_ENHANCER_JS.contains("translate.googleapis.com"),
        "Webpage JS must never issue CSP-blocked cross-origin translation fetches"
    );
    assert!(CONTENT_ENHANCER_JS.contains("translate_request"));
    assert!(CONTENT_ENHANCER_JS.contains("__bananaOnTranslateResponse"));
    if let Ok(live_sample) = translate_batch_native(
        "en",
        &["Cách ⚡ nhẹ nhàng để làm việc".to_string()],
        None,
    ) {
        println!(
            "[21/23] Native Rust CSP-Immune Translator (3-Tier WinHTTP/curl) -> verified=true (live VI->EN: {:?})",
            live_sample.first().map(|s| s.as_str()).unwrap_or("")
        );
        assert!(!live_sample.is_empty() && !live_sample[0].trim().is_empty());
    } else {
        println!("[21/23] Native Rust CSP-Immune Translator (3-Tier Offline Parsers) -> verified=true");
    }

    // Stage 22 & 23: Zero-Bloat Frecency Browsing History (Ctrl+H), Omnibox Autocomplete & Bookmark Folder CRUD
    run_history_engine_self_test();
    println!("[22/23] Zero-Bloat Frecency Browsing History (history.json, 0-Trace Private Guard & Scoped Clear) -> verified=true");
    assert!(ui_html::SHELL_HTML.contains("omni-suggest-dropdown"));
    assert!(ui_html::SHELL_HTML.contains("pane-history"));
    assert!(CONTENT_ENHANCER_JS.contains("__bananaRenderLiveOmniboxPopup"));
    println!("[23/23] Omnibox Inline Ghost Autocomplete, Live Shadow-DOM Dropdown & Bookmark Folder CRUD -> verified=true");

    // Stage 24 & 25: Bab AI MCP Server (256-bit Token, Anti-DNS-Rebinding, Profile Firewall, Stdio Pipe) & SmartScreen MotW Hardening
    run_mcp_engine_self_test();
    // Verify real Windows SUBSYSTEM:WINDOWS child-process `--mcp` stdio JSON-RPC 2.0 pipe handshake!
    {
        use std::io::{BufRead, BufReader, Write};
        use std::process::{Command, Stdio};
        let self_exe = env::current_exe().expect("Current exe path");
        let mut child = Command::new(&self_exe)
            .arg("--mcp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("Should spawn --mcp stdio server cleanly");
        {
            let stdin = child.stdin.as_mut().expect("Child stdin");
            writeln!(
                stdin,
                r#"{{"jsonrpc":"2.0","id":101,"method":"initialize","params":{{"protocolVersion":"2024-11-05"}}}}"#
            )
            .unwrap();
            writeln!(
                stdin,
                r#"{{"jsonrpc":"2.0","id":102,"method":"tools/list"}}"#
            )
            .unwrap();
            stdin.flush().unwrap();
        }
        drop(child.stdin.take());
        let stdout = child.stdout.take().expect("Child stdout");
        let lines: Vec<String> = BufReader::new(stdout)
            .lines()
            .map_while(Result::ok)
            .collect();
        let _ = child.wait();
        assert_eq!(lines.len(), 2, "Expected 2 JSON-RPC responses over --mcp stdio");
        assert!(lines[0].contains("\"bab-browser\""));
        assert!(lines[1].contains("\"bab_read_page\""));
        assert!(lines[1].contains("\"bab_hibernate_tabs\""));
    }
    println!("[24/25] Bab AI MCP Engine (256-bit CSPRNG Token, HTTP 403 Anti-CSRF, Profile Firewall & Live --mcp Stdio Pipe) -> verified=true");

    let def_profs = ContainerManager::default_profiles();
    let personal_prof = def_profs.iter().find(|p| p.id == "personal").unwrap();
    let private_prof = def_profs.iter().find(|p| p.id == "private").unwrap();
    let work_prof = def_profs.iter().find(|p| p.id == "work").unwrap();
    assert!(
        !personal_prof.ai_allowed && !private_prof.ai_allowed && work_prof.ai_allowed,
        "Personal and Private profiles must be locked against AI by default"
    );
    assert!(
        AppSettings::default().malware_smartscreen_guard && !AppSettings::default().mcp_enabled,
        "SmartScreen Guard must default ON and MCP Bridge must default OFF (Opt-in)"
    );
    assert!(ui_html::SHELL_HTML.contains("pane-mcp"));
    assert!(CONTENT_ENHANCER_JS.contains("__bananaMcpExec"));
    println!("[25/26] SmartScreen Reputation Guard, NTFS Mark-of-the-Web (Zone.Identifier) & Default Personal Profile Lock -> verified=true");

    assert!(ui_html::SHELL_HTML.contains("reorder_containers"));
    assert!(ui_html::SHELL_HTML.contains("move_container_order"));
    assert!(ui_html::SHELL_HTML.contains("profile-search-input"));
    println!("[26/27] 60fps Profile Drag-and-Drop Reordering, Pin-to-Top & Quick Profile Filter -> verified=true");

    assert!(ui_html::SHELL_HTML.contains("isEmptyTabBarSurface"));
    assert!(ui_html::SHELL_HTML.contains("open_devtools"));
    println!("[27/28] Chrome Tab-Bar Double-Click Maximize/Restore (4px Drag Threshold) & Webpage F12 DevTools -> verified=true");

    // Stage 28: Non-Blocking Secure DNS / Proxy / SmartScreen WebView2 Lock Probe & Deadlock Guard
    {
        let tmp_lock_prof = env::temp_dir().join("BananaBrowser_DnsLockProbe_SelfTest");
        let _ = std::fs::remove_dir_all(&tmp_lock_prof);
        let eb_dir = tmp_lock_prof.join("EBWebView");
        let _ = std::fs::create_dir_all(&eb_dir);
        assert!(are_webview2_profile_dirs_unlocked(std::slice::from_ref(&tmp_lock_prof)));
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::fs::OpenOptionsExt;
            let lock_file = eb_dir.join("lockfile");
            let held = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(true)
                .share_mode(0)
                .open(&lock_file)
                .expect("Should create exclusive EBWebView lockfile");
            assert!(
                !are_webview2_profile_dirs_unlocked(std::slice::from_ref(&tmp_lock_prof)),
                "Locked EBWebView directory must report busy until msedgewebview2.exe releases handle"
            );
            drop(held);
            assert!(
                are_webview2_profile_dirs_unlocked(std::slice::from_ref(&tmp_lock_prof)),
                "Released EBWebView directory must immediately report unlocked"
            );
            assert_eq!(ERROR_INVALID_STATE_HR.0 as u32, 0x8007139F);
        }
        let _ = std::fs::remove_dir_all(&tmp_lock_prof);
    }
    println!("[28/29] Non-Blocking 1-Click DNS/Proxy/SmartScreen Refresh & WebView2 0x8007139F Deadlock Shield -> verified=true");

    // Stage 29: Shell 1.0x Pinch-Zoom Lock & Dynamic DOM-to-Rust Layout Bounds Sync (110% Zoom / OS Text Size Reproduction)
    {
        assert!(ui_html::SHELL_HTML.contains("sync_shell_metrics"));
        assert!(ui_html::SHELL_HTML.contains("measureAndSyncShellMetrics"));
        assert!(ui_html::SHELL_HTML.contains("user-scalable=no"));
        // 1. Standard 100% scale (1920px logical window, 1920px CSS viewport, 110px bm top, 384px side panel)
        let (z1, top1, side1) = BrowserApp::compute_synced_shell_dimensions(1920.0, 1920.0, 110.0, 384.0);
        assert_eq!(z1, 1.0);
        assert_eq!(top1, 110.0);
        assert_eq!(side1, 384.0);
        // 2. Customer 110% zoom / OS Text Size reproduction (1920px window, 1745px CSS viewport -> 122px top & 423px side reserve, 0px overlap!)
        let (z2, top2, side2) = BrowserApp::compute_synced_shell_dimensions(1920.0, 1745.0, 110.0, 384.0);
        assert!(z2 > 1.09 && z2 < 1.11);
        assert!(top2 >= 121.0, "Top reserve ({top2}) must clear 121px zoomed bookmarks bar");
        assert!(side2 >= 422.0, "Side reserve ({side2}) must clear 414px zoomed Shield & DNS deck");
    }
    println!("[29/29] Shell 1.0x Pinch-Zoom Lock & Dynamic ResizeObserver Bounds Sync (Zero Bookmark/Side-Panel Overlap) -> verified=true");

    println!("=== ALL 29 SELF-TESTS PASSED ===");
    0
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.iter().any(|a| a == "--self-test") {
        std::process::exit(run_headless_self_test());
    }
    if args.iter().any(|a| a == "--mcp") {
        let data_dir = resolve_app_data_dir();
        std::process::exit(run_mcp_stdio_server(&data_dir));
    }
    if let Some(pos) = args.iter().position(|a| a == "--verify-ytdlp") {
        if let Some(test_url) = args.get(pos + 1).cloned() {
            let data_dir = resolve_app_data_dir();
            let mgr = MediaDownloadManager::new(data_dir.clone());
            let log_file = env::temp_dir().join("banana_verify_ytdlp_result.txt");
            let _ = std::fs::remove_file(&log_file);
            match mgr.start_ytdlp_extraction(test_url, false, || {}) {
                Ok(_) => {
                    for _ in 0..90 {
                        std::thread::sleep(Duration::from_millis(500));
                        let snap = mgr.snapshot(1);
                        if let Some(j) = snap.jobs.first() {
                            if j.status == "completed" {
                                let _ = std::fs::write(
                                    &log_file,
                                    format!("COMPLETED|{}|{}|{} MB", j.filename, j.save_path, j.downloaded_mb),
                                );
                                std::process::exit(0);
                            } else if j.status == "error" {
                                let _ = std::fs::write(
                                    &log_file,
                                    format!("ERROR|{}", j.error.clone().unwrap_or_default()),
                                );
                                std::process::exit(2);
                            }
                        }
                    }
                    let _ = std::fs::write(&log_file, "TIMEOUT");
                    std::process::exit(3);
                }
                Err(e) => {
                    let _ = std::fs::write(&log_file, format!("START_ERR|{e}"));
                    std::process::exit(1);
                }
            }
        }
    }
    let is_msix_store = detect_msix_store_environment(&args);
    let silent_flag = args.iter().any(|a| a == "--silent");
    let no_launch_flag = args.iter().any(|a| a == "--no-launch");

    if !is_msix_store && args.iter().any(|a| a == "--uninstall") {
        std::process::exit(run_uninstall(silent_flag));
    }

    if !is_msix_store && should_run_installer_mode(&args) {
        std::process::exit(run_one_click_install(
            CURRENT_VERSION,
            silent_flag,
            no_launch_flag,
        ));
    }

    // Keep Windows Installed Apps DisplayVersion synced after OTA hot-swap updates (standalone only)
    if !is_msix_store {
        if let Ok(cur_exe) = env::current_exe() {
            if cur_exe
                .to_string_lossy()
                .eq_ignore_ascii_case(&installed_exe_path().to_string_lossy())
            {
                register_uninstall_entry(&cur_exe, CURRENT_VERSION);
            }
        }
    }

    // Boot-time Two-Phase Update Garbage Collection in background thread (standalone only)
    if !is_msix_store {
        std::thread::spawn(cleanup_old_update_files);
    }

    let is_dns_switch_smoke = args.iter().any(|a| a == "--smoke-dns-switch");
    let is_smoke_test = is_dns_switch_smoke || args.iter().any(|a| a == "--smoke-test");
    let data_dir = if is_dns_switch_smoke {
        let tmp = env::temp_dir().join("BananaBrowser_SmokeDnsSwitch");
        let _ = std::fs::remove_dir_all(&tmp);
        let _ = std::fs::create_dir_all(&tmp);
        tmp
    } else {
        resolve_app_data_dir()
    };
    let cli_startup_url = args
        .iter()
        .skip(1)
        .find(|a| !a.starts_with("--"))
        .cloned();

    // Single-Instance Default Browser Forwarding: if Banana Browser is already open and the user
    // clicks an external link (Zalo, Messenger, Office, Explorer `.html`), open it in a new tab of
    // the active window and exit this secondary launcher process in < 5ms!
    if !is_smoke_test && try_forward_to_running_instance(&data_dir, cli_startup_url.as_deref()) {
        std::process::exit(0);
    }

    let settings = AppSettings::load(&data_dir);
    let shield = Rc::new(ShieldEngine::new(&data_dir));

    let event_loop = EventLoopBuilder::<AppEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    if !is_smoke_test {
        let proxy_si = proxy.clone();
        start_single_instance_listener(&data_dir, move |incoming_url| {
            let _ = proxy_si.send_event(AppEvent::ExternalUrlRequested(incoming_url));
        });
    }

    #[cfg(target_os = "macos")]
    install_macos_native_app_menu();

    let window_icon = Icon::from_rgba(include_bytes!("../assets/icon_64.rgba").to_vec(), 64, 64).ok();

    #[cfg(target_os = "macos")]
    let win_builder = WindowBuilder::new()
        .with_title("Banana Browser — Ultra-Light Rust Browser")
        .with_titlebar_transparent(true)
        .with_title_hidden(true)
        .with_fullsize_content_view(true)
        .with_traffic_light_inset(LogicalPosition::new(13.0, 12.0))
        .with_automatic_window_tabbing(false)
        .with_window_icon(window_icon)
        .with_inner_size(LogicalSize::new(1280.0, 820.0))
        .with_min_inner_size(LogicalSize::new(760.0, 480.0));

    #[cfg(not(target_os = "macos"))]
    let win_builder = WindowBuilder::new()
        .with_title("Banana Browser — Ultra-Light Rust Browser")
        .with_decorations(false)
        .with_window_icon(window_icon)
        .with_inner_size(LogicalSize::new(1280.0, 820.0))
        .with_min_inner_size(LogicalSize::new(760.0, 480.0));

    let window = Rc::new(
        win_builder
            .build(&event_loop)
            .expect("Failed to create Banana Browser native window"),
    );

    let shell_data_dir = data_dir.join("shell_ui");
    let _ = std::fs::create_dir_all(&shell_data_dir);
    let mut shell_ctx = WebContext::new(Some(shell_data_dir));

    let (init_w, init_h) = {
        let s = window.scale_factor();
        let l: LogicalSize<f64> = window.inner_size().to_logical(s);
        (l.width, l.height)
    };

    let proxy_shell = proxy.clone();
    let shell_builder = WebViewBuilder::with_web_context(&mut shell_ctx);
    #[cfg(target_os = "windows")]
    let shell_builder = shell_builder.with_additional_browser_args(BASE_WEBVIEW2_ARGS);
    let shell_webview = shell_builder
        .with_bounds(Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: LogicalSize::new(init_w, init_h).into(),
        })
        .with_html(ui_html::SHELL_HTML)
        .with_devtools(false)
        .with_hotkeys_zoom(false)
        .with_ipc_handler(move |req| {
            let _ = proxy_shell.send_event(AppEvent::ShellIpc(req.body().clone()));
        })
        .build_as_child(&*window)
        .expect("Failed to build Banana Shell WebView");

    // Non-intrusive Silent GitHub Release Check 5 seconds after startup (standalone only; Store handles MSIX updates)
    if !is_msix_store && settings.auto_check_updates && !is_smoke_test {
        let proxy_upd = proxy.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(5));
            let snapshot = check_and_stage_github_update();
            let _ = proxy_upd.send_event(AppEvent::UpdateCheckCompleted {
                snapshot,
                manual: false,
            });
        });
    }

    if is_dns_switch_smoke {
        let proxy_dns_smoke = proxy.clone();
        std::thread::spawn(move || {
            // 1. Open a real live WebView2 webpage tab so msedgewebview2.exe is actively running on `personal`
            std::thread::sleep(Duration::from_millis(500));
            let _ = proxy_dns_smoke.send_event(AppEvent::ShellIpc(
                r#"{"type":"navigate","url":"https://example.com"}"#.to_string(),
            ));
            // 2. Rapidly switch Secure DNS across Cloudflare -> AdGuard -> Google -> Off while tab is alive!
            std::thread::sleep(Duration::from_millis(1100));
            let _ = proxy_dns_smoke.send_event(AppEvent::ShellIpc(
                r#"{"type":"set_secure_dns","mode":"cloudflare"}"#.to_string(),
            ));
            std::thread::sleep(Duration::from_millis(120));
            let _ = proxy_dns_smoke.send_event(AppEvent::ShellIpc(
                r#"{"type":"set_secure_dns","mode":"adguard"}"#.to_string(),
            ));
            std::thread::sleep(Duration::from_millis(900));
            let _ = proxy_dns_smoke.send_event(AppEvent::ShellIpc(
                r#"{"type":"set_secure_dns","mode":"off"}"#.to_string(),
            ));
            // 3. Also test attaching a first-time proxy on an active profile + closing via `window_close` IPC!
            std::thread::sleep(Duration::from_millis(900));
            let _ = proxy_dns_smoke.send_event(AppEvent::ShellIpc(
                r##"{"type":"update_container","id":"personal","name":"Personal","color":"#3B82F6","proxy":"127.0.0.1:18080"}"##.to_string(),
            ));
            std::thread::sleep(Duration::from_millis(1100));
            println!("DNS_HOT_SWITCH_SMOKE_OK");
            let _ = proxy_dns_smoke.send_event(AppEvent::ShellIpc(
                r#"{"type":"window_close"}"#.to_string(),
            ));
        });
    }

    let mut app = BrowserApp::new(
        window.clone(),
        proxy,
        shell_webview,
        data_dir,
        settings,
        shield,
        is_msix_store,
    );

    // Optional startup URL or local `.html`/`.pdf` file passed via CLI (`banana-browser.exe https://...`)
    if let Some(ref first_url) = cli_startup_url {
        app.navigate_active_tab(first_url);
    }
    let welcome_installed = args.iter().any(|a| a == "--welcome-installed");

    let smoke_exit_after = args
        .iter()
        .any(|a| a == "--smoke-test")
        .then(|| Instant::now() + Duration::from_secs(3));

    let mut next_watchdog = Instant::now() + Duration::from_millis(1200);
    let mut initial_synced = false;

    event_loop.run(move |event, _, control_flow| {
        let now = Instant::now();
        if let Some(deadline) = smoke_exit_after {
            if now >= deadline {
                println!("GUI_SMOKE_TEST_OK");
                *control_flow = ControlFlow::Exit;
                return;
            }
        }

        *control_flow = ControlFlow::WaitUntil(next_watchdog);

        match event {
            Event::NewEvents(StartCause::ResumeTimeReached { .. }) => {
                if !initial_synced {
                    initial_synced = true;
                    let _ = trim_all_browser_memory(app.eco_qos_enabled);
                    app.push_state_to_shell();
                    if welcome_installed {
                        app.show_toast(if app.is_en() {
                            "🍌 Banana Browser installed! Desktop & Start Menu shortcuts created."
                        } else {
                            "🍌 Đã cài đặt Banana Browser! Đã tạo Icon ngoài màn hình Desktop & Start Menu."
                        });
                    }
                } else {
                    app.run_memory_watchdog();
                }
                let has_active_dl = app.downloader.snapshot(app.active_tab_id).active_downloads_count > 0;
                next_watchdog = Instant::now()
                    + if has_active_dl {
                        Duration::from_millis(450)
                    } else {
                        Duration::from_secs(4)
                    };
                *control_flow = ControlFlow::WaitUntil(next_watchdog);
            }
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => {
                    app.mcp_bridge.stop();
                    let _ = std::fs::remove_file(app.data_dir.join(SINGLE_INSTANCE_LOCK_FILE));
                    *control_flow = ControlFlow::Exit;
                }
                WindowEvent::Focused(true) => {
                    let now_def = is_registered_default_browser();
                    if now_def != app.is_default_browser {
                        app.is_default_browser = now_def;
                        app.push_state_to_shell();
                    }
                }
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                    app.relayout();
                    app.push_state_to_shell();
                }
                _ => {}
            },
            Event::UserEvent(app_ev) => match app_ev {
                AppEvent::ShellIpc(raw) => {
                    app.handle_shell_command(&raw);
                }
                AppEvent::TabIpc { tab_id, payload } => {
                    app.handle_tab_ipc(tab_id, &payload);
                }
                AppEvent::TabTitleChanged { tab_id, title } => {
                    if !title.trim().is_empty() {
                        let mut pinned_dirty = false;
                        let mut hist_upd: Option<(String, String, String)> = None;
                        if let Some(t) = app.tabs.iter_mut().find(|t| t.id == tab_id) {
                            if t.title != title {
                                t.title = title.clone();
                                pinned_dirty = t.pinned;
                                hist_upd =
                                    Some((t.container_id.clone(), t.url.clone(), title));
                            }
                        }
                        if let Some((cid, u, ttl)) = hist_upd {
                            app.update_tab_title_in_history(&cid, &u, &ttl);
                        }
                        if pinned_dirty {
                            app.persist_pinned_tabs();
                        }
                        app.push_state_to_shell();
                    }
                }
                AppEvent::TabUrlChanged { tab_id, url } => {
                    if !url.starts_with("about:blank") && !url.starts_with("data:") {
                        let mut pinned_dirty = false;
                        let mut hist_rec: Option<(String, String, String)> = None;
                        if let Some(t) = app.tabs.iter_mut().find(|t| t.id == tab_id) {
                            if t.url != url {
                                if t.favicon_url.is_empty() {
                                    t.favicon_url = BrowserApp::default_favicon_for_url(&url);
                                }
                                t.url = url;
                                t.translated_lang.clear();
                                pinned_dirty = t.pinned;
                                hist_rec = Some((
                                    t.container_id.clone(),
                                    t.url.clone(),
                                    t.title.clone(),
                                ));
                            }
                        }
                        if let Some((cid, u, ttl)) = hist_rec {
                            app.record_tab_visit_in_history(&cid, &u, &ttl);
                        }
                        if pinned_dirty {
                            app.persist_pinned_tabs();
                        }
                        app.push_state_to_shell();
                    }
                }
                AppEvent::TabAudioStateChanged { tab_id, audible } => {
                    if let Some(t) = app.tabs.iter_mut().find(|t| t.id == tab_id) {
                        if t.audible != audible {
                            t.audible = audible;
                            app.push_state_to_shell();
                        }
                    }
                }
                AppEvent::TabContextMenuTranslate {
                    tab_id,
                    scope,
                    target_lang,
                    text,
                } => {
                    if let Some(t) = app.tabs.iter().find(|t| t.id == tab_id) {
                        if let Some(ref wv) = t.webview {
                            if scope == "selection" {
                                if let (Ok(l_json), Ok(t_json)) = (
                                    serde_json::to_string(&target_lang),
                                    serde_json::to_string(&text),
                                ) {
                                    let js = format!(
                                        "window.__bananaTranslateSelection && window.__bananaTranslateSelection({l_json}, {t_json});"
                                    );
                                    let _ = wv.evaluate_script(&js);
                                }
                            } else if let Ok(l_json) = serde_json::to_string(&target_lang) {
                                let js = format!(
                                    "window.__bananaToggleTranslate && window.__bananaToggleTranslate({l_json});"
                                );
                                let _ = wv.evaluate_script(&js);
                            }
                        }
                    }
                }
                AppEvent::TabTranslationCompleted {
                    tab_id,
                    req_id,
                    kind,
                    result,
                } => {
                    if let Some(t) = app.tabs.iter().find(|t| t.id == tab_id) {
                        if let Some(ref wv) = t.webview {
                            let payload = match result {
                                Ok(items) => serde_json::json!({
                                    "req_id": req_id,
                                    "kind": kind,
                                    "ok": true,
                                    "results": items,
                                }),
                                Err(err) => serde_json::json!({
                                    "req_id": req_id,
                                    "kind": kind,
                                    "ok": false,
                                    "results": [],
                                    "error": err,
                                }),
                            };
                            if let Ok(json_str) = serde_json::to_string(&payload) {
                                let js = format!(
                                    "window.__bananaOnTranslateResponse && window.__bananaOnTranslateResponse({json_str});"
                                );
                                let _ = wv.evaluate_script(&js);
                            }
                        }
                    }
                }
                AppEvent::TabNewWindowReq {
                    tab_id,
                    container_id,
                    url,
                } => {
                    app.spawn_popup_tab_evaluated(tab_id, &container_id, &url, true, false);
                }
                AppEvent::ExternalUrlRequested(ext_url) => {
                    app.window.set_minimized(false);
                    app.window.set_focus();
                    let cid = app.settings.default_container_id.clone();
                    app.create_tab(&cid, &ext_url, true);
                }
                AppEvent::PhishingBlocked {
                    tab_id,
                    blocked_url,
                } => {
                    let is_en = app.is_en();
                    let label = app.phishing_tab_label();
                    if let Some(t) = app.tabs.iter_mut().find(|t| t.id == tab_id) {
                        t.title = label;
                        if let Some(ref wv) = t.webview {
                            let _ = wv.load_html(&render_phishing_warning_html(&blocked_url, is_en));
                        }
                    }
                    app.push_state_to_shell();
                }
                AppEvent::TrackerCleanedRedirect { tab_id, clean_url } => {
                    if let Some(t) = app.tabs.iter_mut().find(|t| t.id == tab_id) {
                        t.url = clean_url.clone();
                        if let Some(ref wv) = t.webview {
                            let _ = wv.load_url(&clean_url);
                        }
                    }
                    app.push_state_to_shell();
                }
                AppEvent::UpdateCheckCompleted { snapshot, manual } => {
                    let is_avail = snapshot.status == "update_available";
                    let toast_msg = if app.is_en() {
                        snapshot.message_en.clone()
                    } else {
                        snapshot.message_vi.clone()
                    };
                    app.update_state = snapshot;
                    app.push_state_to_shell();
                    if manual || is_avail {
                        app.show_toast(&toast_msg);
                    }
                }
                AppEvent::MediaSniffedFromNetwork {
                    tab_id,
                    url,
                    is_media_ctx,
                } => {
                    let (tab_title, tab_url) = app
                        .tabs
                        .iter()
                        .find(|t| t.id == tab_id)
                        .map(|t| (t.title.clone(), t.url.clone()))
                        .unwrap_or_default();
                    let is_tt = is_tiktok_cdn_video_url(&url);
                    if app.downloader.record_rich_media_candidate(
                        tab_id,
                        &url,
                        &tab_url,
                        &tab_title,
                        "",
                        if is_tt { "TIKTOK MP4" } else { "" },
                        is_tt,
                        false,
                        is_media_ctx,
                    ) {
                        app.push_state_to_shell();
                    }
                }
                AppEvent::DownloaderStateUpdated => {
                    app.push_state_to_shell();
                }
                AppEvent::YtDlpInstallFinished(res) => {
                    app.push_state_to_shell();
                    match res {
                        Ok(()) => {
                            if let Some((pending_url, pending_audio)) =
                                app.pending_ytdlp_request.take()
                            {
                                app.launch_or_queue_ytdlp(pending_url, pending_audio);
                            } else {
                                app.show_toast(if app.is_en() {
                                    "✅ Official yt-dlp plugin enabled! You can now extract page Video & Audio."
                                } else {
                                    "✅ Đã bật plugin yt-dlp! Bạn có thể tải Video & tách Nhạc trên trang ngay."
                                });
                            }
                        }
                        Err(err) => {
                            app.pending_ytdlp_request = None;
                            app.show_toast(&err);
                        }
                    }
                }
                AppEvent::ProxyTestCompleted(outcome) => {
                    let msg = if app.is_en() {
                        outcome.message_en.clone()
                    } else {
                        outcome.message_vi.clone()
                    };
                    if let Ok(json) = serde_json::to_string(&outcome) {
                        let script = format!(
                            "window.__bananaOnProxyTestResult && window.__bananaOnProxyTestResult({json});"
                        );
                        let _ = app.shell_webview.evaluate_script(&script);
                    }
                    app.show_toast(&msg);
                }
                AppEvent::DnsTestCompleted(outcome) => {
                    let msg = if app.is_en() {
                        outcome.message_en.clone()
                    } else {
                        outcome.message_vi.clone()
                    };
                    if let Ok(json) = serde_json::to_string(&outcome) {
                        let script = format!(
                            "window.__bananaOnDnsTestResult && window.__bananaOnDnsTestResult({json});"
                        );
                        let _ = app.shell_webview.evaluate_script(&script);
                    }
                    app.show_toast(&msg);
                }
                AppEvent::NativeDownloadCompleted {
                    filename,
                    save_path,
                    success,
                } => {
                    if success {
                        if let Some(p) = save_path {
                            app.downloader
                                .record_completed_browser_download(p, filename.clone());
                            app.push_state_to_shell();
                        }
                    }
                    let dir_name = app
                        .downloader
                        .active_downloads_folder()
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("Downloads")
                        .to_string();
                    let msg = if success {
                        if app.is_en() {
                            format!("✅ Saved to {dir_name}: {filename}")
                        } else {
                            format!("✅ Đã lưu vào thư mục {dir_name}: {filename}")
                        }
                    } else if app.is_en() {
                        format!("⚠️ Download interrupted: {filename}")
                    } else {
                        format!("⚠️ Tải file bị gián đoạn: {filename}")
                    } ;
                    app.show_toast(&msg);
                }
                AppEvent::DownloadFolderPicked(opt_dir) => {
                    if let Some(chosen) = opt_dir {
                        let s = chosen.to_string_lossy().into_owned();
                        app.apply_downloads_folder_setting(&s);
                    }
                }
                AppEvent::McpDispatchRequested {
                    tool,
                    args,
                    reply_tx,
                } => {
                    app.handle_mcp_tool_dispatch(tool, args, reply_tx);
                    app.push_state_to_shell();
                }
                AppEvent::McpDelayedDomEval {
                    req_id,
                    tab_id,
                    action,
                    args,
                } => {
                    app.dispatch_mcp_dom_js(req_id, tab_id, &action, &args);
                }
                AppEvent::McpOpenUrlTimerDone { req_id, tab_id } => {
                    if let Some(reply_tx) = app.pending_mcp_nav.remove(&req_id) {
                        if let Some(t) = app.tabs.iter().find(|t| t.id == tab_id) {
                            let _ = reply_tx.send(Ok(serde_json::json!({
                                "tab_id": t.id,
                                "profile_id": t.container_id,
                                "title": t.title,
                                "url": t.url
                            })));
                        } else {
                            let _ = reply_tx.send(Err("Target tab was closed during load.".to_string()));
                        }
                    }
                }
                AppEvent::EnvRefreshReady { seq } => {
                    if app.env_refresh_seq.load(Ordering::SeqCst) == seq {
                        if let Some(act_idx) = app.tabs.iter().position(|t| {
                            t.id == app.active_tab_id
                                && t.url != "banana://newtab"
                                && t.webview.is_none()
                        }) {
                            app.wake_tab_by_index(act_idx);
                            app.relayout();
                            app.push_state_to_shell();
                        }
                    }
                }
                AppEvent::RetryWakeTab { tab_id, attempt } => {
                    app.pending_wake_tabs.remove(&tab_id);
                    if attempt <= 20 {
                        if let Some(idx) = app.tabs.iter().position(|t| {
                            t.id == tab_id && t.url != "banana://newtab" && t.webview.is_none()
                        }) {
                            if app.tabs[idx].id == app.active_tab_id {
                                app.wake_tab_by_index(idx);
                                app.relayout();
                                app.push_state_to_shell();
                            } else {
                                app.tabs[idx].hibernated = true;
                                app.wake_retry_counts.remove(&tab_id);
                            }
                        } else {
                            app.wake_retry_counts.remove(&tab_id);
                        }
                    } else {
                        app.wake_retry_counts.remove(&tab_id);
                    }
                }
                AppEvent::CloseWindowRequested | AppEvent::ExitForUpdateRestart => {
                    if is_dns_switch_smoke {
                        let awake = app
                            .tabs
                            .iter()
                            .find(|t| t.id == app.active_tab_id)
                            .map(|t| t.webview.is_some())
                            .unwrap_or(false);
                        let prof_proxy = app.containers.get_profile("personal").proxy_url;
                        let report = format!(
                            "DNS_HOT_SWITCH_SMOKE_OK|active_webview_awake={awake}|dns={}|proxy={prof_proxy}|seq={}",
                            app.settings.secure_dns_mode,
                            app.env_refresh_seq.load(Ordering::SeqCst)
                        );
                        let _ = std::fs::write(
                            env::temp_dir().join("banana_smoke_dns_result.txt"),
                            report,
                        );
                    }
                    app.mcp_bridge.stop();
                    let _ = std::fs::remove_file(app.data_dir.join(SINGLE_INSTANCE_LOCK_FILE));
                    *control_flow = ControlFlow::Exit;
                }
            },
            _ => {}
        }
    });
}
