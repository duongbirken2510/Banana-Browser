use adblock::lists::{FilterSet, ParseOptions};
use adblock::request::Request as AdblockRequest;
use adblock::Engine;
use serde::Serialize;
use std::cell::RefCell;
use std::collections::{HashSet, VecDeque};
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use url::Url;
#[cfg(target_os = "windows")]
use webview2_com::Microsoft::Web::WebView2::Win32::*;
#[cfg(target_os = "windows")]
use webview2_com::{
    ContextMenuRequestedEventHandler, CustomItemSelectedEventHandler,
    IsDocumentPlayingAudioChangedEventHandler, WebResourceRequestedEventHandler,
    ZoomFactorChangedEventHandler,
};
#[cfg(target_os = "windows")]
use windows::core::{Interface, HSTRING, PWSTR};
#[cfg(target_os = "windows")]
use windows::Win32::Foundation::BOOL;

/// Built-in high-impact EasyList + EasyPrivacy + YouTube + Vietnam ABPVN filter rules.
const BUILTIN_FILTER_RULES: &[&str] = &[
    // Global Ad Networks & Trackers
    "||doubleclick.net^",
    "||googlesyndication.com^",
    "||googleadservices.com^",
    "||adservice.google.com^",
    "||adservice.google.com.vn^",
    "||pagead2.googlesyndication.com^",
    "||securepubads.g.doubleclick.net^",
    "||tpc.googlesyndication.com^",
    "||google-analytics.com^",
    "||googletagmanager.com/gtag/js",
    "||adnxs.com^",
    "||rubiconproject.com^",
    "||pubmatic.com^",
    "||openx.net^",
    "||criteo.com^",
    "||criteo.net^",
    "||taboola.com^",
    "||outbrain.com^",
    "||mgid.com^",
    "||revcontent.com^",
    "||popads.net^",
    "||popcash.net^",
    "||propellerads.com^",
    "||yllix.com^",
    "||exoclick.com^",
    "||juicyads.com^",
    "||trafficjunky.net^",
    "||adsterra.com^",
    "||hilltopads.net^",
    "||clickadu.com^",
    "||galaksion.com^",
    "||bidvertiser.com^",
    "||monetag.com^",
    "||onclickads.net^",
    "||onclkds.com^",
    "||admaven.com^",
    "||adcash.com^",
    "||evadav.com^",
    "||richads.com^",
    "||rollerads.com^",
    "||push.house^",
    "||tsyndicate.com^",
    "||twinrdsyn.com^",
    "||acscdn.com^",
    "||clksite.com^",
    "||zeroredirect1.com^",
    "||trafficstars.com^",
    "||ero-advertising.com^",
    "||shorte.st^",
    "||adf.ly^",
    "||smartadserver.com^",
    "||casalemedia.com^",
    "||moatads.com^",
    "||scorecardresearch.com^",
    "||quantserve.com^",
    "||hotjar.com^",
    "||clarity.ms^",
    "||mouseflow.com^",
    "||fullstory.com^",
    "||histats.com^",
    "||statcounter.com^",
    "||amplitude.com^",
    "||mixpanel.com^",
    "||segment.io^",
    "||appsflyer.com^",
    "||adjust.com^",
    "||branch.io^",
    "||connect.facebook.net/*/fbevents.js",
    "||analytics.tiktok.com^",
    "||ads-twitter.com^",
    "||amazon-adsystem.com^",
    // Vietnam Ad Networks & Popup Trackers (ABPVN Curated Core)
    "||admicro.vn^",
    "||vcmedia.vn/ads/",
    "||adi.admicro.vn^",
    "||lg1.logging.admicro.vn^",
    "||media1.admicro.vn^",
    "||ambientplatform.vn^",
    "||eclick.vn^",
    "||static.eclick.vn^",
    "||ants.vn^",
    "||adbro.me^",
    "||adpia.vn^",
    "||accesstrade.vn/js/",
    "||novaon.net^",
    "||ad.zing.vn^",
    "||adtima.vn^",
    "||static.adtima.vn^",
    "||polyad.net^",
    "||vietad.vn^",
    "||ad360.vn^",
    "||yomedia.vn^",
    "||blueseed.tv^",
    "||innity.com^",
    "||innity.net^",
    "||geniee.jp^",
    "||gssprt.jp^",
    "||cleverads.vn^",
    "||antsomi.com^",
    // YouTube & Video Ad Endpoints (Safe subresource filters)
    "||youtube.com/api/stats/ads",
    "||youtube.com/pagead/",
    "||youtube.com/ptracking",
    "||youtube.com/get_midroll_info",
    "||s.youtube.com/api/stats/qoe?adformat=",
    "||imasdk.googleapis.com/js/sdkloader/ima3.js$third-party",
    // Generic high-confidence ad paths
    "/ads/banner",
    "/quangcao/",
    "/qc-banner/",
    "/popup-ads",
    "/popunder",
    "/prebid.js",
    "/gpt.js$third-party",
];

/// Offline Vietnam & Global Anti-Phishing domain blocklist (ChongLuaDao style seed + heuristics).
const BUILTIN_PHISHING_DOMAINS: &[&str] = &[
    "vietcombank-verify-login.com",
    "techcombank-baomat247.com",
    "mbbank-xacminh-tai-khoan.com",
    "bidv-capnhat-sinh-trac.com",
    "vpbank-hoantien.com",
    "zalo-xacthuc-baomat.com",
    "dichvucong-capnhat-cccd.com",
    "evn-thanh-toan-dien.com",
    "shopee-nhanqua-tri-an.com",
    "tiktokshop-tuyendung-kiemtien.com",
    "facebook-security-check-account.com",
    "steamcommunlty-gift.com",
    "binance-airdrop-claim-vip.com",
];

/// Query parameters commonly used strictly for cross-site user tracking.
const TRACKING_QUERY_PARAMS: &[&str] = &[
    "fbclid",
    "gclid",
    "ttclid",
    "msclkid",
    "yclid",
    "twclid",
    "mc_eid",
    "igshid",
    "_hsenc",
    "_hsmi",
    "mkt_tok",
    "utm_source",
    "utm_medium",
    "utm_campaign",
    "utm_term",
    "utm_content",
];

#[derive(Clone, Debug, Serialize)]
pub struct BlockedEntry {
    pub kind: String,
    pub host: String,
    pub url_preview: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct BlockedPopupEntry {
    pub popup_url: String,
    pub popup_host: String,
    pub source_host: String,
    pub reason: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct ShieldStatsSnapshot {
    pub enabled: bool,
    pub blocked_ads: u64,
    pub blocked_trackers: u64,
    pub blocked_phishing: u64,
    pub blocked_popups: u64,
    pub stripped_params: u64,
    pub estimated_saved_mb: f64,
    pub rules_loaded: usize,
    pub recent_logs: Vec<BlockedEntry>,
    pub recent_blocked_popups: Vec<BlockedPopupEntry>,
}

pub struct ShieldEngine {
    engine: Engine,
    phishing_domains: HashSet<String>,
    pub enabled: Arc<AtomicBool>,
    pub blocked_ads: Arc<AtomicU64>,
    pub blocked_trackers: Arc<AtomicU64>,
    pub blocked_phishing: Arc<AtomicU64>,
    pub blocked_popups: Arc<AtomicU64>,
    pub stripped_params: Arc<AtomicU64>,
    pub saved_kb: Arc<AtomicU64>,
    pub rules_loaded: usize,
    /// Pre-compiled Apple WebKit `WKContentRuleList` JSON generated from Brave's `adblock-rust`
    /// (`content-blocking` feature) for native zero-overhead C++ network blocking on macOS!
    pub webkit_content_rules_json: String,
    pub recent_logs: Rc<RefCell<VecDeque<BlockedEntry>>>,
    pub recent_blocked_popups: Rc<RefCell<VecDeque<BlockedPopupEntry>>>,
}

impl ShieldEngine {
    pub fn new(data_dir: &PathBuf) -> Self {
        let mut all_rules: Vec<String> = BUILTIN_FILTER_RULES
            .iter()
            .map(|s| (*s).to_string())
            .collect();

        // Load user custom filter list if present (%LOCALAPPDATA%\BananaBrowser\custom_filters.txt)
        let custom_path = data_dir.join("custom_filters.txt");
        if !custom_path.exists() {
            let starter = "# Banana Browser Custom Adblock & ABPVN Rules\n# Thêm luật chặn quảng cáo chuẩn EasyList/uBlock tại đây (mỗi dòng 1 luật)\n||example-ads-tracker.com^\n";
            let _ = fs::create_dir_all(data_dir);
            let _ = fs::write(&custom_path, starter);
        }
        if let Ok(content) = fs::read_to_string(&custom_path) {
            for line in content.lines() {
                let trimmed = line.trim();
                if !trimmed.is_empty() && !trimmed.starts_with('#') && !trimmed.starts_with('!') {
                    all_rules.push(trimmed.to_string());
                }
            }
        }

        let rules_loaded = all_rules.len();
        let joined_rules = all_rules.join("\n");

        // Compile Apple WebKit `WKContentRuleList` JSON directly via Brave `adblock-rust`
        let mut cb_filter_set = FilterSet::new(true);
        cb_filter_set.add_filter_list(joined_rules.clone(), ParseOptions::default());
        let webkit_content_rules_json = cb_filter_set
            .into_content_blocking()
            .ok()
            .and_then(|(cb_rules, _)| serde_json::to_string(&cb_rules).ok())
            .unwrap_or_else(|| "[]".to_string());

        let mut filter_set = FilterSet::new(false);
        filter_set.add_filter_list(joined_rules, ParseOptions::default());
        let engine = Engine::new_with_filter_set(filter_set);

        let mut phishing_domains = HashSet::new();
        for d in BUILTIN_PHISHING_DOMAINS {
            phishing_domains.insert((*d).to_string());
        }

        Self {
            engine,
            phishing_domains,
            enabled: Arc::new(AtomicBool::new(true)),
            blocked_ads: Arc::new(AtomicU64::new(0)),
            blocked_trackers: Arc::new(AtomicU64::new(0)),
            blocked_phishing: Arc::new(AtomicU64::new(0)),
            blocked_popups: Arc::new(AtomicU64::new(0)),
            stripped_params: Arc::new(AtomicU64::new(0)),
            saved_kb: Arc::new(AtomicU64::new(0)),
            rules_loaded,
            webkit_content_rules_json,
            recent_logs: Rc::new(RefCell::new(VecDeque::with_capacity(30))),
            recent_blocked_popups: Rc::new(RefCell::new(VecDeque::with_capacity(10))),
        }
    }

    pub fn snapshot(&self) -> ShieldStatsSnapshot {
        let saved_kb = self.saved_kb.load(Ordering::Relaxed);
        ShieldStatsSnapshot {
            enabled: self.enabled.load(Ordering::Relaxed),
            blocked_ads: self.blocked_ads.load(Ordering::Relaxed),
            blocked_trackers: self.blocked_trackers.load(Ordering::Relaxed),
            blocked_phishing: self.blocked_phishing.load(Ordering::Relaxed),
            blocked_popups: self.blocked_popups.load(Ordering::Relaxed),
            stripped_params: self.stripped_params.load(Ordering::Relaxed),
            estimated_saved_mb: ((saved_kb as f64 / 1024.0) * 10.0).round() / 10.0,
            rules_loaded: self.rules_loaded,
            recent_logs: self.recent_logs.borrow().iter().cloned().collect(),
            recent_blocked_popups: self
                .recent_blocked_popups
                .borrow()
                .iter()
                .cloned()
                .collect(),
        }
    }

    pub fn record_popup_blocked(&self, source_url: &str, popup_url: &str, reason: &str) {
        self.blocked_popups.fetch_add(1, Ordering::Relaxed);
        self.saved_kb.fetch_add(240, Ordering::Relaxed);
        self.push_log("POPUP", popup_url);

        let popup_host = Url::parse(popup_url)
            .ok()
            .and_then(|u| u.host_str().map(|h| h.trim_start_matches("www.").to_string()))
            .unwrap_or_else(|| "popup".to_string());
        let source_host = Url::parse(source_url)
            .ok()
            .and_then(|u| u.host_str().map(|h| h.trim_start_matches("www.").to_string()))
            .unwrap_or_default();

        let mut q = self.recent_blocked_popups.borrow_mut();
        q.retain(|item| item.popup_url != popup_url);
        if q.len() >= 8 {
            q.pop_back();
        }
        q.push_front(BlockedPopupEntry {
            popup_url: popup_url.to_string(),
            popup_host,
            source_host,
            reason: reason.to_string(),
        });
    }

    pub fn clear_blocked_popups(&self) {
        self.recent_blocked_popups.borrow_mut().clear();
    }

    /// Evaluates whether a new-tab/popup request from `source_url` -> `popup_url` should be allowed.
    /// - `is_trusted_anchor`: `true` when user genuinely clicked (`e.isTrusted`) a real visible `<a href>`.
    /// - `mode`: `"smart"` (default) | `"strict"` | `"off"`.
    pub fn evaluate_popup_request(
        &self,
        source_url: &str,
        popup_url: &str,
        is_trusted_anchor: bool,
        mode: &str,
        allow_hosts: &[String],
    ) -> Result<(), &'static str> {
        let Ok(parsed_target) = Url::parse(popup_url) else {
            return Err("invalid_url");
        };
        if !matches!(parsed_target.scheme(), "http" | "https") {
            return Err("invalid_scheme");
        }
        let Some(raw_target_host) = parsed_target.host_str() else {
            return Err("missing_host");
        };
        let target_host = raw_target_host
            .trim_start_matches("www.")
            .to_ascii_lowercase();

        // 1. Always block known Phishing or Adblock Popunder/Ad-Network domains when Shield is enabled!
        if self.enabled.load(Ordering::Relaxed) {
            if self.is_phishing_url(popup_url) {
                return Err("phishing");
            }
            let src_for_adblock = if source_url.starts_with("http") {
                source_url
            } else {
                popup_url
            };
            if self.should_block_request(popup_url, src_for_adblock, "sub_frame")
                || is_known_popup_spam_url(&target_host, popup_url)
            {
                self.record_popup_blocked(source_url, popup_url, "ad_network");
                return Err("ad_network");
            }
        }

        if mode == "off" {
            return Ok(());
        }

        let source_host = Url::parse(source_url)
            .ok()
            .and_then(|u| u.host_str().map(|h| h.trim_start_matches("www.").to_ascii_lowercase()))
            .unwrap_or_default();

        // 2. User-whitelisted source site
        if !source_host.is_empty()
            && allow_hosts
                .iter()
                .any(|a| source_host == *a || source_host.ends_with(&format!(".{a}")))
        {
            return Ok(());
        }

        // 3. Trusted OAuth / SSO / Login / Payment Checkout popups ALWAYS pass (even in Strict mode!)
        if is_trusted_oauth_or_payment_popup(&target_host, &parsed_target) {
            return Ok(());
        }

        // 4. Genuine user click on a real visible `<a target="_blank">` / Ctrl+Click / Middle-Click
        if is_trusted_anchor {
            return Ok(());
        }

        // 5. Scripted `window.open` / native `NewWindowRequested` (no visible `<a>` clicked)
        if mode == "strict" {
            self.record_popup_blocked(source_url, popup_url, "strict_mode");
            return Err("strict_mode");
        }

        // In `"smart"` mode: allow same-site scripted popups (e.g. `banhang.shopee.vn` -> `shopee.vn/print`),
        // block unsolicited cross-domain click-hijacks (`phim-site.com` -> `random-casino.xyz`)!
        if !source_host.is_empty() && is_same_registrable_site(&source_host, &target_host) {
            return Ok(());
        }

        self.record_popup_blocked(source_url, popup_url, "click_hijack");
        Err("click_hijack")
    }

    pub fn record_dom_ad_blocked(&self, kind: &str, host_or_url: &str, saved_kb_est: u64) {
        if !self.enabled.load(Ordering::Relaxed) {
            return;
        }
        if kind == "TRACKER" {
            self.blocked_trackers.fetch_add(1, Ordering::Relaxed);
        } else {
            self.blocked_ads.fetch_add(1, Ordering::Relaxed);
        }
        self.saved_kb.fetch_add(saved_kb_est, Ordering::Relaxed);
        self.push_log(kind, host_or_url);
    }

    fn push_log(&self, kind: &str, url_str: &str) {
        let host = Url::parse(url_str)
            .ok()
            .and_then(|u| u.host_str().map(|h| h.to_string()))
            .unwrap_or_else(|| "unknown".to_string());
        let preview = if url_str.len() > 84 {
            format!("{}...", &url_str[..84])
        } else {
            url_str.to_string()
        };
        let mut logs = self.recent_logs.borrow_mut();
        if logs.len() >= 25 {
            logs.pop_back();
        }
        logs.push_front(BlockedEntry {
            kind: kind.to_string(),
            host,
            url_preview: preview,
        });
    }

    /// Checks if a URL belongs to a known phishing or banking-impersonation scam domain.
    pub fn is_phishing_url(&self, raw_url: &str) -> bool {
        if !self.enabled.load(Ordering::Relaxed) {
            return false;
        }
        let Ok(parsed) = Url::parse(raw_url) else {
            return false;
        };
        let Some(host) = parsed.host_str() else {
            return false;
        };
        let host_lower = host.to_ascii_lowercase();

        if self.phishing_domains.contains(&host_lower) {
            self.blocked_phishing.fetch_add(1, Ordering::Relaxed);
            self.push_log("PHISHING", raw_url);
            return true;
        }

        // Heuristic guard for fake Vietnamese banking / gov domains using suspicious TLDs/hyphens
        let protected_brands = [
            ("vietcombank", "vietcombank.com.vn"),
            ("techcombank", "techcombank.com"),
            ("mbbank", "mbbank.com.vn"),
            ("dichvucong", "dichvucong.gov.vn"),
        ];
        for (keyword, official_suffix) in protected_brands {
            if host_lower.contains(keyword)
                && !host_lower.ends_with(official_suffix)
                && (host_lower.contains("-verify")
                    || host_lower.contains("-xacminh")
                    || host_lower.contains("-baomat")
                    || host_lower.contains("-login")
                    || host_lower.contains("-capnhat"))
            {
                self.blocked_phishing.fetch_add(1, Ordering::Relaxed);
                self.push_log("PHISHING", raw_url);
                return true;
            }
        }

        false
    }

    /// Strips tracking query parameters (`fbclid`, `utm_*`, `ttclid`, `gclid`, etc.) if present.
    pub fn clean_tracking_url(&self, raw_url: &str) -> Option<String> {
        if !self.enabled.load(Ordering::Relaxed) {
            return None;
        }
        if !raw_url.contains('?') {
            return None;
        }
        let Ok(mut parsed) = Url::parse(raw_url) else {
            return None;
        };
        if parsed.scheme() != "http" && parsed.scheme() != "https" {
            return None;
        }

        let pairs: Vec<(String, String)> = parsed
            .query_pairs()
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
        if pairs.is_empty() {
            return None;
        }

        let mut removed = 0u64;
        let kept: Vec<(String, String)> = pairs
            .into_iter()
            .filter(|(k, _)| {
                let lower = k.to_ascii_lowercase();
                let is_tracker = TRACKING_QUERY_PARAMS.iter().any(|p| *p == lower);
                if is_tracker {
                    removed += 1;
                }
                !is_tracker
            })
            .collect();

        if removed == 0 {
            return None;
        }

        self.stripped_params.fetch_add(removed, Ordering::Relaxed);
        if kept.is_empty() {
            parsed.set_query(None);
        } else {
            let mut serializer = url::form_urlencoded::Serializer::new(String::new());
            for (k, v) in kept {
                serializer.append_pair(&k, &v);
            }
            let new_query = serializer.finish();
            parsed.set_query(Some(&new_query));
        }

        Some(parsed.into())
    }

    /// Evaluates a subresource network request through Brave's `adblock-rust` engine.
    pub fn should_block_request(
        &self,
        url: &str,
        source_url: &str,
        request_type: &str,
    ) -> bool {
        if !self.enabled.load(Ordering::Relaxed) {
            return false;
        }
        if !(url.starts_with("http://") || url.starts_with("https://")) {
            return false;
        }

        let src = if source_url.starts_with("http://") || source_url.starts_with("https://") {
            source_url
        } else {
            url
        };

        let Ok(req) = AdblockRequest::new(url, src, request_type, "GET") else {
            return false;
        };

        let result = self.engine.check_network_request(&req);
        if result.should_block() {
            let lower = url.to_ascii_lowercase();
            let is_tracker = lower.contains("analytics")
                || lower.contains("pixel")
                || lower.contains("telemetry")
                || lower.contains("clarity")
                || lower.contains("hotjar")
                || lower.contains("fbevents")
                || lower.contains("logging");

            if is_tracker {
                self.blocked_trackers.fetch_add(1, Ordering::Relaxed);
                self.saved_kb.fetch_add(28, Ordering::Relaxed);
                self.push_log("TRACKER", url);
            } else {
                self.blocked_ads.fetch_add(1, Ordering::Relaxed);
                let weight_kb = match request_type {
                    "media" | "sub_frame" => 140,
                    "script" => 65,
                    "image" => 55,
                    _ => 32,
                };
                self.saved_kb.fetch_add(weight_kb, Ordering::Relaxed);
                self.push_log("AD", url);
            }
            return true;
        }

        false
    }
}

/// Attaches native WebView2 network-layer request interception (`WebResourceRequested`)
/// directly to a tab's COM `ICoreWebView2Controller`, plus zero-overhead open media stream sniffing.
#[cfg(target_os = "windows")]
pub fn attach_webview2_network_shield<F>(
    controller: &ICoreWebView2Controller,
    shield: Rc<ShieldEngine>,
    on_media_url: F,
) where
    F: Fn(&str, bool) + 'static,
{
    unsafe {
        let Ok(webview) = controller.CoreWebView2() else {
            return;
        };
        let Ok(webview2) = webview.cast::<ICoreWebView2_2>() else {
            return;
        };
        let Ok(env) = webview2.Environment() else {
            return;
        };

        // Intercept subresource contexts where ads, popups, and trackers live
        let contexts = [
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT,
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST,
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE,
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA,
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_PING,
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_OTHER,
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_WEBSOCKET,
        ];
        let wildcard = HSTRING::from("http*");
        for ctx in contexts {
            let _ = webview.AddWebResourceRequestedFilter(&wildcard, ctx);
        }

        let mut token = std::mem::zeroed();
        let _ = webview.add_WebResourceRequested(
            &WebResourceRequestedEventHandler::create(Box::new(move |sender, args| {
                let Some(args) = args else {
                    return Ok(());
                };
                if !shield.enabled.load(Ordering::Relaxed) {
                    return Ok(());
                }

                let req = args.Request()?;
                let uri = {
                    let mut pw = PWSTR::null();
                    req.Uri(&mut pw)?;
                    pwstr_to_string_and_free(pw)
                };

                if uri.is_empty() {
                    return Ok(());
                }

                let source_url = if let Some(wv) = sender {
                    let mut pw = PWSTR::null();
                    if wv.Source(&mut pw).is_ok() {
                        pwstr_to_string_and_free(pw)
                    } else {
                        String::new()
                    }
                } else {
                    String::new()
                };

                let mut ctx = COREWEBVIEW2_WEB_RESOURCE_CONTEXT::default();
                let _ = args.ResourceContext(&mut ctx);
                let req_type = match ctx {
                    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT => "script",
                    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST => "xhr",
                    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE => "image",
                    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA => "media",
                    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_PING => "ping",
                    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_WEBSOCKET => "websocket",
                    _ => "other",
                };

                if shield.should_block_request(&uri, &source_url, req_type) {
                    let headers = HSTRING::from(
                        "Access-Control-Allow-Origin: *\r\nCache-Control: no-store\r\n",
                    );
                    if let Ok(resp) = env.CreateWebResourceResponse(
                        None,
                        204,
                        &HSTRING::from("Blocked by Banana Shield"),
                        &headers,
                    ) {
                        let _ = args.SetResponse(&resp);
                    }
                } else {
                    on_media_url(&uri, ctx == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA);
                }

                Ok(())
            })),
            &mut token,
        );
    }
}

/// Applies native Chromium AudioService tab muting (`ICoreWebView2_8::SetIsMuted`) on Windows,
/// silencing 100% of `<video>`, `<audio>`, WebAudio, WebRTC, and cross-origin `<iframe>` streams.
#[cfg(target_os = "windows")]
pub fn set_webview2_tab_muted(controller: &ICoreWebView2Controller, muted: bool) {
    unsafe {
        if let Ok(webview) = controller.CoreWebView2() {
            if let Ok(webview8) = webview.cast::<ICoreWebView2_8>() {
                let _ = webview8.SetIsMuted(BOOL::from(muted));
            }
        }
    }
}

/// Subscribes to event-driven WebView2 audio playback changes (`IsDocumentPlayingAudioChanged`)
/// and optionally sets initial mute state before byte 0 plays.
#[cfg(target_os = "windows")]
pub fn attach_webview2_audio_monitor<F>(
    controller: &ICoreWebView2Controller,
    initial_muted: bool,
    on_audio_changed: F,
) where
    F: Fn(bool) + 'static,
{
    unsafe {
        let Ok(webview) = controller.CoreWebView2() else {
            return;
        };
        let Ok(webview8) = webview.cast::<ICoreWebView2_8>() else {
            return;
        };
        if initial_muted {
            let _ = webview8.SetIsMuted(BOOL::from(true));
        }
        let mut token = std::mem::zeroed();
        let _ = webview8.add_IsDocumentPlayingAudioChanged(
            &IsDocumentPlayingAudioChangedEventHandler::create(Box::new(move |sender, _| {
                if let Some(wv) = sender {
                    if let Ok(wv8) = wv.cast::<ICoreWebView2_8>() {
                        let mut playing = BOOL::from(false);
                        if wv8.IsDocumentPlayingAudio(&mut playing).is_ok() {
                            on_audio_changed(playing.as_bool());
                        }
                    }
                }
                Ok(())
            })),
            &mut token,
        );
    }
}

/// Opens the native Chromium DevTools Inspector window on the active webpage tab (`0 MB` idle RAM when closed).
#[cfg(target_os = "windows")]
pub fn open_webview2_devtools(controller: &ICoreWebView2Controller) {
    unsafe {
        if let Ok(webview) = controller.CoreWebView2() {
            let _ = webview.OpenDevToolsWindow();
        }
    }
}

/// `HRESULT_FROM_WIN32(ERROR_INVALID_STATE)` (`0x8007139F`): returned by WebView2 when an older
/// `msedgewebview2.exe` process for the same `userDataFolder` is still flushing cookies/storage on exit
/// with previous `AdditionalBrowserArguments` (e.g., right after switching 1-Click Secure DNS or Proxy).
#[cfg(target_os = "windows")]
pub const ERROR_INVALID_STATE_HR: windows::core::HRESULT =
    windows::core::HRESULT(0x8007139Fu32 as i32);

/// Deadlock-proof WebView2 environment preflight guard.
///
/// Upstream `wry 0.48.1` + `webview2-com 0.34.0` drops the `mpsc::Sender` on any error inside
/// `CreateCoreWebView2EnvironmentCompletedHandler` (`error_code?;`) while `wait_with_pump` loops
/// `if let Ok(res) = rx.try_recv()` over blocking `GetMessageA` without checking `Disconnected`,
/// causing a permanent UI freeze if `CreateCoreWebView2EnvironmentWithOptions` returns
/// `ERROR_INVALID_STATE` (`0x8007139F`).
///
/// Pre-acquiring the exact `ICoreWebView2Environment` here with a guaranteed `tx.send(...)` and a
/// bounded `PeekMessageW` + `MsgWaitForMultipleObjects` timeout pump makes that hang impossible,
/// while holding the returned `ICoreWebView2Environment` alive across `wry`'s `build_as_child` lets
/// `wry` attach instantaneously to the validated environment!
#[cfg(target_os = "windows")]
pub fn preflight_webview2_environment(
    user_data_dir: &std::path::Path,
    additional_args: &str,
) -> Result<ICoreWebView2Environment, windows::core::HRESULT> {
    use std::sync::mpsc::{self, TryRecvError};
    use std::time::{Duration, Instant};
    use webview2_com::{
        CoreWebView2EnvironmentOptions, CreateCoreWebView2EnvironmentCompletedHandler,
    };
    use windows::core::{HRESULT, PCWSTR};
    use windows::Win32::Foundation::{E_ABORT, E_FAIL, E_POINTER, HWND};
    use windows::Win32::Globalization::{
        GetUserDefaultUILanguage, LCIDToLocaleName, LOCALE_ALLOW_NEUTRAL_NAMES,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, MsgWaitForMultipleObjects, PeekMessageW, PostQuitMessage,
        TranslateMessage, MSG, PM_REMOVE, QS_ALLINPUT, WM_QUIT,
    };

    let data_dir_h = HSTRING::from(user_data_dir);
    let (tx, rx) = mpsc::channel::<Result<ICoreWebView2Environment, HRESULT>>();
    let options = CoreWebView2EnvironmentOptions::default();

    let create_res = unsafe {
        options.set_additional_browser_arguments(additional_args.to_string());
        options.set_are_browser_extensions_enabled(false);

        let lcid = GetUserDefaultUILanguage();
        let mut lang = [0u16; 85];
        let _ = LCIDToLocaleName(lcid as u32, Some(&mut lang), LOCALE_ALLOW_NEUTRAL_NAMES);
        options.set_language(String::from_utf16_lossy(&lang));
        options.set_scroll_bar_style(COREWEBVIEW2_SCROLLBAR_STYLE_DEFAULT);

        CreateCoreWebView2EnvironmentWithOptions(
            PCWSTR::null(),
            &data_dir_h,
            &ICoreWebView2EnvironmentOptions::from(options),
            &CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(
                move |error_code, environment| {
                    let outcome = match error_code {
                        Ok(()) => environment.ok_or(E_POINTER),
                        Err(err) => Err(err.code()),
                    };
                    let _ = tx.send(outcome);
                    Ok(())
                },
            )),
        )
    };

    if let Err(err) = create_res {
        return Err(err.code());
    }

    let deadline = Instant::now() + Duration::from_millis(4500);
    let mut msg = MSG::default();
    loop {
        match rx.try_recv() {
            Ok(res) => return res,
            Err(TryRecvError::Disconnected) => return Err(E_FAIL),
            Err(TryRecvError::Empty) => {}
        }
        if Instant::now() >= deadline {
            return Err(HRESULT::from_win32(1460));
        }
        unsafe {
            while PeekMessageW(&mut msg, HWND::default(), 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT {
                    PostQuitMessage(msg.wParam.0 as i32);
                    return Err(E_ABORT);
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
                match rx.try_recv() {
                    Ok(res) => return res,
                    Err(TryRecvError::Disconnected) => return Err(E_FAIL),
                    Err(TryRecvError::Empty) => {}
                }
            }
            let _ = MsgWaitForMultipleObjects(None, false, 15, QS_ALLINPUT);
        }
    }
}

/// Synchronizes WebView2 `ICoreWebView2Profile::SetPreferredColorScheme` (`Light`, `Dark`, or `Auto`)
/// so websites (`prefers-color-scheme`) and native WebView2 context menus match Bab's active theme!
#[cfg(target_os = "windows")]
pub fn set_webview2_color_scheme(controller: &ICoreWebView2Controller, theme: &str) {
    unsafe {
        if let Ok(webview) = controller.CoreWebView2() {
            if let Ok(webview13) = webview.cast::<ICoreWebView2_13>() {
                if let Ok(profile) = webview13.Profile() {
                    let scheme = match theme {
                        "light" => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_LIGHT,
                        "system" => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_AUTO,
                        _ => COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK,
                    };
                    let _ = profile.SetPreferredColorScheme(scheme);
                }
            }
        }
    }
}

/// Hard-locks the browser chrome `shell_webview` at `100%` (`ZoomFactor = 1.0`), resets any previously
/// persisted zoom inside `shell_ui/EBWebView`, disables laptop touchpad 2-finger pinch-zoom
/// (`ICoreWebView2Settings3::SetIsPinchZoomEnabled(false)`), and snaps any external `ZoomFactorChanged`
/// event back to `1.0` so webpage child `HWND`s never clip the Bookmarks Bar or Right Side Panel.
#[cfg(target_os = "windows")]
pub fn lock_webview2_shell_zoom_100(controller: &ICoreWebView2Controller) {
    unsafe {
        let _ = controller.SetZoomFactor(1.0);
        if let Ok(webview) = controller.CoreWebView2() {
            if let Ok(settings) = webview.Settings() {
                let _ = settings.SetIsZoomControlEnabled(false);
            }
        }
        let mut token = std::mem::zeroed();
        let handler = ZoomFactorChangedEventHandler::create(Box::new(|ctrl, _args| {
            if let Some(c) = ctrl {
                let mut z = 1.0f64;
                if c.ZoomFactor(&mut z).is_ok() && (z - 1.0).abs() > 0.001 {
                    let _ = c.SetZoomFactor(1.0);
                }
            }
            Ok(())
        }));
        let _ = controller.add_ZoomFactorChanged(&handler, &mut token);
    }
}

/// Attaches native Right-Click Translate items (`Translate Selection -> VI / EN` or `Translate Page -> VI / EN`)
/// directly into WebView2's OS context menu (`ICoreWebView2_11::add_ContextMenuRequested`).
#[cfg(target_os = "windows")]
pub fn attach_webview2_translate_context_menu<F>(
    controller: &ICoreWebView2Controller,
    ui_is_en: Arc<AtomicBool>,
    on_translate: F,
) where
    F: Fn(&str, &str, String) + 'static,
{
    let cb = Rc::new(on_translate);
    unsafe {
        let Ok(webview) = controller.CoreWebView2() else {
            return;
        };
        let Ok(webview11) = webview.cast::<ICoreWebView2_11>() else {
            return;
        };
        let Ok(webview2) = webview.cast::<ICoreWebView2_2>() else {
            return;
        };
        let Ok(env) = webview2.Environment() else {
            return;
        };
        let Ok(env9) = env.cast::<ICoreWebView2Environment9>() else {
            return;
        };

        let mut token = std::mem::zeroed();
        let _ = webview11.add_ContextMenuRequested(
            &ContextMenuRequestedEventHandler::create(Box::new(move |_sender, args| {
                let Some(args) = args else {
                    return Ok(());
                };
                let Ok(items) = args.MenuItems() else {
                    return Ok(());
                };
                let Ok(target) = args.ContextMenuTarget() else {
                    return Ok(());
                };

                let mut has_sel = BOOL::from(false);
                let _ = target.HasSelection(&mut has_sel);
                let sel_text = if has_sel.as_bool() {
                    let mut pw = PWSTR::null();
                    if target.SelectionText(&mut pw).is_ok() {
                        pwstr_to_string_and_free(pw)
                    } else {
                        String::new()
                    }
                } else {
                    String::new()
                };
                let is_selection = !sel_text.trim().is_empty();
                let is_en = ui_is_en.load(Ordering::Relaxed);

                let mut count = 0u32;
                let _ = items.Count(&mut count);

                // Append Separator
                if let Ok(sep) = env9.CreateContextMenuItem(
                    &HSTRING::from(""),
                    None,
                    COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_SEPARATOR,
                ) {
                    let _ = items.InsertValueAtIndex(count, &sep);
                    count += 1;
                }

                let (lbl_vi, lbl_en) = if is_selection {
                    if is_en {
                        (
                            "🌐 Translate Selection → Vietnamese",
                            "🌐 Translate Selection → English",
                        )
                    } else {
                        (
                            "🌐 Dịch đoạn đang chọn → Tiếng Việt",
                            "🌐 Dịch đoạn đang chọn → Tiếng Anh",
                        )
                    }
                } else if is_en {
                    (
                        "🌐 Translate Page → Vietnamese",
                        "🌐 Translate Page → English",
                    )
                } else {
                    (
                        "🌐 Dịch toàn trang → Tiếng Việt",
                        "🌐 Dịch toàn trang → Tiếng Anh",
                    )
                };

                let scope = if is_selection { "selection" } else { "page" };
                let prefer_en_first =
                    is_selection && crate::translator::has_vietnamese_chars(&sel_text);
                let ordered_pairs = if prefer_en_first {
                    [(lbl_en, "en"), (lbl_vi, "vi")]
                } else {
                    [(lbl_vi, "vi"), (lbl_en, "en")]
                };

                for (label, target_lang) in ordered_pairs {
                    if let Ok(menu_item) = env9.CreateContextMenuItem(
                        &HSTRING::from(label),
                        None,
                        COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_COMMAND,
                    ) {
                        let cb_clone = cb.clone();
                        let sel_clone = sel_text.clone();
                        let mut item_tok = std::mem::zeroed();
                        let _ = menu_item.add_CustomItemSelected(
                            &CustomItemSelectedEventHandler::create(Box::new(move |_, _| {
                                cb_clone(scope, target_lang, sel_clone.clone());
                                Ok(())
                            })),
                            &mut item_tok,
                        );
                        let _ = items.InsertValueAtIndex(count, &menu_item);
                        count += 1;
                    }
                }

                Ok(())
            })),
            &mut token,
        );
    }
}

#[cfg(target_os = "windows")]
unsafe fn pwstr_to_string_and_free(pw: PWSTR) -> String {
    if pw.is_null() {
        return String::new();
    }
    let len = (0..).take_while(|&i| *pw.0.add(i) != 0).count();
    let slice = std::slice::from_raw_parts(pw.0, len);
    let s = String::from_utf16_lossy(slice);
    windows::Win32::System::Com::CoTaskMemFree(Some(pw.0 as *const _));
    s
}

/// Compiles and attaches Brave's `adblock-rust` rules directly into Apple WebKit's C++ bytecode
/// Content Blocker (`WKContentRuleListStore` -> `WKUserContentController`) on macOS!
#[cfg(target_os = "macos")]
pub fn sync_macos_webkit_shield(wv: &wry::WebView, shield: &ShieldEngine) {
    use objc2::{
        msg_send, msg_send_id,
        rc::Retained,
        runtime::{AnyClass, AnyObject},
    };
    use objc2_foundation::{NSError, NSString};
    use wry::WebViewExtMacOS;

    let manager = wv.manager();
    unsafe {
        if !shield.enabled.load(Ordering::Relaxed) {
            let _: () = msg_send![&manager, removeAllContentRuleLists];
            return;
        }
        if shield.webkit_content_rules_json.len() <= 4 {
            return;
        }
        let Some(store_cls) = AnyClass::get("WKContentRuleListStore") else {
            return;
        };
        let store: Retained<AnyObject> = msg_send_id![store_cls, defaultStore];
        let id_ns = NSString::from_str("BananaShieldRulesV070");
        let json_ns = NSString::from_str(&shield.webkit_content_rules_json);
        let mgr_clone = manager.clone();

        let handler = block2::RcBlock::new(move |rule_list: *mut AnyObject, _err: *mut NSError| {
            if !rule_list.is_null() {
                let _: () = msg_send![&mgr_clone, addContentRuleList: rule_list];
            }
        });

        let _: () = msg_send![
            &store,
            compileContentRuleListForIdentifier: &*id_ns,
            encodedContentRuleList: &*json_ns,
            completionHandler: &*handler
        ];
    }
}

/// Queries the underlying `com.apple.WebKit.WebContent` XPC PID for a live `WKWebView` on macOS
/// so `memory.rs` tracks Banana Browser's exact XNU `phys_footprint` without counting Safari.
#[cfg(target_os = "macos")]
pub fn query_macos_wkwebview_pid(wv: &wry::WebView) -> Option<u32> {
    use objc2::{msg_send, sel};
    use wry::WebViewExtMacOS;

    unsafe {
        let raw_wv = wv.webview();
        let has_sel: bool = msg_send![&raw_wv, respondsToSelector: sel!(_webProcessIdentifier)];
        if has_sel {
            let pid: i32 = msg_send![&raw_wv, _webProcessIdentifier];
            if pid > 1 {
                return Some(pid as u32);
            }
        }
    }
    None
}

/// HTML Warning Page displayed when `PhishingShield` blocks a malicious/scam domain.
pub fn render_phishing_warning_html(blocked_url: &str, is_en: bool) -> String {
    let safe_url = blocked_url
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let (html_lang, title, badge, heading, desc1, desc2, btn_text) = if is_en {
        (
            "en",
            "Banana Shield — Phishing & Scam Protection",
            "🛡️ BANANA ANTI-PHISHING SHIELD",
            "Deceptive / Phishing Website Blocked!",
            "Banana Browser detected that this domain matches known banking, e-wallet, or credential-harvesting phishing signatures:",
            "To protect your credentials and financial security, this connection was terminated natively in Rust before any malicious scripts could execute.",
            "← Back to Safety",
        )
    } else {
        (
            "vi",
            "Banana Shield — Cảnh báo Lừa Đảo",
            "🛡️ BANANA ANTI-PHISHING SHIELD (CHỐNG LỪA ĐẢO VN)",
            "Đã chặn trang web có dấu hiệu giả mạo / lừa đảo!",
            "Banana Browser phát hiện tên miền này nằm trong danh sách cảnh báo giả mạo ngân hàng, ví điện tử hoặc đánh cắp tài khoản:",
            "Vì an toàn tài sản và mật khẩu của bạn, kết nối đã được ngắt ngay từ tầng Rust trước khi trang kịp tải mã độc.",
            "← Quay lại trang an toàn",
        )
    };
    format!(
        r#"<!DOCTYPE html>
<html lang="{html_lang}">
<head>
<meta charset="UTF-8">
<title>{title}</title>
<style>
  body {{ margin:0; background:#0D0F13; color:#F3F4F6; font-family:'Segoe UI',system-ui,sans-serif; display:flex; align-items:center; justify-content:center; height:100vh; }}
  .card {{ max-width:600px; background:#151820; border:2px solid #EF4444; border-radius:14px; padding:32px; box-shadow:0 20px 50px rgba(0,0,0,0.6); }}
  .badge {{ display:inline-block; background:#7F1D1D; color:#FCA5A5; font-weight:700; font-size:12px; padding:5px 12px; border-radius:99px; letter-spacing:0.5px; margin-bottom:16px; }}
  h1 {{ margin:0 0 12px; font-size:24px; color:#F87171; }}
  p {{ line-height:1.6; color:#D1D5DB; font-size:14px; }}
  .url-box {{ background:#090B0E; border:1px solid #2A2E39; padding:10px 14px; border-radius:8px; font-family:Consolas,monospace; color:#FCA5A5; word-break:break-all; margin:16px 0; font-size:13px; }}
  button {{ background:#F5C518; color:#0D0F13; border:none; padding:10px 20px; border-radius:8px; font-weight:700; cursor:pointer; font-size:14px; }}
</style>
</head>
<body>
  <div class="card">
    <div class="badge">{badge}</div>
    <h1>{heading}</h1>
    <p>{desc1}</p>
    <div class="url-box">{safe_url}</div>
    <p>{desc2}</p>
    <button onclick="history.length > 1 ? history.back() : location.href='https://www.google.com'">{btn_text}</button>
  </div>
</body>
</html>"#
    )
}

/// Content Enhancer JS injected into every tab:
/// 1. Cosmetic ad-slot hiding + YouTube ad-overlay cleanup
/// 2. Audio-Only `0% GPU` Video Mode (`window.__bananaSetAudioOnly`)
/// 3. Always-on-Top Picture-in-Picture (`window.__bananaTogglePiP`)
/// 4. Bilingual Inline Translator (`Alt + A` or `window.__bananaToggleTranslate`)
/// 5. Quick Page / Video Digest Extractor (`window.__bananaExtractDigest`)
pub const CONTENT_ENHANCER_JS: &str = r#"
(function() {
  if (window.__bananaEnhancerInstalled) return;
  window.__bananaEnhancerInstalled = true;

  // 1. Cosmetic Ad Hiding & Zero-Waste Layout Cleanup
  const injectCosmeticShield = () => {
    if (document.getElementById('banana-cosmetic-shield')) return;
    const style = document.createElement('style');
    style.id = 'banana-cosmetic-shield';
    style.textContent = `
      .adsbygoogle, ins.adsbygoogle, [id^="div-gpt-ad"], [id^="google_ads_iframe"],
      .admicro-slot, [id^="admzone"], [class*="qc-banner"], .banner-quang-cao,
      ytd-ad-slot-renderer, ytd-in-feed-ad-layout-renderer, #masthead-ad,
      ytd-EngagementPanelSectionListRenderer[target-id="engagement-panel-ads"],
      .ytp-ad-overlay-container, .ytp-ad-message-container,
      [data-ad-slot], [aria-label="Advertisement"] {
        display: none !important;
        height: 0 !important;
        min-height: 0 !important;
        pointer-events: none !important;
      }
      .banana-bilingual-trans {
        display: block;
        margin-top: 6px;
        padding: 6px 10px;
        border-left: 3px solid #F5C518;
        background: rgba(245, 197, 24, 0.12);
        color: inherit;
        font-size: 0.94em;
        border-radius: 0 6px 6px 0;
        line-height: 1.5;
      }
      #banana-sel-pill {
        position: fixed;
        z-index: 2147483646;
        display: none;
        align-items: center;
        gap: 4px;
        padding: 3px 8px;
        border-radius: 999px;
        background: #202228;
        color: #F3F4F6;
        border: 1px solid rgba(245, 197, 24, 0.55);
        box-shadow: 0 6px 20px rgba(0,0,0,0.42);
        font: 600 11.5px/1.2 'Segoe UI', system-ui, -apple-system, sans-serif;
        user-select: none;
      }
      #banana-sel-pill.is-light {
        background: #FFFFFF;
        color: #202124;
        border-color: #DADCE0;
        box-shadow: 0 6px 20px rgba(32,33,36,0.18);
      }
      #banana-sel-pill button {
        all: unset;
        cursor: pointer;
        padding: 2px 6px;
        border-radius: 999px;
        font-weight: 700;
        font-size: 11px;
      }
      #banana-sel-pill button:hover {
        background: rgba(245, 197, 24, 0.22);
      }
      #banana-sel-card {
        position: fixed;
        z-index: 2147483647;
        display: none;
        flex-direction: column;
        gap: 8px;
        width: min(370px, calc(100vw - 24px));
        padding: 12px 14px;
        border-radius: 13px;
        background: #202228;
        color: #F3F4F6;
        border: 1px solid #3C404B;
        box-shadow: 0 18px 44px rgba(0,0,0,0.52);
        font: 400 13px/1.5 'Segoe UI', system-ui, -apple-system, sans-serif;
        user-select: text;
      }
      #banana-sel-card.is-light {
        background: #FFFFFF;
        color: #202124;
        border-color: #DADCE0;
        box-shadow: 0 16px 40px rgba(32,33,36,0.20);
      }
      .banana-sc-top {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 6px;
        user-select: none;
      }
      .banana-sc-tabs {
        display: inline-flex;
        gap: 3px;
        padding: 2px;
        border-radius: 999px;
        background: rgba(128,128,128,0.14);
      }
      .banana-sc-tab {
        all: unset;
        cursor: pointer;
        padding: 2px 9px;
        border-radius: 999px;
        font-size: 11px;
        font-weight: 700;
        color: inherit;
        opacity: 0.72;
      }
      .banana-sc-tab.active {
        background: #1A73E8;
        color: #FFFFFF;
        opacity: 1;
      }
      .banana-sc-btn {
        all: unset;
        cursor: pointer;
        padding: 2px 8px;
        border-radius: 7px;
        font-size: 11px;
        font-weight: 600;
        background: rgba(128,128,128,0.15);
      }
      .banana-sc-btn:hover {
        background: rgba(128,128,128,0.26);
      }
      .banana-sc-body {
        max-height: 195px;
        overflow-y: auto;
        font-size: 13px;
        line-height: 1.52;
        white-space: pre-wrap;
        word-break: break-word;
      }
      #banana-audio-only-banner {
        position: fixed;
        bottom: 16px;
        right: 16px;
        z-index: 2147483646;
        background: #151820;
        color: #F5C518;
        border: 1px solid #F5C518;
        padding: 8px 14px;
        border-radius: 999px;
        font: 600 12px/1.2 'Segoe UI', system-ui, sans-serif;
        box-shadow: 0 8px 24px rgba(0,0,0,0.55);
      }
      body.banana-audio-only-active video,
      body.banana-audio-only-active canvas {
        opacity: 0.001 !important;
        filter: none !important;
        transform: scale(0.02) !important;
        transform-origin: top left !important;
      }
    `;
    (document.head || document.documentElement).appendChild(style);
  };

  if (document.documentElement) injectCosmeticShield();
  document.addEventListener('DOMContentLoaded', injectCosmeticShield);

  // Non-intrusive YouTube skippable-ad fast-forward helper
  let lastYtAdReportedAt = 0;
  setInterval(() => {
    if (!location.hostname.includes('youtube.com')) return;
    const skipBtn = document.querySelector('.ytp-skip-ad-button, .ytp-ad-skip-button, .ytp-ad-skip-button-modern');
    if (skipBtn) {
      skipBtn.click();
      if (window.ipc && Date.now() - lastYtAdReportedAt > 2500) {
        lastYtAdReportedAt = Date.now();
        window.ipc.postMessage(JSON.stringify({ type: 'shield_blocked', kind: 'AD', url: 'https://www.youtube.com/pagead/instream-skip', kb: 160 }));
      }
    }
    const adShowing = document.querySelector('.ad-showing video');
    if (adShowing && isFinite(adShowing.duration) && adShowing.duration > 0 && adShowing.duration < 120) {
      adShowing.muted = true;
      adShowing.currentTime = adShowing.duration;
      if (window.ipc && Date.now() - lastYtAdReportedAt > 2500) {
        lastYtAdReportedAt = Date.now();
        window.ipc.postMessage(JSON.stringify({ type: 'shield_blocked', kind: 'AD', url: 'https://www.youtube.com/api/stats/ads', kb: 220 }));
      }
    }
  }, 900);

  // 2. Audio-Only 0% GPU Video Mode
  window.__bananaSetAudioOnly = function(enable) {
    const active = (typeof enable === 'boolean')
      ? enable
      : !document.body.classList.contains('banana-audio-only-active');
    document.body.classList.toggle('banana-audio-only-active', active);
    let badge = document.getElementById('banana-audio-only-banner');
    if (active) {
      if (!badge) {
        badge = document.createElement('div');
        badge.id = 'banana-audio-only-banner';
        badge.textContent = '🎧 Banana Audio-Only Mode (0% GPU Render)';
        document.body.appendChild(badge);
      }
    } else if (badge) {
      badge.remove();
    }
    if (window.ipc) {
      window.ipc.postMessage(JSON.stringify({ type: 'audio_only_state', active }));
    }
  };

  // 2B. Cross-Platform Tab Audio Mute & Event-Driven Audible State Detector (macOS WKWebView + WebView2)
  let bananaTabMuted = !!window.__bananaInitialMuted;
  let lastReportedAudible = false;

  const syncMediaMuteOnElement = (el) => {
    if (!el || typeof el.muted !== 'boolean') return;
    if (bananaTabMuted) {
      if (!el.hasAttribute('data-banana-prev-muted')) {
        el.setAttribute('data-banana-prev-muted', el.muted ? '1' : '0');
      }
      if (!el.muted) el.muted = true;
    } else if (el.hasAttribute('data-banana-prev-muted')) {
      const wasMuted = el.getAttribute('data-banana-prev-muted') === '1';
      el.removeAttribute('data-banana-prev-muted');
      el.muted = wasMuted;
    }
  };

  const reportAudibleState = () => {
    if (!window.ipc || window !== window.top) return;
    const mediaEls = Array.from(document.querySelectorAll('video, audio'));
    const audible = mediaEls.some(el => {
      const userMuted = el.hasAttribute('data-banana-prev-muted')
        ? el.getAttribute('data-banana-prev-muted') === '1'
        : el.muted;
      return !el.paused && !el.ended && el.readyState >= 2 && el.volume > 0.001 && !userMuted;
    });
    if (audible !== lastReportedAudible) {
      lastReportedAudible = audible;
      window.ipc.postMessage(JSON.stringify({ type: 'audio_playing', audible }));
    }
  };

  window.__bananaSetTabMuted = function(muted) {
    bananaTabMuted = !!muted;
    document.querySelectorAll('video, audio').forEach(syncMediaMuteOnElement);
    reportAudibleState();
  };

  document.addEventListener('play', (e) => {
    if (bananaTabMuted && e && e.target) syncMediaMuteOnElement(e.target);
    reportAudibleState();
  }, true);
  document.addEventListener('playing', (e) => {
    if (bananaTabMuted && e && e.target) syncMediaMuteOnElement(e.target);
    reportAudibleState();
  }, true);
  document.addEventListener('pause', reportAudibleState, true);
  document.addEventListener('ended', reportAudibleState, true);
  document.addEventListener('volumechange', (e) => {
    if (bananaTabMuted && e && e.target && e.target.muted === false) {
      e.target.muted = true;
    }
    reportAudibleState();
  }, true);

  if (bananaTabMuted) {
    document.addEventListener('DOMContentLoaded', () => {
      document.querySelectorAll('video, audio').forEach(syncMediaMuteOnElement);
    });
  }

  // 3. Picture-in-Picture Always-on-Top Launcher
  window.__bananaTogglePiP = async function() {
    const isEn = (window.__bananaLang || 'en') !== 'vi';
    try {
      if (document.pictureInPictureElement) {
        await document.exitPictureInPicture();
        return;
      }
      const videos = Array.from(document.querySelectorAll('video'));
      const target = videos.find(v => !v.paused && v.readyState >= 2) || videos[0];
      if (target && target.requestPictureInPicture) {
        target.removeAttribute('disablePictureInPicture');
        await target.requestPictureInPicture();
      } else if (window.ipc) {
        window.ipc.postMessage(JSON.stringify({
          type: 'toast',
          message: isEn ? 'No HTML5 video found on this page for Picture-in-Picture.' : 'Không tìm thấy khung Video nào trên trang này để ghim PiP.'
        }));
      }
    } catch (err) {
      if (window.ipc) {
        window.ipc.postMessage(JSON.stringify({
          type: 'toast',
          message: (isEn ? 'Could not start PiP: ' : 'Không thể bật PiP: ') + err.message
        }));
      }
    }
  };

  // 4. Smart Bidirectional & Explicit Target-Language Translator (Right-Click Selection, Page VI/EN & Alt+A)
  const hasVietnameseChars = (s) => /[àáạảãâầấậẩẫăằắặẳẵèéẹẻẽêềếệểễìíịỉĩòóọỏõôồốộổỗơờớợởỡùúụủũưừứựửữỳýỵỷỹđ]/i.test(s);
  let bananaThemePref = window.__bananaTheme || 'dark';
  const isEffectiveLightTheme = () => {
    if (bananaThemePref === 'light') return true;
    if (bananaThemePref === 'dark') return false;
    return !!(window.matchMedia && window.matchMedia('(prefers-color-scheme: light)').matches);
  };
  window.__bananaSyncTheme = function(nextTheme) {
    if (nextTheme) bananaThemePref = String(nextTheme).toLowerCase();
    const light = isEffectiveLightTheme();
    const pill = document.getElementById('banana-sel-pill');
    const card = document.getElementById('banana-sel-card');
    if (pill) pill.classList.toggle('is-light', light);
    if (card) card.classList.toggle('is-light', light);
  };

  let bilingualEnabled = false;
  let activePageTransLang = '';
  let pageTransRunId = 0;
  let nextTransReqId = 1;
  let pendingPageTrans = null;
  let pendingSelReqId = 0;

  const notifyTranslateState = (active, lang) => {
    if (window.ipc && window === window.top) {
      window.ipc.postMessage(JSON.stringify({
        type: 'translate_state',
        active: !!active,
        lang: active ? (lang || '') : ''
      }));
    }
  };

  const clearInlinePageTranslations = () => {
    pageTransRunId += 1;
    pendingPageTrans = null;
    document.querySelectorAll('.banana-bilingual-trans').forEach(el => el.remove());
    document.querySelectorAll('[data-banana-translated]').forEach(el => el.removeAttribute('data-banana-translated'));
    bilingualEnabled = false;
    activePageTransLang = '';
    notifyTranslateState(false, '');
  };

  window.__bananaToggleTranslate = function(explicitLang) {
    const isEn = (window.__bananaLang || 'en') !== 'vi';
    const req = explicitLang ? String(explicitLang).toLowerCase() : 'toggle';

    if (req === 'off' || (req === 'toggle' && bilingualEnabled)) {
      clearInlinePageTranslations();
      if (window.ipc) window.ipc.postMessage(JSON.stringify({
        type: 'toast',
        message: isEn ? 'Inline translation hidden.' : 'Đã ẩn bản dịch trên trang.'
      }));
      return;
    }

    // If already translated into the opposite language, clear old spans first so we re-translate cleanly!
    if (bilingualEnabled) {
      clearInlinePageTranslations();
    }

    const candidates = Array.from(document.querySelectorAll('article p, main p, p, h1, h2, h3, li'))
      .filter(el => {
        if (el.hasAttribute('data-banana-translated')) return false;
        const txt = (el.innerText || '').trim();
        return txt.length >= 16 && txt.length <= 750 && el.offsetParent !== null;
      })
      .slice(0, 22);

    if (candidates.length === 0) {
      if (window.ipc) window.ipc.postMessage(JSON.stringify({
        type: 'toast',
        message: isEn ? 'No readable paragraphs found on this page to translate.' : 'Không tìm thấy đoạn văn bản để dịch.'
      }));
      return;
    }

    const texts = candidates.map(el => (el.innerText || '').trim());
    const sampleText = texts.slice(0, 4).join(' ');
    const lang = (req === 'vi' || req === 'en')
      ? req
      : (hasVietnameseChars(sampleText) ? 'en' : 'vi');
    const targetLabel = lang === 'vi' ? (isEn ? 'Vietnamese' : 'Tiếng Việt') : (isEn ? 'English' : 'Tiếng Anh');

    bilingualEnabled = true;
    activePageTransLang = lang;
    const myRun = ++pageTransRunId;
    const reqId = nextTransReqId++;
    pendingPageTrans = { reqId, runId: myRun, lang, elements: candidates, origTexts: texts };
    notifyTranslateState(true, lang);

    if (window.ipc) {
      window.ipc.postMessage(JSON.stringify({
        type: 'toast',
        message: isEn
          ? ('🌐 Translating ' + candidates.length + ' paragraphs → ' + targetLabel + '...')
          : ('🌐 Đang dịch ' + candidates.length + ' đoạn trên trang → ' + targetLabel + '...')
      }));
      window.ipc.postMessage(JSON.stringify({
        type: 'translate_request',
        req_id: reqId,
        kind: 'page',
        target_lang: lang,
        texts
      }));
    }
  };

  // 4A-2. Floating Selection Translator Card & Quick Selection Pill (CSP-Immune Native Rust Bridge)
  if (window === window.top) {
    let lastAnchorX = Math.round((window.innerWidth || 800) / 2 - 160);
    let lastAnchorY = 96;
    let activeSelSourceText = '';
    let activeSelTargetLang = 'vi';
    let lastTranslatedOutput = '';

    const clampCardPos = (x, y) => {
      const vw = window.innerWidth || 800;
      const vh = window.innerHeight || 600;
      return {
        left: Math.max(12, Math.min(x, vw - 384)),
        top: Math.max(12, Math.min(y, vh - 220))
      };
    };

    const renderPillButtonsOrder = (pill, sourceTxt) => {
      if (!pill) return;
      const isViSrc = hasVietnameseChars(sourceTxt || '');
      const firstLang = isViSrc ? 'en' : 'vi';
      const firstLbl = isViSrc ? '→ EN' : '→ VI';
      const secondLang = isViSrc ? 'vi' : 'en';
      const secondLbl = isViSrc ? '→ VI' : '→ EN';
      pill.innerHTML =
        `<span>🍌</span>` +
        `<button type="button" data-tl="${firstLang}">${firstLbl}</button>` +
        `<span style="opacity:0.35">|</span>` +
        `<button type="button" data-tl="${secondLang}">${secondLbl}</button>`;
      pill.querySelectorAll('button[data-tl]').forEach(btn => {
        btn.addEventListener('click', (ev) => {
          ev.preventDefault();
          ev.stopPropagation();
          const tl = btn.getAttribute('data-tl') || firstLang;
          const txt = (window.getSelection && window.getSelection().toString().trim()) || activeSelSourceText;
          pill.style.display = 'none';
          if (txt) window.__bananaTranslateSelection(tl, txt);
        });
      });
    };

    const ensureSelectionUi = () => {
      injectCosmeticShield();
      let pill = document.getElementById('banana-sel-pill');
      if (!pill && document.body) {
        pill = document.createElement('div');
        pill.id = 'banana-sel-pill';
        pill.className = isEffectiveLightTheme() ? 'is-light' : '';
        pill.addEventListener('mousedown', (ev) => { ev.stopPropagation(); });
        renderPillButtonsOrder(pill, activeSelSourceText);
        document.body.appendChild(pill);
      }

      let card = document.getElementById('banana-sel-card');
      if (!card && document.body) {
        card = document.createElement('div');
        card.id = 'banana-sel-card';
        card.className = isEffectiveLightTheme() ? 'is-light' : '';
        card.innerHTML = `
          <div class="banana-sc-top">
            <div class="banana-sc-tabs">
              <button type="button" class="banana-sc-tab active" data-sc-lang="vi">🇻🇳 Tiếng Việt</button>
              <button type="button" class="banana-sc-tab" data-sc-lang="en">🇺🇸 English</button>
            </div>
            <div style="display:flex;align-items:center;gap:5px">
              <button type="button" class="banana-sc-btn" id="banana-sc-copy">📋 Copy</button>
              <button type="button" class="banana-sc-btn" id="banana-sc-close">✕</button>
            </div>
          </div>
          <div class="banana-sc-body" id="banana-sc-body">...</div>
        `;
        card.addEventListener('mousedown', (ev) => { ev.stopPropagation(); });
        card.querySelectorAll('[data-sc-lang]').forEach(tabBtn => {
          tabBtn.addEventListener('click', () => {
            const tl = tabBtn.getAttribute('data-sc-lang') || 'vi';
            if (activeSelSourceText) window.__bananaTranslateSelection(tl, activeSelSourceText);
          });
        });
        card.querySelector('#banana-sc-copy').addEventListener('click', async (ev) => {
          const btn = ev.currentTarget;
          if (!lastTranslatedOutput) return;
          try {
            await navigator.clipboard.writeText(lastTranslatedOutput);
            btn.textContent = '✓ Copied';
            setTimeout(() => { btn.textContent = '📋 Copy'; }, 1400);
          } catch (_) {}
        });
        card.querySelector('#banana-sc-close').addEventListener('click', () => {
          card.style.display = 'none';
        });
        document.body.appendChild(card);
      }
      return { pill, card };
    };

    window.__bananaTranslateSelection = function(targetLang, explicitText) {
      const isEn = (window.__bananaLang || 'en') !== 'vi';
      const rawText = (explicitText || (window.getSelection && window.getSelection().toString()) || activeSelSourceText || '').trim();
      if (!rawText) {
        window.__bananaToggleTranslate(targetLang);
        return;
      }
      activeSelSourceText = rawText.slice(0, 1800);
      if (targetLang === 'auto' || !targetLang) {
        activeSelTargetLang = hasVietnameseChars(activeSelSourceText) ? 'en' : 'vi';
      } else {
        activeSelTargetLang = targetLang === 'en' ? 'en' : 'vi';
      }

      const { pill, card } = ensureSelectionUi();
      if (pill) pill.style.display = 'none';
      if (!card) return;

      card.classList.toggle('is-light', isEffectiveLightTheme());
      card.querySelectorAll('[data-sc-lang]').forEach(b => {
        b.classList.toggle('active', b.getAttribute('data-sc-lang') === activeSelTargetLang);
      });
      const bodyEl = card.querySelector('#banana-sc-body');
      bodyEl.textContent = isEn ? 'Translating selection...' : 'Đang dịch đoạn văn bản...';

      const pos = clampCardPos(lastAnchorX, lastAnchorY);
      card.style.left = pos.left + 'px';
      card.style.top = pos.top + 'px';
      card.style.display = 'flex';

      const reqId = nextTransReqId++;
      pendingSelReqId = reqId;
      if (window.ipc) {
        window.ipc.postMessage(JSON.stringify({
          type: 'translate_request',
          req_id: reqId,
          kind: 'selection',
          target_lang: activeSelTargetLang,
          texts: [activeSelSourceText]
        }));
      }
    };

    window.__bananaOnTranslateResponse = function(resp) {
      if (!resp) return;
      const isEn = (window.__bananaLang || 'en') !== 'vi';
      if (resp.kind === 'selection') {
        if (resp.req_id !== pendingSelReqId) return;
        const bodyEl = document.getElementById('banana-sc-body');
        if (!bodyEl) return;
        if (resp.ok && Array.isArray(resp.results) && resp.results.length > 0 && resp.results[0]) {
          lastTranslatedOutput = resp.results[0];
          bodyEl.textContent = lastTranslatedOutput;
        } else {
          bodyEl.textContent = isEn
            ? 'Unable to connect to translation service.'
            : 'Không thể kết nối máy chủ dịch. Vui lòng kiểm tra mạng.';
        }
      } else if (resp.kind === 'page') {
        if (!pendingPageTrans || resp.req_id !== pendingPageTrans.reqId) return;
        if (!bilingualEnabled || pendingPageTrans.runId !== pageTransRunId) return;
        if (resp.ok && Array.isArray(resp.results)) {
          pendingPageTrans.elements.forEach((el, idx) => {
            const orig = (pendingPageTrans.origTexts[idx] || '').trim();
            const translated = (resp.results[idx] || '').trim();
            if (translated && translated.toLowerCase() !== orig.toLowerCase()) {
              el.setAttribute('data-banana-translated', '1');
              const span = document.createElement('span');
              span.className = 'banana-bilingual-trans';
              span.textContent = '🍌 ' + translated;
              el.appendChild(span);
            }
          });
        } else {
          clearInlinePageTranslations();
          if (window.ipc) {
            window.ipc.postMessage(JSON.stringify({
              type: 'toast',
              message: isEn ? 'Unable to reach translation server.' : 'Không thể kết nối máy chủ dịch.'
            }));
          }
        }
      }
    };

    document.addEventListener('mouseup', (e) => {
      if (e.button !== 0) return;
      setTimeout(() => {
        const sel = window.getSelection ? window.getSelection() : null;
        const txt = sel ? sel.toString().trim() : '';
        const pill = document.getElementById('banana-sel-pill');
        if (!txt || txt.length < 2 || (e.target && e.target.closest && e.target.closest('input, textarea, [contenteditable="true"], #banana-sel-card, #banana-sel-pill'))) {
          if (pill) pill.style.display = 'none';
          return;
        }
        activeSelSourceText = txt.slice(0, 1800);
        try {
          const rect = sel.getRangeAt(0).getBoundingClientRect();
          lastAnchorX = Math.max(12, Math.round(rect.left));
          lastAnchorY = Math.round(rect.bottom + 8);
        } catch (_) {
          lastAnchorX = e.clientX;
          lastAnchorY = e.clientY + 14;
        }
        const ui = ensureSelectionUi();
        if (ui.pill) {
          renderPillButtonsOrder(ui.pill, activeSelSourceText);
          ui.pill.classList.toggle('is-light', isEffectiveLightTheme());
          const vw = window.innerWidth || 800;
          const vh = window.innerHeight || 600;
          ui.pill.style.left = Math.max(10, Math.min(lastAnchorX, vw - 130)) + 'px';
          ui.pill.style.top = Math.max(10, Math.min(lastAnchorY, vh - 40)) + 'px';
          ui.pill.style.display = 'inline-flex';
        }
      }, 15);
    });

    document.addEventListener('contextmenu', (e) => {
      lastAnchorX = e.clientX;
      lastAnchorY = e.clientY + 10;
      const sel = window.getSelection ? window.getSelection().toString().trim() : '';
      if (sel.length >= 2) activeSelSourceText = sel.slice(0, 1800);
    }, true);

    document.addEventListener('mousedown', (e) => {
      const pill = document.getElementById('banana-sel-pill');
      const card = document.getElementById('banana-sel-card');
      if (pill && (!e.target || !pill.contains(e.target))) pill.style.display = 'none';
      if (card && card.style.display !== 'none' && (!e.target || !card.contains(e.target)) && e.button === 0) {
        card.style.display = 'none';
      }
    });

    document.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') {
        const pill = document.getElementById('banana-sel-pill');
        const card = document.getElementById('banana-sel-card');
        if (pill) pill.style.display = 'none';
        if (card) card.style.display = 'none';
      }
    });
  }

  // Keyboard shortcuts inside content tab (Alt+A / Option+A bilingual translate, Ctrl/Cmd+T new tab, Ctrl/Cmd+W close tab, Ctrl/Cmd+L focus Omnibox)
  const IS_MAC_TAB = /Mac|iPhone|iPod|iPad/i.test(navigator.platform || navigator.userAgent || '');
  let lastUserGestureAt = 0;
  const markUserGesture = () => { lastUserGestureAt = Date.now(); };
  window.addEventListener('pointerdown', markUserGesture, true);
  window.addEventListener('mousedown', markUserGesture, true);
  window.addEventListener('keydown', markUserGesture, true);
  window.addEventListener('touchend', markUserGesture, true);

  // 4B. 3-Layer Smart Popup, Click-Hijack & Invisible-Overlay Shield (Windows WebView2 + macOS WKWebView)
  let bananaPopupMode = window.__bananaPopupMode || 'smart';
  let bananaPopupAllow = new Set((window.__bananaPopupAllowHosts || []).map(h => String(h).toLowerCase()));

  window.__bananaSyncPopupConfig = function(mode, allowList) {
    if (mode) bananaPopupMode = String(mode).toLowerCase();
    if (Array.isArray(allowList)) {
      bananaPopupAllow = new Set(allowList.map(h => String(h).toLowerCase()));
    }
  };

  if (window === window.top) {
    const cleanHost = (h) => String(h || '').toLowerCase().replace(/^www\./, '');
    const registrableRoot = (h) => {
      const parts = cleanHost(h).split('.').filter(Boolean);
      if (parts.length <= 2) return parts.join('.');
      const sld = parts[parts.length - 2];
      if (['com', 'co', 'net', 'org', 'gov', 'edu', 'ac'].includes(sld) && parts.length >= 3) {
        return parts.slice(-3).join('.');
      }
      return parts.slice(-2).join('.');
    };
    const isCurrentSiteWhitelisted = () => {
      const h = cleanHost(location.hostname);
      if (!h) return false;
      for (const allowed of bananaPopupAllow) {
        if (h === allowed || h.endsWith('.' + allowed)) return true;
      }
      return false;
    };
    const isTrustedAuthOrPaymentUrl = (uObj) => {
      const h = cleanHost(uObj.hostname);
      const p = (uObj.pathname + uObj.search).toLowerCase();
      const trustedHosts = [
        'accounts.google.com', 'pay.google.com', 'docs.google.com', 'drive.google.com',
        'appleid.apple.com', 'login.microsoftonline.com', 'login.live.com',
        'github.com', 'gitlab.com', 'id.zalo.me', 'oauth.zaloapp.com', 'chat.zalo.me',
        'paypal.com', 'checkout.stripe.com', 'billing.stripe.com',
        'vnpayment.vn', 'momo.vn', 'payment.momo.vn', 'zalopay.vn', 'onepay.vn', 'payos.vn', 'sepay.vn'
      ];
      if (trustedHosts.some(th => h === th || h.endsWith('.' + th))) return true;
      if ((h === 'facebook.com' || h.endsWith('.facebook.com')) && /\/(dialog|oauth|login|sharer|v\d+\.\d+\/dialog)/.test(p)) return true;
      if ((h === 'youtube.com' || h === 'youtu.be') && (p.startsWith('/watch') || p.startsWith('/shorts'))) return true;
      if (/\/(oauth2?|authorize|openid|sso|saml)(\/|\?|$)/.test(p)) return true;
      return false;
    };
    const resolveHttpPopupUrl = (rawHref) => {
      if (!rawHref || typeof rawHref !== 'string') return null;
      const t = rawHref.trim();
      if (!t || t === '#' || /^javascript:|^about:|^data:|^blob:|^mailto:|^tel:/i.test(t)) return null;
      try {
        const u = new URL(t, location.href);
        if (u.protocol === 'http:' || u.protocol === 'https:') return u;
      } catch (_) {}
      return null;
    };
    const isInvisibleClickTrapOverlay = (el) => {
      if (!el || !el.getBoundingClientRect || el === document.body || el === document.documentElement) return false;
      const vw = window.innerWidth || 1;
      const vh = window.innerHeight || 1;
      const r = el.getBoundingClientRect();
      if (r.width < vw * 0.58 || r.height < vh * 0.52) return false;
      const st = window.getComputedStyle(el);
      if (st.position !== 'fixed' && st.position !== 'absolute') return false;
      const z = parseInt(st.zIndex || '0', 10);
      const op = parseFloat(st.opacity || '1');
      const bg = (st.backgroundColor || '').replace(/\s+/g, '');
      const isTransparent = op <= 0.08 || bg === 'transparent' || bg === 'rgba(0,0,0,0)';
      const txtLen = ((el.innerText || '').trim()).length;
      return isTransparent && txtLen < 6 && (isNaN(z) || z >= 50 || el.tagName === 'A');
    };

    let lastClickedNonLinkMedia = false;

    // Layer 1: Neutralize transparent full-screen click-hijack overlays BEFORE click fires!
    document.addEventListener('pointerdown', (e) => {
      if (!e.isTrusted || bananaPopupMode === 'off' || isCurrentSiteWhitelisted()) return;
      const tgt = e.target;
      if (tgt && isInvisibleClickTrapOverlay(tgt)) {
        const hrefObj = tgt.tagName === 'A' ? resolveHttpPopupUrl(tgt.getAttribute('href') || tgt.href) : null;
        tgt.style.setProperty('pointer-events', 'none', 'important');
        tgt.remove();
        if (hrefObj && window.ipc) {
          window.ipc.postMessage(JSON.stringify({
            type: 'popup_blocked',
            url: hrefObj.href,
            reason: 'invisible_overlay'
          }));
        }
        return;
      }
      const anchor = tgt && tgt.closest ? tgt.closest('a[href]') : null;
      const btn = tgt && tgt.closest ? tgt.closest('button, [role="button"], input[type="submit"], input[type="button"]') : null;
      lastClickedNonLinkMedia = !anchor && (!btn || !!(tgt && tgt.closest && tgt.closest('video, audio, canvas, .jwplayer, .video-js, .plyr')));
    }, true);

    // Layer 2: Unified Anchor New-Tab Bridge + Synthetic `!e.isTrusted` Popunder Blocker (Windows & macOS)
    const onSmartLinkClick = (e) => {
      if (e.defaultPrevented) return;
      const anchor = e.target && e.target.closest ? e.target.closest('a[href]') : null;
      if (!anchor || anchor.hasAttribute('download')) return;

      const isMiddle = e.type === 'auxclick' && e.button === 1;
      const isPrimary = e.type === 'click' && e.button === 0;
      if (!isMiddle && !isPrimary) return;

      const targetAttr = (anchor.getAttribute('target') || '').toLowerCase();
      const wantsBlank = targetAttr === '_blank' || targetAttr === 'blank';
      const modNewTab = isPrimary && (IS_MAC_TAB ? e.metaKey : e.ctrlKey);
      const wantsBgTab = isMiddle || modNewTab;
      if (!wantsBlank && !wantsBgTab) return;

      const uObj = resolveHttpPopupUrl(anchor.getAttribute('href') || anchor.href);
      if (!uObj) return;

      // Block synthetic JS `a.click()` (`!e.isTrusted`) or invisible full-screen `<a>` overlays!
      const isSynthetic = !e.isTrusted;
      const isTrap = isInvisibleClickTrapOverlay(anchor) || (anchor.offsetWidth <= 2 && anchor.offsetHeight <= 2);
      if ((isSynthetic || isTrap) && bananaPopupMode !== 'off' && !isCurrentSiteWhitelisted()) {
        const sameRoot = registrableRoot(location.hostname) === registrableRoot(uObj.hostname);
        if (!isTrustedAuthOrPaymentUrl(uObj) && (bananaPopupMode === 'strict' || !sameRoot)) {
          e.preventDefault();
          e.stopImmediatePropagation();
          if (window.ipc) {
            window.ipc.postMessage(JSON.stringify({
              type: 'popup_blocked',
              url: uObj.href,
              reason: isSynthetic ? 'synthetic_click' : 'invisible_overlay'
            }));
          }
          return;
        }
      }

      e.preventDefault();
      e.stopPropagation();
      if (window.ipc) {
        window.ipc.postMessage(JSON.stringify({
          type: 'open_new_tab',
          url: uObj.href,
          background: wantsBgTab,
          trusted_anchor: true
        }));
      }
    };

    document.addEventListener('click', onSmartLinkClick, true);
    document.addEventListener('auxclick', onSmartLinkClick, true);

    // Layer 3: Cross-Platform `window.open` Firewall (stops auto-timers & cross-domain click-hijacks!)
    window.open = function(rawUrl, target) {
      const tgt = String(target || '_blank').toLowerCase();
      const hasGesture = (navigator.userActivation && navigator.userActivation.isActive) || (Date.now() - lastUserGestureAt < 1300);
      const uObj = resolveHttpPopupUrl(typeof rawUrl === 'string' ? rawUrl : (rawUrl && rawUrl.href ? rawUrl.href : ''));
      if (!uObj) return null;

      if (tgt === '_self' || tgt === '_top' || tgt === '_parent') {
        if (hasGesture) location.href = uObj.href;
        return window;
      }

      const whitelisted = isCurrentSiteWhitelisted();
      const trustedDest = isTrustedAuthOrPaymentUrl(uObj);
      const sameRoot = registrableRoot(location.hostname) === registrableRoot(uObj.hostname);

      if (bananaPopupMode !== 'off' && !whitelisted) {
        if (!hasGesture) {
          if (window.ipc) {
            window.ipc.postMessage(JSON.stringify({ type: 'popup_blocked', url: uObj.href, reason: 'auto_timer' }));
          }
          return null;
        }
        if (bananaPopupMode === 'strict' && !trustedDest) {
          if (window.ipc) {
            window.ipc.postMessage(JSON.stringify({ type: 'popup_blocked', url: uObj.href, reason: 'strict_mode' }));
          }
          return null;
        }
        if (bananaPopupMode === 'smart' && !trustedDest && !sameRoot && lastClickedNonLinkMedia) {
          if (window.ipc) {
            window.ipc.postMessage(JSON.stringify({ type: 'popup_blocked', url: uObj.href, reason: 'click_hijack' }));
          }
          return null;
        }
      }

      if (window.ipc) {
        window.ipc.postMessage(JSON.stringify({
          type: 'open_new_tab',
          url: uObj.href,
          background: false,
          trusted_anchor: whitelisted || trustedDest || (!lastClickedNonLinkMedia && hasGesture)
        }));
        return { closed: false, focus() {}, blur() {}, close() { this.closed = true; }, postMessage() {} };
      }
      return null;
    };
  }

  window.addEventListener('keydown', (e) => {
    const primaryMod = IS_MAC_TAB ? e.metaKey : e.ctrlKey;
    if (e.ctrlKey && e.key === 'Tab') {
      e.preventDefault();
      if (window.ipc) window.ipc.postMessage(JSON.stringify({ type: 'hotkey', action: e.shiftKey ? 'prev_tab' : 'next_tab' }));
    } else if (primaryMod && e.shiftKey && !e.altKey && (e.code === 'KeyA' || e.key === 'A' || e.key === 'a')) {
      e.preventDefault();
      if (window.ipc) window.ipc.postMessage(JSON.stringify({ type: 'hotkey', action: 'tab_search' }));
    } else if ((IS_MAC_TAB ? (e.metaKey && !e.shiftKey && (e.code === 'KeyY' || e.key === 'y' || e.key === 'Y')) : (e.ctrlKey && !e.shiftKey && (e.code === 'KeyH' || e.key === 'h' || e.key === 'H'))) && !e.altKey) {
      e.preventDefault();
      if (window.ipc) window.ipc.postMessage(JSON.stringify({ type: 'hotkey', action: 'open_history' }));
    } else if ((IS_MAC_TAB ? (e.metaKey && e.shiftKey) : (e.ctrlKey && !e.shiftKey)) && !e.altKey && (e.code === 'KeyJ' || e.key === 'j' || e.key === 'J')) {
      e.preventDefault();
      if (window.ipc) window.ipc.postMessage(JSON.stringify({ type: 'hotkey', action: 'open_downloads' }));
    } else if (primaryMod && !e.shiftKey && !e.altKey && /^Digit[1-9]$/.test(e.code || '')) {
      e.preventDefault();
      const idx = Number((e.code || 'Digit1').slice(5));
      if (window.ipc) window.ipc.postMessage(JSON.stringify({ type: 'hotkey', action: 'tab_index', index: idx }));
    } else if (e.altKey && !e.ctrlKey && !e.metaKey && (e.code === 'KeyA' || e.key === 'a' || e.key === 'A')) {
      e.preventDefault();
      window.__bananaToggleTranslate();
    } else if (primaryMod && !e.shiftKey && (e.code === 'KeyT' || e.key === 't' || e.key === 'T')) {
      e.preventDefault();
      if (window.ipc) window.ipc.postMessage(JSON.stringify({ type: 'hotkey', action: 'new_tab' }));
    } else if (primaryMod && !e.shiftKey && (e.code === 'KeyW' || e.key === 'w' || e.key === 'W')) {
      e.preventDefault();
      if (window.ipc) window.ipc.postMessage(JSON.stringify({ type: 'hotkey', action: 'close_tab' }));
    } else if (primaryMod && !e.shiftKey && (e.code === 'KeyL' || e.key === 'l' || e.key === 'L')) {
      e.preventDefault();
      if (window.ipc) window.ipc.postMessage(JSON.stringify({ type: 'hotkey', action: 'focus_url' }));
    } else if (e.ctrlKey && !e.shiftKey && !e.altKey && !e.metaKey && (e.code === 'KeyM' || e.key === 'm' || e.key === 'M')) {
      e.preventDefault();
      if (window.ipc) window.ipc.postMessage(JSON.stringify({ type: 'hotkey', action: 'toggle_mute' }));
    } else if (primaryMod && !e.shiftKey && (e.code === 'KeyD' || e.key === 'd' || e.key === 'D')) {
      e.preventDefault();
      if (window.ipc) window.ipc.postMessage(JSON.stringify({ type: 'hotkey', action: 'bookmark_tab' }));
    }
  });

  // 4C. Zero-RAM Closed-Shadow-DOM Live Omnibox Suggestion Dropdown Mirror (0px Page Shift, Zero Clipping!)
  if (window === window.top) {
    let omniHost = null;
    let omniRoot = null;
    let omniOpen = false;

    const ensureLiveOmniOverlay = () => {
      if (omniHost && omniRoot) {
        if (!omniHost.isConnected && document.documentElement) {
          document.documentElement.appendChild(omniHost);
        }
        return omniRoot;
      }
      if (!document.documentElement) return null;
      omniHost = document.createElement('div');
      omniHost.id = 'banana-live-omni-host';
      omniHost.style.cssText = 'all:initial;position:fixed;top:0;left:0;width:0;height:0;z-index:2147483647;pointer-events:none;';
      omniRoot = omniHost.attachShadow({ mode: 'closed' });
      const st = document.createElement('style');
      st.textContent = `
        .omni-box {
          position: fixed;
          top: 3px;
          pointer-events: auto;
          background: #24262C;
          color: #E6E7E9;
          border: 1px solid #3D414C;
          border-radius: 13px;
          box-shadow: 0 16px 40px rgba(0,0,0,0.52), 0 2px 8px rgba(0,0,0,0.28);
          padding: 5px;
          font-family: 'Segoe UI Variable Text', 'Segoe UI', system-ui, -apple-system, sans-serif;
          box-sizing: border-box;
          overflow: hidden;
        }
        .omni-box.is-light {
          background: #FFFFFF;
          color: #202124;
          border-color: #DADCE0;
          box-shadow: 0 14px 36px rgba(32,33,36,0.2), 0 2px 8px rgba(32,33,36,0.08);
        }
        .omni-row {
          display: flex;
          align-items: center;
          justify-content: space-between;
          gap: 9px;
          padding: 6px 9px;
          border-radius: 9px;
          cursor: pointer;
          user-select: none;
        }
        .omni-row:hover, .omni-row.sel {
          background: rgba(138,180,248,0.14);
        }
        .omni-box.is-light .omni-row:hover, .omni-box.is-light .omni-row.sel {
          background: #E8F0FE;
        }
        .omni-left {
          display: flex;
          align-items: center;
          gap: 9px;
          min-width: 0;
          flex: 1;
        }
        .omni-ic {
          width: 22px;
          height: 22px;
          border-radius: 6px;
          background: rgba(128,128,128,0.13);
          display: flex;
          align-items: center;
          justify-content: center;
          font-size: 11.5px;
          flex-shrink: 0;
        }
        .omni-ic img {
          width: 15px;
          height: 15px;
          border-radius: 3px;
        }
        .omni-txt {
          display: flex;
          align-items: baseline;
          gap: 7px;
          min-width: 0;
          flex: 1;
          overflow: hidden;
        }
        .omni-title {
          font-size: 12.5px;
          font-weight: 500;
          white-space: nowrap;
          overflow: hidden;
          text-overflow: ellipsis;
          max-width: 58%;
        }
        .omni-url {
          font-size: 11.5px;
          color: #8AB4F8;
          white-space: nowrap;
          overflow: hidden;
          text-overflow: ellipsis;
          flex: 1;
        }
        .omni-box.is-light .omni-url { color: #1A73E8; }
        .omni-right {
          display: flex;
          align-items: center;
          gap: 5px;
          flex-shrink: 0;
        }
        .omni-tag {
          font-size: 10px;
          font-weight: 600;
          padding: 1px 6px;
          border-radius: 999px;
          background: rgba(128,128,128,0.15);
          color: #A6A9AE;
        }
        .omni-box.is-light .omni-tag { color: #5F6368; background: #F1F3F4; }
        .omni-del {
          all: unset;
          width: 18px;
          height: 18px;
          border-radius: 50%;
          display: inline-flex;
          align-items: center;
          justify-content: center;
          font-size: 10px;
          opacity: 0.65;
          cursor: pointer;
        }
        .omni-del:hover { opacity: 1; background: rgba(239,68,68,0.2); color: #EF4444; }
      `;
      omniRoot.appendChild(st);
      const box = document.createElement('div');
      box.className = 'omni-box';
      box.id = 'box';
      box.style.display = 'none';
      omniRoot.appendChild(box);
      document.documentElement.appendChild(omniHost);
      return omniRoot;
    };

    window.__bananaRenderLiveOmniboxPopup = function(payload) {
      const root = ensureLiveOmniOverlay();
      if (!root) return;
      const box = root.getElementById('box');
      if (!box) return;
      if (!payload || !payload.open || !Array.isArray(payload.items) || payload.items.length === 0) {
        box.style.display = 'none';
        omniOpen = false;
        return;
      }
      omniOpen = true;
      box.classList.toggle('is-light', isEffectiveLightTheme());
      const vw = window.innerWidth || 900;
      const w = Math.max(260, Math.min(Number(payload.width || 520), vw - 16));
      const l = Math.max(8, Math.min(Number(payload.left || 140), vw - w - 8));
      box.style.left = l + 'px';
      box.style.width = w + 'px';
      box.innerHTML = '';

      payload.items.forEach((it, idx) => {
        const row = document.createElement('div');
        row.className = 'omni-row' + (idx === payload.selected_index ? ' sel' : '');
        row.addEventListener('mousedown', (ev) => {
          ev.preventDefault();
          ev.stopPropagation();
          box.style.display = 'none';
          omniOpen = false;
          if (window.ipc) {
            window.ipc.postMessage(JSON.stringify({
              type: 'omnibox_pick',
              url: it.url || '',
              switch_tab_id: it.switch_tab_id || 0
            }));
          }
        });

        const left = document.createElement('div');
        left.className = 'omni-left';
        const ic = document.createElement('div');
        ic.className = 'omni-ic';
        if (it.favicon_host) {
          const img = document.createElement('img');
          img.src = 'https://www.google.com/s2/favicons?domain=' + encodeURIComponent(it.favicon_host) + '&sz=32';
          img.onerror = () => { ic.textContent = it.icon_txt || '🌐'; };
          ic.appendChild(img);
        } else {
          ic.textContent = it.icon_txt || '🔍';
        }
        left.appendChild(ic);

        const txt = document.createElement('div');
        txt.className = 'omni-txt';
        const title = document.createElement('span');
        title.className = 'omni-title';
        title.textContent = it.title || it.url || '';
        txt.appendChild(title);
        if (it.display_url) {
          const uSpan = document.createElement('span');
          uSpan.className = 'omni-url';
          uSpan.textContent = '— ' + it.display_url;
          txt.appendChild(uSpan);
        }
        left.appendChild(txt);
        row.appendChild(left);

        const right = document.createElement('div');
        right.className = 'omni-right';
        if (it.badge) {
          const tag = document.createElement('span');
          tag.className = 'omni-tag';
          tag.textContent = it.badge;
          right.appendChild(tag);
        }
        if (it.history_id) {
          const del = document.createElement('button');
          del.type = 'button';
          del.className = 'omni-del';
          del.textContent = '✕';
          del.title = 'Remove from history';
          del.addEventListener('mousedown', (ev) => {
            ev.preventDefault();
            ev.stopPropagation();
            row.remove();
            if (window.ipc) {
              window.ipc.postMessage(JSON.stringify({
                type: 'omnibox_del_history',
                id: it.history_id
              }));
            }
          });
          right.appendChild(del);
        }
        row.appendChild(right);
        box.appendChild(row);
      });
      box.style.display = 'block';
    };

    document.addEventListener('mousedown', (e) => {
      if (omniOpen && (!omniHost || e.target !== omniHost)) {
        omniOpen = false;
        const box = omniRoot && omniRoot.getElementById('box');
        if (box) box.style.display = 'none';
        if (window.ipc) {
          window.ipc.postMessage(JSON.stringify({ type: 'omnibox_dismiss' }));
        }
      }
    });
  }

  // 5. Instant Offline Page / YouTube Key-Point Digest Extractor
  window.__bananaExtractDigest = function() {
    const title = document.title || location.href;
    const metaDesc = document.querySelector('meta[name="description"]')?.content || '';
    const blocks = Array.from(document.querySelectorAll('article p, main p, p, h2, h3'))
      .map(el => (el.innerText || '').replace(/\s+/g, ' ').trim())
      .filter(t => t.length > 45 && t.length < 420);

    const unique = [];
    for (const b of blocks) {
      if (!unique.some(u => u.slice(0, 35) === b.slice(0, 35))) {
        unique.push(b);
      }
      if (unique.length >= 6) break;
    }
    if (unique.length === 0 && metaDesc) unique.push(metaDesc);

    const wordCount = (document.body?.innerText || '').split(/\s+/).filter(Boolean).length;
    const readMin = Math.max(1, Math.round(wordCount / 220));

    if (window.ipc) {
      window.ipc.postMessage(JSON.stringify({
        type: 'page_digest',
        title,
        url: location.href,
        read_minutes: readMin,
        word_count: wordCount,
        bullets: unique
      }));
    }
  };
  // 6. Real-Time SPA URL Sync + TikTok / YouTube / Reels / Open HTML5 Media Sniffer (100% DRM-Respecting)
  let lastReportedHref = location.href;
  const reportedMedia = new Set();
  const reportedYtMeta = new Map();

  // Finds the primary visible <video> near the center of the viewport (crucial for TikTok For-You & Shorts/Reels feeds!)
  const findActiveViewportVideo = () => {
    const vids = Array.from(document.querySelectorAll('video'));
    if (vids.length === 0) return null;
    const playing = vids.filter(v => !v.paused && v.readyState >= 2 && v.offsetWidth > 120 && v.offsetHeight > 120);
    const pool = playing.length > 0 ? playing : vids.filter(v => v.offsetWidth > 120 && v.offsetHeight > 120);
    if (pool.length === 0) return vids[0];
    const cy = window.innerHeight / 2;
    let best = pool[0];
    let bestDist = Infinity;
    for (const v of pool) {
      const r = v.getBoundingClientRect();
      const mid = (r.top + r.bottom) / 2;
      const d = Math.abs(mid - cy);
      if (d < bestDist) {
        bestDist = d;
        best = v;
      }
    }
    return best;
  };

  // Extracts the exact TikTok video permalink & direct CDN stream for the currently visible video card (works on /foryou, /@user, and /video/ID!)
  const detectTikTokActiveVideo = (activeVid) => {
    if (!location.hostname.includes('tiktok.com')) return null;
    let permalink = null;
    if (/\/@[^/]+\/(video|photo)\/\d+/.test(location.pathname)) {
      permalink = location.origin + location.pathname;
    }
    let author = '';
    let caption = '';
    let directCdnUrl = '';

    if (activeVid) {
      const srcs = [];
      if (activeVid.currentSrc && activeVid.currentSrc.startsWith('http')) srcs.push(activeVid.currentSrc);
      if (activeVid.src && activeVid.src.startsWith('http')) srcs.push(activeVid.src);
      activeVid.querySelectorAll('source').forEach(s => {
        if (s.src && s.src.startsWith('http')) srcs.push(s.src);
      });
      if (srcs.length > 0) directCdnUrl = srcs[0];

      // Walk up DOM ancestors to find xgwrapper-<idx>-<19_digit_video_id> or nearby /@user/video/ID links
      let node = activeVid;
      for (let depth = 0; depth < 14 && node && node !== document.body; depth++, node = node.parentElement) {
        if (!permalink) {
          const idMatch = node.id ? node.id.match(/xgwrapper[^-]*-(\d{17,21})/i) : null;
          if (idMatch && idMatch[1]) {
            const vidId = idMatch[1];
            const authorAnchor = node.parentElement?.querySelector('a[href^="/@"]');
            const rawHref = authorAnchor ? (authorAnchor.getAttribute('href') || '') : '';
            const handle = rawHref.split('/')[1] || '@_';
            permalink = 'https://www.tiktok.com/' + handle + '/video/' + vidId;
          }
          const xgw = (!permalink && node.querySelector) ? node.querySelector('[id*="xgwrapper"]') : null;
          const xgwMatch = (xgw && xgw.id) ? xgw.id.match(/(\d{17,21})/) : null;
          if (!permalink && xgwMatch && xgwMatch[1]) {
            const vidId = xgwMatch[1];
            const authorAnchor = node.querySelector('a[href^="/@"]');
            const rawHref = authorAnchor ? (authorAnchor.getAttribute('href') || '') : '';
            const handle = rawHref.split('/')[1] || '@_';
            permalink = 'https://www.tiktok.com/' + handle + '/video/' + vidId;
          }
          const vidLink = (!permalink && node.querySelector) ? node.querySelector('a[href*="/video/"]') : null;
          if (!permalink && vidLink && vidLink.href) {
            permalink = vidLink.href.split('?')[0];
          }
        }
        if (!author && node.querySelector) {
          const aEl = node.querySelector('[data-e2e="video-author-uniqueid"], [data-e2e="browse-username"], a[href^="/@"]');
          if (aEl && aEl.textContent) author = aEl.textContent.trim().replace(/^@/, '');
        }
        if (!caption && node.querySelector) {
          const cEl = node.querySelector('[data-e2e="video-desc"], [data-e2e="browse-video-desc"]');
          if (cEl && cEl.textContent) caption = cEl.textContent.trim().slice(0, 70);
        }
        if (permalink && (author || caption)) break;
      }
    }

    const label = [author ? ('@' + author) : 'TikTok', caption || document.title || 'Video'].filter(Boolean).join(' — ');
    return { permalink, directCdnUrl, label };
  };

  // In-browser authenticated fetch downloader for cookie-bound CDN streams (e.g. TikTok v16-webapp-prime CDN!)
  window.__bananaFetchDownload = async function(cdnUrl, suggestedFilename, fallbackPermalink) {
    const isEn = (window.__bananaLang || 'en') !== 'vi';
    try {
      if (window.ipc) {
        window.ipc.postMessage(JSON.stringify({
          type: 'toast',
          message: isEn ? '⚡ Saving video via authenticated browser session...' : '⚡ Đang tải nhanh Video qua phiên trình duyệt...'
        }));
      }
      const resp = await fetch(cdnUrl, { credentials: 'include' });
      if (!resp.ok) throw new Error('HTTP ' + resp.status);
      const blob = await resp.blob();
      if (blob.size < 1024) throw new Error('Empty stream');
      const blobUrl = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = blobUrl;
      a.download = suggestedFilename || ('Banana_Video_' + Date.now() + '.mp4');
      document.body.appendChild(a);
      a.click();
      setTimeout(() => {
        URL.revokeObjectURL(blobUrl);
        a.remove();
      }, 6000);
    } catch (err) {
      // Fallback to yt-dlp extraction if CORS blocks direct fetch
      if (window.ipc) {
        window.ipc.postMessage(JSON.stringify({
          type: 'fallback_ytdlp',
          url: fallbackPermalink || location.href
        }));
      }
    }
  };

  const scanHtml5MediaElements = () => {
    if (!window.ipc) return;

    // Report page video availability for contextual toolbar icons (0% GPU / PiP)
    const allVideos = Array.from(document.querySelectorAll('video'));
    const hasVideo = allVideos.length > 0;
    if (window.__bananaLastHasVideo !== hasVideo) {
      window.__bananaLastHasVideo = hasVideo;
      window.ipc.postMessage(JSON.stringify({ type: 'video_presence', has_video: hasVideo }));
    }

    const activeVid = findActiveViewportVideo();
    const host = location.hostname.toLowerCase();

    // A) TikTok Specialized Detection (For-You Feed + Profile + Direct Video URL)
    if (host.includes('tiktok.com')) {
      const tt = detectTikTokActiveVideo(activeVid);
      if (tt) {
        const res = (activeVid && activeVid.videoHeight > 0) ? (activeVid.videoHeight + 'p') : 'HD';
        if (tt.directCdnUrl && !reportedMedia.has(tt.directCdnUrl)) {
          reportedMedia.add(tt.directCdnUrl);
          window.ipc.postMessage(JSON.stringify({
            type: 'media_detected',
            url: tt.directCdnUrl,
            page_permalink: tt.permalink || location.href,
            title: tt.label,
            resolution: res,
            format_override: 'TIKTOK MP4',
            in_page_fetch: true,
            is_media: true
          }));
        }
        if (tt.permalink && !reportedMedia.has(tt.permalink)) {
          reportedMedia.add(tt.permalink);
          window.ipc.postMessage(JSON.stringify({
            type: 'media_detected',
            url: tt.permalink,
            page_permalink: tt.permalink,
            title: tt.label,
            resolution: res,
            format_override: 'TIKTOK HD',
            use_ytdlp: true,
            is_media: true
          }));
        }
      }
    }

    // B) YouTube Watch & Shorts Detection (MSE blob: streams -> auto-register active video permalink + live title/res refresh!)
    if (host.includes('youtube.com') && (location.pathname === '/watch' || location.pathname.startsWith('/shorts/'))) {
      let cleanYtUrl = location.origin + location.pathname;
      if (location.pathname === '/watch') {
        const vParam = new URLSearchParams(location.search).get('v');
        if (vParam) cleanYtUrl = 'https://www.youtube.com/watch?v=' + vParam;
      }
      const domH1 = document.querySelector('ytd-watch-metadata h1 yt-formatted-string, #title h1 yt-formatted-string, ytd-reel-video-renderer[is-active] h2')?.textContent?.trim() || '';
      const docTitle = (document.title || '').replace(/^\(\d+\)\s*/, '').replace(/\s*-\s*YouTube$/i, '').trim();
      const ytTitle = domH1 || (docTitle && docTitle.toLowerCase() !== 'youtube' ? docTitle : 'YouTube Video (MP4)');
      const res = (activeVid && activeVid.videoHeight > 0) ? (activeVid.videoHeight + 'p') : '1080p';
      const metaSig = ytTitle + '|' + res;

      if (reportedYtMeta.get(cleanYtUrl) !== metaSig) {
        reportedYtMeta.set(cleanYtUrl, metaSig);
        window.ipc.postMessage(JSON.stringify({
          type: 'media_detected',
          url: cleanYtUrl,
          page_permalink: cleanYtUrl,
          title: ytTitle,
          resolution: res,
          format_override: 'YOUTUBE MP4',
          use_ytdlp: true,
          is_media: true
        }));
      }
    }

    // C) Facebook Reels / Watch & X / Instagram Video Permalinks
    if (
      (host.includes('facebook.com') && /\/(reel|watch|videos)\b/.test(location.pathname + location.search)) ||
      ((host.includes('x.com') || host.includes('twitter.com')) && location.pathname.includes('/status/') && hasVideo) ||
      (host.includes('instagram.com') && /\/(reel|p)\//.test(location.pathname) && hasVideo)
    ) {
      if (!reportedMedia.has(location.href)) {
        reportedMedia.add(location.href);
        window.ipc.postMessage(JSON.stringify({
          type: 'media_detected',
          url: location.href,
          page_permalink: location.href,
          title: document.title || host,
          resolution: 'HD',
          format_override: 'SOCIAL HD',
          use_ytdlp: true,
          is_media: true
        }));
      }
    }

    // D) Standard Open HTML5 <video> & <audio> Streams (100% DRM-Respecting)
    document.querySelectorAll('video, audio').forEach(el => {
      if (el.mediaKeys) return; // Skip DRM/EME streams (Netflix, Spotify, etc.)
      const candidates = [];
      if (el.currentSrc) candidates.push(el.currentSrc);
      if (el.src) candidates.push(el.src);
      el.querySelectorAll('source').forEach(s => { if (s.src) candidates.push(s.src); });

      const res = (el.tagName === 'VIDEO' && el.videoHeight > 0) ? (el.videoHeight + 'p') : '';
      for (const u of candidates) {
        if ((u.startsWith('http://') || u.startsWith('https://')) && !reportedMedia.has(u)) {
          reportedMedia.add(u);
          const isTikTokCdn = /tiktokcdn|tiktokv\.com|webapp-prime\.tiktok|byteoversea/i.test(u);
          window.ipc.postMessage(JSON.stringify({
            type: 'media_detected',
            url: u,
            title: document.title || '',
            resolution: res,
            format_override: isTikTokCdn ? 'TIKTOK MP4' : '',
            in_page_fetch: isTikTokCdn,
            is_media: true
          }));
        }
      }
    });
  };

  // Hook SPA history.pushState / replaceState / popstate so YouTube & TikTok URLs ALWAYS stay in sync!
  let lastReportedFavicon = '';
  const detectAndReportFavicon = () => {
    if (!window.ipc || !location.href.startsWith('http')) return;
    const iconEl = document.querySelector(
      'link[rel="icon"], link[rel="shortcut icon"], link[rel*="icon"]'
    );
    const fav = (iconEl && iconEl.href) ? iconEl.href : (location.origin + '/favicon.ico');
    if (fav && fav !== lastReportedFavicon) {
      lastReportedFavicon = fav;
      window.ipc.postMessage(JSON.stringify({ type: 'favicon_detected', favicon_url: fav }));
    }
  };

  const notifySpaUrlIfChanged = () => {
    if (location.href !== lastReportedHref) {
      lastReportedHref = location.href;
      reportedMedia.delete(location.href);
      reportedYtMeta.clear();
      if (window.ipc) {
        window.ipc.postMessage(JSON.stringify({
          type: 'spa_url_changed',
          url: location.href,
          title: document.title || ''
        }));
      }
      detectAndReportFavicon();
      setTimeout(scanHtml5MediaElements, 350);
    }
  };

  const origPushState = history.pushState;
  history.pushState = function(...args) {
    const ret = origPushState.apply(this, args);
    notifySpaUrlIfChanged();
    return ret;
  };
  const origReplaceState = history.replaceState;
  history.replaceState = function(...args) {
    const ret = origReplaceState.apply(this, args);
    notifySpaUrlIfChanged();
    return ret;
  };
  window.addEventListener('popstate', notifySpaUrlIfChanged);

  // Periodic lightweight check for infinite-scroll feeds (TikTok For-You, Shorts, Reels)
  setInterval(() => {
    notifySpaUrlIfChanged();
    if (document.visibilityState === 'visible') {
      scanHtml5MediaElements();
    }
  }, 1100);

  // 7. Bab AI MCP Token-Saving Clean Markdown + Interactive Ref Agent Bridge (`~85%` fewer tokens vs raw DOM!)
  window.__bananaMcpExec = function(reqId, action, params) {
    const sendMcpReply = (ok, data, error) => {
      if (window.ipc) {
        window.ipc.postMessage(JSON.stringify({
          type: 'mcp_dom_result',
          req_id: reqId,
          ok: !!ok,
          data: data || {},
          error: error || ''
        }));
      }
    };

    try {
      const p = params || {};
      const isElVisible = (el) => {
        if (!el || el.nodeType !== 1) return false;
        if (el.closest('#banana-sel-pill, #banana-sel-card, #banana-live-omni-host, script, style, noscript, template, svg')) return false;
        const st = window.getComputedStyle(el);
        if (!st || st.display === 'none' || st.visibility === 'hidden' || parseFloat(st.opacity || '1') === 0) return false;
        const r = el.getBoundingClientRect();
        return r.width > 1 && r.height > 1;
      };

      const flashAiTarget = (el) => {
        try {
          el.scrollIntoView({ behavior: 'smooth', block: 'center', inline: 'nearest' });
          const prev = el.style.outline;
          el.style.outline = '2.5px solid #F5C518';
          setTimeout(() => { el.style.outline = prev; }, 900);
        } catch (_) {}
      };

      const resolveTarget = () => {
        if (p.ref_id && Number(p.ref_id) > 0) {
          const byRef = document.querySelector(`[data-bab-ref="${Number(p.ref_id)}"]`);
          if (byRef) return byRef;
        }
        if (p.selector && typeof p.selector === 'string' && p.selector.trim()) {
          return document.querySelector(p.selector.trim());
        }
        return null;
      };

      if (action === 'read_page') {
        const maxChars = Math.max(1000, Math.min(32000, Number(p.max_chars || 12000)));
        const includeLinks = p.include_links !== false;
        document.querySelectorAll('[data-bab-ref]').forEach(n => n.removeAttribute('data-bab-ref'));

        let nextRef = 1;
        const interactive = [];
        const interSel = 'a[href], button, input:not([type="hidden"]), textarea, select, [role="button"], [role="link"], [contenteditable="true"]';
        document.querySelectorAll(interSel).forEach(el => {
          if (nextRef > 140 || !isElVisible(el)) return;
          const tag = el.tagName.toLowerCase();
          const typeAttr = (el.getAttribute('type') || '').toLowerCase();
          const label = (
            el.getAttribute('aria-label') ||
            el.innerText ||
            el.value ||
            el.getAttribute('placeholder') ||
            el.getAttribute('title') ||
            el.getAttribute('name') ||
            ''
          ).replace(/\s+/g, ' ').trim().slice(0, 90);
          const href = tag === 'a' ? (el.href || '') : '';
          if (!label && !href && tag !== 'input' && tag !== 'textarea') return;

          const idNum = nextRef++;
          el.setAttribute('data-bab-ref', String(idNum));
          if (includeLinks) {
            const entry = { ref: idNum, tag: typeAttr ? `${tag}(${typeAttr})` : tag, label };
            if (href && /^https?:/i.test(href)) entry.href = href.slice(0, 160);
            if ((tag === 'input' || tag === 'textarea' || tag === 'select') && el.value) {
              entry.value = typeAttr === 'password' ? '***' : String(el.value).slice(0, 80);
            }
            interactive.push(entry);
          }
        });

        const lines = [];
        let usedChars = 0;
        const root = document.querySelector('main, article, [role="main"]') || document.body;
        if (root) {
          const blockSel = 'h1, h2, h3, h4, p, li, pre, blockquote, tr';
          const seen = new Set();
          root.querySelectorAll(blockSel).forEach(node => {
            if (usedChars >= maxChars || !isElVisible(node)) return;
            const txt = (node.innerText || '').replace(/\s+/g, ' ').trim();
            if (!txt || txt.length < 2) return;
            const dedupKey = txt.slice(0, 80);
            if (seen.has(dedupKey)) return;
            seen.add(dedupKey);

            const t = node.tagName.toLowerCase();
            let formatted = txt;
            if (t === 'h1') formatted = `# ${txt}`;
            else if (t === 'h2') formatted = `## ${txt}`;
            else if (t === 'h3' || t === 'h4') formatted = `### ${txt}`;
            else if (t === 'li') formatted = `- ${txt}`;
            else if (t === 'blockquote') formatted = `> ${txt}`;
            else if (t === 'tr') {
              const cells = Array.from(node.querySelectorAll('th, td'))
                .map(c => (c.innerText || '').replace(/\s+/g, ' ').trim())
                .filter(Boolean);
              if (cells.length >= 2) formatted = `| ${cells.join(' | ')} |`;
            }

            lines.push(formatted);
            usedChars += formatted.length + 1;
          });
        }

        let markdown = lines.join('\n');
        if (markdown.length < 80 && document.body) {
          markdown = (document.body.innerText || '').replace(/\n{3,}/g, '\n\n').trim().slice(0, maxChars);
        } else if (markdown.length > maxChars) {
          markdown = markdown.slice(0, maxChars) + '\n...[truncated]';
        }

        sendMcpReply(true, {
          title: document.title || '',
          url: location.href,
          approx_tokens: Math.max(1, Math.round((markdown.length + interactive.length * 36) / 4)),
          markdown,
          interactive_elements: interactive
        });
        return;
      }

      if (action === 'click') {
        const el = resolveTarget();
        if (!el) {
          sendMcpReply(false, null, 'Target element not found. Call bab_read_page first to refresh ref_id.');
          return;
        }
        flashAiTarget(el);
        if (typeof el.focus === 'function') el.focus();
        ['mousedown', 'mouseup', 'click'].forEach(evType => {
          el.dispatchEvent(new MouseEvent(evType, { bubbles: true, cancelable: true, view: window }));
        });
        if (typeof el.click === 'function') el.click();
        sendMcpReply(true, {
          clicked: true,
          tag: el.tagName.toLowerCase(),
          label: (el.innerText || el.value || el.getAttribute('aria-label') || '').replace(/\s+/g, ' ').trim().slice(0, 90),
          url: location.href
        });
        return;
      }

      if (action === 'fill') {
        const el = resolveTarget();
        if (!el) {
          sendMcpReply(false, null, 'Target input element not found. Call bab_read_page first to refresh ref_id.');
          return;
        }
        flashAiTarget(el);
        const val = String(p.value ?? '');
        if (typeof el.focus === 'function') el.focus();

        const tag = el.tagName.toLowerCase();
        if (tag === 'input' || tag === 'textarea') {
          const proto = tag === 'textarea' ? window.HTMLTextAreaElement.prototype : window.HTMLInputElement.prototype;
          const nativeSetter = Object.getOwnPropertyDescriptor(proto, 'value')?.set;
          if (nativeSetter) nativeSetter.call(el, val);
          else el.value = val;
        } else if (tag === 'select') {
          el.value = val;
        } else if (el.isContentEditable) {
          el.innerText = val;
        } else {
          el.value = val;
        }

        el.dispatchEvent(new Event('input', { bubbles: true }));
        el.dispatchEvent(new Event('change', { bubbles: true }));

        if (p.press_enter) {
          ['keydown', 'keypress', 'keyup'].forEach(kEv => {
            el.dispatchEvent(new KeyboardEvent(kEv, { key: 'Enter', code: 'Enter', keyCode: 13, which: 13, bubbles: true }));
          });
          if (el.form && typeof el.form.requestSubmit === 'function') {
            el.form.requestSubmit();
          } else if (el.form && typeof el.form.submit === 'function') {
            el.form.submit();
          }
        }

        sendMcpReply(true, {
          filled: true,
          tag,
          press_enter: !!p.press_enter,
          url: location.href
        });
        return;
      }

      sendMcpReply(false, null, `Unsupported DOM MCP action: ${action}`);
    } catch (err) {
      sendMcpReply(false, null, String(err && err.message ? err.message : err));
    }
  };

  document.addEventListener('loadedmetadata', scanHtml5MediaElements, true);
  document.addEventListener('play', scanHtml5MediaElements, true);
  window.addEventListener('DOMContentLoaded', detectAndReportFavicon);
  window.addEventListener('load', () => {
    detectAndReportFavicon();
    setTimeout(scanHtml5MediaElements, 700);
  });
})();
"#;

fn registrable_site_root(clean_host: &str) -> String {
    let parts: Vec<&str> = clean_host.split('.').filter(|s| !s.is_empty()).collect();
    if parts.len() <= 2 {
        return parts.join(".");
    }
    let sld = parts[parts.len() - 2];
    if matches!(sld, "com" | "co" | "net" | "org" | "gov" | "edu" | "ac") && parts.len() >= 3 {
        parts[parts.len() - 3..].join(".")
    } else {
        parts[parts.len() - 2..].join(".")
    }
}

pub fn is_same_registrable_site(host_a: &str, host_b: &str) -> bool {
    if host_a.is_empty() || host_b.is_empty() {
        return false;
    }
    registrable_site_root(host_a) == registrable_site_root(host_b)
}

pub fn is_known_popup_spam_url(target_host: &str, full_url: &str) -> bool {
    let lower_url = full_url.to_ascii_lowercase();
    if lower_url.contains("/popunder")
        || lower_url.contains("/popup-ads")
        || lower_url.contains("popunder=")
        || lower_url.contains("ad_type=pop")
    {
        return true;
    }
    const SPAM_POPUP_HOSTS: &[&str] = &[
        "popads.net",
        "popcash.net",
        "propellerads.com",
        "adsterra.com",
        "clickadu.com",
        "galaksion.com",
        "hilltopads.net",
        "exoclick.com",
        "juicyads.com",
        "monetag.com",
        "onclickads.net",
        "onclkds.com",
        "admaven.com",
        "adcash.com",
        "evadav.com",
        "richads.com",
        "rollerads.com",
        "push.house",
        "tsyndicate.com",
        "twinrdsyn.com",
        "acscdn.com",
        "clksite.com",
        "zeroredirect1.com",
    ];
    SPAM_POPUP_HOSTS
        .iter()
        .any(|d| target_host == *d || target_host.ends_with(&format!(".{d}")))
}

pub fn is_trusted_oauth_or_payment_popup(target_host: &str, parsed: &Url) -> bool {
    const TRUSTED_AUTH_PAY_HOSTS: &[&str] = &[
        "accounts.google.com",
        "pay.google.com",
        "docs.google.com",
        "drive.google.com",
        "appleid.apple.com",
        "login.microsoftonline.com",
        "login.live.com",
        "github.com",
        "gitlab.com",
        "id.zalo.me",
        "oauth.zaloapp.com",
        "chat.zalo.me",
        "paypal.com",
        "checkout.stripe.com",
        "billing.stripe.com",
        "vnpayment.vn",
        "momo.vn",
        "payment.momo.vn",
        "zalopay.vn",
        "onepay.vn",
        "payos.vn",
        "sepay.vn",
    ];
    if TRUSTED_AUTH_PAY_HOSTS
        .iter()
        .any(|th| target_host == *th || target_host.ends_with(&format!(".{th}")))
    {
        return true;
    }
    let path_q = format!(
        "{}{}",
        parsed.path(),
        parsed.query().map(|q| format!("?{q}")).unwrap_or_default()
    )
    .to_ascii_lowercase();

    if (target_host == "facebook.com" || target_host.ends_with(".facebook.com"))
        && (path_q.contains("/dialog/")
            || path_q.contains("/oauth")
            || path_q.contains("/login")
            || path_q.contains("/sharer"))
    {
        return true;
    }
    if (target_host == "youtube.com" || target_host == "youtu.be")
        && (path_q.starts_with("/watch") || path_q.starts_with("/shorts"))
    {
        return true;
    }
    path_q.contains("/oauth")
        || path_q.contains("/authorize")
        || path_q.contains("/openid")
        || path_q.contains("/sso")
        || path_q.contains("/saml")
}

/// Deterministic Stage 19 Self-Test verifying Smart / Strict / Off Popup Blocking,
/// Click-Hijack Rejection, OAuth & Payment Pass-Through, and Per-Domain Whitelist.
pub fn run_popup_shield_self_test(shield: &ShieldEngine) {
    shield.clear_blocked_popups();
    let base_count = shield.blocked_popups.load(Ordering::Relaxed);

    // 1. Ad-network popunder must ALWAYS be blocked even if disguised as a trusted anchor click!
    assert_eq!(
        shield.evaluate_popup_request(
            "https://phim-hd.example/watch/ep1",
            "https://onclickads.net/afu.php?zoneid=9999",
            true,
            "smart",
            &[],
        ),
        Err("ad_network")
    );

    // 2. Unsolicited cross-domain click-hijack (`window.open` when clicking <video>) must be blocked in `smart` mode!
    assert_eq!(
        shield.evaluate_popup_request(
            "https://phim-hd.example/watch/ep1",
            "https://lucky-vip-promo.xyz/landing",
            false,
            "smart",
            &[],
        ),
        Err("click_hijack")
    );
    assert_eq!(
        shield.blocked_popups.load(Ordering::Relaxed),
        base_count + 2
    );
    assert_eq!(
        shield.snapshot().recent_blocked_popups[0].popup_host,
        "lucky-vip-promo.xyz"
    );

    // 3. Genuine user-clicked visible `<a target="_blank">` to GitHub/editorial site is ALLOWED in `smart` mode!
    assert!(shield
        .evaluate_popup_request(
            "https://phim-hd.example/watch/ep1",
            "https://crates.io/crates/adblock",
            true,
            "smart",
            &[],
        )
        .is_ok());

    // 4. Trusted Google OAuth, VNPAY Checkout, and Same-Site (`banhang.shopee.vn` -> `shopee.vn`) pass cleanly!
    assert!(shield
        .evaluate_popup_request(
            "https://shop-app.example/login",
            "https://accounts.google.com/o/oauth2/v2/auth?client_id=123",
            false,
            "strict",
            &[],
        )
        .is_ok());
    assert!(shield
        .evaluate_popup_request(
            "https://shop-app.example/checkout",
            "https://sandbox.vnpayment.vn/paymentv2/vpcpay.html",
            false,
            "strict",
            &[],
        )
        .is_ok());
    assert!(shield
        .evaluate_popup_request(
            "https://banhang.shopee.vn/portal/sale",
            "https://shopee.vn/buyer/order",
            false,
            "smart",
            &[],
        )
        .is_ok());

    // 5. `strict` mode blocks even same-site scripted `window.open`, UNLESS source domain is whitelisted!
    assert_eq!(
        shield.evaluate_popup_request(
            "https://erp.company.com.vn/orders",
            "https://erp.company.com.vn/print-invoice",
            false,
            "strict",
            &[],
        ),
        Err("strict_mode")
    );
    let allow = vec!["company.com.vn".to_string()];
    assert!(shield
        .evaluate_popup_request(
            "https://erp.company.com.vn/orders",
            "https://erp.company.com.vn/print-invoice",
            false,
            "strict",
            &allow,
        )
        .is_ok());

    shield.clear_blocked_popups();
}
