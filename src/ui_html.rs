/// Embedded zero-blur (0% GPU idle) Chrome Material You HTML/CSS/JS shell for Banana Browser v0.8.0.
/// Features a frameless Win32/macOS tab-titlebar, connected Material folder tabs with real favicons,
/// 100% crisp monochrome SVG vector icons, a 999px Pill Omnibox, right-aligned 372px Chrome Popover /
/// Side Panel menus (zero full-width dead space, zero white scrollbars), 1-Click Secure DNS (DoH + ECH),
/// and a clean minimalist Chrome-style New Tab page.
pub const SHELL_HTML: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0, maximum-scale=1.0, user-scalable=no">
<title>Banana Browser Shell</title>
<style>
  :root {
    color-scheme: dark;
    --chrome-top-h: 82px;
    --chrome-frame: #1F2024;
    --chrome-toolbar: #2B2D31;
    --chrome-omnibox: #1E1F23;
    --chrome-omnibox-hover: #23252A;
    --chrome-surface: #24262B;
    --chrome-card: #2C2E35;
    --chrome-elev: #343740;
    --chrome-hover: rgba(255, 255, 255, 0.08);
    --chrome-hover-strong: rgba(255, 255, 255, 0.13);
    --chrome-divider: #3C4043;
    --chrome-border: #383B44;
    --text-main: #E6E7E9;
    --text-muted: #A6A9AE;
    --text-dim: #767A80;
    --icon-fg: #C4C7C5;
    --banana: #F5C518;
    --banana-hover: #FFD43B;
    --banana-soft: rgba(245, 197, 24, 0.14);
    --emerald: #34D399;
    --emerald-soft: rgba(52, 211, 153, 0.14);
    --blue-focus: #8AB4F8;
    --blue-soft: rgba(138, 180, 248, 0.15);
    --crimson: #E81123;
    --mono: 'Cascadia Mono', 'JetBrains Mono', Consolas, monospace;
    --sans: 'Segoe UI Variable Text', 'Segoe UI', system-ui, -apple-system, sans-serif;
  }

  * {
    box-sizing: border-box;
    user-select: none;
    scrollbar-width: thin;
    scrollbar-color: rgba(255, 255, 255, 0.18) transparent;
  }
  ::-webkit-scrollbar { width: 5px; height: 5px; }
  ::-webkit-scrollbar-track { background: transparent; }
  ::-webkit-scrollbar-thumb {
    background: rgba(255, 255, 255, 0.17);
    border-radius: 999px;
  }
  ::-webkit-scrollbar-thumb:hover {
    background: rgba(255, 255, 255, 0.32);
  }

  html, body {
    margin: 0;
    padding: 0;
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: #1B1C20;
    color: var(--text-main);
    font-family: var(--sans);
    font-size: 13px;
    -webkit-font-smoothing: antialiased;
  }

  /* ================= CHROME MATERIAL YOU LIGHT THEME (`body.theme-light`) ================= */
  body.theme-light {
    color-scheme: light;
    --chrome-frame: #DEE1E6;
    --chrome-toolbar: #FFFFFF;
    --chrome-omnibox: #F1F3F4;
    --chrome-omnibox-hover: #E8EAED;
    --chrome-surface: #FFFFFF;
    --chrome-card: #F8F9FA;
    --chrome-elev: #EEF0F4;
    --chrome-hover: rgba(32, 33, 36, 0.07);
    --chrome-hover-strong: rgba(32, 33, 36, 0.12);
    --chrome-divider: #DADCE0;
    --chrome-border: #DADCE0;
    --text-main: #202124;
    --text-muted: #5F6368;
    --text-dim: #80868B;
    --icon-fg: #444746;
    --banana: #B45309;
    --banana-hover: #92400E;
    --banana-soft: rgba(245, 158, 11, 0.15);
    --emerald: #059669;
    --emerald-soft: rgba(5, 150, 105, 0.13);
    --blue-focus: #1A73E8;
    --blue-soft: rgba(26, 115, 232, 0.12);
    background: #F1F3F4;
  }
  body.theme-light * {
    scrollbar-color: rgba(32, 33, 36, 0.22) transparent;
  }
  body.theme-light ::-webkit-scrollbar-thumb {
    background: rgba(32, 33, 36, 0.2);
  }
  body.theme-light ::-webkit-scrollbar-thumb:hover {
    background: rgba(32, 33, 36, 0.36);
  }
  body.theme-light .tab-search-btn,
  body.theme-light .tab-scroll-arrow {
    background: rgba(32, 33, 36, 0.055);
  }
  body.theme-light .tab-search-btn:hover,
  body.theme-light .tab-search-btn.active,
  body.theme-light .tab-scroll-arrow:hover:not(:disabled),
  body.theme-light .new-tab-btn:hover,
  body.theme-light .chrome-icon-btn:hover,
  body.theme-light .popover-back-btn:hover {
    color: #202124;
  }
  body.theme-light .tab-hover-bg {
    background: rgba(32, 33, 36, 0.065);
  }
  body.theme-light .tab-sleep-pill {
    background: rgba(32, 33, 36, 0.07);
  }
  body.theme-light .tab-close:hover {
    background: rgba(32, 33, 36, 0.12);
    color: #202124;
  }
  body.theme-light .tab-audio-btn.is-pinned-audio {
    background: #FFFFFF;
    border-color: #DADCE0;
  }
  body.theme-light .status-chip {
    background: #FFFFFF;
  }
  body.theme-light .status-chip:hover {
    background: #F1F3F4;
  }
  body.theme-light .win-btn:hover:not(.win-close) {
    background: rgba(32, 33, 36, 0.09);
    color: #202124;
  }
  body.theme-light .url-wrap:focus-within {
    background: #FFFFFF;
    box-shadow: 0 1px 6px rgba(26, 115, 232, 0.18);
  }
  body.theme-light .omni-icon-btn:hover {
    background: rgba(32, 33, 36, 0.09);
    color: #202124;
  }
  body.theme-light .omni-icon-btn.omni-site-btn {
    background: rgba(32, 33, 36, 0.055);
  }
  body.theme-light .profile-avatar-btn:hover,
  body.theme-light .profile-avatar-btn.active {
    background: rgba(32, 33, 36, 0.09);
  }
  body.theme-light .profile-ring,
  body.theme-light .c-mini-ring {
    background: #FFFFFF;
  }
  body.theme-light .bm-more-btn {
    background: #F8F9FA;
    border-color: #DADCE0;
    color: #444746;
  }
  body.theme-light .bm-more-btn:hover {
    background: #E8EAED;
    color: #202124;
  }
  body.theme-light .bm-more-btn.bm-overflow-trig {
    color: #B45309;
    border-color: rgba(180, 83, 9, 0.35);
    background: rgba(245, 158, 11, 0.1);
  }
  body.theme-light .bm-more-btn.bm-compact-active {
    color: #1A73E8;
    border-color: rgba(26, 115, 232, 0.4);
    background: rgba(26, 115, 232, 0.1);
  }
  body.theme-light .side-dock-rail {
    background: #F8F9FA;
    border-left-color: #DADCE0;
  }
  body.theme-light .command-deck {
    border-color: #DADCE0;
    box-shadow: 0 14px 38px rgba(32, 33, 36, 0.18), 0 2px 8px rgba(32, 33, 36, 0.08);
  }
  body.theme-light .popover-header {
    background: #F8F9FA;
    border-bottom-color: #E8EAED;
  }
  body.theme-light .cmenu-sep {
    background: #E8EAED;
  }
  body.theme-light .cmenu-badge {
    background: rgba(32, 33, 36, 0.065);
  }
  body.theme-light .lang-seg {
    background: #F1F3F4;
  }
  body.theme-light .lang-seg button.active {
    background: #1A73E8;
    color: #FFFFFF;
  }
  body.theme-light .pill-btn:hover {
    border-color: #BDC1C6;
  }
  body.theme-light .pill-btn.active-gold {
    color: #1A73E8;
    border-color: rgba(26, 115, 232, 0.42);
  }
  body.theme-light .mini-stat,
  body.theme-light .dns-opt,
  body.theme-light .open-tab-row,
  body.theme-light .log-list,
  body.theme-light .dl-path-chip {
    background: #FFFFFF;
    border-color: #E0E3E7;
  }
  body.theme-light .c-act-btn:hover {
    background: rgba(32, 33, 36, 0.09);
    color: #202124;
  }
  body.theme-light .profile-editor-bar {
    background: #F8F9FA;
  }
  body.theme-light .editor-field {
    background: #FFFFFF;
    border-color: #DADCE0;
    color: #202124;
  }
  body.theme-light .dns-opt:hover,
  body.theme-light .open-tab-row:hover {
    background: #F1F3F4;
    border-color: #BDC1C6;
  }
  body.theme-light .log-row {
    border-bottom-color: #EEF0F3;
  }
  body.theme-light .c-act-btn:hover {
    background: rgba(32, 33, 36, 0.09);
    color: #202124;
  }
  body.theme-light .profile-editor-bar {
    background: #F8F9FA;
  }
  body.theme-light .editor-field {
    background: #FFFFFF;
    border-color: #DADCE0;
  }
  body.theme-light .swatch-btn.selected {
    border-color: #202124;
  }
  body.theme-light .canvas-stage {
    background: #F8F9FA;
  }
  body.theme-light .hero-logo {
    background: #FFFFFF;
    border-color: rgba(245, 158, 11, 0.5);
    box-shadow: 0 4px 14px rgba(32, 33, 36, 0.08);
  }
  body.theme-light .nt-brand-title {
    color: #202124;
  }
  body.theme-light .hero-search {
    background: #FFFFFF;
    border-color: #DADCE0;
    box-shadow: 0 2px 10px rgba(32, 33, 36, 0.08);
  }
  body.theme-light .hero-search:hover:not(:focus-within) {
    background: #FFFFFF;
    border-color: #BDC1C6;
    box-shadow: 0 4px 14px rgba(32, 33, 36, 0.12);
  }
  body.theme-light .hero-search:focus-within {
    background: #FFFFFF;
    border-color: #1A73E8;
    box-shadow: 0 4px 18px rgba(26, 115, 232, 0.18);
  }
  body.theme-light .hero-enter-hint {
    background: #F1F3F4;
  }
  body.theme-light .nt-chip {
    background: #FFFFFF;
    border-color: #DADCE0;
  }
  body.theme-light .nt-chip:hover {
    background: #F1F3F4;
    border-color: #BDC1C6;
  }
  body.theme-light .speed-card {
    background: #FFFFFF;
    border-color: #E2E5E9;
    box-shadow: 0 1px 4px rgba(32, 33, 36, 0.05);
  }
  body.theme-light .speed-card:hover {
    background: #FFFFFF;
    border-color: #BDC1C6;
    box-shadow: 0 4px 14px rgba(32, 33, 36, 0.1);
  }
  body.theme-light .speed-card.speed-add-card {
    background: rgba(255, 255, 255, 0.65);
    border-color: #C4C7CC;
  }
  body.theme-light .speed-card.speed-add-card:hover {
    background: #FFFFFF;
    border-color: #1A73E8;
    color: #1A73E8;
  }
  body.theme-light .speed-icon,
  body.theme-light .speed-tag {
    background: #F1F3F4;
  }
  body.theme-light .speed-act-btn {
    background: #F8F9FA;
    border-color: #DADCE0;
  }
  body.theme-light .speed-act-btn:hover {
    background: #E8EAED;
    color: #202124;
    border-color: #BDC1C6;
  }
  body.theme-light .speed-name {
    color: #202124;
  }
  body.theme-light .nt-mini-btn {
    background: #FFFFFF;
    border-color: #DADCE0;
  }
  body.theme-light .nt-mini-btn:hover {
    background: #F1F3F4;
    border-color: #BDC1C6;
    color: #202124;
  }
  body.theme-light .hp-modal-backdrop {
    background: rgba(32, 33, 36, 0.42);
  }
  body.theme-light .hp-modal-card,
  body.theme-light .sleep-card {
    background: #FFFFFF;
    border-color: #DADCE0;
    box-shadow: 0 18px 42px rgba(32, 33, 36, 0.2);
  }
  body.theme-light .hp-bm-chip {
    background: #F1F3F4;
    border-color: #DADCE0;
  }
  body.theme-light .hp-bm-chip:hover {
    background: #E8EAED;
    border-color: #1A73E8;
  }
  body.theme-light .wake-btn {
    color: #FFFFFF;
  }
  body.theme-light .toast-bar {
    background: #FFFFFF;
    border-color: #DADCE0;
    box-shadow: 0 4px 16px rgba(32, 33, 36, 0.16);
  }

  /* ================= CHROME-STYLE CIRCULAR DOWNLOAD PROGRESS RING ================= */
  .dl-ring-svg {
    display: none;
    position: absolute;
    inset: 1px;
    width: 28px;
    height: 28px;
    pointer-events: none;
    transform: rotate(-90deg);
  }
  .chrome-icon-btn.is-downloading .dl-ring-svg,
  .chrome-icon-btn.is-dl-complete .dl-ring-svg {
    display: block;
  }
  .dl-ring-track {
    fill: none;
    stroke: rgba(138, 180, 248, 0.22);
    stroke-width: 2.2;
  }
  body.theme-light .dl-ring-track {
    stroke: rgba(26, 115, 232, 0.18);
  }
  .dl-ring-prog {
    fill: none;
    stroke: var(--blue-focus);
    stroke-width: 2.3;
    stroke-linecap: round;
    stroke-dasharray: 75.4;
    stroke-dashoffset: 75.4;
    transition: stroke-dashoffset 0.28s ease, stroke 0.2s ease;
  }
  @keyframes bananaDlOrbit {
    0% { transform: rotate(-90deg); }
    100% { transform: rotate(270deg); }
  }
  .chrome-icon-btn.is-downloading.is-indeterminate .dl-ring-svg {
    animation: bananaDlOrbit 0.95s linear infinite;
  }
  .chrome-icon-btn.is-downloading.is-indeterminate .dl-ring-prog {
    stroke-dashoffset: 52.5 !important;
    transition: none;
  }
  .chrome-icon-btn.is-downloading {
    color: var(--blue-focus);
  }
  .chrome-icon-btn.is-dl-complete {
    color: var(--emerald);
  }
  .chrome-icon-btn.is-dl-complete .dl-ring-track {
    stroke: rgba(52, 211, 153, 0.22);
  }
  .chrome-icon-btn.is-dl-complete .dl-ring-prog {
    stroke: var(--emerald);
    stroke-dashoffset: 0 !important;
  }
  .chrome-icon-btn.is-downloading .dot-badge,
  .chrome-icon-btn.is-dl-complete .dot-badge {
    display: none !important;
  }

  /* ================= OMNIBOX AUTOCOMPLETE DROPDOWN & BOOKMARK FOLDER UI ================= */
  .omni-suggest-dropdown {
    display: none;
    position: fixed;
    top: 80px;
    left: 148px;
    width: 540px;
    background: var(--chrome-surface);
    border: 1px solid var(--chrome-border);
    border-radius: 13px;
    box-shadow: 0 16px 40px rgba(0, 0, 0, 0.52), 0 2px 8px rgba(0, 0, 0, 0.28);
    padding: 5px;
    z-index: 860;
    flex-direction: column;
    gap: 1px;
  }
  body.theme-light .omni-suggest-dropdown {
    box-shadow: 0 14px 36px rgba(32, 33, 36, 0.18), 0 2px 8px rgba(32, 33, 36, 0.08);
  }
  .omni-suggest-dropdown.open {
    display: flex;
  }
  .omni-suggest-dropdown.hero-omni-dropdown {
    position: absolute;
    top: 50px;
    left: 0;
    right: 0;
    width: 100%;
    z-index: 850;
  }
  .omni-sug-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 9px;
    padding: 6px 9px;
    border-radius: 9px;
    cursor: pointer;
    transition: background 0.08s ease;
  }
  .omni-sug-row:hover,
  .omni-sug-row.selected {
    background: var(--blue-soft);
  }
  .omni-sug-left {
    display: flex;
    align-items: center;
    gap: 9px;
    min-width: 0;
    flex: 1;
  }
  .omni-sug-ic {
    width: 22px;
    height: 22px;
    border-radius: 6px;
    background: var(--chrome-hover);
    color: var(--icon-fg);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-size: 11.5px;
    flex-shrink: 0;
  }
  .omni-sug-ic img {
    width: 15px;
    height: 15px;
    border-radius: 3px;
    object-fit: contain;
  }
  .omni-sug-txt {
    display: flex;
    align-items: baseline;
    gap: 7px;
    min-width: 0;
    flex: 1;
    overflow: hidden;
  }
  .omni-sug-title {
    font-size: 12.5px;
    font-weight: 500;
    color: var(--text-main);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 58%;
  }
  .omni-sug-url {
    font-size: 11.5px;
    color: var(--blue-focus);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    flex: 1;
  }
  .omni-sug-right {
    display: flex;
    align-items: center;
    gap: 5px;
    flex-shrink: 0;
  }
  .omni-sug-tag {
    font-size: 10px;
    font-weight: 600;
    padding: 1px 6px;
    border-radius: 999px;
    background: var(--chrome-hover);
    color: var(--text-muted);
  }
  .omni-sug-del {
    width: 18px;
    height: 18px;
    border-radius: 50%;
    border: none;
    background: transparent;
    color: var(--text-muted);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-size: 10px;
    cursor: pointer;
    padding: 0;
  }
  .omni-sug-del:hover {
    background: rgba(239, 68, 68, 0.18);
    color: #EF4444;
  }

  .bm-folder-strip {
    display: flex;
    align-items: center;
    gap: 5px;
    overflow-x: auto;
    padding: 2px 0 6px;
    margin-bottom: 4px;
  }
  .bm-fchip {
    height: 23px;
    padding: 0 8px;
    border-radius: 999px;
    border: 1px solid var(--chrome-border);
    background: var(--chrome-elev);
    color: var(--text-main);
    font-size: 11px;
    font-weight: 500;
    display: inline-flex;
    align-items: center;
    gap: 4px;
    cursor: pointer;
    flex-shrink: 0;
    white-space: nowrap;
  }
  .bm-fchip:hover {
    border-color: var(--blue-focus);
  }
  .bm-fchip.active {
    background: var(--blue-soft);
    border-color: var(--blue-focus);
    color: var(--blue-focus);
    font-weight: 600;
  }
  .bm-fchip-mini {
    border: none;
    background: transparent;
    color: var(--text-muted);
    font-size: 10px;
    padding: 0 2px;
    cursor: pointer;
    line-height: 1;
  }
  .bm-fchip-mini:hover {
    color: var(--text-main);
  }
  .bm-inline-editor {
    display: none;
    flex-direction: column;
    gap: 7px;
    background: var(--chrome-elev);
    border: 1px solid var(--blue-focus);
    border-radius: 11px;
    padding: 10px 11px;
  }
  .bm-inline-editor.open {
    display: flex;
  }

  svg { display: block; flex-shrink: 0; }

  /* Frameless Win32 Edge Resize Hit Strips */
  .resize-n { position: fixed; top: 0; left: 10px; right: 140px; height: 4px; cursor: ns-resize; z-index: 9000; }
  .resize-nw { position: fixed; top: 0; left: 0; width: 10px; height: 10px; cursor: nwse-resize; z-index: 9001; }
  .resize-ne { position: fixed; top: 0; right: 0; width: 6px; height: 6px; cursor: nesw-resize; z-index: 9001; }
  .resize-w { position: fixed; top: 10px; left: 0; width: 4px; height: 72px; cursor: ew-resize; z-index: 9000; }
  .resize-e { position: fixed; top: 40px; right: 0; width: 4px; height: 42px; cursor: ew-resize; z-index: 9000; }
  body.is-maximized .resize-n,
  body.is-maximized .resize-nw,
  body.is-maximized .resize-ne,
  body.is-maximized .resize-w,
  body.is-maximized .resize-e,
  body.is-macos .resize-n,
  body.is-macos .resize-nw,
  body.is-macos .resize-ne,
  body.is-macos .resize-w,
  body.is-macos .resize-e,
  body.is-macos .win-controls { display: none !important; }

  /* macOS Native Traffic Lights Left Inset */
  body.is-macos .tab-row { padding-left: 78px; }
  body.is-macos .tabs-strip { max-width: calc(100vw - 208px); }

  /* ================= ROW 1: FRAMELESS CHROME TAB STRIP (38px) ================= */
  .tab-row {
    height: 38px;
    display: flex;
    align-items: flex-end;
    padding: 0 0 0 6px;
    background: var(--chrome-frame);
    position: relative;
    z-index: 700;
  }

  .tab-search-btn {
    width: 28px;
    height: 28px;
    margin: 0 3px 5px 2px;
    border-radius: 8px;
    border: none;
    background: rgba(255, 255, 255, 0.05);
    color: var(--icon-fg);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
    position: relative;
    transition: background 0.12s ease, color 0.12s ease;
  }
  .tab-search-btn:hover,
  .tab-search-btn.active {
    background: var(--chrome-hover-strong);
    color: #FFFFFF;
  }
  .tab-search-btn.has-overflow::after {
    content: '';
    position: absolute;
    top: 4px;
    right: 4px;
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: var(--banana);
  }

  .tab-scroll-arrow {
    width: 21px;
    height: 28px;
    margin: 0 1px 4px 1px;
    border-radius: 6px;
    border: none;
    background: rgba(255, 255, 255, 0.05);
    color: var(--icon-fg);
    display: none;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
    padding: 0;
    transition: background 0.12s ease, color 0.12s ease, opacity 0.12s ease;
  }
  .tab-scroll-arrow.visible { display: inline-flex; }
  .tab-scroll-arrow:hover:not(:disabled) {
    background: var(--chrome-hover-strong);
    color: #FFFFFF;
  }
  .tab-scroll-arrow:disabled {
    opacity: 0.28;
    cursor: default;
  }

  .tabs-strip {
    flex: 0 1 auto;
    min-width: 0;
    max-width: calc(100vw - 266px);
    height: 34px;
    display: flex;
    align-items: flex-end;
    overflow-x: auto;
    overflow-y: hidden;
    scrollbar-width: none;
    padding: 0 6px;
  }
  .tabs-strip::-webkit-scrollbar { display: none; }

  .tab-item {
    position: relative;
    display: flex;
    align-items: center;
    gap: 7px;
    height: 32px;
    flex: 0 1 210px;
    width: 210px;
    min-width: 76px;
    max-width: 218px;
    padding: 0 7px 0 10px;
    border-radius: 10px 10px 0 0;
    background: transparent;
    color: var(--text-muted);
    cursor: pointer;
    transition: color 0.12s ease;
  }
  .tab-item.active {
    min-width: 120px;
  }
  .tab-item.tab-compact {
    gap: 5px;
    padding: 0 6px 0 8px;
  }
  .tab-item.tab-compact:not(.active):not(:hover) .tab-close {
    display: none;
  }
  .tab-item.tab-compact:not(.active) .tab-sleep-pill {
    display: none;
  }
  .tab-item.tab-pinned {
    flex: 0 0 42px;
    width: 42px;
    min-width: 42px !important;
    max-width: 42px;
    justify-content: center;
    padding: 0;
    gap: 0;
  }
  .tab-audio-btn {
    width: 18px;
    height: 18px;
    border-radius: 50%;
    border: none;
    background: rgba(138, 180, 248, 0.14);
    color: var(--blue-focus);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    padding: 0;
    z-index: 2;
    flex-shrink: 0;
    transition: background 0.12s ease, color 0.12s ease, transform 0.1s ease;
  }
  .tab-audio-btn:hover {
    background: rgba(138, 180, 248, 0.28);
    color: #FFFFFF;
    transform: scale(1.06);
  }
  .tab-audio-btn.is-muted {
    background: rgba(248, 113, 113, 0.16);
    color: #F87171;
  }
  .tab-audio-btn.is-muted:hover {
    background: rgba(248, 113, 113, 0.3);
    color: #FFFFFF;
  }
  .tab-audio-btn.is-pinned-audio {
    position: absolute;
    top: 2px;
    right: 2px;
    width: 14px;
    height: 14px;
    background: #23252C;
    border: 1px solid #3E424E;
  }

  /* Open Tabs Search Popover Rows */
  .open-tab-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 7px 9px;
    border-radius: 9px;
    background: #1E2026;
    border: 1px solid #2D3039;
    cursor: pointer;
    transition: background 0.12s ease, border-color 0.12s ease;
  }
  .open-tab-row:hover {
    background: #262932;
    border-color: #3E4350;
  }
  .open-tab-row.is-current {
    background: rgba(138, 180, 248, 0.11);
    border-color: rgba(138, 180, 248, 0.48);
  }
  .dl-loc-bar {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .dl-path-chip {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    background: #16181D;
    border: 1px solid #2E313A;
    border-radius: 8px;
    padding: 5px 8px;
    font-family: var(--mono);
    font-size: 10.5px;
    color: var(--text-muted);
  }
  .tab-item::after {
    content: '';
    position: absolute;
    right: 0;
    top: 8px;
    width: 1px;
    height: 16px;
    background: var(--chrome-divider);
    opacity: 0.7;
    pointer-events: none;
  }
  .tab-item:hover:not(.active) { color: var(--text-main); }
  .tab-item:hover:not(.active) .tab-hover-bg { opacity: 1; }
  .tab-hover-bg {
    position: absolute;
    inset: 2px 3px 4px 3px;
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.065);
    opacity: 0;
    transition: opacity 0.12s ease;
    pointer-events: none;
  }
  .tab-item.active {
    background: var(--chrome-toolbar);
    color: var(--text-main);
    z-index: 3;
  }
  .tab-item.active::after,
  .tab-item.before-active::after,
  .tab-item:last-child::after { opacity: 0 !important; }
  .tab-item.active .tab-curve-l,
  .tab-item.active .tab-curve-r { display: block; }
  .tab-curve-l, .tab-curve-r {
    display: none;
    position: absolute;
    bottom: 0;
    width: 8px;
    height: 8px;
    pointer-events: none;
  }
  .tab-curve-l {
    left: -8px;
    background: radial-gradient(circle at 0 0, transparent 8px, var(--chrome-toolbar) 8.4px);
  }
  .tab-curve-r {
    right: -8px;
    background: radial-gradient(circle at 100% 0, transparent 8px, var(--chrome-toolbar) 8.4px);
  }
  .tab-item.hibernated { opacity: 0.68; }

  .tab-fav-wrap {
    position: relative;
    width: 16px;
    height: 16px;
    display: flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
    z-index: 1;
  }
  .tab-fav-img {
    width: 16px;
    height: 16px;
    border-radius: 3px;
    object-fit: contain;
  }
  .tab-c-dot {
    position: absolute;
    right: -3px;
    bottom: -2px;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    border: 1.2px solid var(--chrome-frame);
  }
  .tab-item.active .tab-c-dot { border-color: var(--chrome-toolbar); }

  .tab-title {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-size: 12px;
    font-weight: 450;
    z-index: 1;
  }
  .tab-item.active .tab-title { font-weight: 500; }

  .tab-sleep-pill {
    font-family: var(--mono);
    font-size: 9.5px;
    color: var(--text-muted);
    background: rgba(255, 255, 255, 0.07);
    padding: 1px 4px;
    border-radius: 4px;
    z-index: 1;
  }
  .tab-proxy-pill {
    font-family: var(--mono);
    font-size: 9px;
    font-weight: 700;
    color: var(--emerald);
    background: rgba(52, 211, 153, 0.14);
    border: 1px solid rgba(52, 211, 153, 0.35);
    padding: 0 4px;
    border-radius: 4px;
    z-index: 1;
    flex-shrink: 0;
  }
  .tab-close {
    width: 18px;
    height: 18px;
    border-radius: 50%;
    border: none;
    background: transparent;
    color: var(--text-muted);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    padding: 0;
    opacity: 0.72;
    z-index: 1;
    flex-shrink: 0;
    transition: background 0.12s ease, color 0.12s ease, opacity 0.12s ease;
  }
  .tab-item:hover .tab-close { opacity: 1; }
  .tab-close:hover {
    background: rgba(255, 255, 255, 0.15);
    color: #FFFFFF;
  }

  .new-tab-btn {
    width: 28px;
    height: 28px;
    margin: 0 4px 3px 2px;
    border-radius: 50%;
    border: none;
    background: transparent;
    color: var(--icon-fg);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
    transition: background 0.12s ease, color 0.12s ease;
  }
  .new-tab-btn:hover {
    background: var(--chrome-hover-strong);
    color: #FFFFFF;
  }

  .titlebar-drag {
    flex: 1;
    height: 100%;
    min-width: 48px;
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: 6px;
    padding-right: 10px;
  }

  .status-chip {
    height: 22px;
    padding: 0 10px;
    border-radius: 999px;
    border: 1px solid var(--chrome-border);
    background: #282A30;
    color: var(--text-main);
    font-size: 11px;
    font-weight: 500;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    cursor: pointer;
    white-space: nowrap;
  }
  .status-chip:hover { background: #32353D; }
  .status-chip.gold {
    background: var(--banana-soft);
    border-color: rgba(245, 197, 24, 0.45);
    color: var(--banana);
    font-weight: 600;
  }

  .win-controls {
    display: flex;
    align-items: stretch;
    height: 38px;
    flex-shrink: 0;
  }
  .win-btn {
    width: 46px;
    height: 38px;
    border: none;
    background: transparent;
    color: var(--icon-fg);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    padding: 0;
    transition: background 0.1s ease, color 0.1s ease;
  }
  .win-btn:hover {
    background: rgba(255, 255, 255, 0.09);
    color: #FFFFFF;
  }
  .win-btn.win-close:hover {
    background: var(--crimson);
    color: #FFFFFF;
  }

  /* ================= ROW 2: CHROME MATERIAL TOOLBAR & PILL OMNIBOX (44px) ================= */
  .nav-row {
    height: 44px;
    display: flex;
    align-items: center;
    gap: 4px;
    padding: 0 8px;
    background: var(--chrome-toolbar);
    border-bottom: 1px solid var(--chrome-divider);
    position: relative;
    z-index: 700;
  }
  body.has-bm-bar .nav-row {
    border-bottom: none;
  }

  /* ================= ROW 3: OPTIONAL 28px CHROME BOOKMARKS BAR ================= */
  .bookmarks-bar {
    display: none;
    min-height: 28px;
    height: auto;
    align-items: center;
    justify-content: space-between;
    gap: 4px;
    padding: 2px 10px 3px 10px;
    background: var(--chrome-toolbar);
    border-bottom: 1px solid var(--chrome-divider);
    position: relative;
    z-index: 695;
  }
  body.has-bm-bar {
    --chrome-top-h: 110px;
  }
  body.has-bm-bar .bookmarks-bar {
    display: flex;
  }
  .bm-strip {
    display: flex;
    align-items: center;
    gap: 3px;
    flex: 1;
    min-width: 0;
    overflow: hidden;
  }
  .bm-pill {
    min-height: 22px;
    height: auto;
    max-width: 154px;
    padding: 2px 8px;
    line-height: 1.25;
    border-radius: 999px;
    border: none;
    background: transparent;
    color: var(--text-main);
    font-family: var(--sans);
    font-size: 11.5px;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    cursor: pointer;
    flex-shrink: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    transition: background 0.1s ease;
  }
  .bm-pill:hover {
    background: var(--chrome-hover-strong);
  }
  .bm-pill.bm-compact-icon {
    width: 26px;
    max-width: 26px;
    padding: 0;
    justify-content: center;
  }
  .bm-pill.bm-folder-pill {
    max-width: 142px;
    font-weight: 500;
  }
  body.bm-compact .bm-pill.bm-folder-pill {
    max-width: 114px;
    padding: 0 7px;
  }
  .bm-pill img {
    width: 14px;
    height: 14px;
    border-radius: 3px;
    flex-shrink: 0;
  }
  .bm-pill-txt {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .bm-folder-cnt {
    font-size: 10px;
    color: var(--text-muted);
    font-family: var(--mono);
    flex-shrink: 0;
  }
  .bm-right-cluster {
    display: flex;
    align-items: center;
    gap: 4px;
    flex-shrink: 0;
  }
  .bm-vsep {
    width: 1px;
    height: 14px;
    background: var(--chrome-divider);
    margin: 0 2px;
    flex-shrink: 0;
  }
  .bm-more-btn {
    height: 22px;
    padding: 0 8px;
    border-radius: 999px;
    border: 1px solid #3A3D46;
    background: #23252B;
    color: var(--text-muted);
    font-family: var(--sans);
    font-size: 11px;
    font-weight: 600;
    cursor: pointer;
    flex-shrink: 0;
    display: inline-flex;
    align-items: center;
    gap: 4px;
    transition: background 0.1s ease, color 0.1s ease, border-color 0.1s ease;
  }
  .bm-more-btn:hover {
    background: var(--chrome-hover-strong);
    color: #FFFFFF;
  }
  .bm-more-btn.bm-overflow-trig {
    border-color: rgba(245, 197, 24, 0.38);
    color: #FDE68A;
    background: rgba(245, 197, 24, 0.08);
  }
  .bm-more-btn.bm-overflow-trig:hover {
    background: rgba(245, 197, 24, 0.18);
    color: #FFFFFF;
  }
  .bm-more-btn.bm-compact-active {
    border-color: rgba(138, 180, 248, 0.45);
    color: #8AB4F8;
    background: rgba(138, 180, 248, 0.1);
  }

  .chrome-icon-btn {
    position: relative;
    width: 30px;
    height: 30px;
    border-radius: 50%;
    border: none;
    background: transparent;
    color: var(--icon-fg);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    padding: 0;
    flex-shrink: 0;
    transition: background 0.12s ease, color 0.12s ease;
  }
  .chrome-icon-btn:hover {
    background: var(--chrome-hover);
    color: #FFFFFF;
  }
  .chrome-icon-btn.active {
    background: var(--blue-soft);
    color: var(--blue-focus);
  }
  .chrome-icon-btn .dot-badge {
    display: none;
    position: absolute;
    top: 5px;
    right: 5px;
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--banana);
    box-shadow: 0 0 0 2px var(--chrome-toolbar);
  }
  .chrome-icon-btn.has-alert .dot-badge { display: block; }

  .url-wrap {
    flex: 1;
    height: 32px;
    display: flex;
    align-items: center;
    gap: 4px;
    background: var(--chrome-omnibox);
    border: 1.5px solid transparent;
    border-radius: 999px;
    padding: 0 6px 0 5px;
    margin: 0 6px;
    min-width: 180px;
    transition: background 0.12s ease, border-color 0.12s ease;
  }
  .url-wrap:hover:not(:focus-within) { background: var(--chrome-omnibox-hover); }
  .url-wrap:focus-within {
    background: #17181C;
    border-color: var(--blue-focus);
  }

  .omni-icon-btn {
    width: 24px;
    height: 24px;
    border-radius: 50%;
    border: none;
    background: transparent;
    color: var(--icon-fg);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    padding: 0;
    flex-shrink: 0;
    transition: background 0.12s ease, color 0.12s ease;
  }
  .omni-icon-btn:hover {
    background: rgba(255, 255, 255, 0.1);
    color: #FFFFFF;
  }
  .omni-icon-btn.omni-site-btn { background: rgba(255, 255, 255, 0.05); }
  .omni-icon-btn.omni-site-btn.dns-protected {
    color: var(--emerald);
    background: rgba(52, 211, 153, 0.13);
  }
  .omni-icon-btn.omni-site-btn.active {
    color: var(--blue-focus);
    background: var(--blue-soft);
  }
  .omni-icon-btn.gold-active {
    color: var(--banana);
    background: var(--banana-soft);
  }
  .omni-icon-btn.gold-active:hover { background: rgba(245, 197, 24, 0.24); }

  #url-input {
    flex: 1;
    height: 100%;
    background: transparent;
    border: none;
    outline: none;
    color: var(--text-main);
    font-family: var(--sans);
    font-size: 13px;
    padding: 0 4px;
    user-select: text;
    min-width: 80px;
  }
  #url-input::placeholder { color: var(--text-dim); }

  .profile-avatar-btn {
    width: 30px;
    height: 30px;
    border-radius: 50%;
    border: none;
    background: transparent;
    padding: 0;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
    margin: 0 1px;
    transition: background 0.12s ease;
  }
  .profile-avatar-btn:hover,
  .profile-avatar-btn.active {
    background: rgba(255, 255, 255, 0.1);
  }
  .profile-ring {
    width: 24px;
    height: 24px;
    border-radius: 50%;
    border: 2px solid #3B82F6;
    background: #1E1F23;
    color: var(--text-main);
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 10.5px;
    font-weight: 700;
    transition: transform 0.12s ease;
  }
  .profile-avatar-btn:hover .profile-ring { transform: scale(1.05); }

  /* ================= RIGHT-ALIGNED CHROME POPOVER / SIDE PANEL (372px, ZERO DEAD SPACE) ================= */
  .popover-backdrop {
    display: none;
    position: fixed;
    inset: var(--chrome-top-h, 82px) 0 0 0;
    background: transparent;
    z-index: 580;
  }
  body.has-bm-bar .popover-backdrop {
    inset: var(--chrome-top-h, 110px) 0 0 0;
  }
  body.deck-open:not(.live-web) .popover-backdrop {
    display: block;
  }

  .side-dock-rail {
    display: none;
    position: fixed;
    top: var(--chrome-top-h, 82px);
    right: 0;
    bottom: 0;
    width: 384px;
    background: #1B1C20;
    border-left: 1px solid #2F323A;
    z-index: 590;
  }
  body.has-bm-bar .side-dock-rail {
    top: var(--chrome-top-h, 110px);
  }
  body.deck-open.live-web .side-dock-rail {
    display: block;
  }

  .command-deck {
    display: none;
    position: fixed;
    top: calc(var(--chrome-top-h, 82px) + 6px);
    right: 8px;
    width: 368px;
    max-height: calc(100vh - var(--chrome-top-h, 82px) - 16px);
    background: var(--chrome-surface);
    border: 1px solid #3B3F48;
    border-radius: 14px;
    box-shadow: 0 18px 44px rgba(0, 0, 0, 0.56), 0 2px 8px rgba(0, 0, 0, 0.32);
    z-index: 610;
    flex-direction: column;
    overflow: hidden;
  }
  body.deck-open.live-web .command-deck {
    top: calc(var(--chrome-top-h, 82px) + 6px);
    right: 8px;
    max-height: calc(100vh - var(--chrome-top-h, 82px) - 14px);
  }
  body.has-bm-bar .command-deck,
  body.has-bm-bar.deck-open.live-web .command-deck {
    top: calc(var(--chrome-top-h, 110px) + 6px);
    max-height: calc(100vh - var(--chrome-top-h, 110px) - 14px);
  }
  .command-deck.open {
    display: flex;
  }

  .popover-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 44px;
    padding: 0 10px 0 14px;
    border-bottom: 1px solid #32353D;
    background: #282A30;
    flex-shrink: 0;
  }
  .popover-title-wrap {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }
  .popover-back-btn {
    width: 26px;
    height: 26px;
    border-radius: 50%;
    border: none;
    background: transparent;
    color: var(--icon-fg);
    display: none;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    padding: 0;
    margin-left: -4px;
  }
  .popover-back-btn:hover {
    background: var(--chrome-hover);
    color: #FFFFFF;
  }
  .popover-title {
    font-size: 13px;
    font-weight: 600;
    color: var(--text-main);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .popover-body {
    padding: 12px;
    overflow-y: auto;
    overflow-x: hidden;
    flex: 1;
  }

  /* Chrome 3-Dots Vertical Menu Rows */
  .cmenu-list {
    display: flex;
    flex-direction: column;
    gap: 2px;
    margin: -4px;
  }
  .cmenu-item {
    width: 100%;
    min-height: 34px;
    padding: 0 10px;
    border-radius: 8px;
    border: none;
    background: transparent;
    color: var(--text-main);
    font-family: var(--sans);
    font-size: 12.5px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
    cursor: pointer;
    text-align: left;
    transition: background 0.1s ease;
  }
  .cmenu-item:hover { background: var(--chrome-hover-strong); }
  .cmenu-left {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }
  .cmenu-left span {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .cmenu-kbd {
    font-size: 11px;
    color: var(--text-dim);
    font-family: var(--mono);
    flex-shrink: 0;
  }
  .cmenu-badge {
    font-size: 10.5px;
    font-family: var(--mono);
    padding: 1px 7px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.07);
    color: var(--text-muted);
    flex-shrink: 0;
  }
  .cmenu-badge.green {
    background: var(--emerald-soft);
    color: var(--emerald);
  }
  .cmenu-badge.gold {
    background: var(--banana-soft);
    color: var(--banana);
    font-weight: 600;
  }
  .cmenu-sep {
    height: 1px;
    background: #33363F;
    margin: 5px 4px;
  }

  .lang-seg {
    display: inline-flex;
    background: #1B1C20;
    border: 1px solid var(--chrome-border);
    border-radius: 999px;
    padding: 2px;
    gap: 2px;
  }
  .lang-seg button {
    border: none;
    background: transparent;
    color: var(--text-muted);
    font-size: 11px;
    font-weight: 600;
    padding: 2px 9px;
    border-radius: 999px;
    cursor: pointer;
  }
  .lang-seg button.active {
    background: var(--blue-focus);
    color: #111318;
  }

  /* Reusable Pills & Cards inside Popover */
  .pill-btn {
    height: 28px;
    border-radius: 999px;
    border: 1px solid var(--chrome-border);
    background: var(--chrome-card);
    color: var(--text-main);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    padding: 0 12px;
    cursor: pointer;
    font-family: var(--sans);
    font-size: 12px;
    font-weight: 500;
    white-space: nowrap;
    transition: background 0.12s ease, border-color 0.12s ease;
  }
  .pill-btn:hover {
    background: var(--chrome-elev);
    border-color: #4D525D;
  }
  .pill-btn.active-gold {
    background: var(--blue-soft);
    border-color: rgba(138, 180, 248, 0.45);
    color: #D2E3FC;
  }
  .pill-btn.cta-gold {
    background: var(--banana-soft);
    border-color: rgba(245, 197, 24, 0.48);
    color: var(--banana);
  }
  .pill-btn.active-green {
    background: var(--emerald-soft);
    border-color: rgba(52, 211, 153, 0.42);
    color: var(--emerald);
  }
  .update-ready-pill {
    background: var(--banana);
    border-color: var(--banana);
    color: #111318 !important;
    font-weight: 700;
  }

  .deck-stack {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .deck-card {
    background: var(--chrome-card);
    border: 1px solid var(--chrome-border);
    border-radius: 11px;
    padding: 11px 12px;
  }
  .deck-card h4 {
    margin: 0 0 5px;
    font-size: 11.5px;
    color: var(--text-muted);
    font-weight: 500;
  }
  .big-metric {
    font-family: var(--mono);
    font-size: 20px;
    font-weight: 700;
    color: var(--text-main);
  }
  .sub-metric {
    font-size: 11px;
    color: var(--text-muted);
    margin-top: 3px;
    line-height: 1.4;
  }

  .mini-stat-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 7px;
  }
  .mini-stat {
    background: #202227;
    border: 1px solid #32353E;
    border-radius: 9px;
    padding: 8px 10px;
  }
  .mini-stat-lbl { font-size: 10.5px; color: var(--text-muted); }
  .mini-stat-val { font-family: var(--mono); font-size: 15px; font-weight: 700; margin-top: 2px; }

  /* 1-Click Secure DNS (DoH + ECH) Selector Grid */
  .dns-grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px;
    margin-top: 8px;
  }
  .dns-opt {
    background: #1E2025;
    border: 1px solid #343841;
    border-radius: 9px;
    padding: 8px 9px;
    text-align: left;
    cursor: pointer;
    color: var(--text-main);
    transition: border-color 0.12s ease, background 0.12s ease;
  }
  .dns-opt:hover {
    background: #252830;
    border-color: #4B505E;
  }
  .dns-opt.selected {
    background: rgba(52, 211, 153, 0.12);
    border-color: var(--emerald);
  }
  .dns-opt-title {
    font-size: 11.5px;
    font-weight: 600;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 4px;
  }
  .dns-opt-sub {
    font-size: 10px;
    color: var(--text-muted);
    margin-top: 2px;
  }

  /* Vertical 1-Column Profile Cards inside 368px Popover (Never Clipped!) */
  .container-cards {
    display: flex;
    flex-direction: column;
    gap: 7px;
  }
  .c-card {
    position: relative;
    background: var(--chrome-card);
    border: 1px solid var(--chrome-border);
    border-radius: 11px;
    padding: 9px 11px;
    cursor: pointer;
    transition: border-color 0.12s ease, background 0.12s ease, box-shadow 0.12s ease, opacity 0.12s ease;
  }
  .c-card:hover { background: var(--chrome-elev); border-color: var(--blue-focus); }
  .c-card.is-dragging {
    opacity: 0.92;
    border-color: var(--banana) !important;
    box-shadow: 0 10px 24px rgba(0, 0, 0, 0.28);
    z-index: 12;
  }
  .c-drag-grip {
    width: 15px;
    height: 24px;
    margin-left: -3px;
    margin-right: -2px;
    border-radius: 5px;
    color: var(--text-dim);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: grab;
    flex-shrink: 0;
    touch-action: none;
    opacity: 0.62;
    transition: color 0.12s ease, background 0.12s ease, opacity 0.12s ease;
  }
  .c-card:hover .c-drag-grip {
    opacity: 1;
    color: var(--text-muted);
  }
  .c-drag-grip:hover {
    background: var(--chrome-hover-strong);
    color: var(--text-main) !important;
  }
  .c-drag-grip:active {
    cursor: grabbing;
  }
  .c-order-group {
    display: none;
    align-items: center;
    gap: 1px;
  }
  .c-card:hover .c-order-group {
    display: inline-flex;
  }
  .c-card-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .c-card-title {
    font-weight: 600;
    font-size: 12.5px;
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }
  .c-mini-ring {
    width: 24px;
    height: 24px;
    border-radius: 50%;
    border: 2px solid #3B82F6;
    background: #1B1C20;
    color: var(--text-main);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-size: 9.5px;
    font-weight: 700;
    flex-shrink: 0;
  }
  .c-card-actions {
    display: flex;
    align-items: center;
    gap: 2px;
    flex-shrink: 0;
  }
  .c-act-btn {
    min-width: 24px;
    height: 24px;
    border-radius: 6px;
    border: none;
    background: transparent;
    color: var(--text-muted);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    padding: 0 5px;
    font-size: 10px;
    font-weight: 600;
    transition: background 0.12s ease, color 0.12s ease;
  }
  .c-act-btn:hover {
    background: rgba(255, 255, 255, 0.12);
    color: #FFFFFF;
  }
  .c-act-btn.confirm-warn {
    background: rgba(245, 197, 24, 0.2);
    color: var(--banana);
  }
  .c-act-btn.confirm-del {
    background: rgba(232, 17, 35, 0.85);
    color: #FFFFFF;
  }
  .c-card-desc {
    font-size: 11px;
    color: var(--text-muted);
    margin-top: 4px;
    padding-left: 32px;
    line-height: 1.35;
  }
  .c-proxy-pill {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    margin-top: 5px;
    margin-left: 32px;
    padding: 2px 7px;
    border-radius: 6px;
    background: rgba(52, 211, 153, 0.12);
    border: 1px solid rgba(52, 211, 153, 0.32);
    color: var(--emerald);
    font-family: var(--mono);
    font-size: 10px;
    max-width: calc(100% - 34px);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .c-dot { width: 8px; height: 8px; border-radius: 50%; display: inline-block; flex-shrink: 0; }

  /* Compact Vertical Profile & Proxy Editor fitting 344px */
  .profile-editor-bar {
    display: none;
    flex-direction: column;
    gap: 8px;
    background: #1C1E23;
    border: 1px solid var(--blue-focus);
    border-radius: 11px;
    padding: 10px 11px;
    margin-bottom: 10px;
  }
  .profile-editor-bar.open { display: flex; }
  .editor-field {
    width: 100%;
    height: 29px;
    border-radius: 8px;
    border: 1px solid var(--chrome-border);
    background: #262930;
    color: var(--text-main);
    padding: 0 10px;
    font-size: 12px;
    outline: none;
    user-select: text;
  }
  .editor-field:focus { border-color: var(--blue-focus); }
  .swatch-btn {
    width: 19px;
    height: 19px;
    border-radius: 50%;
    border: 2px solid transparent;
    cursor: pointer;
    padding: 0;
    transition: transform 0.1s ease, border-color 0.1s ease;
  }
  .swatch-btn.selected {
    border-color: #FFFFFF;
    transform: scale(1.14);
  }

  .log-list {
    max-height: 128px;
    overflow-y: auto;
    font-family: var(--mono);
    font-size: 11px;
    background: #1D1F24;
    border: 1px solid var(--chrome-border);
    border-radius: 9px;
    padding: 6px 9px;
  }
  .log-row {
    display: flex;
    gap: 6px;
    padding: 4px 0;
    border-bottom: 1px solid #282B32;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .log-row:last-child { border-bottom: none; }

  /* ================= CLEAN MINIMALIST CHROME NEW TAB & HIBERNATED STAGE ================= */
  .canvas-stage {
    display: none;
    height: calc(100vh - var(--chrome-top-h, 82px));
    overflow-y: auto;
    padding: 32px 24px 36px;
    background: #1F2024;
  }
  body.has-bm-bar .canvas-stage {
    height: calc(100vh - var(--chrome-top-h, 110px));
  }
  .canvas-stage.visible {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
  }

  .hero-box {
    width: 100%;
    max-width: 720px;
    display: flex;
    flex-direction: column;
    align-items: center;
  }

  .nt-brand {
    display: flex;
    align-items: center;
    gap: 12px;
    margin-bottom: 22px;
  }
  .hero-logo {
    width: 44px;
    height: 44px;
    border-radius: 13px;
    background: #2A2C32;
    border: 1px solid rgba(245, 197, 24, 0.42);
    display: flex;
    align-items: center;
    justify-content: center;
    box-shadow: 0 6px 18px rgba(0, 0, 0, 0.24);
  }
  .nt-brand-title {
    font-size: 25px;
    font-weight: 650;
    letter-spacing: -0.4px;
    color: #F3F4F6;
  }

  /* Clean Chrome Pill Search Box (Press Enter to search — zero clunky Open button) */
  .hero-search {
    width: 100%;
    max-width: 600px;
    display: flex;
    align-items: center;
    height: 46px;
    border-radius: 999px;
    background: #2B2D33;
    border: 1px solid #3C4048;
    padding: 0 16px;
    margin-bottom: 16px;
    box-shadow: 0 4px 18px rgba(0, 0, 0, 0.22);
    transition: border-color 0.14s ease, background 0.14s ease, box-shadow 0.14s ease;
  }
  .hero-search:hover:not(:focus-within) {
    background: #2F3239;
    border-color: #4A4F5A;
  }
  .hero-search:focus-within {
    background: #30333B;
    border-color: var(--blue-focus);
    box-shadow: 0 6px 22px rgba(0, 0, 0, 0.32);
  }
  .hero-search input {
    flex: 1;
    height: 100%;
    border: none;
    background: transparent;
    color: var(--text-main);
    padding: 0 12px;
    font-size: 14px;
    outline: none;
    user-select: text;
  }
  .hero-search input::placeholder { color: var(--text-muted); }
  .hero-enter-hint {
    width: 26px;
    height: 26px;
    border-radius: 50%;
    border: none;
    background: rgba(255, 255, 255, 0.06);
    color: var(--text-muted);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    padding: 0;
    transition: background 0.12s ease, color 0.12s ease;
  }
  .hero-enter-hint:hover {
    background: var(--blue-soft);
    color: var(--blue-focus);
  }

  /* Subtle 1-Row Status Micro-Pills (Replaces 4 bulky boxes & eliminates negative numbers!) */
  .nt-status-bar {
    display: flex;
    align-items: center;
    justify-content: center;
    flex-wrap: wrap;
    gap: 8px;
    margin-bottom: 26px;
  }
  .nt-chip {
    height: 27px;
    padding: 0 11px;
    border-radius: 999px;
    border: 1px solid #343740;
    background: #26282E;
    color: var(--text-muted);
    font-size: 11.5px;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    cursor: pointer;
    transition: background 0.12s ease, border-color 0.12s ease, color 0.12s ease;
  }
  .nt-chip:hover {
    background: #2E3139;
    border-color: #4A4E59;
    color: var(--text-main);
  }
  .nt-chip strong {
    color: var(--text-main);
    font-weight: 600;
  }
  .nt-chip.dns-on {
    border-color: rgba(52, 211, 153, 0.36);
    color: var(--emerald);
  }
  .nt-chip.dns-on strong { color: var(--emerald); }

  .speed-grid {
    width: 100%;
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 10px;
  }
  .speed-card {
    position: relative;
    background: #26282E;
    border: 1px solid #343740;
    border-radius: 12px;
    padding: 13px 14px;
    cursor: pointer;
    transition: background 0.12s ease, border-color 0.12s ease, transform 0.12s ease;
  }
  .speed-card:hover {
    border-color: #4E5360;
    background: #2D3038;
    transform: translateY(-1px);
  }
  .speed-card.speed-add-card {
    background: rgba(38, 40, 46, 0.52);
    border: 1px dashed #3E424E;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    min-height: 92px;
    color: var(--text-muted);
  }
  .speed-card.speed-add-card:hover {
    background: #2B2E36;
    border-color: var(--banana);
    color: #FFFFFF;
  }
  .speed-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 8px;
    min-height: 30px;
    gap: 6px;
  }
  .speed-icon {
    width: 30px;
    height: 30px;
    border-radius: 8px;
    background: #1D1E22;
    color: var(--icon-fg);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    flex-shrink: 0;
  }
  .speed-icon img {
    width: 18px;
    height: 18px;
    border-radius: 4px;
    object-fit: contain;
  }
  .speed-tag {
    font-size: 10px;
    padding: 2px 7px;
    border-radius: 999px;
    background: #1D1E22;
    color: var(--text-muted);
    font-family: var(--mono);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 106px;
  }
  .speed-card:hover .speed-tag {
    display: none;
  }
  .speed-actions {
    display: none;
    align-items: center;
    gap: 3px;
    margin-left: auto;
  }
  .speed-card:hover .speed-actions {
    display: inline-flex;
  }
  .speed-act-btn {
    width: 22px;
    height: 22px;
    border-radius: 6px;
    border: 1px solid #3D414D;
    background: #1C1E24;
    color: var(--text-muted);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    padding: 0;
    font-size: 11px;
    transition: background 0.1s ease, color 0.1s ease, border-color 0.1s ease;
  }
  .speed-act-btn:hover {
    background: #353945;
    color: #FFFFFF;
    border-color: #5A6072;
  }
  .speed-act-btn.del:hover {
    background: rgba(232, 17, 35, 0.22);
    color: #FCA5A5;
    border-color: rgba(248, 113, 113, 0.55);
  }
  .speed-name {
    font-weight: 600;
    font-size: 13px;
    margin-bottom: 2px;
    color: #F1F3F5;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .speed-url {
    font-size: 11px;
    color: var(--text-dim);
    font-family: var(--mono);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .nt-customize-bar {
    display: flex;
    align-items: center;
    justify-content: center;
    flex-wrap: wrap;
    gap: 8px;
    margin-top: 14px;
  }
  .nt-mini-btn {
    height: 26px;
    padding: 0 11px;
    border-radius: 999px;
    border: 1px solid #32353E;
    background: rgba(38, 40, 46, 0.72);
    color: var(--text-muted);
    font-family: var(--sans);
    font-size: 11px;
    font-weight: 500;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    cursor: pointer;
    transition: background 0.12s ease, color 0.12s ease, border-color 0.12s ease;
  }
  .nt-mini-btn:hover {
    background: #2E3139;
    border-color: #4D5260;
    color: #FFFFFF;
  }
  .hp-modal-backdrop {
    display: none;
    position: fixed;
    inset: var(--chrome-top-h, 82px) 0 0 0;
    background: rgba(12, 13, 16, 0.68);
    z-index: 820;
    align-items: center;
    justify-content: center;
    padding: 16px;
  }
  body.has-bm-bar .hp-modal-backdrop {
    inset: var(--chrome-top-h, 110px) 0 0 0;
  }
  .hp-modal-backdrop.open {
    display: flex;
  }
  .hp-modal-card {
    width: 100%;
    max-width: 430px;
    background: #24262C;
    border: 1px solid #3D414D;
    border-radius: 14px;
    padding: 16px;
    box-shadow: 0 20px 48px rgba(0, 0, 0, 0.58);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .hp-bm-picks {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
    max-height: 86px;
    overflow-y: auto;
    padding: 2px 0;
  }
  .hp-bm-chip {
    height: 23px;
    max-width: 180px;
    padding: 0 8px;
    border-radius: 999px;
    border: 1px solid #363A45;
    background: #1B1D22;
    color: var(--text-main);
    font-size: 11px;
    display: inline-flex;
    align-items: center;
    gap: 5px;
    cursor: pointer;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .hp-bm-chip:hover {
    border-color: var(--banana);
    background: #2B2E37;
  }

  .sleep-card {
    max-width: 480px;
    width: 100%;
    background: #27292E;
    border: 1px solid var(--chrome-border);
    border-radius: 16px;
    padding: 28px;
    text-align: center;
  }
  .wake-btn {
    height: 36px;
    padding: 0 22px;
    border-radius: 999px;
    border: none;
    background: var(--blue-focus);
    color: #111318;
    font-weight: 600;
    font-size: 13px;
    cursor: pointer;
  }
  .wake-btn:hover { background: #AECBFA; }

  .toast-bar {
    position: fixed;
    top: 6px;
    right: 146px;
    z-index: 9999;
    background: #2B2D33;
    border: 1px solid #4A4E59;
    color: var(--text-main);
    padding: 4px 13px;
    border-radius: 999px;
    font-size: 11.5px;
    font-weight: 500;
    max-width: 420px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    pointer-events: none;
    box-shadow: 0 4px 14px rgba(0, 0, 0, 0.35);
    display: none;
  }
</style>
</head>
<body>
  <!-- Frameless Win32 Edge Resize Grips -->
  <div class="resize-n" onmousedown="sendCmd({type:'window_resize', dir:'n'})"></div>
  <div class="resize-nw" onmousedown="sendCmd({type:'window_resize', dir:'nw'})"></div>
  <div class="resize-ne" onmousedown="sendCmd({type:'window_resize', dir:'ne'})"></div>
  <div class="resize-w" onmousedown="sendCmd({type:'window_resize', dir:'w'})"></div>
  <div class="resize-e" onmousedown="sendCmd({type:'window_resize', dir:'e'})"></div>

  <!-- ================= ROW 1: FRAMELESS CHROME TAB STRIP ================= -->
  <div class="tab-row">
    <button class="tab-search-btn" id="tab-search-btn" onclick="sendCmd({type:'toggle_deck', tab:'tabs'})" title="Search & Switch All Open Tabs (Ctrl+Shift+A)">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
        <polyline points="6 9 12 15 18 9"></polyline>
      </svg>
    </button>

    <button class="tab-scroll-arrow" id="tab-scroll-left" type="button" onclick="scrollTabStripBy(-220)" title="Scroll Tabs Left">
      <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">
        <polyline points="15 18 9 12 15 6"></polyline>
      </svg>
    </button>

    <div class="tabs-strip" id="tabs-strip"></div>

    <button class="tab-scroll-arrow" id="tab-scroll-right" type="button" onclick="scrollTabStripBy(220)" title="Scroll Tabs Right">
      <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">
        <polyline points="9 18 15 12 9 6"></polyline>
      </svg>
    </button>

    <button class="new-tab-btn" id="btn-new-tab" onclick="sendCmd({type:'new_tab'})" title="New Tab (Ctrl+T)">
      <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round">
        <line x1="12" y1="5" x2="12" y2="19"></line>
        <line x1="5" y1="12" x2="19" y2="12"></line>
      </svg>
    </button>

    <div class="titlebar-drag" id="titlebar-drag">
      <button class="status-chip" id="mcp-active-pill" style="display:none;border-color:rgba(52,211,153,0.45);color:var(--emerald)" onclick="event.stopPropagation(); sendCmd({type:'toggle_deck', tab:'mcp'})" title="Bab AI MCP Bridge Active — Click to manage Profile AI Firewall">
        🤖 MCP
      </button>
      <button class="status-chip" id="undo-btn" style="display:none" onclick="event.stopPropagation(); sendCmd({type:'undo_close_tab'})"></button>
      <button class="status-chip gold" id="update-pill" style="display:none" onclick="event.stopPropagation(); sendCmd({type:'toggle_deck', tab:'updates'})" title="Update Ready">
        Update
      </button>
    </div>

    <div class="win-controls">
      <button class="win-btn" onclick="sendCmd({type:'window_minimize'})" title="Minimize">
        <svg width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1.2">
          <line x1="0" y1="5" x2="10" y2="5"></line>
        </svg>
      </button>
      <button class="win-btn" id="win-max-btn" onclick="sendCmd({type:'window_toggle_maximize'})" title="Maximize">
        <svg id="win-max-svg" width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1.15">
          <rect x="0.7" y="0.7" width="8.6" height="8.6" rx="1"></rect>
        </svg>
      </button>
      <button class="win-btn win-close" onclick="sendCmd({type:'window_close'})" title="Close">
        <svg width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1.25" stroke-linecap="round">
          <line x1="1" y1="1" x2="9" y2="9"></line>
          <line x1="9" y1="1" x2="1" y2="9"></line>
        </svg>
      </button>
    </div>
  </div>

  <!-- ================= ROW 2: CHROME MATERIAL TOOLBAR & PILL OMNIBOX ================= -->
  <div class="nav-row">
    <button class="chrome-icon-btn" onclick="sendCmd({type:'nav_back'})" title="Back">
      <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
        <line x1="19" y1="12" x2="5" y2="12"></line>
        <polyline points="12 19 5 12 12 5"></polyline>
      </svg>
    </button>
    <button class="chrome-icon-btn" onclick="sendCmd({type:'nav_forward'})" title="Forward">
      <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
        <line x1="5" y1="12" x2="19" y2="12"></line>
        <polyline points="12 5 19 12 12 19"></polyline>
      </svg>
    </button>
    <button class="chrome-icon-btn" onclick="sendCmd({type:'nav_reload'})" title="Reload (F5)">
      <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round">
        <path d="M21 12a9 9 0 1 1-2.64-6.36"></path>
        <polyline points="21 3 21 9 15 9"></polyline>
      </svg>
    </button>
    <button class="chrome-icon-btn" id="btn-toolbar-home" onclick="sendCmd({type:'nav_home'})" title="Home (Alt+Home)">
      <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round">
        <path d="m3 9 9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"></path>
        <polyline points="9 22 9 12 15 12 15 22"></polyline>
      </svg>
    </button>

    <div class="url-wrap">
      <button class="omni-icon-btn omni-site-btn" id="shield-pill" onclick="sendCmd({type:'toggle_deck', tab:'shield'})" title="Banana Shield & 1-Click Secure DNS">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round">
          <path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"></path>
        </svg>
        <span id="shield-count" style="display:none">0</span>
      </button>

      <input id="url-input" type="text" spellcheck="false" autocomplete="off"
        placeholder="Search Google or type a URL" />

      <button class="omni-icon-btn gold-active" id="media-pill" style="display:none" onclick="sendCmd({type:'toggle_deck', tab:'media'})" title="Video / Audio Detected — Click to Download">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path>
          <polyline points="7 10 12 15 17 10"></polyline>
          <line x1="12" y1="15" x2="12" y2="3"></line>
        </svg>
      </button>

      <button class="omni-icon-btn" id="audio-pill" style="display:none" onclick="sendCmd({type:'toggle_audio_only'})" title="Audio-Only Mode (0% GPU Video Paint)">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round">
          <path d="M3 18v-6a9 9 0 0 1 18 0v6"></path>
          <path d="M21 19a2 2 0 0 1-2 2h-1a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2h3zM3 19a2 2 0 0 0 2 2h1a2 2 0 0 0 2-2v-3a2 2 0 0 0-2-2H3z"></path>
        </svg>
      </button>

      <button class="omni-icon-btn" id="pip-pill" style="display:none" onclick="sendCmd({type:'trigger_pip'})" title="Picture-in-Picture Floating Video">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round">
          <rect x="2" y="4" width="20" height="16" rx="2"></rect>
          <rect x="12" y="11" width="7" height="6" rx="1" fill="currentColor"></rect>
        </svg>
      </button>

      <button class="omni-icon-btn gold-active" id="trans-omni-btn" style="display:none" onclick="sendCmd({type:'trigger_translate_lang', lang:'off'})" title="Page Translated — Click to restore original (Alt+A)">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
          <path d="m5 8 6 6"></path>
          <path d="m4 14 6-6 2-3"></path>
          <path d="M2 5h12"></path>
          <path d="M7 2h1"></path>
          <path d="m22 22-5-10-5 10"></path>
          <path d="M14 18h6"></path>
        </svg>
      </button>

      <button class="omni-icon-btn" id="bookmark-star-btn" onclick="sendCmd({type:'toggle_bookmark_current'})" title="Bookmark This Tab (Ctrl+D)">
        <svg id="bookmark-star-svg" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round">
          <polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"></polygon>
        </svg>
      </button>
    </div>

    <button class="chrome-icon-btn" id="dl-toolbar-btn" onclick="sendCmd({type:'toggle_deck', tab:'media'})" title="Downloads & Media Grabber">
      <svg class="dl-ring-svg" id="dl-ring-svg" viewBox="0 0 28 28" aria-hidden="true">
        <circle class="dl-ring-track" cx="14" cy="14" r="12"></circle>
        <circle class="dl-ring-prog" id="dl-ring-prog" cx="14" cy="14" r="12"></circle>
      </svg>
      <span id="dl-btn-icon-wrap" style="display:inline-flex;align-items:center;justify-content:center">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
          <path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path>
          <polyline points="7 10 12 15 17 10"></polyline>
          <line x1="12" y1="15" x2="12" y2="3"></line>
        </svg>
      </span>
      <span class="dot-badge"></span>
    </button>

    <button class="chrome-icon-btn" id="ram-pill" onclick="sendCmd({type:'toggle_deck', tab:'ram'})" title="Memory Saver & Gaming RAM Cap">
      <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">
        <path d="M12 14 15.5 10.5"></path>
        <path d="M20.3 18a9 9 0 1 0-16.6 0Z"></path>
      </svg>
      <span id="ram-mb" style="display:none">-- MB</span>
    </button>

    <button class="profile-avatar-btn" id="container-picker-btn" onclick="sendCmd({type:'toggle_deck', tab:'containers'})" title="Active Isolated Profile">
      <div class="profile-ring" id="profile-ring">P</div>
    </button>

    <button class="chrome-icon-btn" id="menu-btn" onclick="sendCmd({type:'toggle_deck', tab:'menu'})" title="Customize and Control Banana Browser">
      <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor">
        <circle cx="12" cy="5" r="1.75"></circle>
        <circle cx="12" cy="12" r="1.75"></circle>
        <circle cx="12" cy="19" r="1.75"></circle>
      </svg>
    </button>
  </div>
  <div class="omni-suggest-dropdown" id="omni-suggest-dropdown"></div>

  <!-- ================= ROW 3: CHROME MATERIAL BOOKMARKS BAR ================= -->
  <div class="bookmarks-bar" id="bookmarks-bar">
    <div class="bm-strip" id="bm-strip"></div>
    <div class="bm-right-cluster" id="bm-right-cluster">
      <button class="bm-more-btn bm-overflow-trig" id="bm-overflow-btn" style="display:none" onclick="openOverflowBookmarkMenu(this)" title="Hidden Bookmarks">
        <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><polyline points="13 17 18 12 13 7"/><polyline points="6 17 11 12 6 7"/></svg>
        <span id="bm-overflow-lbl">0</span>
      </button>
      <div class="bm-vsep" id="bm-right-sep" style="display:none"></div>
      <button class="bm-more-btn" id="bm-other-btn" style="display:none" onclick="openNativeBookmarkPopup(this, 'other', '', 0)" title="Other Bookmarks">
        <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="#F5C518" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/></svg>
        <span id="bm-other-lbl">Other</span>
      </button>
      <button class="bm-more-btn" id="bm-new-folder-bar-btn" onclick="openBarNewFolderModal()" title="Create New Bookmark Folder">
        <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="#F5C518" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/><line x1="12" y1="11" x2="12" y2="17"/><line x1="9" y1="14" x2="15" y2="14"/></svg>
      </button>
      <button class="bm-more-btn" id="bm-compact-bar-btn" onclick="sendCmd({type:'toggle_compact_bookmarks_bar'})" title="Toggle Compact Icon-Only Mode">
        <svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect x="3" y="4" width="7" height="7" rx="1.5"/><rect x="14" y="4" width="7" height="7" rx="1.5"/><rect x="3" y="13" width="7" height="7" rx="1.5"/><rect x="14" y="13" width="7" height="7" rx="1.5"/></svg>
      </button>
      <button class="bm-more-btn" id="bm-all-btn" onclick="sendCmd({type:'toggle_deck', tab:'bookmarks'})" title="Search & Manage Profile Bookmarks">
        <span id="bm-prof-dot" style="width:7px;height:7px;border-radius:50%;background:#3B82F6;flex-shrink:0"></span>
        <span id="bm-all-lbl">0</span>
      </button>
    </div>
  </div>

  <!-- Click-outside backdrop on New Tab + Right Side Rail when docked beside live webpage -->
  <div class="popover-backdrop" onclick="sendCmd({type:'close_deck'})"></div>
  <div class="side-dock-rail"></div>

  <!-- ================= RIGHT-ALIGNED CHROME POPOVER / SIDE PANEL (368px) ================= -->
  <div class="command-deck" id="command-deck">
    <div class="popover-header">
      <div class="popover-title-wrap">
        <button class="popover-back-btn" id="popover-back-btn" onclick="sendCmd({type:'toggle_deck', tab:'menu'})" title="Back to Menu">
          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <line x1="19" y1="12" x2="5" y2="12"></line>
            <polyline points="12 19 5 12 12 5"></polyline>
          </svg>
        </button>
        <span class="popover-title" id="popover-title">Banana Browser</span>
      </div>
      <button class="chrome-icon-btn" style="width:26px;height:26px" onclick="sendCmd({type:'close_deck'})" title="Close (Esc)">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
          <line x1="18" y1="6" x2="6" y2="18"></line>
          <line x1="6" y1="6" x2="18" y2="18"></line>
        </svg>
      </button>
    </div>

    <div class="popover-body">
      <!-- PANE 0: CHROME 3-DOTS VERTICAL MENU -->
      <div id="pane-menu" style="display:none">
        <div class="cmenu-list">
          <button class="cmenu-item" onclick="sendCmd({type:'new_tab'}); sendCmd({type:'close_deck'})">
            <span class="cmenu-left">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"><line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/></svg>
              <span data-i18n="menu_new_tab">New Tab</span>
            </span>
            <span class="cmenu-kbd" id="kbd-new-tab">Ctrl+T</span>
          </button>

          <button class="cmenu-item" onclick="sendCmd({type:'new_tab_in_container', container_id:'private'})">
            <span class="cmenu-left">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M2 12h20"/><path d="M5 12 7 5h10l2 7"/><circle cx="7.5" cy="16.5" r="2.5"/><circle cx="16.5" cy="16.5" r="2.5"/><path d="M10 16.5h4"/></svg>
              <span data-i18n="menu_private_tab">New Private Tab</span>
            </span>
            <span class="cmenu-badge" data-i18n="badge_ephemeral">0 Trace</span>
          </button>

          <div class="cmenu-sep"></div>

          <button class="cmenu-item" onclick="openSubPane('tabs')">
            <span class="cmenu-left">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="18" height="16" rx="2"/><line x1="3" y1="9" x2="21" y2="9"/><circle cx="15.5" cy="14.5" r="2.2"/><line x1="17.2" y1="16.2" x2="19" y2="18"/></svg>
              <span data-i18n="deck_tabs">Search Open Tabs</span>
            </span>
            <span class="cmenu-badge" id="menu-badge-tabs">1</span>
          </button>

          <button class="cmenu-item" onclick="openSubPane('containers')">
            <span class="cmenu-left">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M22 21v-2a4 4 0 0 0-3-3.87"/><path d="M16 3.13a4 4 0 0 1 0 7.75"/></svg>
              <span data-i18n="deck_containers">Profiles & Proxy</span>
            </span>
            <span class="cmenu-badge" id="menu-badge-profiles">5</span>
          </button>

          <button class="cmenu-item" onclick="openSubPane('mcp')">
            <span class="cmenu-left">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="8" width="18" height="12" rx="3"/><path d="M12 3v5"/><circle cx="12" cy="3" r="1"/><circle cx="9" cy="14" r="1.3"/><circle cx="15" cy="14" r="1.3"/></svg>
              <span data-i18n="deck_mcp">Bab AI Agent (MCP)</span>
            </span>
            <span class="cmenu-badge" id="menu-badge-mcp">OFF</span>
          </button>

          <button class="cmenu-item" onclick="openSubPane('bookmarks')">
            <span class="cmenu-left">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>
              <span data-i18n="deck_bookmarks">Bookmarks & Brave Import</span>
            </span>
            <span class="cmenu-badge" id="menu-badge-bm">0</span>
          </button>

          <button class="cmenu-item" onclick="openSubPane('history')">
            <span class="cmenu-left">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/><path d="M12 7v5l4 2"/></svg>
              <span data-i18n="deck_history">Browsing History</span>
            </span>
            <span class="cmenu-kbd" id="kbd-history">Ctrl+H</span>
          </button>

          <button class="cmenu-item" onclick="openSubPane('shield')">
            <span class="cmenu-left">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>
              <span data-i18n="deck_shield">Privacy Shield & Secure DNS</span>
            </span>
            <span class="cmenu-badge green" id="menu-badge-dns">ON</span>
          </button>

          <button class="cmenu-item" onclick="openSubPane('media')">
            <span class="cmenu-left">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/></svg>
              <span data-i18n="deck_media">Downloads & Media</span>
            </span>
            <span class="cmenu-badge" id="menu-badge-dl">0</span>
          </button>

          <button class="cmenu-item" onclick="openSubPane('ram')">
            <span class="cmenu-left">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 14 15.5 10.5"/><path d="M20.3 18a9 9 0 1 0-16.6 0Z"/></svg>
              <span data-i18n="deck_ram">Memory Saver</span>
            </span>
            <span class="cmenu-badge" id="menu-badge-ram">-- MB</span>
          </button>

          <div class="cmenu-sep"></div>

          <div class="cmenu-item" style="cursor:default">
            <span class="cmenu-left" style="cursor:pointer;flex:1" onclick="sendCmd({type:'trigger_translate'}); sendCmd({type:'close_deck'})">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="m5 8 6 6"/><path d="m4 14 6-6 2-3"/><path d="M2 5h12"/><path d="M7 2h1"/><path d="m22 22-5-10-5 10"/><path d="M14 18h6"/></svg>
              <span data-i18n="menu_translate">Translate Page</span>
            </span>
            <div class="lang-seg">
              <button type="button" id="menu-trans-vi" onclick="sendCmd({type:'trigger_translate_lang', lang:'vi'}); sendCmd({type:'close_deck'})" title="Translate Page → Vietnamese">→ VI</button>
              <button type="button" id="menu-trans-en" onclick="sendCmd({type:'trigger_translate_lang', lang:'en'}); sendCmd({type:'close_deck'})" title="Translate Page → English">→ EN</button>
            </div>
          </div>

          <button class="cmenu-item" onclick="fromMenu=true; sendCmd({type:'extract_digest'})">
            <span class="cmenu-left">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><line x1="8" y1="6" x2="21" y2="6"/><line x1="8" y1="12" x2="21" y2="12"/><line x1="8" y1="18" x2="16" y2="18"/><line x1="3" y1="6" x2="3.01" y2="6"/><line x1="3" y1="12" x2="3.01" y2="12"/><line x1="3" y1="18" x2="3.01" y2="18"/></svg>
              <span data-i18n="deck_digest">Instant Page Digest</span>
            </span>
          </button>

          <button class="cmenu-item" onclick="sendCmd({type:'hibernate_background_tabs'}); sendCmd({type:'close_deck'})">
            <span class="cmenu-left">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"/></svg>
              <span data-i18n="btn_hib_bg">Sleep Background Tabs</span>
            </span>
            <span class="cmenu-badge">0 MB</span>
          </button>

          <button class="cmenu-item" onclick="sendCmd({type:'close_deck'}); sendCmd({type:'open_devtools'})">
            <span class="cmenu-left">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><polyline points="16 18 22 12 16 6"/><polyline points="8 6 2 12 8 18"/></svg>
              <span data-i18n="menu_devtools">Developer Tools (Inspect)</span>
            </span>
            <span class="cmenu-kbd" id="kbd-devtools">F12</span>
          </button>

          <button class="cmenu-item" onclick="sendCmd({type:'nav_home'})">
            <span class="cmenu-left">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="m3 9 9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><polyline points="9 22 9 12 15 12 15 22"/></svg>
              <span data-i18n="menu_home">Speed Dial Home</span>
            </span>
          </button>

          <div class="cmenu-sep"></div>

          <button class="cmenu-item" id="menu-default-browser-btn" onclick="sendCmd({type:'set_default_browser'}); sendCmd({type:'close_deck'})">
            <span class="cmenu-left">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M22 11.08V12a10 10 0 1 1-5.93-9.14"/><polyline points="22 4 12 14.01 9 11.01"/></svg>
              <span data-i18n="menu_set_default">Set as Default Browser</span>
            </span>
            <span class="cmenu-badge gold" id="menu-badge-default">1-Click</span>
          </button>

          <div class="cmenu-item" style="cursor:default">
            <span class="cmenu-left">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="4"/><path d="M12 2v2"/><path d="M12 20v2"/><path d="m4.93 4.93 1.41 1.41"/><path d="m17.66 17.66 1.41 1.41"/><path d="M2 12h2"/><path d="M20 12h2"/><path d="m6.34 17.66-1.41 1.41"/><path d="m19.07 4.93-1.41 1.41"/></svg>
              <span data-i18n="menu_theme">Appearance</span>
            </span>
            <div class="lang-seg">
              <button type="button" id="seg-theme-dark" onclick="setThemeExplicit('dark')" title="Dark Theme">🌙</button>
              <button type="button" id="seg-theme-light" onclick="setThemeExplicit('light')" title="Light Theme">☀️</button>
              <button type="button" id="seg-theme-system" onclick="setThemeExplicit('system')" title="Follow System">Auto</button>
            </div>
          </div>

          <div class="cmenu-item" style="cursor:default">
            <span class="cmenu-left">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="2" y1="12" x2="22" y2="12"/><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/></svg>
              <span data-i18n="menu_lang">Language</span>
            </span>
            <div class="lang-seg">
              <button type="button" id="seg-lang-en" onclick="setLangExplicit('en')">EN</button>
              <button type="button" id="seg-lang-vi" onclick="setLangExplicit('vi')">VI</button>
            </div>
          </div>

          <button class="cmenu-item" onclick="openSubPane('updates')">
            <span class="cmenu-left">
              <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="12" y1="16" x2="12" y2="12"/><line x1="12" y1="8" x2="12.01" y2="8"/></svg>
              <span data-i18n="deck_updates">About Banana Browser</span>
            </span>
            <span class="cmenu-badge" id="menu-badge-ver">v0.8.0</span>
          </button>
        </div>
      </div>

      <!-- PANE 0B: CHROME TAB SEARCH & ALL OPEN TABS SWITCHER (Ctrl+Shift+A) -->
      <div id="pane-tabs" style="display:none">
        <div class="deck-stack">
          <div style="display:flex;align-items:center;justify-content:space-between;gap:8px">
            <span style="font-size:11.5px;color:var(--text-muted)" id="open-tabs-summary-lbl">1 Open Tab</span>
            <div style="display:flex;gap:5px">
              <button class="pill-btn" style="height:24px;padding:0 9px;font-size:11px" onclick="sendCmd({type:'hibernate_background_tabs'})">
                <span data-i18n="btn_hib_bg">Sleep BG Tabs</span>
              </button>
              <button class="pill-btn cta-gold" style="height:24px;padding:0 10px;font-size:11px" onclick="sendCmd({type:'new_tab'}); sendCmd({type:'close_deck'})">+ Tab</button>
            </div>
          </div>
          <input id="open-tabs-search" type="text" class="editor-field" style="height:30px;font-size:12px" placeholder="Search open tabs by title, URL, or profile..." oninput="renderOpenTabsList()" />
          <div id="open-tabs-list" style="display:flex;flex-direction:column;gap:6px;max-height:calc(100vh - 210px);overflow-y:auto;padding-right:2px"></div>
        </div>
      </div>

      <!-- PANE 1: MULTI-ACCOUNT CONTAINERS & PER-PROFILE PROXY -->
      <div id="pane-containers" style="display:none">
        <div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:10px;gap:8px">
          <span style="font-size:11.5px;color:var(--text-muted);line-height:1.3" id="profiles-summary-lbl">5 Isolated Profiles · Independent Cookies & Proxy</span>
          <button class="pill-btn cta-gold" style="height:26px;padding:0 11px;font-size:11.5px;flex-shrink:0" id="btn-add-profile" onclick="openProfileEditor(null)">
            <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/></svg>
            <span id="lbl-add-profile">Add Profile</span>
          </button>
        </div>

        <!-- Compact Vertical Create / Edit Profile Form (fits 344px cleanly!) -->
        <div class="profile-editor-bar" id="profile-editor-bar">
          <div style="display:flex;align-items:center;justify-content:space-between">
            <span style="font-size:11.5px;font-weight:600;color:var(--blue-focus)" id="profile-editor-mode">New Profile</span>
            <div style="display:flex;align-items:center;gap:5px" id="profile-color-swatches"></div>
          </div>
          <input id="profile-name-input" class="editor-field" type="text" maxlength="28" placeholder="Profile name (e.g. Shop 3, TikTok, Work)..." />
          <input id="profile-proxy-input" class="editor-field" type="text" spellcheck="false" style="font-family:var(--mono);font-size:11px" placeholder="Optional Proxy: ip:port:user:pass or socks5://ip:port" />
          <div style="display:flex;align-items:center;justify-content:space-between;gap:6px">
            <button class="pill-btn active-green" type="button" style="height:25px;padding:0 10px;font-size:11px" onclick="testCurrentEditorProxy()" id="btn-test-proxy">Test IP</button>
            <div style="display:flex;gap:5px">
              <button class="pill-btn" style="height:25px;padding:0 10px;font-size:11.5px" onclick="closeProfileEditor()" id="btn-cancel-profile">Cancel</button>
              <button class="pill-btn cta-gold" style="height:25px;padding:0 13px;font-size:11.5px" onclick="saveProfileEditor()" id="btn-save-profile">Save</button>
            </div>
          </div>
          <div id="proxy-test-status" style="font-size:11px;font-family:var(--mono);color:var(--text-muted);line-height:1.35;word-break:break-word"></div>
        </div>

        <div id="profile-filter-wrap" style="display:none;position:relative;margin-bottom:8px">
          <input id="profile-search-input" class="editor-field" type="text" spellcheck="false" style="height:29px;padding-right:28px;font-size:11.5px" placeholder="Search profiles (press Enter to open)..." oninput="renderProfileCardsList()" />
          <button type="button" id="profile-search-clear" class="c-act-btn" style="display:none;position:absolute;right:3px;top:2.5px;min-width:22px;height:24px" onclick="clearProfileSearchFilter()" title="Clear">✕</button>
        </div>

        <div class="container-cards" id="container-cards-grid"></div>
      </div>

      <!-- PANE 2: DOWNLOADS, PERSISTENT HISTORY & CUSTOM DEFAULT FOLDER -->
      <div id="pane-media" style="display:none">
        <div class="deck-stack">
          <div class="deck-card">
            <div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:7px;gap:6px;flex-wrap:wrap">
              <span style="font-weight:600;font-size:12px" data-i18n="media_detected_hdr">Detected Video / Audio</span>
              <div style="display:flex;gap:5px" id="ytdlp-controls"></div>
            </div>
            <div class="log-list" id="detected-media-list" style="max-height:100px;margin-bottom:8px"></div>
            <div style="display:flex;gap:6px">
              <input id="direct-dl-input" type="text" class="editor-field" style="flex:1;height:28px;border-radius:999px;padding:0 11px;font-size:11.5px" placeholder="Paste direct MP4 / MP3 / ZIP URL..." />
              <button class="pill-btn cta-gold" style="height:28px;padding:0 11px;font-size:11.5px" onclick="submitDirectTurboDownload()">4x</button>
            </div>
          </div>

          <!-- Default Download Folder Configurator -->
          <div class="deck-card">
            <div class="dl-loc-bar">
              <div style="display:flex;align-items:center;justify-content:space-between;gap:6px">
                <div style="display:flex;align-items:center;gap:6px">
                  <span style="font-weight:600;font-size:12px" data-i18n="dl_folder_hdr">Download Location</span>
                  <span id="dl-custom-badge" style="display:none;font-size:9.5px;font-weight:700;color:var(--banana);background:var(--banana-soft);padding:1px 6px;border-radius:999px">Custom</span>
                </div>
                <div style="display:flex;gap:4px">
                  <button class="pill-btn cta-gold" style="height:23px;padding:0 9px;font-size:10.5px" onclick="sendCmd({type:'pick_downloads_folder'})"><span data-i18n="btn_browse_dl">Browse...</span></button>
                  <button class="pill-btn" style="height:23px;padding:0 8px;font-size:10.5px" onclick="toggleEditDownloadPath()" id="btn-edit-dl-path">✎</button>
                  <button class="pill-btn" style="height:23px;padding:0 8px;font-size:10.5px;display:none" id="btn-reset-dl-dir" onclick="sendCmd({type:'set_downloads_folder', path:''})"><span data-i18n="btn_reset_dl">Default</span></button>
                </div>
              </div>
              <div class="dl-path-chip" title="Click Folder to open in Explorer / Finder">
                <span id="dl-current-dir-lbl" style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap;flex:1">Downloads</span>
                <button class="pill-btn" style="height:20px;padding:0 7px;font-size:10px;flex-shrink:0" onclick="sendCmd({type:'open_downloads_folder'})"><span data-i18n="btn_open_dl">Folder</span></button>
              </div>
              <div id="dl-manual-path-row" style="display:none;gap:5px">
                <input id="dl-manual-path-input" type="text" class="editor-field" style="flex:1;height:26px;font-size:11px;font-family:var(--mono)" placeholder="C:\Downloads or ~/Downloads/Videos" />
                <button class="pill-btn active-green" style="height:26px;padding:0 10px;font-size:11px" onclick="saveManualDownloadPath()">Save</button>
              </div>
            </div>
          </div>

          <!-- Persistent Download Queue & History -->
          <div class="deck-card">
            <div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:7px;gap:6px">
              <span style="font-weight:600;font-size:12px" id="dl-history-hdr" data-i18n="dl_queue_hdr">Download History</span>
              <div style="display:flex;gap:5px">
                <button class="pill-btn" style="height:22px;padding:0 8px;font-size:10.5px;display:none" id="btn-clear-dl-history" onclick="sendCmd({type:'clear_download_history'})"><span data-i18n="btn_clear_dl">Clear</span></button>
              </div>
            </div>
            <input id="dl-history-filter" type="text" class="editor-field" style="display:none;height:26px;font-size:11px;margin-bottom:7px" placeholder="Filter download history..." oninput="renderDownloadHistoryRows()" />
            <div class="log-list" id="download-jobs-list" style="max-height:215px;font-family:var(--sans)"></div>
          </div>
        </div>
      </div>

      <!-- PANE 3: MEMORY SAVER & GAMING RAM CAP -->
      <div id="pane-ram" style="display:none">
        <div class="deck-stack">
          <div class="deck-card">
            <h4 data-i18n="ram_actual">Physical Browser RAM</h4>
            <div style="display:flex;align-items:baseline;justify-content:space-between;gap:8px">
              <div class="big-metric" id="deck-total-ram">-- MB</div>
              <span style="font-size:11px;color:var(--emerald);font-weight:600" id="deck-saved-ram">Eco Active</span>
            </div>
            <div class="sub-metric" id="deck-rust-ram">Rust Native Host: -- MB · -- OS processes</div>
            <div class="sub-metric" id="deck-chrome-est">Multi-profile Chromium equivalent: ~-- MB</div>
          </div>

          <div class="deck-card">
            <h4 data-i18n="ram_actions">Instant Memory Reclamation</h4>
            <div style="display:flex;gap:6px;flex-wrap:wrap;margin-top:6px">
              <button class="pill-btn cta-gold" style="flex:1" onclick="sendCmd({type:'trim_memory'})"><span data-i18n="btn_trim">Trim WorkingSet</span></button>
              <button class="pill-btn" style="flex:1" onclick="sendCmd({type:'hibernate_background_tabs'})"><span data-i18n="btn_hib_bg">Sleep BG Tabs</span></button>
            </div>
            <div class="sub-metric" id="mem-engine-sub" style="margin-top:7px">Win32 EmptyWorkingSet + EcoQoS E-Core</div>
          </div>

          <div class="deck-card">
            <h4 data-i18n="gaming_cap">Hard Gaming RAM Cap</h4>
            <div style="display:grid;grid-template-columns:repeat(4,1fr);gap:5px;margin-top:6px" id="cap-buttons">
              <button class="pill-btn" style="padding:0" id="cap-off-btn" data-cap="0" onclick="sendCmd({type:'set_ram_cap', mb:0})">Off</button>
              <button class="pill-btn" style="padding:0" data-cap="500" onclick="sendCmd({type:'set_ram_cap', mb:500})">500M</button>
              <button class="pill-btn" style="padding:0" data-cap="800" onclick="sendCmd({type:'set_ram_cap', mb:800})">800M</button>
              <button class="pill-btn" style="padding:0" data-cap="1200" onclick="sendCmd({type:'set_ram_cap', mb:1200})">1.2G</button>
            </div>
            <div class="sub-metric" style="margin-top:7px" data-i18n="cap_hint">Auto-hibernates background tabs above limit</div>
          </div>
        </div>
      </div>

      <!-- PANE 4: PRIVACY SHIELD + 1-CLICK SECURE DNS (DoH + ECH) -->
      <div id="pane-shield" style="display:none">
        <div class="deck-stack">
          <div class="deck-card">
            <div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:8px">
              <span style="font-weight:600;font-size:12.5px" data-i18n="shield_status">Banana Ad & Phishing Shield</span>
              <button class="pill-btn active-green" style="height:24px;font-size:11px;padding:0 10px" id="btn-toggle-shield" onclick="sendCmd({type:'toggle_shield'})">ENABLED</button>
            </div>
            <div class="mini-stat-grid">
              <div class="mini-stat">
                <div class="mini-stat-lbl" data-i18n="stat_ads">Ads Blocked</div>
                <div class="mini-stat-val" style="color:var(--banana)" id="sh-stat-ads">0</div>
              </div>
              <div class="mini-stat">
                <div class="mini-stat-lbl" data-i18n="stat_trackers">Trackers Cut</div>
                <div class="mini-stat-val" style="color:var(--emerald)" id="sh-stat-trk">0</div>
              </div>
              <div class="mini-stat">
                <div class="mini-stat-lbl" data-i18n="stat_params">URLs Cleaned</div>
                <div class="mini-stat-val" id="sh-stat-prm">0</div>
              </div>
              <div class="mini-stat">
                <div class="mini-stat-lbl" data-i18n="stat_phish">Phishing Blocked</div>
                <div class="mini-stat-val" style="color:#F87171" id="sh-stat-phs">0</div>
              </div>
            </div>
          </div>

          <!-- 3-LAYER SMART POPUP & CLICK-HIJACK BLOCKER -->
          <div class="deck-card">
            <div style="display:flex;align-items:center;justify-content:space-between;gap:6px">
              <div style="display:flex;align-items:center;gap:6px">
                <span style="font-weight:600;font-size:12.5px" id="popup-shield-hdr">Smart Popup Shield</span>
                <span id="sh-stat-popups-badge" style="font-size:10px;font-family:var(--mono);font-weight:700;color:#F5C518;background:var(--banana-soft);padding:1px 7px;border-radius:999px">0</span>
              </div>
              <button type="button" class="pill-btn" style="height:22px;padding:0 8px;font-size:10.5px;display:none" id="btn-popup-site-toggle" onclick="sendCmd({type:'toggle_popup_whitelist_current'})">Allow Site</button>
            </div>
            <div class="sub-metric" id="popup-shield-desc">Blocks click-hijacks & auto-popups while keeping Google/OAuth logins working</div>

            <div style="display:grid;grid-template-columns:repeat(3,1fr);gap:5px;margin-top:7px" id="popup-mode-grid">
              <button type="button" class="pill-btn" style="padding:0;font-size:11px" data-pmode="smart" onclick="sendCmd({type:'set_popup_block_mode', mode:'smart'})" id="pmode-btn-smart">Smart</button>
              <button type="button" class="pill-btn" style="padding:0;font-size:11px" data-pmode="strict" onclick="sendCmd({type:'set_popup_block_mode', mode:'strict'})" id="pmode-btn-strict">Strict</button>
              <button type="button" class="pill-btn" style="padding:0;font-size:11px" data-pmode="off" onclick="sendCmd({type:'set_popup_block_mode', mode:'off'})" id="pmode-btn-off">Off</button>
            </div>

            <div id="blocked-popups-wrap" style="display:none;margin-top:8px;padding-top:7px;border-top:1px solid #2F333D">
              <div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:4px">
                <span style="font-size:11px;color:var(--text-muted)" id="blocked-popups-lbl">Recently Blocked Popups</span>
                <button type="button" class="pill-btn" style="height:19px;padding:0 6px;font-size:9.5px" onclick="sendCmd({type:'clear_blocked_popups'})" id="btn-clear-popups">Clear</button>
              </div>
              <div class="log-list" id="blocked-popups-list" style="max-height:92px;font-family:var(--sans)"></div>
            </div>

            <div id="popup-allow-wrap" style="display:none;margin-top:7px;flex-wrap:wrap;gap:4px"></div>
          </div>

          <!-- MALWARE & WINDOWS DEFENDER SMARTSCREEN + MARK-OF-THE-WEB GUARD -->
          <div class="deck-card">
            <div style="display:flex;align-items:center;justify-content:space-between;gap:6px">
              <span style="font-weight:600;font-size:12.5px" id="smartscreen-hdr">Malware &amp; SmartScreen Guard</span>
              <button type="button" class="pill-btn active-green" style="height:23px;font-size:10.5px;padding:0 10px" id="btn-toggle-smartscreen" onclick="sendCmd({type:'toggle_smartscreen_guard'})">ENABLED</button>
            </div>
            <div class="sub-metric" id="smartscreen-desc" style="margin-top:4px;line-height:1.4">
              OS Evergreen WebView2 zero-day security + Windows SmartScreen &amp; Mark-of-the-Web (Zone.Identifier) scan on every downloaded file.
            </div>
          </div>

          <!-- 1-CLICK SECURE DNS (DoH + TLS 1.3 ECH) -->
          <div class="deck-card">
            <div style="display:flex;align-items:center;justify-content:space-between;gap:6px">
              <span style="font-weight:600;font-size:12.5px" data-i18n="dns_hdr">1-Click Secure DNS (DoH + ECH)</span>
              <button class="pill-btn" style="height:22px;padding:0 8px;font-size:10.5px" id="btn-verify-dns" onclick="verifyCurrentDns()">Verify</button>
            </div>
            <div class="sub-metric" data-i18n="dns_desc">Bypass ISP DNS blocks & encrypt SNI with 0 MB extra RAM</div>

            <div class="dns-grid" id="dns-provider-grid">
              <button type="button" class="dns-opt" data-dns="off" onclick="selectSecureDns('off')">
                <div class="dns-opt-title"><span data-i18n="dns_off_lbl">System DNS</span></div>
                <div class="dns-opt-sub" data-i18n="dns_off_sub">OS Default</div>
              </button>
              <button type="button" class="dns-opt" data-dns="cloudflare" onclick="selectSecureDns('cloudflare')">
                <div class="dns-opt-title"><span>Cloudflare</span><span style="color:var(--banana);font-family:var(--mono);font-size:10px">1.1.1.1</span></div>
                <div class="dns-opt-sub" data-i18n="dns_cf_sub">Fastest · Anti-Block</div>
              </button>
              <button type="button" class="dns-opt" data-dns="adguard" onclick="selectSecureDns('adguard')">
                <div class="dns-opt-title"><span>AdGuard</span><span style="color:var(--emerald);font-family:var(--mono);font-size:10px">DoH</span></div>
                <div class="dns-opt-sub" data-i18n="dns_ag_sub">Anti-Block + Ad DNS</div>
              </button>
              <button type="button" class="dns-opt" data-dns="google" onclick="selectSecureDns('google')">
                <div class="dns-opt-title"><span>Google</span><span style="color:var(--blue-focus);font-family:var(--mono);font-size:10px">8.8.8.8</span></div>
                <div class="dns-opt-sub" data-i18n="dns_gg_sub">Global Stable DoH</div>
              </button>
            </div>
            <div id="dns-test-status" style="font-size:11px;font-family:var(--mono);color:var(--text-muted);margin-top:7px;line-height:1.35"></div>
          </div>

          <div class="deck-card">
            <div style="display:flex;align-items:center;justify-content:space-between;margin-bottom:6px">
              <span style="font-size:11.5px;color:var(--text-muted)" data-i18n="recent_blocked_lbl">Recent Blocked Requests</span>
              <button class="pill-btn" style="height:22px;padding:0 8px;font-size:10.5px" id="btn-test-phishing" onclick="sendCmd({type:'navigate', url:'https://vietcombank-verify-login.com/login'})">Test Phishing</button>
            </div>
            <div class="log-list" id="shield-logs" style="max-height:105px">
              <div style="color:var(--text-dim)" id="shield-empty-msg">No ad or tracker requests blocked yet in this session.</div>
            </div>
          </div>
        </div>
      </div>

      <!-- PANE 5: PAGE DIGEST -->
      <div id="pane-digest" style="display:none">
        <div class="deck-stack">
          <div class="deck-card" id="digest-box">
            <h4 id="digest-title" style="color:var(--text-main);font-size:12.5px;line-height:1.45;margin-bottom:8px">Click "Extract Digest" while reading any article to summarize key points instantly (0 MB AI Extension).</h4>
            <div id="digest-bullets" style="font-size:12px;color:var(--text-main);line-height:1.55"></div>
            <div style="margin-top:10px">
              <button class="pill-btn cta-gold" onclick="sendCmd({type:'extract_digest'})" data-i18n="btn_run_digest">Extract Key Points</button>
            </div>
          </div>
        </div>
      </div>

      <!-- PANE 6: ABOUT & SILENT GITHUB OTA UPDATE -->
      <div id="pane-updates" style="display:none">
        <div class="deck-stack">
          <div class="deck-card">
            <h4 data-i18n="upd_current_lbl">Installed Version</h4>
            <div class="big-metric" id="upd-cur-ver">v0.8.0</div>
            <div class="sub-metric" id="upd-channel-lbl" data-i18n="upd_channel">Channel: GitHub Open-Source Releases (TLS 1.3)</div>
          </div>
          <div class="deck-card">
            <h4 data-i18n="upd_status_lbl">Update Status</h4>
            <div style="font-weight:600;font-size:12.5px;color:var(--text-main);margin-bottom:8px;line-height:1.4" id="upd-status-msg">Up to date.</div>
            <div style="display:flex;gap:6px;flex-wrap:wrap">
              <button class="pill-btn cta-gold" id="btn-ms-store" style="display:none" onclick="sendCmd({type:'open_ms_store_page'})">Microsoft Store</button>
              <button class="pill-btn cta-gold" id="btn-check-upd" onclick="sendCmd({type:'check_updates_now'})"><span data-i18n="btn_check_now">Check Updates</span></button>
              <button class="pill-btn update-ready-pill" id="btn-apply-upd" style="display:none" onclick="sendCmd({type:'apply_update'})"><span data-i18n="btn_install_restart">Install & Restart (1s)</span></button>
              <button class="pill-btn" onclick="sendCmd({type:'open_releases_page'})"><span data-i18n="btn_view_gh">GitHub</span></button>
              <button class="pill-btn" id="btn-pin-desktop" onclick="sendCmd({type:'create_desktop_shortcut'})"><span data-i18n="btn_pin_desktop">Desktop Icon</span></button>
              <button class="pill-btn active-green" id="btn-set-default-upd" onclick="sendCmd({type:'set_default_browser'})"><span data-i18n="btn_set_default_short">Set Default Browser</span></button>
              <button class="pill-btn" id="btn-auto-upd" onclick="sendCmd({type:'toggle_auto_update'})">Auto: ON</button>
            </div>
          </div>
        </div>
      </div>

      <!-- PANE 7: BOOKMARKS, FOLDERS & 1-CLICK BRAVE / CHROME / EDGE / HTML IMPORTER -->
      <div id="pane-bookmarks" style="display:none">
        <div class="deck-stack">
          <!-- Inline Bookmark & Folder Editor (Opened on ★ Ctrl+D, ✎ Edit, or 📁+ New Folder) -->
          <div class="bm-inline-editor" id="bm-inline-editor">
            <div style="display:flex;align-items:center;justify-content:space-between;gap:6px">
              <strong style="font-size:12px;color:var(--blue-focus)" id="bm-editor-hdr">Edit Bookmark & Folder</strong>
              <button type="button" class="c-act-btn" onclick="closeBmInlineEditor()">✕</button>
            </div>

            <!-- Sub-mode A: Bookmark Title / URL / Folder Picker -->
            <div id="bm-ed-bookmark-fields" style="display:none;flex-direction:column;gap:6px">
              <input id="bm-ed-title" type="text" class="editor-field" maxlength="90" placeholder="Bookmark title..." />
              <input id="bm-ed-url" type="text" class="editor-field" spellcheck="false" style="font-family:var(--mono);font-size:11px" placeholder="https://..." />
              <div style="font-size:11px;color:var(--text-muted)" id="bm-ed-folder-lbl">Choose folder (or type new folder path e.g. Work/Shop 1):</div>
              <div id="bm-ed-folder-picks" style="display:flex;flex-wrap:wrap;gap:4px;max-height:76px;overflow-y:auto"></div>
              <input id="bm-ed-folder" type="text" class="editor-field" maxlength="120" placeholder="Leave blank for Top Bar, or type folder name..." />
              <div style="display:flex;align-items:center;justify-content:space-between;gap:6px;margin-top:2px">
                <button type="button" class="pill-btn" style="height:25px;font-size:11px;color:#EF4444" onclick="removeEditingBookmark()" id="bm-ed-remove-btn">Remove</button>
                <div style="display:flex;gap:5px">
                  <button type="button" class="pill-btn" style="height:25px;font-size:11px" onclick="closeBmInlineEditor()" id="bm-ed-cancel-btn">Cancel</button>
                  <button type="button" class="pill-btn cta-gold" style="height:25px;font-size:11px" onclick="saveBmInlineEditor()" id="bm-ed-save-btn">Save</button>
                </div>
              </div>
            </div>

            <!-- Sub-mode B: Create / Subfolder / Rename Folder -->
            <div id="bm-ed-folder-only" style="display:none;flex-direction:column;gap:6px">
              <div style="font-size:11px;color:var(--text-muted)" id="bm-ed-folder-hint">Use "/" for nested subfolders (e.g. Sales/Shopee).</div>
              <input id="bm-ed-folder-name-inp" type="text" class="editor-field" maxlength="120" placeholder="Folder name (e.g. Tin tức, Bán hàng)..." />
              <div style="display:flex;justify-content:flex-end;gap:5px">
                <button type="button" class="pill-btn" style="height:25px;font-size:11px" onclick="closeBmInlineEditor()" id="bm-ed-fcancel">Cancel</button>
                <button type="button" class="pill-btn cta-gold" style="height:25px;font-size:11px" onclick="submitFolderModalAction()" id="bm-ed-fsave">Create Folder</button>
              </div>
            </div>

            <!-- Sub-mode C: Safe Delete Non-Empty Folder -->
            <div id="bm-ed-folder-delete" style="display:none;flex-direction:column;gap:7px">
              <div style="font-size:11.5px;color:var(--text-main);line-height:1.4" id="bm-ed-fdel-msg">Delete this folder?</div>
              <div style="display:flex;flex-wrap:wrap;gap:5px;justify-content:flex-end">
                <button type="button" class="pill-btn active-green" style="height:25px;font-size:10.5px" onclick="confirmDeleteFolder(false)" id="bm-ed-fdel-keep">Keep Bookmarks on Bar</button>
                <button type="button" class="pill-btn" style="height:25px;font-size:10.5px;color:#EF4444" onclick="confirmDeleteFolder(true)" id="bm-ed-fdel-wipe">Delete All</button>
              </div>
            </div>
          </div>

          <!-- Saved Bookmarks, Folders & Quick Add (At Top for Immediate Access!) -->
          <div class="deck-card">
            <div style="display:flex;align-items:center;justify-content:space-between;gap:5px;margin-bottom:7px;flex-wrap:wrap">
              <span style="font-weight:600;font-size:12px" id="bm-saved-count-hdr">Profile Bookmarks (0)</span>
              <div style="display:flex;gap:4px">
                <button type="button" class="pill-btn" style="height:23px;padding:0 8px;font-size:10.5px" onclick="window.__bananaOpenFolderModal('create', '')" id="btn-bm-new-folder">📁+ Folder</button>
                <button type="button" class="pill-btn cta-gold" style="height:23px;padding:0 9px;font-size:11px" onclick="sendCmd({type:'toggle_bookmark_current'})" id="btn-bm-save-cur">★ Bookmark Tab</button>
              </div>
            </div>
            <div style="display:grid;grid-template-columns:1fr 1fr;gap:5px;margin-bottom:6px">
              <button type="button" class="pill-btn active-gold" style="height:24px;font-size:11px;padding:0 6px" id="bm-scope-profile-btn" onclick="setBookmarkManagerScope('profile')">This Profile (0)</button>
              <button type="button" class="pill-btn" style="height:24px;font-size:11px;padding:0 6px" id="bm-scope-all-btn" onclick="setBookmarkManagerScope('all')">All Profiles (0)</button>
            </div>
            <div class="bm-folder-strip" id="bm-folder-strip" style="display:none"></div>
            <input id="bm-search-input" type="text" class="editor-field" style="height:27px;font-size:11.5px;margin-bottom:7px" placeholder="Filter bookmarks by title, URL, or folder..." oninput="renderBookmarksManagerList()" />
            <div class="log-list" id="bm-manager-list" style="max-height:185px;font-family:var(--sans)"></div>
          </div>

          <!-- Default Search Engine Selector -->
          <div class="deck-card">
            <h4 data-i18n="search_engine_hdr">Omnibox Search Engine</h4>
            <div style="display:grid;grid-template-columns:repeat(4,1fr);gap:5px;margin-top:6px" id="search-engine-grid">
              <button type="button" class="pill-btn" style="padding:0;font-size:11px" data-se="google" onclick="sendCmd({type:'set_search_engine', engine:'google'})">Google</button>
              <button type="button" class="pill-btn" style="padding:0;font-size:11px" data-se="brave" onclick="sendCmd({type:'set_search_engine', engine:'brave'})">Brave</button>
              <button type="button" class="pill-btn" style="padding:0;font-size:11px" data-se="duckduckgo" onclick="sendCmd({type:'set_search_engine', engine:'duckduckgo'})">DDG</button>
              <button type="button" class="pill-btn" style="padding:0;font-size:11px" data-se="bing" onclick="sendCmd({type:'set_search_engine', engine:'bing'})">Bing</button>
            </div>
          </div>

          <!-- 1-Click Migration from Brave / Chrome / Edge / HTML -->
          <div class="deck-card">
            <div style="display:flex;align-items:center;justify-content:space-between;gap:6px;margin-bottom:4px">
              <span style="font-weight:600;font-size:12.5px" data-i18n="bm_import_hdr">Import from Brave / Chrome / Edge</span>
              <div style="display:flex;gap:4px">
                <button class="pill-btn" style="height:22px;padding:0 7px;font-size:10.5px" id="btn-toggle-bm-compact" onclick="sendCmd({type:'toggle_compact_bookmarks_bar'})">Icons: OFF</button>
                <button class="pill-btn" style="height:22px;padding:0 8px;font-size:10.5px" id="btn-toggle-bm-bar" onclick="sendCmd({type:'toggle_bookmarks_bar'})">Bar: ON</button>
              </div>
            </div>
            <div class="sub-metric" style="margin-bottom:8px;line-height:1.38" data-i18n="bm_import_sub">
              1-click import of Bookmarks, Folders, Extra Profiles, Brave Shield custom rules, Search &amp; Secure DNS.
            </div>

            <div id="detected-browsers-list" style="display:flex;flex-direction:column;gap:6px;margin-bottom:8px"></div>

            <label style="display:flex;align-items:center;gap:7px;font-size:11.5px;color:var(--text-muted);cursor:pointer;margin-bottom:8px">
              <input type="checkbox" id="chk-import-profiles" checked style="accent-color:#8AB4F8" />
              <span data-i18n="bm_import_profiles_chk">Also import extra profiles as isolated Containers</span>
            </label>

            <div style="display:flex;gap:6px">
              <input id="import-custom-path" type="text" class="editor-field" style="flex:1;height:27px;font-size:11px;font-family:var(--mono)" placeholder="Or paste bookmarks.html / User Data path..." />
              <button class="pill-btn cta-gold" style="height:27px;padding:0 10px;font-size:11px" onclick="submitCustomBrowserImport()"><span data-i18n="btn_import_file">Import</span></button>
            </div>
            <div id="import-status-msg" style="font-size:11px;font-family:var(--mono);color:var(--emerald);margin-top:6px;line-height:1.35"></div>
          </div>
        </div>
      </div>

      <!-- PANE 8: ZERO-BLOAT FRECENCY BROWSING HISTORY (Ctrl+H / ⌘+Y) -->
      <div id="pane-history" style="display:none">
        <div class="deck-stack">
          <div class="deck-card">
            <div style="display:flex;align-items:center;justify-content:space-between;gap:6px;margin-bottom:7px">
              <span style="font-weight:600;font-size:12.5px" id="hist-count-hdr">Browsing History (0)</span>
              <span class="cmenu-badge green" id="hist-privacy-badge">0-Trace Private</span>
            </div>
            <div style="display:grid;grid-template-columns:1fr 1fr;gap:5px;margin-bottom:7px">
              <button type="button" class="pill-btn active-gold" style="height:24px;font-size:11px;padding:0 6px" id="hist-scope-profile-btn" onclick="setHistoryScope('profile')">This Profile</button>
              <button type="button" class="pill-btn" style="height:24px;font-size:11px;padding:0 6px" id="hist-scope-all-btn" onclick="setHistoryScope('all')">All Profiles</button>
            </div>
            <input id="history-search-input" type="text" class="editor-field" style="height:28px;font-size:11.5px;margin-bottom:7px" placeholder="Search visited pages by title or domain..." oninput="renderHistoryManagerList()" />
            <div style="display:flex;align-items:center;justify-content:space-between;gap:4px;margin-bottom:7px;flex-wrap:wrap">
              <span style="font-size:10.5px;color:var(--text-muted)" id="hist-clear-lbl">Clear:</span>
              <div style="display:flex;gap:4px;flex-wrap:wrap">
                <button type="button" class="pill-btn" style="height:21px;padding:0 7px;font-size:10px" onclick="sendCmd({type:'clear_history', scope:'hour'})" id="btn-hist-clr-1h">Last 1h</button>
                <button type="button" class="pill-btn" style="height:21px;padding:0 7px;font-size:10px" onclick="sendCmd({type:'clear_history', scope:'day'})" id="btn-hist-clr-24h">24h</button>
                <button type="button" class="pill-btn" style="height:21px;padding:0 7px;font-size:10px" onclick="sendCmd({type:'clear_history', scope:'profile'})" id="btn-hist-clr-prof">Profile</button>
                <button type="button" class="pill-btn" style="height:21px;padding:0 7px;font-size:10px;color:#EF4444" onclick="triggerClearAllHistoryConfirm(this)" id="btn-hist-clr-all">All</button>
              </div>
            </div>
            <div class="log-list" id="history-manager-list" style="max-height:calc(100vh - 295px);min-height:140px;font-family:var(--sans)"></div>
          </div>
        </div>
      </div>

      <!-- PANE 9: BAB AI AGENT (MCP) & PROFILE-SCOPED FIREWALL -->
      <div id="pane-mcp" style="display:none">
        <div class="deck-stack">
          <div class="deck-card">
            <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;margin-bottom:6px">
              <span style="font-weight:650;font-size:12.5px" id="mcp-status-hdr">🤖 Bab AI MCP Bridge</span>
              <button type="button" class="pill-btn" style="height:25px;font-size:11px;padding:0 12px" id="btn-toggle-mcp" onclick="sendCmd({type:'toggle_mcp_bridge'})">OFF</button>
            </div>
            <div class="sub-metric" id="mcp-status-sub" style="line-height:1.42">
              Native Rust stdio MCP server (~0 MB idle, 0 Node.js). Authenticated via 256-bit CSPRNG token &amp; HTTP 403 Anti-CSRF guard.
            </div>
            <div class="mini-stat-grid" style="margin-top:8px">
              <div class="mini-stat">
                <div class="mini-stat-lbl" id="mcp-lbl-port">Loopback Endpoint</div>
                <div class="mini-stat-val" style="font-size:12.5px;font-family:var(--mono)" id="mcp-val-port">OFF</div>
              </div>
              <div class="mini-stat">
                <div class="mini-stat-lbl" id="mcp-lbl-calls">AI Calls / Blocked</div>
                <div class="mini-stat-val" style="font-size:12.5px;font-family:var(--mono);color:var(--emerald)" id="mcp-val-calls">0 / 0</div>
              </div>
            </div>
          </div>

          <div class="deck-card">
            <div style="display:flex;align-items:center;justify-content:space-between;gap:6px;margin-bottom:5px">
              <span style="font-weight:650;font-size:12px" id="mcp-fw-hdr">🛡️ Profile AI Firewall</span>
              <button type="button" class="pill-btn cta-gold" style="height:22px;padding:0 9px;font-size:10.5px" id="btn-create-ai-prof" onclick="sendCmd({type:'create_ai_worker_profile'})">+ 🤖 AI Worker</button>
            </div>
            <div class="sub-metric" id="mcp-fw-desc" style="margin-bottom:8px;line-height:1.38">
              AI can ONLY view or control unlocked profiles below. Locked profiles (Personal, Banking, Private) are isolated in Rust.
            </div>
            <div id="mcp-profile-firewall-list" style="display:flex;flex-direction:column;gap:5px"></div>
          </div>

          <div class="deck-card">
            <div style="display:flex;align-items:center;justify-content:space-between;gap:6px;margin-bottom:6px">
              <span style="font-weight:650;font-size:12px" id="mcp-cfg-hdr">1-Click Connect (Claude / Cursor / Antigravity)</span>
            </div>
            <div style="display:flex;gap:5px;flex-wrap:wrap;margin-bottom:7px">
              <button type="button" class="pill-btn cta-gold" style="height:25px;font-size:11px;flex:1" id="btn-copy-mcp-json" onclick="copyMcpConfigSnippet('json')">📋 Copy MCP JSON</button>
              <button type="button" class="pill-btn active-green" style="height:25px;font-size:11px" id="btn-copy-mcp-cli" onclick="copyMcpConfigSnippet('cli')">📋 Claude CLI</button>
            </div>
            <pre id="mcp-json-preview" style="margin:0;padding:8px 9px;border-radius:8px;background:var(--chrome-omnibox);border:1px solid var(--chrome-border);font-family:var(--mono);font-size:10px;line-height:1.38;color:var(--text-muted);overflow-x:auto;user-select:text;white-space:pre"></pre>
          </div>
        </div>
      </div>
    </div>
  </div>

  <!-- ================= CLEAN MINIMALIST CHROME NEW TAB ================= -->
  <div class="canvas-stage visible" id="newtab-stage">
    <div class="hero-box">
      <div class="nt-brand">
        <div class="hero-logo">
          <svg width="24" height="24" viewBox="0 0 240 240" fill="none">
            <path d="M120 20L200 55V118C200 170 166 206 120 223C74 206 40 170 40 118V55L120 20Z" stroke="#F5C518" stroke-width="14"/>
            <path d="M88 156C126 164 161 131 159 83C144 112 118 131 82 131C72 131 67 147 88 156Z" fill="#F5C518"/>
          </svg>
        </div>
        <span class="nt-brand-title">Banana Browser</span>
      </div>

      <div style="position:relative;width:100%;max-width:600px">
        <div class="hero-search">
          <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="#9AA0A6" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <circle cx="11" cy="11" r="8"></circle>
            <line x1="21" y1="21" x2="16.65" y2="16.65"></line>
          </svg>
          <input id="hero-search-input" type="text" spellcheck="false" autocomplete="off" placeholder="Search Google or type a URL" />
          <button class="hero-enter-hint" onclick="submitHeroSearch()" id="hero-go-btn" title="Open (Enter)">
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
              <line x1="5" y1="12" x2="19" y2="12"></line>
              <polyline points="12 5 19 12 12 19"></polyline>
            </svg>
          </button>
        </div>
        <div class="omni-suggest-dropdown hero-omni-dropdown" id="hero-suggest-dropdown"></div>
      </div>

      <!-- Single Minimalist Interactive Status Pill Row -->
      <div class="nt-status-bar">
        <button class="nt-chip" onclick="sendCmd({type:'toggle_deck', tab:'containers'})">
          <span class="c-dot" id="hero-c-dot" style="background:#3B82F6"></span>
          <strong id="hero-c-name">Personal</strong>
        </button>
        <button class="nt-chip" onclick="sendCmd({type:'toggle_deck', tab:'shield'})">
          <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="#34D399" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>
          <strong id="tile-blocked">0</strong>
          <span data-i18n="chip_blocked">Blocked</span>
        </button>
        <button class="nt-chip" id="nt-dns-chip" onclick="sendCmd({type:'toggle_deck', tab:'shield'})">
          <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="2" y1="12" x2="22" y2="12"/><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/></svg>
          <span>DNS:</span>
          <strong id="nt-dns-label">System</strong>
        </button>
        <button class="nt-chip" onclick="sendCmd({type:'toggle_deck', tab:'ram'})">
          <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="#F5C518" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"/></svg>
          <strong id="tile-ram">-- MB</strong>
        </button>
        <button class="nt-chip" id="nt-import-chip" onclick="sendCmd({type:'toggle_deck', tab:'bookmarks'})">
          <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="#F5C518" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>
          <strong id="nt-bm-label">Import Brave</strong>
        </button>
        <button class="nt-chip" id="nt-default-chip" style="display:none" onclick="sendCmd({type:'set_default_browser'})">
          <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="#8AB4F8" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M22 11.08V12a10 10 0 1 1-5.93-9.14"/><polyline points="22 4 12 14.01 9 11.01"/></svg>
          <strong id="nt-default-label">Set Default</strong>
        </button>
      </div>

      <div class="speed-grid" id="speed-grid"></div>

      <div class="nt-customize-bar" id="nt-customize-bar">
        <button type="button" class="nt-mini-btn" id="btn-nt-add-shortcut" onclick="openShortcutModal(null)">
          <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="#F5C518" stroke-width="2.2" stroke-linecap="round"><line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/></svg>
          <span id="lbl-nt-add-shortcut">Add Shortcut</span>
        </button>
        <button type="button" class="nt-mini-btn" id="btn-nt-home-settings" onclick="openHomeConfigModal()">
          <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 20h9"/><path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z"/></svg>
          <span id="lbl-nt-home-settings">Customize Home</span>
        </button>
        <button type="button" class="nt-mini-btn" id="btn-nt-reset-shortcuts" style="display:none" onclick="sendCmd({type:'reset_speed_dial'})">
          <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/></svg>
          <span id="lbl-nt-reset-shortcuts">Reset Defaults</span>
        </button>
      </div>
    </div>
  </div>

  <!-- ================= HOMEPAGE SHORTCUT & CUSTOM HOME URL MODAL ================= -->
  <div class="hp-modal-backdrop" id="hp-modal-backdrop" onclick="if(event.target===this) closeHomepageModal()">
    <div class="hp-modal-card">
      <div style="display:flex;align-items:center;justify-content:space-between;gap:8px">
        <div style="display:flex;align-items:center;gap:7px;min-width:0">
          <span id="hp-modal-prof-dot" style="width:9px;height:9px;border-radius:50%;background:#3B82F6;flex-shrink:0"></span>
          <strong style="font-size:13.5px;color:var(--text-main);overflow:hidden;text-overflow:ellipsis;white-space:nowrap" id="hp-modal-title">Add Homepage Shortcut</strong>
        </div>
        <button type="button" class="chrome-icon-btn" style="width:24px;height:24px" onclick="closeHomepageModal()">✕</button>
      </div>

      <!-- Mode A: Add / Edit Speed Dial Shortcut -->
      <div id="hp-shortcut-form" style="display:flex;flex-direction:column;gap:8px">
        <div style="font-size:11.5px;color:var(--text-muted);line-height:1.35" id="hp-shortcut-sub">Saved independently for this isolated profile (0 MB extra RAM).</div>
        <input id="hp-inp-title" type="text" class="editor-field" maxlength="36" placeholder="Shortcut name (e.g. Shopee Seller, Facebook)..." />
        <input id="hp-inp-url" type="text" class="editor-field" spellcheck="false" style="font-family:var(--mono);font-size:11.5px" placeholder="Website URL (e.g. banhang.shopee.vn or https://...)" />
        <input id="hp-inp-tag" type="text" class="editor-field" maxlength="20" placeholder="Optional badge label (e.g. Main Shop, Daily)..." />

        <div id="hp-bm-quick-wrap" style="display:none;flex-direction:column;gap:4px">
          <span style="font-size:11px;color:var(--text-muted)" id="hp-bm-quick-lbl">Quick-pick from this profile's Bookmarks:</span>
          <div class="hp-bm-picks" id="hp-bm-picks"></div>
        </div>

        <div style="display:flex;justify-content:flex-end;gap:6px;margin-top:2px">
          <button type="button" class="pill-btn" onclick="closeHomepageModal()" id="hp-btn-cancel-1">Cancel</button>
          <button type="button" class="pill-btn cta-gold" onclick="submitShortcutModal()" id="hp-btn-save-1">Save Shortcut</button>
        </div>
      </div>

      <!-- Mode B: Home Button & Startup URL Settings -->
      <div id="hp-homeurl-form" style="display:none;flex-direction:column;gap:9px">
        <div style="font-size:11.5px;color:var(--text-muted);line-height:1.4" id="hp-homeurl-sub">Choose what opens when you click the Home button on the toolbar:</div>
        <div style="display:flex;gap:6px">
          <button type="button" class="pill-btn" style="flex:1" id="hp-mode-speeddial" onclick="selectHomeUrlMode('speeddial')">Banana Speed Dial</button>
          <button type="button" class="pill-btn" style="flex:1" id="hp-mode-custom" onclick="selectHomeUrlMode('custom')">Custom Website</button>
        </div>
        <div id="hp-custom-url-wrap" style="display:none;flex-direction:column;gap:7px">
          <input id="hp-custom-home-inp" type="text" class="editor-field" spellcheck="false" style="font-family:var(--mono);font-size:11.5px" placeholder="https://www.google.com or https://banhang.shopee.vn" />
          <label style="display:flex;align-items:center;gap:7px;font-size:11.5px;color:var(--text-main);cursor:pointer">
            <input type="checkbox" id="hp-open-startup-chk" />
            <span id="hp-open-startup-lbl">Also open this page automatically on browser startup</span>
          </label>
        </div>
        <div style="display:flex;align-items:center;justify-content:space-between;gap:6px;margin-top:4px">
          <button type="button" class="pill-btn" onclick="sendCmd({type:'reset_speed_dial'}); closeHomepageModal()" id="hp-btn-reset-cards">↺ Reset Tiles</button>
          <div style="display:flex;gap:6px">
            <button type="button" class="pill-btn" onclick="closeHomepageModal()" id="hp-btn-cancel-2">Cancel</button>
            <button type="button" class="pill-btn cta-gold" onclick="submitHomeConfigModal()" id="hp-btn-save-2">Save</button>
          </div>
        </div>
      </div>
    </div>
  </div>

  <!-- ================= HIBERNATED TAB STAGE (0 MB RENDERER) ================= -->
  <div class="canvas-stage" id="hibernated-stage">
    <div class="sleep-card">
      <div style="display:inline-flex;width:48px;height:48px;border-radius:50%;background:#1E1F23;align-items:center;justify-content:center;color:var(--blue-focus);margin-bottom:14px">
        <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round">
          <path d="M12 3a6 6 0 0 0 9 9 9 9 0 1 1-9-9Z"></path>
        </svg>
      </div>
      <h2 style="margin:0 0 8px;font-size:18px;font-weight:600;color:var(--text-main)" id="sleep-title">Tab Sleeping (0 MB Renderer RAM)</h2>
      <p style="color:var(--text-muted);font-size:12.5px;line-height:1.5;word-break:break-all" id="sleep-url"></p>
      <p style="color:var(--emerald);font-size:12px;margin-bottom:18px" id="sleep-desc">100% of this tab's V8/Blink memory has been returned to Windows while keeping your Container login session intact.</p>
      <button class="wake-btn" id="sleep-wake-btn" onclick="sendCmd({type:'wake_active_tab'})">Wake Tab</button>
    </div>
  </div>

  <div class="toast-bar" id="toast-bar"></div>

<script>
  let currentLang = 'en';
  let currentThemePref = 'dark';
  let currentDeckTab = 'menu';
  let fromMenu = false;
  let lastState = null;
  let undoTimer = null;
  let undoRemaining = 0;
  let prevActiveDlCount = 0;
  let dlCompleteFlashTimer = null;
  let dlCompleteFlashing = false;

  const DL_TRAY_SVG = '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"></path><polyline points="7 10 12 15 17 10"></polyline><line x1="12" y1="15" x2="12" y2="3"></line></svg>';
  const DL_CHECK_SVG = '<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"></polyline></svg>';

  const osLightMedia = window.matchMedia ? window.matchMedia('(prefers-color-scheme: light)') : null;
  function applyThemeVisuals(pref) {
    currentThemePref = ['light', 'system', 'dark'].includes(pref) ? pref : 'dark';
    const isLight = currentThemePref === 'light' || (currentThemePref === 'system' && osLightMedia && osLightMedia.matches);
    document.body.classList.toggle('theme-light', !!isLight);
    const bDark = document.getElementById('seg-theme-dark');
    const bLight = document.getElementById('seg-theme-light');
    const bSys = document.getElementById('seg-theme-system');
    if (bDark) bDark.classList.toggle('active', currentThemePref === 'dark');
    if (bLight) bLight.classList.toggle('active', currentThemePref === 'light');
    if (bSys) bSys.classList.toggle('active', currentThemePref === 'system');
  }
  if (osLightMedia && osLightMedia.addEventListener) {
    osLightMedia.addEventListener('change', () => {
      if (currentThemePref === 'system') applyThemeVisuals('system');
    });
  }
  function setThemeExplicit(nextTheme) {
    applyThemeVisuals(nextTheme);
    sendCmd({ type: 'set_theme', theme: nextTheme });
  }

  const SVG_ICONS = {
    banana: '<svg width="14" height="14" viewBox="0 0 240 240" fill="none"><path d="M120 20L200 55V118C200 170 166 206 120 223C74 206 40 170 40 118V55L120 20Z" stroke="#F5C518" stroke-width="18"/><path d="M88 156C126 164 161 131 159 83C144 112 118 131 82 131C72 131 67 147 88 156Z" fill="#F5C518"/></svg>',
    play: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#F87171" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="5" width="20" height="14" rx="4"/><polygon points="10 9 15 12 10 15 10 9" fill="#F87171" stroke="none"/></svg>',
    music: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#38BDF8" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/></svg>',
    code: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#E3E3E3" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="16 18 22 12 16 6"/><polyline points="8 6 2 12 8 18"/></svg>',
    globe: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#93C5FD" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><line x1="2" y1="12" x2="22" y2="12"/><path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z"/></svg>',
    store: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#34D399" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M6 2 3 6v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2V6l-3-4Z"/><line x1="3" y1="6" x2="21" y2="6"/><path d="M16 10a4 4 0 0 1-8 0"/></svg>',
    book: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#C084FC" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M4 19.5v-15A2.5 2.5 0 0 1 6.5 2H20v20H6.5a2.5 2.5 0 0 1 0-5H20"/></svg>',
    chat: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#60A5FA" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/></svg>',
    shield: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#34D399" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>',
    search: '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="#FBBF24" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><line x1="21" y1="21" x2="16.65" y2="16.65"/></svg>',
    incognito: '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M2 12h20"/><path d="M5 12 7 5h10l2 7"/><circle cx="7.5" cy="16.5" r="2.5"/><circle cx="16.5" cy="16.5" r="2.5"/><path d="M10 16.5h4"/></svg>'
  };

  function fallbackSvgForUrl(url, containerId) {
    const u = (url || '').toLowerCase();
    if (!u || u.startsWith('banana://')) return SVG_ICONS.banana;
    if (u.includes('youtube.com')) return SVG_ICONS.play;
    if (u.includes('tiktok.com')) return SVG_ICONS.music;
    if (u.includes('github.com')) return SVG_ICONS.code;
    if (u.includes('rust-lang.org') || u.includes('wikipedia.org')) return SVG_ICONS.book;
    if (u.includes('shop') || u.includes('seller') || containerId === 'shop1' || containerId === 'shop2') return SVG_ICONS.store;
    if (u.includes('zalo') || u.includes('chat')) return SVG_ICONS.chat;
    return SVG_ICONS.globe;
  }

  const SPEED_CARDS = {
    en: [
      { url: 'https://www.youtube.com', svg: 'play', tag: '4K60 · 0 Ads', name: 'YouTube', host: 'youtube.com' },
      { url: 'https://www.tiktok.com', svg: 'music', tag: '1-Click MP4', name: 'TikTok Feed', host: 'tiktok.com' },
      { url: 'https://github.com/duongbirken2510/Banana-Browser', svg: 'code', tag: 'MIT Repo', name: 'Banana GitHub', host: 'github.com' },
      { url: 'https://en.wikipedia.org/wiki/Rust_(programming_language)', svg: 'book', tag: 'Alt+A EN↔VI', name: 'Wikipedia', host: 'en.wikipedia.org' },
      { url: 'https://news.ycombinator.com', svg: 'globe', tag: 'Tech News', name: 'Hacker News', host: 'news.ycombinator.com' },
      { url: 'https://medium.com', svg: 'book', tag: 'DoH Ready', name: 'Medium', host: 'medium.com' },
      { url: 'https://www.google.com', svg: 'search', tag: 'Default Search', name: 'Google Search', host: 'google.com' },
      { url: 'https://vietcombank-verify-login.com/auth', svg: 'shield', tag: 'Anti-Scam', name: 'Phishing Guard', host: 'Offline <0.01ms' }
    ],
    vi: [
      { url: 'https://www.youtube.com', svg: 'play', tag: '4K60 · 0 Ads', name: 'YouTube', host: 'youtube.com' },
      { url: 'https://www.tiktok.com', svg: 'music', tag: 'Tự bắt MP4', name: 'TikTok Web', host: 'tiktok.com' },
      { url: 'https://vnexpress.net', svg: 'globe', tag: 'Chặn QC', name: 'VnExpress', host: 'vnexpress.net' },
      { url: 'https://chat.zalo.me', svg: 'chat', tag: 'Đa Tài Khoản', name: 'Zalo Web', host: 'chat.zalo.me' },
      { url: 'https://banhang.shopee.vn', svg: 'store', tag: 'Multi-Shop', name: 'Shopee Seller', host: 'banhang.shopee.vn' },
      { url: 'https://medium.com', svg: 'book', tag: '1-Click DoH', name: 'Medium', host: 'medium.com' },
      { url: 'https://github.com/duongbirken2510/Banana-Browser', svg: 'code', tag: 'Mã Nguồn Mở', name: 'Banana GitHub', host: 'github.com' },
      { url: 'https://vietcombank-verify-login.com/xac-minh', svg: 'shield', tag: 'Chống Lừa Đảo', name: 'Test Phishing', host: 'Chặn <0.01ms' }
    ]
  };

  const I18N = {
    en: {
      url_ph: 'Search Google or type a URL',
      menu_title: 'Banana Browser',
      menu_new_tab: 'New Tab',
      menu_private_tab: 'New Private Tab',
      badge_ephemeral: '0 Trace',
      menu_translate: 'Translate Page',
      menu_devtools: 'Developer Tools (Inspect)',
      menu_home: 'Speed Dial Home',
      menu_theme: 'Appearance',
      menu_lang: 'UI Language',
      deck_tabs: 'Open Tabs Search',
      deck_containers: 'Profiles & Proxy',
      deck_mcp: 'Bab AI Agent (MCP)',
      deck_bookmarks: 'Bookmarks & Folders',
      deck_history: 'Browsing History',
      deck_media: 'Downloads & History',
      deck_ram: 'Memory Saver',
      deck_shield: 'Privacy Shield & DNS',
      deck_digest: 'Instant Page Digest',
      deck_updates: 'About Banana Browser',
      menu_set_default: 'Set as Default Browser',
      btn_set_default_short: 'Set Default Browser',
      bm_import_hdr: '1-Click Import (Brave / Chrome / Edge)',
      bm_import_sub: 'Imports Bookmarks, Folders, Extra Profiles, Brave Shield rules, Search & DoH. OS-encrypted passwords stay locked in Windows DPAPI / Keychain.',
      bm_import_profiles_chk: 'Also create isolated Containers for extra profiles',
      btn_import_file: 'Import',
      search_engine_hdr: 'Default Omnibox Search Engine',
      ram_actual: 'Physical Browser RAM',
      ram_actions: 'Instant Memory Reclamation',
      btn_trim: 'Trim WorkingSet',
      btn_hib_bg: 'Sleep BG Tabs',
      gaming_cap: 'Hard Gaming RAM Cap',
      cap_hint: 'Auto-hibernates background tabs above limit',
      shield_status: 'Banana Ad & Phishing Shield',
      stat_ads: 'Ads Blocked',
      stat_trackers: 'Trackers Cut',
      stat_params: 'URLs Cleaned',
      stat_phish: 'Phishing Blocked',
      dns_hdr: '1-Click Secure DNS (DoH + ECH)',
      dns_desc: 'Bypass ISP DNS blocks & encrypt SNI with 0 MB extra RAM',
      dns_off_lbl: 'System DNS',
      dns_off_sub: 'OS Default',
      dns_cf_sub: 'Fastest · Anti-Block',
      dns_ag_sub: 'Anti-Block + Ad DNS',
      dns_gg_sub: 'Global Stable DoH',
      recent_blocked_lbl: 'Recent Blocked Requests',
      chip_blocked: 'Blocked',
      btn_run_digest: 'Extract Key Points',
      undo_prefix: 'Reopen closed tab',
      upd_current_lbl: 'Installed Version',
      upd_channel: 'Channel: GitHub Open-Source Releases (TLS 1.3)',
      upd_status_lbl: 'Update Status',
      btn_check_now: 'Check Updates',
      btn_install_restart: 'Install & Restart (1s)',
      btn_view_gh: 'GitHub',
      btn_pin_desktop: 'Desktop Icon',
      media_detected_hdr: 'Detected Video / Audio',
      dl_folder_hdr: 'Download Location',
      btn_browse_dl: 'Browse...',
      btn_reset_dl: 'Default',
      dl_queue_hdr: 'Download History',
      btn_clear_dl: 'Clear History',
      btn_open_dl: 'Folder',
      sleep_desc: "100% of this tab's V8/Blink memory has been returned to Windows while keeping your Container login session intact.",
      sleep_wake: 'Wake Tab',
      shield_empty: 'No ad or tracker requests blocked yet in this session.',
      digest_hint: 'Open any article and click "Extract Key Points" to summarize instantly (0 MB AI Extension).'
    },
    vi: {
      url_ph: 'Tìm kiếm trên Google hoặc nhập địa chỉ web',
      menu_title: 'Banana Browser',
      menu_new_tab: 'Tab mới',
      menu_private_tab: 'Tab ẩn danh mới',
      badge_ephemeral: '0 Dấu vết',
      menu_translate: 'Dịch toàn trang',
      menu_devtools: 'Công cụ Nhà phát triển (Inspect)',
      menu_home: 'Trang chủ Speed Dial',
      menu_theme: 'Giao diện Sáng / Tối',
      menu_lang: 'Ngôn ngữ giao diện',
      deck_tabs: 'Tất Cả Tab Đang Mở',
      deck_containers: 'Hồ Sơ & Proxy',
      deck_mcp: 'Cổng Bab AI (MCP)',
      deck_bookmarks: 'Dấu Trang & Thư Mục',
      deck_history: 'Lịch Sử Duyệt Web',
      deck_media: 'Tải Về & Lịch Sử',
      deck_ram: 'Tiết Kiệm Bộ Nhớ',
      deck_shield: 'Khiên Bảo Mật & DNS',
      deck_digest: 'Tóm Tắt Ý Chính Trang',
      deck_updates: 'Thông Tin & Cập Nhật',
      menu_set_default: 'Đặt làm trình duyệt mặc định',
      btn_set_default_short: 'Đặt Làm Mặc Định',
      bm_import_hdr: 'Nhập 1-Chạm Từ Brave / Chrome / Edge',
      bm_import_sub: 'Tự động nhập Dấu trang, Thư mục, Hồ sơ phụ, Luật chặn quảng cáo Brave, Tìm kiếm & DoH. Mật khẩu mã hóa phần cứng vẫn khóa an toàn trong Windows DPAPI / Keychain.',
      bm_import_profiles_chk: 'Tạo luôn Hồ sơ cô lập cho các Profile phụ',
      btn_import_file: 'Nhập',
      search_engine_hdr: 'Công Cụ Tìm Kiếm Mặc Định',
      ram_actual: 'RAM Vật Lý Đang Dùng',
      ram_actions: 'Giải Phóng RAM Tức Thì',
      btn_trim: 'Dọn WorkingSet',
      btn_hib_bg: 'Ngủ Đông Tab Nền',
      gaming_cap: 'Khóa Trần RAM Gaming',
      cap_hint: 'Tự ngủ đông tab nền cũ khi vượt ngưỡng',
      shield_status: 'Khiên Chặn Quảng Cáo & Lừa Đảo',
      stat_ads: 'Quảng cáo chặn',
      stat_trackers: 'Tracker đã cắt',
      stat_params: 'Link làm sạch',
      stat_phish: 'Web lừa đảo chặn',
      dns_hdr: '1-Click Secure DNS (DoH + ECH)',
      dns_desc: 'Vượt chặn web nhà mạng & mã hóa DNS/ECH tốn 0 MB RAM',
      dns_off_lbl: 'DNS Hệ thống',
      dns_off_sub: 'Mặc định máy',
      dns_cf_sub: 'Nhanh nhất · Vượt chặn',
      dns_ag_sub: 'Vượt chặn + Lọc QC',
      dns_gg_sub: 'Ổn định toàn cầu',
      recent_blocked_lbl: 'Yêu cầu bị chặn gần đây',
      chip_blocked: 'Đã chặn',
      btn_run_digest: 'Rút Trích Ý Chính',
      undo_prefix: 'Mở lại tab vừa đóng',
      upd_current_lbl: 'Phiên Bản Đang Chạy',
      upd_channel: 'Kênh: GitHub Open-Source Releases (TLS 1.3)',
      upd_status_lbl: 'Trạng Thái Cập Nhật',
      btn_check_now: 'Kiểm Tra Bản Mới',
      btn_install_restart: 'Cập Nhật & Mở Lại (1s)',
      btn_view_gh: 'GitHub',
      btn_pin_desktop: 'Tạo Icon Desktop',
      media_detected_hdr: 'Video / Nhạc Phát Hiện',
      dl_folder_hdr: 'Thư Mục Lưu Mặc Định',
      btn_browse_dl: 'Chọn...',
      btn_reset_dl: 'Mặc định',
      dl_queue_hdr: 'Lịch Sử Tải Về',
      btn_clear_dl: 'Xóa lịch sử',
      btn_open_dl: 'Thư mục',
      sleep_desc: 'Toàn bộ bộ nhớ V8/Blink của tab này đã được trả lại 100% cho Windows nhưng phiên đăng nhập Hồ sơ vẫn giữ nguyên.',
      sleep_wake: 'Đánh Thức Tab',
      shield_empty: 'Chưa có quảng cáo/tracker nào bị chặn trong phiên này.',
      digest_hint: 'Mở bài báo bất kỳ và bấm "Rút Trích Ý Chính" để tóm tắt tức thì (0 MB AI Extension).'
    }
  };

  function getPaneTitle(tab) {
    const dict = I18N[currentLang] || I18N.en;
    switch (tab) {
      case 'tabs': return dict.deck_tabs;
      case 'containers': return dict.deck_containers;
      case 'mcp': return dict.deck_mcp;
      case 'bookmarks': return dict.deck_bookmarks;
      case 'history': return dict.deck_history;
      case 'media': return dict.deck_media;
      case 'ram': return dict.deck_ram;
      case 'shield': return dict.deck_shield;
      case 'digest': return dict.deck_digest;
      case 'updates': return dict.deck_updates;
      default: return dict.menu_title;
    }
  }

  function openSubPane(tab) {
    fromMenu = true;
    sendCmd({ type: 'toggle_deck', tab });
  }

  let lastSpeedGridSig = '';
  let editingShortcutId = null;
  let selectedHomeMode = 'speeddial';

  function speakerSvgIcon(muted, size) {
    const s = size || 11;
    if (muted) {
      return `<svg width="${s}" height="${s}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><line x1="23" y1="9" x2="17" y2="15"/><line x1="17" y1="9" x2="23" y2="15"/></svg>`;
    }
    return `<svg width="${s}" height="${s}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/><path d="M19.07 4.93a10 10 0 0 1 0 14.14"/></svg>`;
  }

  function pinSvgIcon(size) {
    const s = size || 11;
    return `<svg width="${s}" height="${s}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="12" y1="17" x2="12" y2="22"/><path d="M5 17h14v-1.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V6h1a2 2 0 0 0 0-4H8a2 2 0 0 0 0 4h1v4.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24Z"/></svg>`;
  }

  function getActiveHomepageCards() {
    if (lastState && Array.isArray(lastState.speed_dial_items) && lastState.speed_dial_items.length > 0) {
      return lastState.speed_dial_items.map(it => ({
        id: it.id,
        url: it.url,
        svg: it.svg || 'globe',
        tag: it.tag || '',
        name: it.title || it.host || it.url,
        host: it.host || it.url
      }));
    }
    if (lastState && lastState.speed_dial_customized && Array.isArray(lastState.speed_dial_items)) {
      return [];
    }
    const isMsix = !!(lastState && lastState.is_msix_store);
    const rawList = SPEED_CARDS[currentLang] || SPEED_CARDS.en;
    return rawList.map((item, idx) => {
      if (isMsix && idx === 1) {
        return currentLang === 'vi'
          ? { id: idx + 1, url: 'https://learn.microsoft.com', svg: 'book', tag: 'Tài Liệu Kỹ Thuật', name: 'Microsoft Learn', host: 'learn.microsoft.com' }
          : { id: idx + 1, url: 'https://learn.microsoft.com', svg: 'book', tag: 'Docs & Reference', name: 'Microsoft Learn', host: 'learn.microsoft.com' };
      }
      return { id: idx + 1, ...item };
    });
  }

  function renderSpeedCards(forceRebuild) {
    const grid = document.getElementById('speed-grid');
    if (!grid) return;
    const isEn = currentLang === 'en';
    const list = getActiveHomepageCards();
    const activeBmCid = (lastState && lastState.active_bookmark_container_id) || 'personal';
    const isCustomized = !!(lastState && lastState.speed_dial_customized);
    const customHome = (lastState && lastState.custom_home_url) || '';

    const addLbl = document.getElementById('lbl-nt-add-shortcut');
    if (addLbl) addLbl.textContent = isEn ? 'Add Shortcut' : 'Thêm lối tắt';
    const addBtn = document.getElementById('btn-nt-add-shortcut');
    if (addBtn) addBtn.style.display = list.length < 16 ? 'inline-flex' : 'none';

    const homeSetLbl = document.getElementById('lbl-nt-home-settings');
    if (homeSetLbl) {
      homeSetLbl.textContent = customHome
        ? (isEn ? 'Home: Custom URL' : 'Home: Link riêng')
        : (isEn ? 'Customize Home' : 'Cài đặt Trang chủ');
    }
    const resetBtn = document.getElementById('btn-nt-reset-shortcuts');
    const resetLbl = document.getElementById('lbl-nt-reset-shortcuts');
    if (resetBtn) resetBtn.style.display = isCustomized ? 'inline-flex' : 'none';
    if (resetLbl) resetLbl.textContent = isEn ? 'Reset Defaults' : 'Khôi phục mặc định';

    const sig = JSON.stringify([currentLang, activeBmCid, isCustomized, list]);
    if (!forceRebuild && sig === lastSpeedGridSig) return;
    lastSpeedGridSig = sig;

    grid.innerHTML = '';
    list.forEach((item, idx) => {
      const card = document.createElement('div');
      card.className = 'speed-card';
      card.onclick = () => openQuick(item.url);

      const top = document.createElement('div');
      top.className = 'speed-top';

      const iconWrap = document.createElement('span');
      iconWrap.className = 'speed-icon';
      const fbSvg = SVG_ICONS[item.svg] || fallbackSvgForUrl(item.url, activeBmCid);
      let attachedFav = false;
      try {
        const u = new URL(item.url);
        if ((u.protocol === 'http:' || u.protocol === 'https:') && u.hostname && u.hostname.includes('.') && !u.hostname.includes('vietcombank-verify')) {
          const img = document.createElement('img');
          img.src = `https://www.google.com/s2/favicons?domain=${encodeURIComponent(u.hostname)}&sz=64`;
          img.alt = '';
          img.decoding = 'async';
          img.onerror = () => { iconWrap.innerHTML = fbSvg; };
          iconWrap.appendChild(img);
          attachedFav = true;
        }
      } catch (_) {}
      if (!attachedFav) iconWrap.innerHTML = fbSvg;
      top.appendChild(iconWrap);

      if (item.tag) {
        const tagSpan = document.createElement('span');
        tagSpan.className = 'speed-tag';
        tagSpan.textContent = item.tag;
        top.appendChild(tagSpan);
      }

      const actions = document.createElement('div');
      actions.className = 'speed-actions';

      if (idx > 0) {
        const mvL = document.createElement('button');
        mvL.type = 'button';
        mvL.className = 'speed-act-btn';
        mvL.title = isEn ? 'Move left' : 'Chuyển sang trái';
        mvL.textContent = '‹';
        mvL.onclick = (ev) => {
          ev.stopPropagation();
          sendCmd({ type: 'move_speed_dial', id: item.id, delta: -1 });
        };
        actions.appendChild(mvL);
      }
      if (idx < list.length - 1) {
        const mvR = document.createElement('button');
        mvR.type = 'button';
        mvR.className = 'speed-act-btn';
        mvR.title = isEn ? 'Move right' : 'Chuyển sang phải';
        mvR.textContent = '›';
        mvR.onclick = (ev) => {
          ev.stopPropagation();
          sendCmd({ type: 'move_speed_dial', id: item.id, delta: 1 });
        };
        actions.appendChild(mvR);
      }

      const editBtn = document.createElement('button');
      editBtn.type = 'button';
      editBtn.className = 'speed-act-btn';
      editBtn.title = isEn ? 'Edit shortcut' : 'Sửa ô lối tắt';
      editBtn.textContent = '✎';
      editBtn.onclick = (ev) => {
        ev.stopPropagation();
        openShortcutModal(item);
      };
      actions.appendChild(editBtn);

      const delBtn = document.createElement('button');
      delBtn.type = 'button';
      delBtn.className = 'speed-act-btn del';
      delBtn.title = isEn ? 'Remove from Homepage' : 'Xóa khỏi Trang chủ';
      delBtn.textContent = '✕';
      delBtn.onclick = (ev) => {
        ev.stopPropagation();
        sendCmd({ type: 'remove_speed_dial', id: item.id });
      };
      actions.appendChild(delBtn);

      top.appendChild(actions);
      card.appendChild(top);

      const nameDiv = document.createElement('div');
      nameDiv.className = 'speed-name';
      nameDiv.textContent = item.name;
      card.appendChild(nameDiv);

      const urlDiv = document.createElement('div');
      urlDiv.className = 'speed-url';
      urlDiv.textContent = item.host;
      card.appendChild(urlDiv);

      grid.appendChild(card);
    });

    if (list.length < 16 && (list.length === 0 || list.length % 4 !== 0)) {
      const addCard = document.createElement('div');
      addCard.className = 'speed-card speed-add-card';
      addCard.onclick = () => openShortcutModal(null);
      addCard.innerHTML = `
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/></svg>
        <span style="font-size:12px;font-weight:600">${isEn ? 'Add Shortcut' : 'Thêm lối tắt'}</span>
      `;
      grid.appendChild(addCard);
    }
  }

  function currentHomepageProfileMeta() {
    const isEn = currentLang === 'en';
    if (!lastState || !lastState.containers) {
      return { name: isEn ? 'Personal' : 'Cá nhân', color: '#3B82F6', cid: 'personal' };
    }
    const cid = lastState.active_bookmark_container_id || 'personal';
    const c = lastState.containers.find(x => x.id === cid) || lastState.containers[0];
    return {
      name: isEn ? c.name_en : c.name_vi,
      color: c.color || '#3B82F6',
      cid
    };
  }

  function openShortcutModal(item) {
    const isEn = currentLang === 'en';
    const prof = currentHomepageProfileMeta();
    editingShortcutId = item ? item.id : null;

    document.getElementById('hp-modal-prof-dot').style.background = prof.color;
    document.getElementById('hp-modal-title').textContent = item
      ? (isEn ? `Edit Shortcut · ${prof.name}` : `Sửa Lối Tắt · Hồ sơ ${prof.name}`)
      : (isEn ? `Add Shortcut · ${prof.name}` : `Thêm Lối Tắt · Hồ sơ ${prof.name}`);
    document.getElementById('hp-shortcut-sub').textContent = isEn
      ? `Customized independently for profile "${prof.name}" (0 MB extra RAM).`
      : `Lưu riêng biệt cho Hồ sơ "${prof.name}" (tốn 0 MB RAM phụ).`;

    document.getElementById('hp-shortcut-form').style.display = 'flex';
    document.getElementById('hp-homeurl-form').style.display = 'none';

    const tInp = document.getElementById('hp-inp-title');
    const uInp = document.getElementById('hp-inp-url');
    const gInp = document.getElementById('hp-inp-tag');
    tInp.placeholder = isEn ? 'Name (e.g. Shopee Seller, TikTok Shop)...' : 'Tên hiển thị (VD: Shopee Seller, KiotViet)...';
    uInp.placeholder = isEn ? 'Website URL (e.g. banhang.shopee.vn)...' : 'Địa chỉ web (VD: banhang.shopee.vn)...';
    gInp.placeholder = isEn ? 'Optional note badge (e.g. Main Shop)...' : 'Nhãn ghi chú tùy chọn (VD: Shop Chính)...';

    tInp.value = item ? (item.name || '') : '';
    uInp.value = item ? (item.url || '') : '';
    gInp.value = item ? (item.tag || '') : '';

    document.getElementById('hp-btn-cancel-1').textContent = isEn ? 'Cancel' : 'Hủy';
    document.getElementById('hp-btn-save-1').textContent = item
      ? (isEn ? 'Save Changes' : 'Lưu thay đổi')
      : (isEn ? 'Add to Homepage' : 'Thêm vào Trang chủ');

    // Populate 1-click quick-picks from this profile's Bookmarks!
    const bmWrap = document.getElementById('hp-bm-quick-wrap');
    const bmPicks = document.getElementById('hp-bm-picks');
    const bmLbl = document.getElementById('hp-bm-quick-lbl');
    if (bmLbl) {
      bmLbl.textContent = isEn
        ? `Or 1-click pick from ${prof.name} Bookmarks:`
        : `Hoặc chọn nhanh 1-chạm từ Dấu trang ${prof.name}:`;
    }
    const existingUrls = new Set(getActiveHomepageCards().map(c => (c.url || '').replace(/\/$/, '').toLowerCase()));
    const profBms = ((lastState && lastState.bookmarks) || []).filter(b => {
      const bCid = b.container_id || 'personal';
      const norm = (b.url || '').replace(/\/$/, '').toLowerCase();
      return bCid === prof.cid && (!!item || !existingUrls.has(norm));
    });

    if (profBms.length > 0 && bmWrap && bmPicks) {
      bmWrap.style.display = 'flex';
      bmPicks.innerHTML = '';
      profBms.slice(0, 16).forEach(b => {
        const chip = document.createElement('button');
        chip.type = 'button';
        chip.className = 'hp-bm-chip';
        chip.title = `${b.title}\n${b.url}`;
        chip.textContent = `★ ${b.title || b.url}`;
        chip.onclick = () => {
          tInp.value = (b.title || '').slice(0, 36);
          uInp.value = b.url || '';
          if (!gInp.value && b.folder) gInp.value = b.folder.split('/').pop().slice(0, 20);
        };
        bmPicks.appendChild(chip);
      });
    } else if (bmWrap) {
      bmWrap.style.display = 'none';
    }

    document.getElementById('hp-modal-backdrop').classList.add('open');
    setTimeout(() => { (item ? tInp : uInp).focus(); }, 25);
  }

  function submitShortcutModal() {
    const title = (document.getElementById('hp-inp-title').value || '').trim();
    const url = (document.getElementById('hp-inp-url').value || '').trim();
    const tag = (document.getElementById('hp-inp-tag').value || '').trim();
    if (!url) {
      document.getElementById('hp-inp-url').focus();
      return;
    }
    sendCmd({
      type: 'upsert_speed_dial',
      id: editingShortcutId,
      title,
      url,
      tag
    });
    closeHomepageModal();
  }

  function selectHomeUrlMode(mode) {
    selectedHomeMode = mode === 'custom' ? 'custom' : 'speeddial';
    document.getElementById('hp-mode-speeddial').classList.toggle('active-gold', selectedHomeMode === 'speeddial');
    document.getElementById('hp-mode-custom').classList.toggle('active-gold', selectedHomeMode === 'custom');
    document.getElementById('hp-custom-url-wrap').style.display = selectedHomeMode === 'custom' ? 'flex' : 'none';
    if (selectedHomeMode === 'custom') {
      setTimeout(() => document.getElementById('hp-custom-home-inp').focus(), 20);
    }
  }

  function openHomeConfigModal() {
    const isEn = currentLang === 'en';
    const prof = currentHomepageProfileMeta();
    const curCustom = (lastState && lastState.custom_home_url) || '';
    const openStartup = !!(lastState && lastState.open_home_on_startup);

    document.getElementById('hp-modal-prof-dot').style.background = prof.color;
    document.getElementById('hp-modal-title').textContent = isEn
      ? 'Customize Home & Startup Page'
      : 'Cài Đặt Nút Home & Trang Chủ';
    document.getElementById('hp-shortcut-form').style.display = 'none';
    document.getElementById('hp-homeurl-form').style.display = 'flex';

    document.getElementById('hp-homeurl-sub').textContent = isEn
      ? 'Choose what opens when clicking the Home button (🏠) on the toolbar:'
      : 'Chọn trang sẽ mở khi anh bấm nút Home (🏠) trên thanh công cụ:';
    document.getElementById('hp-mode-speeddial').textContent = isEn ? 'Banana Speed Dial (0 MB)' : 'Banana Speed Dial (0 MB)';
    document.getElementById('hp-mode-custom').textContent = isEn ? 'Custom Website URL' : 'Đặt Link Trang Chủ Riêng';
    document.getElementById('hp-custom-home-inp').value = curCustom;
    document.getElementById('hp-open-startup-chk').checked = openStartup;
    document.getElementById('hp-open-startup-lbl').textContent = isEn
      ? 'Also open this custom URL automatically when launching browser'
      : 'Tự động mở luôn trang này ngay khi khởi động trình duyệt';
    document.getElementById('hp-btn-reset-cards').textContent = isEn
      ? `↺ Reset ${prof.name} Tiles`
      : `↺ Khôi phục ô ${prof.name}`;
    document.getElementById('hp-btn-cancel-2').textContent = isEn ? 'Cancel' : 'Hủy';
    document.getElementById('hp-btn-save-2').textContent = isEn ? 'Save' : 'Lưu cài đặt';

    selectHomeUrlMode(curCustom ? 'custom' : 'speeddial');
    document.getElementById('hp-modal-backdrop').classList.add('open');
  }

  function submitHomeConfigModal() {
    const rawUrl = selectedHomeMode === 'custom'
      ? (document.getElementById('hp-custom-home-inp').value || '').trim()
      : '';
    const openStartup = selectedHomeMode === 'custom' && !!document.getElementById('hp-open-startup-chk').checked;
    sendCmd({
      type: 'set_home_config',
      custom_home_url: rawUrl,
      open_home_on_startup: openStartup
    });
    closeHomepageModal();
  }

  function closeHomepageModal() {
    editingShortcutId = null;
    const modal = document.getElementById('hp-modal-backdrop');
    if (modal) modal.classList.remove('open');
  }

  ['hp-inp-title', 'hp-inp-url', 'hp-inp-tag'].forEach(id => {
    const el = document.getElementById(id);
    if (el) {
      el.addEventListener('keydown', (e) => {
        if (e.key === 'Enter') submitShortcutModal();
        else if (e.key === 'Escape') closeHomepageModal();
      });
    }
  });
  document.getElementById('hp-custom-home-inp').addEventListener('keydown', (e) => {
    if (e.key === 'Enter') submitHomeConfigModal();
    else if (e.key === 'Escape') closeHomepageModal();
  });

  function sendCmd(payload) {
    if (window.ipc) {
      window.ipc.postMessage(JSON.stringify(payload));
    }
  }

  // Chrome-Grade Tab Bar Window Drag (4px movement threshold) & Instant Double-Click Maximize/Restore:
  // Deferring `window_drag` until the pointer moves >= 4px prevents Win32 `WM_NCLBUTTONDOWN` capture
  // from swallowing the 2nd click of a double-click anywhere on empty tab-strip / titlebar space!
  const tabRowEl = document.querySelector('.tab-row');
  function isEmptyTabBarSurface(target) {
    if (!target || !tabRowEl || !tabRowEl.contains(target)) return false;
    return !target.closest('button, .tab-item, .win-controls, input, a');
  }
  if (tabRowEl) {
    let winDragArmed = false;
    let winDragStartX = 0;
    let winDragStartY = 0;
    let lastMaxToggleAt = 0;

    const cleanupWinDragListeners = () => {
      winDragArmed = false;
      window.removeEventListener('mousemove', onTabBarMouseMove, true);
      window.removeEventListener('mouseup', cleanupWinDragListeners, true);
    };

    const onTabBarMouseMove = (mv) => {
      if (!winDragArmed) return;
      if ((mv.buttons & 1) === 0) {
        cleanupWinDragListeners();
        return;
      }
      const dx = mv.screenX - winDragStartX;
      const dy = mv.screenY - winDragStartY;
      if ((dx * dx + dy * dy) >= 16) {
        cleanupWinDragListeners();
        sendCmd({ type: 'window_drag' });
      }
    };

    tabRowEl.addEventListener('mousedown', (e) => {
      if (e.button !== 0 || !isEmptyTabBarSurface(e.target)) return;
      if (e.detail >= 2) {
        cleanupWinDragListeners();
        e.preventDefault();
        lastMaxToggleAt = Date.now();
        sendCmd({ type: 'window_toggle_maximize' });
        return;
      }
      winDragArmed = true;
      winDragStartX = e.screenX;
      winDragStartY = e.screenY;
      window.addEventListener('mousemove', onTabBarMouseMove, true);
      window.addEventListener('mouseup', cleanupWinDragListeners, true);
    });

    tabRowEl.addEventListener('dblclick', (e) => {
      if (!isEmptyTabBarSurface(e.target)) return;
      cleanupWinDragListeners();
      if (Date.now() - lastMaxToggleAt > 280) {
        lastMaxToggleAt = Date.now();
        sendCmd({ type: 'window_toggle_maximize' });
      }
    });
  }

  function openQuick(url) { sendCmd({ type: 'navigate', url }); }

  // ================= ZERO-BLOAT FRECENCY OMNIBOX AUTOCOMPLETE & INLINE GHOST COMPLETION =================
  const POPULAR_SITES_SEED = [
    { host: 'vnexpress.net', url: 'https://vnexpress.net', title_vi: 'VnExpress — Báo tiếng Việt nhiều người xem nhất', title_en: 'VnExpress News' },
    { host: 'facebook.com', url: 'https://www.facebook.com', title_vi: 'Facebook — Mạng xã hội', title_en: 'Facebook' },
    { host: 'youtube.com', url: 'https://www.youtube.com', title_vi: 'YouTube — Xem video 4K 0 quảng cáo', title_en: 'YouTube' },
    { host: 'google.com', url: 'https://www.google.com', title_vi: 'Google Tìm kiếm', title_en: 'Google Search' },
    { host: 'tiktok.com', url: 'https://www.tiktok.com', title_vi: 'TikTok — Xu hướng & Bắt video MP4', title_en: 'TikTok' },
    { host: 'chat.zalo.me', url: 'https://chat.zalo.me', title_vi: 'Zalo Web — Nhắn tin công việc', title_en: 'Zalo Web' },
    { host: 'shopee.vn', url: 'https://shopee.vn', title_vi: 'Shopee Việt Nam', title_en: 'Shopee Vietnam' },
    { host: 'banhang.shopee.vn', url: 'https://banhang.shopee.vn', title_vi: 'Shopee Kênh Người Bán', title_en: 'Shopee Seller Center' },
    { host: 'seller-vn.tiktok.com', url: 'https://seller-vn.tiktok.com', title_vi: 'TikTok Shop Seller Center', title_en: 'TikTok Shop Seller Center' },
    { host: 'dantri.com.vn', url: 'https://dantri.com.vn', title_vi: 'Báo Dân Trí', title_en: 'Dan Tri News' },
    { host: 'tuoitre.vn', url: 'https://tuoitre.vn', title_vi: 'Báo Tuổi Trẻ Online', title_en: 'Tuoi Tre News' },
    { host: 'thanhnien.vn', url: 'https://thanhnien.vn', title_vi: 'Báo Thanh Niên', title_en: 'Thanh Nien News' },
    { host: 'cafef.vn', url: 'https://cafef.vn', title_vi: 'CafeF — Kinh tế & Chứng khoán', title_en: 'CafeF Finance' },
    { host: 'tinhte.vn', url: 'https://tinhte.vn', title_vi: 'Tinh tế — Cộng đồng Công nghệ', title_en: 'Tinhte Tech' },
    { host: 'voz.vn', url: 'https://voz.vn', title_vi: 'VOZ Forums', title_en: 'VOZ Forums' },
    { host: '24h.com.vn', url: 'https://www.24h.com.vn', title_vi: 'Tin tức 24h', title_en: '24h News' },
    { host: 'lazada.vn', url: 'https://www.lazada.vn', title_vi: 'Lazada Việt Nam', title_en: 'Lazada Vietnam' },
    { host: 'tiki.vn', url: 'https://tiki.vn', title_vi: 'Tiki — Mua sắm trực tuyến', title_en: 'Tiki' },
    { host: 'chatgpt.com', url: 'https://chatgpt.com', title_vi: 'ChatGPT — OpenAI', title_en: 'ChatGPT' },
    { host: 'gemini.google.com', url: 'https://gemini.google.com', title_vi: 'Google Gemini AI', title_en: 'Google Gemini' },
    { host: 'claude.ai', url: 'https://claude.ai', title_vi: 'Claude AI — Anthropic', title_en: 'Claude AI' },
    { host: 'mail.google.com', url: 'https://mail.google.com', title_vi: 'Gmail — Hộp thư Google', title_en: 'Gmail' },
    { host: 'drive.google.com', url: 'https://drive.google.com', title_vi: 'Google Drive', title_en: 'Google Drive' },
    { host: 'docs.google.com', url: 'https://docs.google.com', title_vi: 'Google Docs & Sheets', title_en: 'Google Docs' },
    { host: 'translate.google.com', url: 'https://translate.google.com', title_vi: 'Google Dịch', title_en: 'Google Translate' },
    { host: 'github.com', url: 'https://github.com', title_vi: 'GitHub — Mã nguồn mở', title_en: 'GitHub' },
    { host: 'wikipedia.org', url: 'https://vi.wikipedia.org', title_vi: 'Wikipedia Bách khoa toàn thư', title_en: 'Wikipedia' },
    { host: 'canva.com', url: 'https://www.canva.com', title_vi: 'Canva — Thiết kế đồ họa', title_en: 'Canva' },
    { host: 'figma.com', url: 'https://www.figma.com', title_vi: 'Figma Design', title_en: 'Figma' },
    { host: 'reddit.com', url: 'https://www.reddit.com', title_vi: 'Reddit', title_en: 'Reddit' },
    { host: 'x.com', url: 'https://x.com', title_vi: 'X (Twitter)', title_en: 'X (Twitter)' },
    { host: 'linkedin.com', url: 'https://www.linkedin.com', title_vi: 'LinkedIn', title_en: 'LinkedIn' },
    { host: 'netflix.com', url: 'https://www.netflix.com', title_vi: 'Netflix', title_en: 'Netflix' }
  ];

  let activeOmniTarget = null;
  let activeOmniItems = [];
  let activeOmniSelectedIdx = -1;
  let lastOmniRawTyped = '';

  function cleanHostFromUrl(u) {
    if (!u) return '';
    try {
      if (u.startsWith('http://') || u.startsWith('https://')) {
        return new URL(u).hostname.replace(/^www\./i, '').toLowerCase();
      }
    } catch (_) {}
    return '';
  }

  function compactUrlForDisplay(u) {
    if (!u) return '';
    return u.replace(/^https?:\/\/(www\.)?/i, '').replace(/\/$/, '');
  }

  function computeOmniboxSuggestions(rawQuery) {
    const q = (rawQuery || '').trim().toLowerCase();
    if (!q) return [];
    const isEn = currentLang === 'en';
    const activeCid = (lastState && lastState.active_bookmark_container_id) || 'personal';
    const nowSec = Math.floor(Date.now() / 1000);
    const byUrl = new Map();

    const addCandidate = (cand) => {
      const normKey = (cand.url || '').replace(/\/$/, '').toLowerCase();
      if (!normKey || normKey.startsWith('banana://')) return;
      const prev = byUrl.get(normKey);
      if (!prev || cand.score > prev.score) {
        byUrl.set(normKey, cand);
      }
    };

    const scoreMatch = (host, urlDisp, title, baseWeight) => {
      const h = (host || '').toLowerCase();
      const u = (urlDisp || '').toLowerCase();
      const t = (title || '').toLowerCase();
      if (h.startsWith(q)) return baseWeight + 160 - Math.min(30, h.length);
      if (u.startsWith(q)) return baseWeight + 140;
      const hParts = h.split('.');
      if (hParts.some(seg => seg.startsWith(q))) return baseWeight + 115;
      const words = t.split(/[\s\-—·|\/]+/);
      if (words.some(w => w.startsWith(q))) return baseWeight + 85;
      if (u.includes(q)) return baseWeight + 60;
      if (t.includes(q)) return baseWeight + 42;
      return -1;
    };

    // 1. Open Tabs
    if (lastState && Array.isArray(lastState.tabs)) {
      lastState.tabs.forEach(t => {
        if (!t.url || t.url === 'banana://newtab' || t.id === lastState.active_tab_id) return;
        const host = cleanHostFromUrl(t.url);
        const disp = compactUrlForDisplay(t.url);
        const sc = scoreMatch(host, disp, t.title || '', 78);
        if (sc > 0) {
          addCandidate({
            url: t.url,
            title: t.title || disp,
            display_url: disp,
            favicon_host: host,
            ghost_domain: host.startsWith(q) ? host : (disp.startsWith(q) && !disp.includes(' ') ? disp : ''),
            badge: isEn ? 'Switch Tab' : 'Chuyển Tab',
            icon_txt: '↗',
            switch_tab_id: t.id,
            history_id: 0,
            score: sc
          });
        }
      });
    }

    // 2. Bookmarks (Active profile boosted!)
    if (lastState && Array.isArray(lastState.bookmarks)) {
      lastState.bookmarks.forEach(b => {
        const bCid = b.container_id || 'personal';
        const host = cleanHostFromUrl(b.url);
        const disp = compactUrlForDisplay(b.url);
        const profBonus = bCid === activeCid ? 96 : 45;
        const sc = scoreMatch(host, disp, b.title || '', profBonus);
        if (sc > 0) {
          addCandidate({
            url: b.url,
            title: b.title || disp,
            display_url: disp,
            favicon_host: host,
            ghost_domain: host.startsWith(q) ? host : (disp.startsWith(q) && !disp.includes(' ') ? disp : ''),
            badge: b.folder ? `★ ${b.folder.split('/').pop()}` : (isEn ? '★ Bookmark' : '★ Dấu trang'),
            icon_txt: '★',
            switch_tab_id: 0,
            history_id: 0,
            score: sc
          });
        }
      });
    }

    // 3. Frecency Browsing History
    if (lastState && Array.isArray(lastState.history)) {
      lastState.history.forEach(h => {
        const host = h.host || cleanHostFromUrl(h.url);
        const disp = compactUrlForDisplay(h.url);
        const ageHours = Math.max(0, (nowSec - (h.last_visited || 0)) / 3600);
        const recencyBonus = ageHours < 2 ? 36 : (ageHours < 24 ? 22 : (ageHours < 168 ? 10 : 2));
        const freqBonus = Math.min(80, (h.visit_count || 1) * 11);
        const profBonus = (h.container_id || 'personal') === activeCid ? 65 : 25;
        const sc = scoreMatch(host, disp, h.title || '', profBonus + recencyBonus + freqBonus);
        if (sc > 0) {
          addCandidate({
            url: h.url,
            title: h.title || disp,
            display_url: disp,
            favicon_host: host,
            ghost_domain: host.startsWith(q) ? host : (disp.startsWith(q) && !disp.includes(' ') ? disp : ''),
            badge: (h.visit_count || 1) > 1
              ? (isEn ? `History · ${h.visit_count}×` : `Lịch sử · ${h.visit_count}×`)
              : (isEn ? 'History' : 'Lịch sử'),
            icon_txt: '🕒',
            switch_tab_id: 0,
            history_id: h.id || 0,
            score: sc
          });
        }
      });
    }

    // 4. Active Profile Speed Dial Shortcuts
    getActiveHomepageCards().forEach(sd => {
      const host = cleanHostFromUrl(sd.url);
      const disp = compactUrlForDisplay(sd.url);
      const sc = scoreMatch(host, disp, sd.name || '', 68);
      if (sc > 0) {
        addCandidate({
          url: sd.url,
          title: sd.name || disp,
          display_url: disp,
          favicon_host: host,
          ghost_domain: host.startsWith(q) ? host : '',
          badge: isEn ? 'Speed Dial' : 'Trang chủ',
          icon_txt: '⚡',
          switch_tab_id: 0,
          history_id: 0,
          score: sc
        });
      }
    });

    // 5. Curated Popular VN & Global Sites (`vnex` -> `vnexpress.net`, `face` -> `facebook.com` on Day 1!)
    POPULAR_SITES_SEED.forEach(seed => {
      const title = isEn ? seed.title_en : seed.title_vi;
      const sc = scoreMatch(seed.host, seed.host, title, 54);
      if (sc > 0) {
        addCandidate({
          url: seed.url,
          title,
          display_url: seed.host,
          favicon_host: seed.host,
          ghost_domain: seed.host.startsWith(q) ? seed.host : '',
          badge: isEn ? 'Popular' : 'Gợi ý nhanh',
          icon_txt: '🌐',
          switch_tab_id: 0,
          history_id: 0,
          score: sc
        });
      }
    });

    const ranked = Array.from(byUrl.values())
      .sort((a, b) => b.score - a.score)
      .slice(0, 6);

    const se = ((lastState && lastState.search_engine) || 'google').toLowerCase();
    const seLabel = se === 'brave' ? 'Brave' : (se === 'duckduckgo' ? 'DuckDuckGo' : (se === 'bing' ? 'Bing' : 'Google'));
    const looksLikeUrl = !rawQuery.includes(' ') && (rawQuery.includes('.') || rawQuery.startsWith('http://') || rawQuery.startsWith('https://') || rawQuery.startsWith('localhost'));
    ranked.push({
      url: rawQuery.trim(),
      title: looksLikeUrl
        ? (isEn ? `Open URL: ${rawQuery.trim()}` : `Mở trang: ${rawQuery.trim()}`)
        : (isEn ? `Search ${seLabel} for "${rawQuery.trim()}"` : `Tìm "${rawQuery.trim()}" trên ${seLabel}`),
      display_url: '',
      favicon_host: '',
      ghost_domain: '',
      badge: looksLikeUrl ? 'URL' : seLabel,
      icon_txt: looksLikeUrl ? '🌐' : '🔍',
      switch_tab_id: 0,
      history_id: 0,
      score: 1
    });

    return ranked;
  }

  window.__bananaCloseOmniboxPopup = function() {
    activeOmniTarget = null;
    activeOmniItems = [];
    activeOmniSelectedIdx = -1;
    const topDrop = document.getElementById('omni-suggest-dropdown');
    const heroDrop = document.getElementById('hero-suggest-dropdown');
    if (topDrop) topDrop.classList.remove('open');
    if (heroDrop) heroDrop.classList.remove('open');
    if (document.body.classList.contains('live-web')) {
      sendCmd({
        type: 'sync_live_omnibox_popup',
        payload_json: JSON.stringify({ open: false, items: [] })
      });
    }
  };

  function pickOmniboxItem(item, inputEl) {
    if (!item) return;
    window.__bananaCloseOmniboxPopup();
    if (inputEl && inputEl.id === 'hero-search-input') inputEl.value = '';
    if (inputEl) inputEl.blur();
    if (item.switch_tab_id && item.switch_tab_id > 0) {
      sendCmd({ type: 'switch_tab', id: item.switch_tab_id });
    } else if (item.url) {
      sendCmd({ type: 'navigate', url: item.url });
    }
  }

  function renderOmniboxSuggestionsUI(targetKind) {
    const isTop = targetKind === 'top';
    const urlWrap = document.querySelector('.url-wrap');
    const rect = urlWrap ? urlWrap.getBoundingClientRect() : { left: 148, width: 540, bottom: 78 };
    const isLiveWeb = isTop && document.body.classList.contains('live-web') && !(lastState && lastState.deck_open);

    const topDrop = document.getElementById('omni-suggest-dropdown');
    const heroDrop = document.getElementById('hero-suggest-dropdown');

    if (activeOmniItems.length === 0) {
      window.__bananaCloseOmniboxPopup();
      return;
    }

    if (isTop && isLiveWeb) {
      if (topDrop) topDrop.classList.remove('open');
      sendCmd({
        type: 'sync_live_omnibox_popup',
        payload_json: JSON.stringify({
          open: true,
          left: Math.round(rect.left),
          width: Math.round(rect.width),
          selected_index: activeOmniSelectedIdx,
          items: activeOmniItems
        })
      });
      return;
    }

    if (isTop) {
      sendCmd({
        type: 'sync_live_omnibox_popup',
        payload_json: JSON.stringify({ open: false, items: [] })
      });
    }

    const box = isTop ? topDrop : heroDrop;
    const other = isTop ? heroDrop : topDrop;
    if (other) other.classList.remove('open');
    if (!box) return;

    if (isTop) {
      box.style.top = Math.round(rect.bottom + 4) + 'px';
      box.style.left = Math.round(rect.left) + 'px';
      box.style.width = Math.round(rect.width) + 'px';
    }

    const inpEl = document.getElementById(isTop ? 'url-input' : 'hero-search-input');
    box.innerHTML = '';
    activeOmniItems.forEach((it, idx) => {
      const row = document.createElement('div');
      row.className = 'omni-sug-row' + (idx === activeOmniSelectedIdx ? ' selected' : '');
      row.onmousedown = (ev) => {
        ev.preventDefault();
        ev.stopPropagation();
        pickOmniboxItem(it, inpEl);
      };

      const left = document.createElement('div');
      left.className = 'omni-sug-left';
      const ic = document.createElement('span');
      ic.className = 'omni-sug-ic';
      if (it.favicon_host) {
        const img = document.createElement('img');
        img.src = `https://www.google.com/s2/favicons?domain=${encodeURIComponent(it.favicon_host)}&sz=32`;
        img.alt = '';
        img.onerror = () => { ic.textContent = it.icon_txt || '🌐'; };
        ic.appendChild(img);
      } else {
        ic.textContent = it.icon_txt || '🔍';
      }
      left.appendChild(ic);

      const txt = document.createElement('div');
      txt.className = 'omni-sug-txt';
      const tSpan = document.createElement('span');
      tSpan.className = 'omni-sug-title';
      tSpan.textContent = it.title || it.url;
      txt.appendChild(tSpan);
      if (it.display_url) {
        const uSpan = document.createElement('span');
        uSpan.className = 'omni-sug-url';
        uSpan.textContent = `— ${it.display_url}`;
        txt.appendChild(uSpan);
      }
      left.appendChild(txt);
      row.appendChild(left);

      const right = document.createElement('div');
      right.className = 'omni-sug-right';
      if (it.badge) {
        const tag = document.createElement('span');
        tag.className = 'omni-sug-tag';
        tag.textContent = it.badge;
        right.appendChild(tag);
      }
      if (it.history_id) {
        const del = document.createElement('button');
        del.type = 'button';
        del.className = 'omni-sug-del';
        del.textContent = '✕';
        del.title = currentLang === 'en' ? 'Remove from history' : 'Xóa khỏi lịch sử';
        del.onmousedown = (ev) => {
          ev.preventDefault();
          ev.stopPropagation();
          sendCmd({ type: 'remove_history_item', id: it.history_id });
          activeOmniItems = activeOmniItems.filter(x => x.history_id !== it.history_id);
          renderOmniboxSuggestionsUI(targetKind);
        };
        right.appendChild(del);
      }
      row.appendChild(right);
      box.appendChild(row);
    });
    box.classList.add('open');
  }

  function attachOmniboxAutocomplete(inputId, targetKind) {
    const inp = document.getElementById(inputId);
    if (!inp) return;

    inp.addEventListener('input', (e) => {
      const val = inp.value || '';
      const trimmed = val.trim();
      if (!trimmed) {
        lastOmniRawTyped = '';
        window.__bananaCloseOmniboxPopup();
        return;
      }

      const isDeleting = e && (
        (e.inputType && e.inputType.startsWith('delete')) ||
        val.length < lastOmniRawTyped.length
      );
      lastOmniRawTyped = val;
      activeOmniTarget = targetKind;
      activeOmniItems = computeOmniboxSuggestions(trimmed);

      const first = activeOmniItems[0];
      if (
        !isDeleting &&
        first &&
        first.ghost_domain &&
        trimmed.length >= 2 &&
        !trimmed.includes(' ') &&
        first.ghost_domain.toLowerCase().startsWith(trimmed.toLowerCase()) &&
        first.ghost_domain.length > trimmed.length
      ) {
        const completed = val + first.ghost_domain.slice(trimmed.length);
        inp.value = completed;
        inp.setSelectionRange(val.length, completed.length);
        activeOmniSelectedIdx = 0;
      } else {
        activeOmniSelectedIdx = 0;
      }

      renderOmniboxSuggestionsUI(targetKind);
    });

    inp.addEventListener('keydown', (e) => {
      if (e.key === 'ArrowDown' && activeOmniTarget === targetKind && activeOmniItems.length > 0) {
        e.preventDefault();
        activeOmniSelectedIdx = (activeOmniSelectedIdx + 1) % activeOmniItems.length;
        const picked = activeOmniItems[activeOmniSelectedIdx];
        if (picked && picked.url) {
          inp.value = picked.display_url || picked.url;
        }
        renderOmniboxSuggestionsUI(targetKind);
      } else if (e.key === 'ArrowUp' && activeOmniTarget === targetKind && activeOmniItems.length > 0) {
        e.preventDefault();
        activeOmniSelectedIdx = (activeOmniSelectedIdx - 1 + activeOmniItems.length) % activeOmniItems.length;
        const picked = activeOmniItems[activeOmniSelectedIdx];
        if (picked && picked.url) {
          inp.value = picked.display_url || picked.url;
        }
        renderOmniboxSuggestionsUI(targetKind);
      } else if (e.key === 'Enter') {
        e.preventDefault();
        const rawVal = (inp.value || '').trim();
        if (
          activeOmniTarget === targetKind &&
          activeOmniSelectedIdx >= 0 &&
          activeOmniSelectedIdx < activeOmniItems.length
        ) {
          const sel = activeOmniItems[activeOmniSelectedIdx];
          const dispLow = (sel.display_url || '').toLowerCase();
          const urlLow = (sel.url || '').toLowerCase();
          if (activeOmniSelectedIdx > 0 || rawVal.toLowerCase() === dispLow || rawVal.toLowerCase() === urlLow) {
            pickOmniboxItem(sel, inp);
            return;
          }
        }
        window.__bananaCloseOmniboxPopup();
        if (rawVal) {
          sendCmd({ type: 'navigate', url: rawVal });
          if (inputId === 'hero-search-input') inp.value = '';
          inp.blur();
        }
      } else if (e.key === 'Escape') {
        if (activeOmniTarget === targetKind && activeOmniItems.length > 0) {
          e.preventDefault();
          e.stopPropagation();
          window.__bananaCloseOmniboxPopup();
        } else if (inputId === 'url-input') {
          if (lastState) inp.value = lastState.active_url === 'banana://newtab' ? '' : (lastState.active_url || '');
          inp.blur();
        }
      }
    });

    inp.addEventListener('blur', () => {
      setTimeout(() => {
        if (document.activeElement !== inp) {
          window.__bananaCloseOmniboxPopup();
        }
      }, 150);
    });
  }

  function submitHeroSearch() {
    const inp = document.getElementById('hero-search-input');
    const val = (inp.value || '').trim();
    window.__bananaCloseOmniboxPopup();
    if (val) {
      sendCmd({ type: 'navigate', url: val });
      inp.value = '';
    }
  }

  attachOmniboxAutocomplete('url-input', 'top');
  attachOmniboxAutocomplete('hero-search-input', 'hero');

  let isMacPlatform = /Mac|iPhone|iPod|iPad/i.test(navigator.platform || navigator.userAgent || '');
  if (isMacPlatform) document.body.classList.add('is-macos');

  window.addEventListener('keydown', (e) => {
    const primaryMod = isMacPlatform ? e.metaKey : e.ctrlKey;
    if (e.key === 'Escape' && document.getElementById('hp-modal-backdrop').classList.contains('open')) {
      e.preventDefault();
      closeHomepageModal();
    } else if (e.key === 'Escape' && lastState && lastState.deck_open) {
      e.preventDefault();
      sendCmd({ type: 'close_deck' });
    } else if (e.key === 'F12' || ((isMacPlatform ? (e.metaKey && e.altKey) : (e.ctrlKey && e.shiftKey)) && (e.code === 'KeyI' || e.key === 'I' || e.key === 'i'))) {
      e.preventDefault();
      sendCmd({ type: 'open_devtools' });
    } else if (e.altKey && e.key === 'Home') {
      e.preventDefault();
      sendCmd({ type: 'nav_home' });
    } else if (e.ctrlKey && !e.shiftKey && !e.altKey && !e.metaKey && (e.code === 'KeyM' || e.key === 'm' || e.key === 'M')) {
      e.preventDefault();
      sendCmd({ type: 'toggle_mute_tab', id: null });
    } else if (e.ctrlKey && e.key === 'Tab') {
      e.preventDefault();
      sendCmd({ type: e.shiftKey ? 'switch_prev_tab' : 'switch_next_tab' });
    } else if (primaryMod && e.shiftKey && !e.altKey && (e.code === 'KeyA' || e.key === 'a' || e.key === 'A')) {
      e.preventDefault();
      sendCmd({ type: 'toggle_deck', tab: 'tabs' });
    } else if ((isMacPlatform ? (e.metaKey && !e.shiftKey && (e.code === 'KeyY' || e.key === 'y' || e.key === 'Y')) : (e.ctrlKey && !e.shiftKey && (e.code === 'KeyH' || e.key === 'h' || e.key === 'H'))) && !e.altKey) {
      e.preventDefault();
      sendCmd({ type: 'toggle_deck', tab: 'history' });
      setTimeout(() => { window.__bananaFocusHistorySearch && window.__bananaFocusHistorySearch(); }, 30);
    } else if ((isMacPlatform ? (e.metaKey && e.shiftKey) : (e.ctrlKey && !e.shiftKey)) && !e.altKey && (e.code === 'KeyJ' || e.key === 'j' || e.key === 'J')) {
      e.preventDefault();
      sendCmd({ type: 'toggle_deck', tab: 'media' });
    } else if (primaryMod && !e.shiftKey && !e.altKey && /^Digit[1-9]$/.test(e.code || '')) {
      e.preventDefault();
      const idx = Number((e.code || 'Digit1').slice(5));
      sendCmd({ type: 'switch_tab_index', index: idx });
    } else if (e.altKey && !e.ctrlKey && !e.metaKey && (e.code === 'KeyA' || e.key === 'a' || e.key === 'A')) {
      e.preventDefault();
      sendCmd({ type: 'trigger_translate' });
    } else if (primaryMod && !e.shiftKey && (e.code === 'KeyT' || e.key === 't' || e.key === 'T')) {
      e.preventDefault();
      sendCmd({ type: 'new_tab' });
    } else if (primaryMod && !e.shiftKey && (e.code === 'KeyW' || e.key === 'w' || e.key === 'W')) {
      e.preventDefault();
      if (lastState) sendCmd({ type: 'close_tab', id: lastState.active_tab_id });
    } else if (primaryMod && !e.shiftKey && (e.code === 'KeyL' || e.key === 'l' || e.key === 'L')) {
      e.preventDefault();
      const inp = document.getElementById('url-input');
      inp.focus();
      inp.select();
    } else if (primaryMod && !e.shiftKey && (e.code === 'KeyD' || e.key === 'd' || e.key === 'D')) {
      e.preventDefault();
      sendCmd({ type: 'toggle_bookmark_current' });
    }
  });

  function setLangExplicit(next) {
    if (next !== 'en' && next !== 'vi') return;
    currentLang = next;
    applyI18n();
    sendCmd({ type: 'set_language', lang: next });
  }

  function applyI18n() {
    const isEn = currentLang === 'en';
    const dict = I18N[currentLang] || I18N.en;
    document.documentElement.lang = currentLang;

    const segEn = document.getElementById('seg-lang-en');
    const segVi = document.getElementById('seg-lang-vi');
    if (segEn) segEn.classList.toggle('active', isEn);
    if (segVi) segVi.classList.toggle('active', !isEn);

    document.getElementById('url-input').placeholder = dict.url_ph;
    document.getElementById('hero-search-input').placeholder = dict.url_ph;
    document.getElementById('cap-off-btn').textContent = isEn ? 'Off' : 'Tắt';
    document.getElementById('btn-test-phishing').textContent = isEn ? 'Test Phishing' : 'Thử Lừa Đảo';
    document.getElementById('btn-verify-dns').textContent = isEn ? 'Verify DoH' : 'Đo tốc độ';

    const kbdNew = document.getElementById('kbd-new-tab');
    if (kbdNew) kbdNew.textContent = isMacPlatform ? '⌘T' : 'Ctrl+T';
    const kbdHist = document.getElementById('kbd-history');
    if (kbdHist) kbdHist.textContent = isMacPlatform ? '⌘Y' : 'Ctrl+H';
    const kbdTrans = document.getElementById('kbd-trans');
    if (kbdTrans) kbdTrans.textContent = isMacPlatform ? '⌥A' : 'Alt+A';
    const kbdDev = document.getElementById('kbd-devtools');
    if (kbdDev) kbdDev.textContent = isMacPlatform ? '⌥⌘I' : 'F12';

    document.getElementById('sleep-desc').textContent = isMacPlatform
      ? (isEn
          ? "100% of this tab's WebKit WebContent memory has been returned to macOS while keeping your Container login intact."
          : 'Toàn bộ bộ nhớ WebKit WebContent của tab này đã trả lại 100% cho macOS nhưng phiên đăng nhập Hồ sơ vẫn giữ nguyên.')
      : dict.sleep_desc;
    document.getElementById('sleep-wake-btn').textContent = dict.sleep_wake;

    const emptyLog = document.getElementById('shield-empty-msg');
    if (emptyLog) emptyLog.textContent = dict.shield_empty;
    if (!document.getElementById('digest-bullets').innerHTML.trim()) {
      document.getElementById('digest-title').textContent = dict.digest_hint;
    }

    document.querySelectorAll('[data-i18n]').forEach(el => {
      const k = el.getAttribute('data-i18n');
      if (!dict[k]) return;
      let val = dict[k];
      if (isMacPlatform) {
        if (k === 'upd_channel') {
          val = isEn
            ? 'Channel: GitHub Open-Source Releases (macOS TLS 1.3)'
            : 'Kênh: GitHub Open-Source Releases (macOS TLS 1.3)';
        } else if (k === 'btn_pin_desktop') {
          val = isEn ? 'Install to /Applications' : 'Cài vào /Applications';
        } else if (k === 'btn_trim') {
          val = isEn ? 'Trim Memory' : 'Dọn Bộ Nhớ';
        }
      }
      el.textContent = val;
    });

    const memSub = document.getElementById('mem-engine-sub');
    if (memSub) {
      memSub.textContent = isMacPlatform
        ? 'Mach PhysFootprint + Apple Silicon E-Core QoS'
        : 'Win32 EmptyWorkingSet + EcoQoS E-Core';
    }
    const newTabBtn = document.getElementById('btn-new-tab');
    if (newTabBtn) {
      newTabBtn.title = isMacPlatform
        ? (isEn ? 'New Tab (⌘T)' : 'Tab mới (⌘T)')
        : (isEn ? 'New Tab (Ctrl+T)' : 'Tab mới (Ctrl+T)');
    }
    const bSys = document.getElementById('seg-theme-system');
    if (bSys) bSys.textContent = isEn ? 'Auto' : 'Tự động';

    document.getElementById('popover-title').textContent = getPaneTitle(currentDeckTab);
    renderSpeedCards(true);
  }

  function submitDirectTurboDownload() {
    const inp = document.getElementById('direct-dl-input');
    const url = (inp.value || '').trim();
    if (url) {
      sendCmd({ type: 'start_media_download', url, title: null });
      inp.value = '';
    }
  }

  document.getElementById('direct-dl-input').addEventListener('keydown', (e) => {
    if (e.key === 'Enter') submitDirectTurboDownload();
  });

  function switchDeckTab(tab) {
    const valid = ['menu', 'tabs', 'containers', 'mcp', 'bookmarks', 'history', 'media', 'ram', 'shield', 'digest', 'updates'];
    const target = valid.includes(tab) ? tab : 'menu';
    if (target === 'menu') fromMenu = false;
    currentDeckTab = target;

    valid.forEach(t => {
      const pane = document.getElementById('pane-' + t);
      if (pane) pane.style.display = (t === target) ? 'block' : 'none';
    });

    document.getElementById('popover-title').textContent = getPaneTitle(target);
    const backBtn = document.getElementById('popover-back-btn');
    if (backBtn) backBtn.style.display = (target !== 'menu' && fromMenu) ? 'inline-flex' : 'none';
  }

  // ================= TAB STRIP WHEEL SCROLL, OVERFLOW ARROWS & TAB SEARCH =================
  let prevRenderedActiveTabId = null;
  let prevRenderedTabCount = 0;

  function updateTabScrollArrows() {
    const strip = document.getElementById('tabs-strip');
    const btnL = document.getElementById('tab-scroll-left');
    const btnR = document.getElementById('tab-scroll-right');
    const searchBtn = document.getElementById('tab-search-btn');
    if (!strip || !btnL || !btnR) return;
    const maxScroll = Math.max(0, strip.scrollWidth - strip.clientWidth);
    const hasOverflow = maxScroll > 3;
    btnL.classList.toggle('visible', hasOverflow);
    btnR.classList.toggle('visible', hasOverflow);
    if (searchBtn) searchBtn.classList.toggle('has-overflow', hasOverflow);
    if (hasOverflow) {
      btnL.disabled = strip.scrollLeft <= 2;
      btnR.disabled = strip.scrollLeft >= maxScroll - 2;
    }
  }

  function scrollTabStripBy(px) {
    const strip = document.getElementById('tabs-strip');
    if (!strip) return;
    strip.scrollBy({ left: px, behavior: 'smooth' });
    setTimeout(updateTabScrollArrows, 180);
  }

  (function initTabStripScrolling() {
    const strip = document.getElementById('tabs-strip');
    if (!strip) return;
    strip.addEventListener('wheel', (e) => {
      if (strip.scrollWidth <= strip.clientWidth + 1) return;
      const delta = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
      if (delta !== 0) {
        e.preventDefault();
        strip.scrollLeft += delta;
        updateTabScrollArrows();
      }
    }, { passive: false });
    strip.addEventListener('scroll', updateTabScrollArrows, { passive: true });
    window.addEventListener('resize', () => {
      requestAnimationFrame(updateTabScrollArrows);
    });
  })();

  window.__bananaFocusTabSearch = function() {
    const inp = document.getElementById('open-tabs-search');
    if (inp) {
      inp.focus();
      inp.select();
    }
  };

  document.getElementById('open-tabs-search').addEventListener('keydown', (e) => {
    if (e.key === 'Enter' && lastState) {
      const q = (e.target.value || '').trim().toLowerCase();
      const defC = lastState.containers[0];
      const match = lastState.tabs.find(t => {
        if (!q) return true;
        const c = lastState.containers.find(x => x.id === t.container_id) || defC;
        const hay = `${t.title || ''} ${t.url || ''} ${c.name_en || ''} ${c.name_vi || ''}`.toLowerCase();
        return hay.includes(q);
      });
      if (match) {
        e.target.value = '';
        sendCmd({ type: 'switch_tab', id: match.id });
        sendCmd({ type: 'close_deck' });
      }
    }
  });

  function renderOpenTabsList() {
    const listBox = document.getElementById('open-tabs-list');
    const sumLbl = document.getElementById('open-tabs-summary-lbl');
    const searchInp = document.getElementById('open-tabs-search');
    if (!listBox || !lastState) return;
    const isEn = currentLang === 'en';
    const tabs = lastState.tabs || [];
    const sleepCnt = tabs.filter(t => t.hibernated).length;
    if (sumLbl) {
      sumLbl.textContent = isEn
        ? `${tabs.length} Open Tab${tabs.length > 1 ? 's' : ''}${sleepCnt > 0 ? ' · ' + sleepCnt + ' Sleeping (0 MB)' : ''}`
        : `${tabs.length} Tab đang mở${sleepCnt > 0 ? ' · ' + sleepCnt + ' đang ngủ đông (0 MB)' : ''}`;
    }
    if (searchInp) {
      searchInp.placeholder = isEn
        ? 'Search open tabs by title, URL, or profile...'
        : 'Tìm nhanh tab theo tên web, URL hoặc Hồ sơ...';
    }

    const q = ((searchInp && searchInp.value) || '').trim().toLowerCase();
    const defC = lastState.containers.find(c => c.id === lastState.default_container_id) || lastState.containers[0];
    listBox.innerHTML = '';

    const filtered = tabs.filter(t => {
      if (!q) return true;
      const c = lastState.containers.find(x => x.id === t.container_id) || defC;
      const hay = `${t.title || ''} ${t.url || ''} ${c.name_en || ''} ${c.name_vi || ''}`.toLowerCase();
      return hay.includes(q);
    });

    if (filtered.length === 0) {
      listBox.innerHTML = `<div style="color:var(--text-dim);font-size:12px;padding:12px 4px;text-align:center">${
        isEn ? 'No open tabs match your search.' : 'Không tìm thấy tab nào khớp từ khóa.'
      }</div>`;
      return;
    }

    filtered.forEach((t) => {
      const c = lastState.containers.find(x => x.id === t.container_id) || defC;
      const isAct = t.id === lastState.active_tab_id;
      const row = document.createElement('div');
      row.className = 'open-tab-row' + (isAct ? ' is-current' : '');
      row.onclick = () => {
        sendCmd({ type: 'switch_tab', id: t.id });
        sendCmd({ type: 'close_deck' });
      };
      row.onmousedown = (ev) => { if (ev.button === 1) ev.preventDefault(); };
      row.onauxclick = (ev) => {
        if (ev.button === 1) {
          ev.preventDefault();
          ev.stopPropagation();
          sendCmd({ type: 'close_tab', id: t.id });
        }
      };

      const left = document.createElement('div');
      left.style.display = 'flex';
      left.style.alignItems = 'center';
      left.style.gap = '9px';
      left.style.minWidth = '0';
      left.style.flex = '1';

      const favBox = document.createElement('div');
      favBox.className = 'tab-fav-wrap';
      const fbSvg = fallbackSvgForUrl(t.url, t.container_id);
      if (t.favicon_url && (t.favicon_url.startsWith('http://') || t.favicon_url.startsWith('https://') || t.favicon_url.startsWith('data:image/'))) {
        const img = document.createElement('img');
        img.className = 'tab-fav-img';
        img.src = t.favicon_url;
        img.alt = '';
        img.onerror = () => { favBox.innerHTML = fbSvg; };
        favBox.appendChild(img);
      } else {
        favBox.innerHTML = fbSvg;
      }
      left.appendChild(favBox);

      const textCol = document.createElement('div');
      textCol.style.minWidth = '0';
      textCol.style.flex = '1';

      const tLine = document.createElement('div');
      tLine.style.fontSize = '12px';
      tLine.style.fontWeight = isAct ? '600' : '500';
      tLine.style.color = 'var(--text-main)';
      tLine.style.overflow = 'hidden';
      tLine.style.textOverflow = 'ellipsis';
      tLine.style.whiteSpace = 'nowrap';
      tLine.textContent = t.title || (isEn ? 'New Tab' : 'Tab mới');
      textCol.appendChild(tLine);

      const subLine = document.createElement('div');
      subLine.style.display = 'flex';
      subLine.style.alignItems = 'center';
      subLine.style.gap = '6px';
      subLine.style.fontSize = '10.5px';
      subLine.style.color = 'var(--text-muted)';
      subLine.style.marginTop = '2px';

      const pBadge = document.createElement('span');
      pBadge.style.display = 'inline-flex';
      pBadge.style.alignItems = 'center';
      pBadge.style.gap = '4px';
      pBadge.style.color = c.color || '#8AB4F8';
      pBadge.style.fontWeight = '600';
      pBadge.style.flexShrink = '0';
      pBadge.textContent = `● ${isEn ? c.name_en : c.name_vi}${c.proxy_badge ? ' · IP' : ''}`;
      subLine.appendChild(pBadge);

      const hostSpan = document.createElement('span');
      hostSpan.style.overflow = 'hidden';
      hostSpan.style.textOverflow = 'ellipsis';
      hostSpan.style.whiteSpace = 'nowrap';
      let hostTxt = t.url === 'banana://newtab' ? 'banana://newtab' : (t.url || '');
      try {
        if (hostTxt.startsWith('http')) hostTxt = new URL(hostTxt).hostname.replace(/^www\./, '');
      } catch (_) {}
      hostSpan.textContent = `· ${hostTxt}`;
      subLine.appendChild(hostSpan);
      textCol.appendChild(subLine);

      left.appendChild(textCol);
      row.appendChild(left);

      const right = document.createElement('div');
      right.style.display = 'flex';
      right.style.alignItems = 'center';
      right.style.gap = '5px';
      right.style.flexShrink = '0';

      if (t.pinned) {
        const pBadge = document.createElement('span');
        pBadge.className = 'tab-sleep-pill';
        pBadge.style.color = '#F5C518';
        pBadge.textContent = '📌';
        right.appendChild(pBadge);
      }

      if (isAct) {
        const actPill = document.createElement('span');
        actPill.style.fontSize = '9.5px';
        actPill.style.fontWeight = '700';
        actPill.style.color = '#8AB4F8';
        actPill.style.background = 'rgba(138,180,248,0.14)';
        actPill.style.padding = '1px 6px';
        actPill.style.borderRadius = '999px';
        actPill.textContent = isEn ? 'Active' : 'Đang xem';
        right.appendChild(actPill);
      } else if (t.hibernated) {
        const sPill = document.createElement('span');
        sPill.className = 'tab-sleep-pill';
        sPill.textContent = '0MB';
        right.appendChild(sPill);
      } else if (t.audio_only) {
        const aPill = document.createElement('span');
        aPill.className = 'tab-sleep-pill';
        aPill.style.color = 'var(--banana)';
        aPill.textContent = '0% GPU';
        right.appendChild(aPill);
      }

      const muteRowBtn = document.createElement('button');
      muteRowBtn.className = 'tab-close';
      muteRowBtn.style.opacity = (t.muted || t.audible) ? '1' : '0.62';
      muteRowBtn.style.color = t.muted ? '#F87171' : (t.audible ? '#8AB4F8' : 'var(--text-muted)');
      muteRowBtn.title = t.muted
        ? (isEn ? 'Unmute Tab (Ctrl+M)' : 'Bật tiếng Tab (Ctrl+M)')
        : (isEn ? 'Mute Tab (Ctrl+M)' : 'Tắt tiếng Tab (Ctrl+M)');
      muteRowBtn.innerHTML = speakerSvgIcon(!!t.muted, 11);
      muteRowBtn.onclick = (ev) => {
        ev.stopPropagation();
        sendCmd({ type: 'toggle_mute_tab', id: t.id });
      };
      right.appendChild(muteRowBtn);

      const pinRowBtn = document.createElement('button');
      pinRowBtn.className = 'tab-close';
      pinRowBtn.style.opacity = t.pinned ? '1' : '0.62';
      pinRowBtn.style.color = t.pinned ? '#F5C518' : 'var(--text-muted)';
      pinRowBtn.title = t.pinned
        ? (isEn ? 'Unpin Tab' : 'Bỏ ghim Tab')
        : (isEn ? 'Pin Tab to left' : 'Ghim cố định Tab sang trái');
      pinRowBtn.innerHTML = pinSvgIcon(11);
      pinRowBtn.onclick = (ev) => {
        ev.stopPropagation();
        sendCmd({ type: 'toggle_pin_tab', id: t.id });
      };
      right.appendChild(pinRowBtn);

      if (!t.pinned) {
        const cls = document.createElement('button');
        cls.className = 'tab-close';
        cls.style.opacity = '0.88';
        cls.title = isEn ? 'Close Tab' : 'Đóng Tab';
        cls.innerHTML = '<svg width="10" height="10" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><line x1="2.5" y1="2.5" x2="9.5" y2="9.5"/><line x1="9.5" y1="2.5" x2="2.5" y2="9.5"/></svg>';
        cls.onclick = (ev) => {
          ev.stopPropagation();
          sendCmd({ type: 'close_tab', id: t.id });
        };
        right.appendChild(cls);
      }
      row.appendChild(right);
      listBox.appendChild(row);
    });
  }

  function toggleEditDownloadPath() {
    const row = document.getElementById('dl-manual-path-row');
    const inp = document.getElementById('dl-manual-path-input');
    if (!row || !inp) return;
    const nextOpen = row.style.display === 'none';
    row.style.display = nextOpen ? 'flex' : 'none';
    if (nextOpen && lastState && lastState.media) {
      inp.value = lastState.media.downloads_dir || '';
      inp.focus();
      inp.select();
    }
  }

  function saveManualDownloadPath() {
    const inp = document.getElementById('dl-manual-path-input');
    const row = document.getElementById('dl-manual-path-row');
    if (!inp) return;
    const val = (inp.value || '').trim();
    sendCmd({ type: 'set_downloads_folder', path: val });
    if (row) row.style.display = 'none';
  }

  document.getElementById('dl-manual-path-input').addEventListener('keydown', (e) => {
    if (e.key === 'Enter') saveManualDownloadPath();
    else if (e.key === 'Escape') document.getElementById('dl-manual-path-row').style.display = 'none';
  });

  function formatDownloadTimestamp(epochSecs, isEn) {
    if (!epochSecs || epochSecs <= 0) return '';
    const diff = Math.max(0, Math.floor(Date.now() / 1000) - Number(epochSecs));
    if (diff < 60) return isEn ? 'Just now' : 'Vừa xong';
    if (diff < 3600) return `${Math.floor(diff / 60)}m`;
    const d = new Date(Number(epochSecs) * 1000);
    const now = new Date();
    const pad = n => String(n).padStart(2, '0');
    if (d.toDateString() === now.toDateString()) {
      return `${pad(d.getHours())}:${pad(d.getMinutes())}`;
    }
    return `${pad(d.getDate())}/${pad(d.getMonth() + 1)}`;
  }

  function renderDownloadHistoryRows() {
    const jobsBox = document.getElementById('download-jobs-list');
    const filterInp = document.getElementById('dl-history-filter');
    if (!jobsBox || !lastState || !lastState.media) return;
    const isEn = currentLang === 'en';
    const m = lastState.media;
    const jobs = m.jobs || [];
    const q = ((filterInp && filterInp.value) || '').trim().toLowerCase();

    if (jobs.length === 0) {
      jobsBox.innerHTML = `<div style="color:var(--text-dim);padding:6px 0;white-space:normal;line-height:1.45;font-size:11.5px">${
        isEn
          ? `No download history yet. Files save directly to: ${m.downloads_dir}`
          : `Chưa có lịch sử tải về. Các tệp tải xuống sẽ lưu tại: ${m.downloads_dir}`
      }</div>`;
      return;
    }

    const filtered = q
      ? jobs.filter(j => `${j.filename || ''} ${j.save_path || ''} ${j.mode_label || ''}`.toLowerCase().includes(q))
      : jobs;

    if (filtered.length === 0) {
      jobsBox.innerHTML = `<div style="color:var(--text-dim);padding:6px 0;font-size:11.5px">${
        isEn ? 'No matching downloaded files.' : 'Không có tệp nào khớp từ khóa.'
      }</div>`;
      return;
    }

    jobsBox.innerHTML = '';
    filtered.forEach(j => {
      const wrap = document.createElement('div');
      wrap.style.padding = '6px 0';
      wrap.style.borderBottom = '1px solid var(--chrome-divider)';

      const top = document.createElement('div');
      top.style.display = 'flex';
      top.style.justifyContent = 'space-between';
      top.style.alignItems = 'center';
      top.style.gap = '6px';

      const nameSpan = document.createElement('span');
      nameSpan.style.color = (j.status === 'completed' && j.file_exists === false) ? 'var(--text-dim)' : 'var(--text-main)';
      if (j.status === 'completed' && j.file_exists === false) {
        nameSpan.style.textDecoration = 'line-through';
      }
      nameSpan.style.fontWeight = '500';
      nameSpan.style.fontSize = '11.5px';
      nameSpan.style.overflow = 'hidden';
      nameSpan.style.textOverflow = 'ellipsis';
      nameSpan.style.whiteSpace = 'nowrap';
      nameSpan.style.cursor = (j.status === 'completed' && j.file_exists !== false) ? 'pointer' : 'default';
      nameSpan.title = j.save_path || j.filename;
      nameSpan.textContent = j.filename;
      if (j.status === 'completed' && j.file_exists !== false && j.save_path) {
        nameSpan.onclick = () => sendCmd({ type: 'open_downloaded_file', path: j.save_path });
      }
      top.appendChild(nameSpan);

      if (j.is_executable_risk && j.status === 'completed') {
        const ssPill = document.createElement('span');
        ssPill.style.fontSize = '9.5px';
        ssPill.style.fontWeight = '700';
        ssPill.style.color = 'var(--banana)';
        ssPill.style.background = 'var(--banana-soft)';
        ssPill.style.padding = '1px 6px';
        ssPill.style.borderRadius = '999px';
        ssPill.style.flexShrink = '0';
        ssPill.title = isEn
          ? 'Executable tagged with Mark-of-the-Web (Zone.Identifier) for Windows SmartScreen scan'
          : 'Tệp thực thi đã gắn nhãn Mark-of-the-Web để Windows SmartScreen quét chữ ký số';
        ssPill.textContent = '🛡️ SmartScreen';
        top.appendChild(ssPill);
      }

      const right = document.createElement('div');
      right.style.display = 'flex';
      right.style.alignItems = 'center';
      right.style.gap = '4px';
      right.style.flexShrink = '0';

      if (j.status === 'completed') {
        if (j.file_exists !== false && j.save_path) {
          const playBtn = document.createElement('button');
          playBtn.className = 'pill-btn active-green';
          playBtn.style.height = '20px';
          playBtn.style.fontSize = '10px';
          playBtn.style.padding = '0 7px';
          playBtn.textContent = isEn ? 'Open' : 'Mở';
          playBtn.onclick = () => sendCmd({ type: 'open_downloaded_file', path: j.save_path });
          right.appendChild(playBtn);

          const revBtn = document.createElement('button');
          revBtn.className = 'pill-btn';
          revBtn.style.height = '20px';
          revBtn.style.fontSize = '10px';
          revBtn.style.padding = '0 6px';
          revBtn.title = j.save_path;
          revBtn.textContent = isEn ? 'Folder' : 'Vị trí';
          revBtn.onclick = () => sendCmd({ type: 'reveal_downloaded_file', path: j.save_path });
          right.appendChild(revBtn);
        } else {
          const miss = document.createElement('span');
          miss.style.fontSize = '10px';
          miss.style.color = '#9AA0A6';
          miss.textContent = isEn ? 'Removed' : 'Đã xóa file';
          right.appendChild(miss);
        }
      }

      if (j.status !== 'downloading') {
        const rmBtn = document.createElement('button');
        rmBtn.className = 'tab-close';
        rmBtn.style.width = '18px';
        rmBtn.style.height = '18px';
        rmBtn.title = isEn ? 'Remove from history' : 'Xóa khỏi lịch sử';
        rmBtn.innerHTML = '<svg width="9" height="9" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><line x1="2.5" y1="2.5" x2="9.5" y2="9.5"/><line x1="9.5" y1="2.5" x2="2.5" y2="9.5"/></svg>';
        rmBtn.onclick = () => sendCmd({ type: 'remove_download_history', id: j.id });
        right.appendChild(rmBtn);
      }

      top.appendChild(right);
      wrap.appendChild(top);

      const sub = document.createElement('div');
      sub.style.display = 'flex';
      sub.style.alignItems = 'center';
      sub.style.justifyContent = 'space-between';
      sub.style.fontSize = '10px';
      sub.style.fontFamily = 'var(--mono)';
      sub.style.color = 'var(--text-muted)';
      sub.style.marginTop = '3px';

      const statusCol = j.status === 'completed' ? '#34D399' : (j.status === 'error' ? '#F87171' : '#8AB4F8');
      const sizeStr = j.status === 'completed'
        ? `${j.downloaded_mb} MB`
        : (j.status === 'error' ? (j.error || 'Failed') : `${j.progress_pct}% · ${j.downloaded_mb} MB`);
      const timeStr = formatDownloadTimestamp(j.finished_at, isEn);

      const leftMeta = document.createElement('span');
      leftMeta.style.color = statusCol;
      leftMeta.style.overflow = 'hidden';
      leftMeta.style.textOverflow = 'ellipsis';
      leftMeta.style.whiteSpace = 'nowrap';
      leftMeta.textContent = sizeStr;
      sub.appendChild(leftMeta);

      const rightMeta = document.createElement('span');
      rightMeta.style.flexShrink = '0';
      rightMeta.textContent = `${j.mode_label || ''}${timeStr ? ' · ' + timeStr : ''}`;
      sub.appendChild(rightMeta);

      wrap.appendChild(sub);

      if (j.status === 'downloading') {
        const barBg = document.createElement('div');
        barBg.style.height = '3px';
        barBg.style.background = '#2A2D35';
        barBg.style.borderRadius = '99px';
        barBg.style.marginTop = '4px';
        barBg.style.overflow = 'hidden';
        const barFill = document.createElement('div');
        barFill.style.height = '100%';
        barFill.style.width = `${Math.max(4, j.progress_pct || 4)}%`;
        barFill.style.background = 'linear-gradient(90deg, #F5C518, #34D399)';
        barBg.appendChild(barFill);
        wrap.appendChild(barBg);
      }

      jobsBox.appendChild(wrap);
    });
  }

  function selectSecureDns(mode) {
    const dnsStatus = document.getElementById('dns-test-status');
    if (dnsStatus) dnsStatus.textContent = '';
    sendCmd({ type: 'set_secure_dns', mode });
  }

  function verifyCurrentDns() {
    const isEn = currentLang === 'en';
    const dnsStatus = document.getElementById('dns-test-status');
    const btn = document.getElementById('btn-verify-dns');
    if (dnsStatus) {
      dnsStatus.style.color = '#8AB4F8';
      dnsStatus.textContent = isEn ? 'Testing encrypted DoH handshake...' : 'Đang kiểm tra kết nối DoH mã hóa...';
    }
    if (btn) {
      btn.disabled = true;
      btn.textContent = '...';
    }
    sendCmd({ type: 'test_secure_dns', mode: null });
  }

  window.__bananaOnDnsTestResult = function(res) {
    const isEn = currentLang === 'en';
    const dnsStatus = document.getElementById('dns-test-status');
    const btn = document.getElementById('btn-verify-dns');
    if (btn) {
      btn.disabled = false;
      btn.textContent = isEn ? 'Verify DoH' : 'Đo tốc độ';
    }
    if (!dnsStatus || !res) return;
    dnsStatus.style.color = res.ok ? '#34D399' : '#F87171';
    dnsStatus.textContent = isEn ? (res.message_en || '') : (res.message_vi || res.message_en || '');
  };

  window.__bananaFocusUrl = function() {
    const inp = document.getElementById('url-input');
    inp.focus();
    inp.select();
  };

  window.__bananaShowToast = function(msg) {
    const bar = document.getElementById('toast-bar');
    bar.textContent = msg;
    bar.style.display = 'block';
    clearTimeout(window.__toastTimer);
    window.__toastTimer = setTimeout(() => { bar.style.display = 'none'; }, 3400);
  };

  window.__bananaTriggerUndoCountdown = function() {
    clearInterval(undoTimer);
    undoRemaining = 5;
    const btn = document.getElementById('undo-btn');
    const render = () => {
      btn.textContent = `${I18N[currentLang].undo_prefix} (${undoRemaining}s)`;
      btn.style.display = 'inline-flex';
    };
    render();
    undoTimer = setInterval(() => {
      undoRemaining -= 1;
      if (undoRemaining <= 0) {
        clearInterval(undoTimer);
        btn.style.display = 'none';
      } else {
        render();
      }
    }, 1000);
  };

  window.__bananaShowDigest = function(digest) {
    const isEn = currentLang === 'en';
    switchDeckTab('digest');
    document.getElementById('digest-title').textContent = isEn
      ? `${digest.title} (~${digest.read_minutes} min read · ${digest.word_count} words)`
      : `${digest.title} (~${digest.read_minutes} phút đọc · ${digest.word_count} từ)`;
    const box = document.getElementById('digest-bullets');
    box.innerHTML = '';
    if (!digest.bullets || digest.bullets.length === 0) {
      box.textContent = isEn
        ? 'This page contains minimal article text or is an interactive web application.'
        : 'Trang này ít văn bản hoặc là ứng dụng tương tác.';
      return;
    }
    const ul = document.createElement('ul');
    ul.style.margin = '4px 0 0';
    ul.style.paddingLeft = '18px';
    digest.bullets.forEach(b => {
      const li = document.createElement('li');
      li.style.marginBottom = '5px';
      li.textContent = b;
      ul.appendChild(li);
    });
    box.appendChild(ul);
  };

  function profileShortCode(c, isEn) {
    if (c.incognito) return SVG_ICONS.incognito;
    if (c.badge && c.badge.trim()) return c.badge.trim().slice(0, 2).toUpperCase();
    const label = (isEn ? c.name_en : c.name_vi) || 'P';
    if (c.id === 'shop1') return 'S1';
    if (c.id === 'shop2') return 'S2';
    return label.trim().charAt(0).toUpperCase();
  }

  const PROFILE_COLORS = ['#3B82F6', '#10B981', '#F97316', '#A855F7', '#EC4899', '#06B6D4', '#EAB308', '#6366F1'];
  let editingProfileId = null;
  let selectedProfileColor = PROFILE_COLORS[0];
  let pendingCardConfirm = null;
  let activeProfileDragId = null;

  function clearProfileSearchFilter() {
    const inp = document.getElementById('profile-search-input');
    if (inp) {
      inp.value = '';
      renderProfileCardsList();
      inp.focus();
    }
  }

  function startProfilePointerDrag(ev, cardEl, cid) {
    if (ev.button !== 0) return;
    ev.preventDefault();
    ev.stopPropagation();
    const grid = document.getElementById('container-cards-grid');
    if (!grid) return;

    activeProfileDragId = cid;
    cardEl.classList.add('is-dragging');
    const scrollBox = cardEl.closest('.popover-body');
    let moved = false;

    const onMove = (mv) => {
      mv.preventDefault();
      if (scrollBox) {
        const sr = scrollBox.getBoundingClientRect();
        if (mv.clientY < sr.top + 38) scrollBox.scrollTop -= 12;
        else if (mv.clientY > sr.bottom - 38) scrollBox.scrollTop += 12;
      }
      const siblings = Array.from(grid.querySelectorAll('.c-card[data-draggable="1"]'));
      for (const sib of siblings) {
        if (sib === cardEl) continue;
        const r = sib.getBoundingClientRect();
        const midY = r.top + r.height / 2;
        if (mv.clientY >= r.top - 4 && mv.clientY <= r.bottom + 4) {
          if (mv.clientY < midY) {
            if (sib.previousElementSibling !== cardEl) {
              grid.insertBefore(cardEl, sib);
              moved = true;
            }
          } else if (cardEl.previousElementSibling !== sib) {
            grid.insertBefore(cardEl, sib.nextElementSibling);
            moved = true;
          }
          break;
        }
      }
    };

    const onUp = (upEv) => {
      upEv.preventDefault();
      window.removeEventListener('pointermove', onMove, true);
      window.removeEventListener('pointerup', onUp, true);
      window.removeEventListener('pointercancel', onUp, true);
      cardEl.classList.remove('is-dragging');
      setTimeout(() => { activeProfileDragId = null; }, 60);
      if (moved) {
        const ordered_ids = Array.from(grid.querySelectorAll('.c-card[data-draggable="1"]'))
          .map(el => el.getAttribute('data-cid'))
          .filter(Boolean);
        sendCmd({ type: 'reorder_containers', ordered_ids });
      }
    };

    window.addEventListener('pointermove', onMove, true);
    window.addEventListener('pointerup', onUp, true);
    window.addEventListener('pointercancel', onUp, true);
  }

  function renderColorSwatches() {
    const box = document.getElementById('profile-color-swatches');
    if (!box) return;
    box.innerHTML = '';
    PROFILE_COLORS.forEach(col => {
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'swatch-btn' + (col.toUpperCase() === selectedProfileColor.toUpperCase() ? ' selected' : '');
      b.style.background = col;
      b.onclick = () => {
        selectedProfileColor = col;
        renderColorSwatches();
      };
      box.appendChild(b);
    });
  }

  function openProfileEditor(profileObj) {
    const isEn = currentLang === 'en';
    const bar = document.getElementById('profile-editor-bar');
    const inp = document.getElementById('profile-name-input');
    const proxyInp = document.getElementById('profile-proxy-input');
    const proxyStatus = document.getElementById('proxy-test-status');
    const modeLbl = document.getElementById('profile-editor-mode');

    if (profileObj) {
      editingProfileId = profileObj.id;
      selectedProfileColor = profileObj.color || PROFILE_COLORS[0];
      inp.value = isEn ? profileObj.name_en : profileObj.name_vi;
      if (proxyInp) proxyInp.value = profileObj.proxy_url || '';
      modeLbl.textContent = isEn ? 'Edit Profile' : 'Sửa Hồ sơ';
    } else {
      editingProfileId = null;
      const nextColorIdx = (lastState && lastState.containers) ? (lastState.containers.length % PROFILE_COLORS.length) : 0;
      selectedProfileColor = PROFILE_COLORS[nextColorIdx];
      inp.value = '';
      if (proxyInp) proxyInp.value = '';
      modeLbl.textContent = isEn ? 'New Profile' : 'Tạo Hồ sơ mới';
    }
    if (proxyStatus) {
      proxyStatus.textContent = '';
      proxyStatus.style.color = 'var(--text-muted)';
    }
    inp.placeholder = isEn
      ? 'Profile name (e.g. Shop 3, TikTok, Work)...'
      : 'Tên Hồ sơ (VD: Shop Giày, TikTok 2, Kế toán)...';
    if (proxyInp) {
      proxyInp.placeholder = isEn
        ? 'Optional Proxy: ip:port:user:pass or socks5://ip:port'
        : 'Proxy tùy chọn: ip:port:user:pass hoặc socks5://ip:port';
    }
    const testBtn = document.getElementById('btn-test-proxy');
    if (testBtn) {
      testBtn.disabled = false;
      testBtn.textContent = isEn ? 'Test IP' : 'Kiểm tra IP';
    }
    document.getElementById('btn-save-profile').textContent = isEn ? 'Save' : 'Lưu';
    document.getElementById('btn-cancel-profile').textContent = isEn ? 'Cancel' : 'Hủy';
    renderColorSwatches();
    bar.classList.add('open');
    setTimeout(() => { inp.focus(); inp.select(); }, 20);
  }

  function closeProfileEditor() {
    editingProfileId = null;
    const bar = document.getElementById('profile-editor-bar');
    if (bar) bar.classList.remove('open');
  }

  function testCurrentEditorProxy() {
    const isEn = currentLang === 'en';
    const proxyInp = document.getElementById('profile-proxy-input');
    const proxyStatus = document.getElementById('proxy-test-status');
    const testBtn = document.getElementById('btn-test-proxy');
    const proxy = proxyInp ? (proxyInp.value || '').trim() : '';
    if (proxyStatus) {
      proxyStatus.style.color = '#8AB4F8';
      proxyStatus.textContent = isEn ? 'Probing exit IP...' : 'Đang kiểm tra IP đầu ra...';
    }
    if (testBtn) {
      testBtn.disabled = true;
      testBtn.textContent = isEn ? 'Testing...' : 'Đang đo...';
    }
    sendCmd({ type: 'test_proxy', proxy });
  }

  window.__bananaOnProxyTestResult = function(res) {
    const isEn = currentLang === 'en';
    const proxyStatus = document.getElementById('proxy-test-status');
    const testBtn = document.getElementById('btn-test-proxy');
    if (testBtn) {
      testBtn.disabled = false;
      testBtn.textContent = isEn ? 'Test IP' : 'Kiểm tra IP';
    }
    if (!proxyStatus || !res) return;
    const msg = isEn ? (res.message_en || '') : (res.message_vi || res.message_en || '');
    proxyStatus.style.color = res.ok ? '#34D399' : '#F87171';
    proxyStatus.textContent = msg;
    proxyStatus.title = msg;
  };

  function saveProfileEditor() {
    const inp = document.getElementById('profile-name-input');
    const proxyInp = document.getElementById('profile-proxy-input');
    const name = (inp.value || '').trim();
    const proxy = proxyInp ? (proxyInp.value || '').trim() : '';
    if (!name) {
      inp.focus();
      return;
    }
    if (editingProfileId) {
      sendCmd({ type: 'update_container', id: editingProfileId, name, color: selectedProfileColor, proxy });
    } else {
      sendCmd({ type: 'create_container', name, color: selectedProfileColor, proxy });
    }
    closeProfileEditor();
  }

  document.getElementById('profile-name-input').addEventListener('keydown', (e) => {
    if (e.key === 'Enter') saveProfileEditor();
    else if (e.key === 'Escape') closeProfileEditor();
  });
  document.getElementById('profile-proxy-input').addEventListener('keydown', (e) => {
    if (e.key === 'Enter') saveProfileEditor();
    else if (e.key === 'Escape') closeProfileEditor();
  });
  document.getElementById('profile-search-input').addEventListener('keydown', (e) => {
    if (e.key === 'Escape') {
      if (e.target.value) {
        e.preventDefault();
        e.stopPropagation();
        clearProfileSearchFilter();
      }
    } else if (e.key === 'Enter' && lastState && lastState.containers) {
      const q = (e.target.value || '').trim().toLowerCase();
      if (!q) return;
      const hit = lastState.containers.find(c =>
        `${c.name_en || ''} ${c.name_vi || ''} ${c.badge || ''} ${c.proxy_badge || ''}`.toLowerCase().includes(q)
      );
      if (hit) {
        e.preventDefault();
        e.target.value = '';
        sendCmd({ type: 'new_tab_in_container', container_id: hit.id });
      }
    }
  });

  function triggerBrowserImport(sourceId) {
    const chk = document.getElementById('chk-import-profiles');
    const import_profiles = chk ? !!chk.checked : true;
    sendCmd({ type: 'import_browser_data', source: sourceId, import_profiles });
  }

  function submitCustomBrowserImport() {
    const inp = document.getElementById('import-custom-path');
    const val = inp ? (inp.value || '').trim() : '';
    if (!val) {
      if (inp) inp.focus();
      return;
    }
    triggerBrowserImport(val);
  }

  window.__bananaOnImportResult = function(rep) {
    const isEn = currentLang === 'en';
    const msgEl = document.getElementById('import-status-msg');
    if (!msgEl || !rep) return;
    msgEl.style.color = rep.ok ? '#34D399' : '#F87171';
    msgEl.textContent = isEn ? (rep.message_en || '') : (rep.message_vi || rep.message_en || '');
  };

  let visibleBarNodeCount = 0;
  let cachedBarNodesTotal = 0;

  function openNativeBookmarkPopup(anchorEl, kind, folder, startIndex) {
    if (!anchorEl) return;
    const r = anchorEl.getBoundingClientRect();
    sendCmd({
      type: 'open_bookmark_menu',
      kind,
      folder: folder || '',
      start_index: startIndex || 0,
      x: Math.round(r.left),
      y: Math.round(r.bottom + 2)
    });
  }

  function openOverflowBookmarkMenu(anchorEl) {
    openNativeBookmarkPopup(anchorEl, 'overflow', '', visibleBarNodeCount);
  }

  function createBookmarkFaviconNode(url) {
    const wrap = document.createElement('span');
    wrap.style.display = 'inline-flex';
    wrap.style.alignItems = 'center';
    wrap.style.justifyContent = 'center';
    wrap.style.width = '14px';
    wrap.style.height = '14px';
    wrap.style.flexShrink = '0';
    try {
      const host = new URL(url).hostname;
      if (host && host.includes('.')) {
        const img = document.createElement('img');
        img.src = `https://www.google.com/s2/favicons?domain=${encodeURIComponent(host)}&sz=32`;
        img.alt = '';
        img.decoding = 'async';
        img.onerror = () => {
          wrap.innerHTML = fallbackSvgForUrl(url, '');
        };
        wrap.appendChild(img);
        return wrap;
      }
    } catch (_) {}
    wrap.innerHTML = fallbackSvgForUrl(url, '');
    return wrap;
  }

  function recalculateBookmarksBarOverflow() {
    const bmBar = document.getElementById('bookmarks-bar');
    const bmStrip = document.getElementById('bm-strip');
    const ovBtn = document.getElementById('bm-overflow-btn');
    const ovLbl = document.getElementById('bm-overflow-lbl');
    const rightSep = document.getElementById('bm-right-sep');
    const otherBtn = document.getElementById('bm-other-btn');
    if (!bmBar || !bmStrip || !ovBtn || !ovLbl || !document.body.classList.contains('has-bm-bar')) return;

    const pills = Array.from(bmStrip.children);
    const total = cachedBarNodesTotal;
    if (total === 0) {
      ovBtn.style.display = 'none';
      visibleBarNodeCount = 0;
      if (rightSep) rightSep.style.display = (otherBtn && otherBtn.style.display !== 'none') ? 'block' : 'none';
      return;
    }

    // Pass 1: check if 100% of bar nodes fit without showing the `»` overflow button
    ovBtn.style.display = 'none';
    pills.forEach(p => { p.style.display = 'inline-flex'; });

    const fullAvailW = bmStrip.clientWidth;
    if (total <= pills.length) {
      let sumW = 0;
      for (let i = 0; i < pills.length; i++) {
        sumW += (i > 0 ? 3 : 0) + pills[i].offsetWidth;
      }
      if (sumW <= fullAvailW) {
        visibleBarNodeCount = total;
        if (rightSep) rightSep.style.display = (otherBtn && otherBtn.style.display !== 'none') ? 'block' : 'none';
        return;
      }
    }

    // Pass 2: show `»` button first so Flexbox reserves its exact width, then fit whole pills cleanly!
    ovLbl.textContent = `${total}`;
    ovBtn.style.display = 'inline-flex';
    const constrainedW = bmStrip.clientWidth;
    let usedW = 0;
    let fitCount = 0;
    for (let i = 0; i < pills.length; i++) {
      const nextW = usedW + (i > 0 ? 3 : 0) + pills[i].offsetWidth;
      if (nextW <= constrainedW || (i === 0 && constrainedW >= 44)) {
        pills[i].style.display = 'inline-flex';
        usedW = nextW;
        fitCount = i + 1;
      } else {
        pills[i].style.display = 'none';
      }
    }
    visibleBarNodeCount = fitCount;
    const hiddenCount = Math.max(1, total - fitCount);
    ovLbl.textContent = `${hiddenCount}`;
    const isEn = currentLang === 'en';
    ovBtn.title = isEn
      ? `${hiddenCount} more bookmark(s) / folder(s) — Click to open dropdown`
      : `Còn ${hiddenCount} dấu trang / thư mục bị ẩn — Bấm để xổ danh sách`;
    if (rightSep) rightSep.style.display = 'block';
  }

  window.__bananaFocusBookmarkSearch = function(query) {
    const inp = document.getElementById('bm-search-input');
    if (inp) {
      inp.value = query || '';
      renderBookmarksManagerList();
      setTimeout(() => { inp.focus(); inp.select(); }, 30);
    }
  };

  if (typeof ResizeObserver !== 'undefined') {
    let bmResizeRaf = 0;
    const ro = new ResizeObserver(() => {
      cancelAnimationFrame(bmResizeRaf);
      bmResizeRaf = requestAnimationFrame(recalculateBookmarksBarOverflow);
    });
    const barEl = document.getElementById('bookmarks-bar');
    if (barEl) ro.observe(barEl);
  } else {
    window.addEventListener('resize', recalculateBookmarksBarOverflow);
  }

  let bmManagerScope = 'profile'; // 'profile' | 'all'
  let bmFolderFilter = '';
  let editingBookmarkId = null;
  let folderModalMode = '';
  let folderModalTarget = '';
  let historyScope = 'profile';

  function openBarNewFolderModal() {
    sendCmd({ type: 'toggle_deck', tab: 'bookmarks' });
    setTimeout(() => {
      window.__bananaOpenFolderModal('create', '');
    }, 35);
  }

  function closeBmInlineEditor() {
    editingBookmarkId = null;
    folderModalMode = '';
    folderModalTarget = '';
    const box = document.getElementById('bm-inline-editor');
    if (box) box.classList.remove('open');
  }

  window.__bananaOpenBookmarkEditor = function(bmId) {
    if (!lastState) return;
    const isEn = currentLang === 'en';
    const bm = (lastState.bookmarks || []).find(x => x.id === bmId);
    if (!bm) return;
    editingBookmarkId = bm.id;
    folderModalMode = 'bookmark';

    const box = document.getElementById('bm-inline-editor');
    document.getElementById('bm-editor-hdr').textContent = isEn
      ? '★ Edit Bookmark & Choose Folder'
      : '★ Chỉnh sửa Dấu trang & Chọn Thư mục';
    document.getElementById('bm-ed-bookmark-fields').style.display = 'flex';
    document.getElementById('bm-ed-folder-only').style.display = 'none';
    document.getElementById('bm-ed-folder-delete').style.display = 'none';

    document.getElementById('bm-ed-title').value = bm.title || '';
    document.getElementById('bm-ed-url').value = bm.url || '';
    document.getElementById('bm-ed-folder').value = bm.folder || '';
    document.getElementById('bm-ed-folder').placeholder = isEn
      ? 'Blank = Top Bar, or type new folder (e.g. Work/Shop 1)...'
      : 'Để trống = Thanh chính, hoặc gõ tên Thư mục mới (VD: Bán hàng/Shop 1)...';
    document.getElementById('bm-ed-folder-lbl').textContent = isEn
      ? '1-click pick folder (or type a new folder below):'
      : 'Chọn nhanh Thư mục có sẵn (hoặc gõ tên Thư mục mới bên dưới):';
    document.getElementById('bm-ed-remove-btn').textContent = isEn ? '🗑 Remove' : '🗑 Bỏ lưu';
    document.getElementById('bm-ed-cancel-btn').textContent = isEn ? 'Done' : 'Đóng';
    document.getElementById('bm-ed-save-btn').textContent = isEn ? 'Save' : 'Lưu';

    const picks = document.getElementById('bm-ed-folder-picks');
    picks.innerHTML = '';
    const folders = ['', ...((lastState && lastState.profile_bookmark_folders) || [])];
    if (!folders.some(f => f.toLowerCase() === 'other')) folders.push('Other');

    const renderPickChips = () => {
      const curVal = (document.getElementById('bm-ed-folder').value || '').trim().toLowerCase();
      picks.innerHTML = '';
      folders.forEach(f => {
        const chip = document.createElement('button');
        chip.type = 'button';
        chip.className = 'bm-fchip' + (f.toLowerCase() === curVal ? ' active' : '');
        chip.textContent = f === ''
          ? (isEn ? '★ Top Bar' : '★ Thanh chính')
          : (f.toLowerCase() === 'other' ? (isEn ? '📁 Other' : '📁 Khác') : `📁 ${f}`);
        chip.onclick = () => {
          document.getElementById('bm-ed-folder').value = f;
          renderPickChips();
        };
        picks.appendChild(chip);
      });
    };
    renderPickChips();
    document.getElementById('bm-ed-folder').oninput = renderPickChips;

    box.classList.add('open');
    setTimeout(() => document.getElementById('bm-ed-folder').focus(), 25);
  };

  function saveBmInlineEditor() {
    if (!editingBookmarkId) return;
    const title = (document.getElementById('bm-ed-title').value || '').trim();
    const url = (document.getElementById('bm-ed-url').value || '').trim();
    const folder = (document.getElementById('bm-ed-folder').value || '').trim();
    if (!url) {
      document.getElementById('bm-ed-url').focus();
      return;
    }
    sendCmd({ type: 'update_bookmark', id: editingBookmarkId, title, url, folder });
    closeBmInlineEditor();
  }

  function removeEditingBookmark() {
    if (!editingBookmarkId) return;
    sendCmd({ type: 'delete_bookmark', id: editingBookmarkId });
    closeBmInlineEditor();
  }

  window.__bananaOpenFolderModal = function(mode, targetFolder) {
    const isEn = currentLang === 'en';
    folderModalMode = mode;
    folderModalTarget = targetFolder || '';
    editingBookmarkId = null;

    const box = document.getElementById('bm-inline-editor');
    document.getElementById('bm-ed-bookmark-fields').style.display = 'none';
    const fOnly = document.getElementById('bm-ed-folder-only');
    const fDel = document.getElementById('bm-ed-folder-delete');
    const inp = document.getElementById('bm-ed-folder-name-inp');

    if (mode === 'delete') {
      fOnly.style.display = 'none';
      fDel.style.display = 'flex';
      document.getElementById('bm-editor-hdr').textContent = isEn
        ? `🗑 Delete Folder "${folderModalTarget}"`
        : `🗑 Xóa thư mục "${folderModalTarget}"`;
      document.getElementById('bm-ed-fdel-msg').textContent = isEn
        ? `How would you like to remove folder "${folderModalTarget}"?`
        : `Thư mục "${folderModalTarget}" đang có dấu trang bên trong. Anh muốn xử lý thế nào?`;
      document.getElementById('bm-ed-fdel-keep').textContent = isEn
        ? 'Keep Bookmarks (Move out)'
        : 'Giữ dấu trang (Đưa ra ngoài)';
      document.getElementById('bm-ed-fdel-wipe').textContent = isEn
        ? 'Delete Folder & Bookmarks'
        : 'Xóa cả thư mục & dấu trang';
      box.classList.add('open');
      return;
    }

    fDel.style.display = 'none';
    fOnly.style.display = 'flex';
    document.getElementById('bm-ed-fcancel').textContent = isEn ? 'Cancel' : 'Hủy';
    document.getElementById('bm-ed-folder-hint').textContent = isEn
      ? 'Tip: Use "/" to create nested folders (e.g. Sales/Shopee).'
      : 'Mẹo: Dùng dấu "/" để tạo thư mục con nhiều cấp (VD: Bán hàng/Shopee).';

    if (mode === 'rename') {
      document.getElementById('bm-editor-hdr').textContent = isEn
        ? `✎ Rename Folder "${folderModalTarget}"`
        : `✎ Đổi tên thư mục "${folderModalTarget}"`;
      inp.value = folderModalTarget;
      document.getElementById('bm-ed-fsave').textContent = isEn ? 'Rename' : 'Lưu tên mới';
    } else if (mode === 'subfolder') {
      document.getElementById('bm-editor-hdr').textContent = isEn
        ? `📁+ New Subfolder in "${folderModalTarget}"`
        : `📁+ Tạo thư mục con trong "${folderModalTarget}"`;
      inp.value = `${folderModalTarget}/`;
      document.getElementById('bm-ed-fsave').textContent = isEn ? 'Create' : 'Tạo thư mục';
    } else {
      document.getElementById('bm-editor-hdr').textContent = isEn
        ? '📁+ Create Bookmark Folder'
        : '📁+ Tạo Thư Mục Dấu Trang Mới';
      inp.value = '';
      inp.placeholder = isEn ? 'Folder name (e.g. Work, Shop, News)...' : 'Nhập tên thư mục (VD: Bán hàng, Công việc, Tin tức)...';
      document.getElementById('bm-ed-fsave').textContent = isEn ? 'Create Folder' : 'Tạo thư mục';
    }

    box.classList.add('open');
    setTimeout(() => {
      inp.focus();
      if (mode === 'rename') inp.select();
      else inp.setSelectionRange(inp.value.length, inp.value.length);
    }, 25);
  };

  function submitFolderModalAction() {
    const inp = document.getElementById('bm-ed-folder-name-inp');
    const val = (inp.value || '').trim().replace(/^\/+|\/+$/g, '');
    if (!val) {
      inp.focus();
      return;
    }
    if (folderModalMode === 'rename') {
      sendCmd({ type: 'rename_bookmark_folder', old_folder: folderModalTarget, new_folder: val });
      if (bmFolderFilter.toLowerCase() === folderModalTarget.toLowerCase()) bmFolderFilter = val;
    } else {
      sendCmd({ type: 'create_bookmark_folder', folder: val });
    }
    closeBmInlineEditor();
  }

  function confirmDeleteFolder(deleteItems) {
    if (!folderModalTarget) return;
    sendCmd({ type: 'delete_bookmark_folder', folder: folderModalTarget, delete_items: !!deleteItems });
    if (bmFolderFilter.toLowerCase() === folderModalTarget.toLowerCase()) bmFolderFilter = '';
    closeBmInlineEditor();
  }

  ['bm-ed-title', 'bm-ed-url', 'bm-ed-folder'].forEach(id => {
    const el = document.getElementById(id);
    if (el) {
      el.addEventListener('keydown', (e) => {
        if (e.key === 'Enter') saveBmInlineEditor();
        else if (e.key === 'Escape') closeBmInlineEditor();
      });
    }
  });
  document.getElementById('bm-ed-folder-name-inp').addEventListener('keydown', (e) => {
    if (e.key === 'Enter') submitFolderModalAction();
    else if (e.key === 'Escape') closeBmInlineEditor();
  });

  function setBookmarkManagerScope(scope) {
    bmManagerScope = scope === 'all' ? 'all' : 'profile';
    if (bmManagerScope === 'all') bmFolderFilter = '';
    const pBtn = document.getElementById('bm-scope-profile-btn');
    const aBtn = document.getElementById('bm-scope-all-btn');
    if (pBtn) pBtn.classList.toggle('active-gold', bmManagerScope === 'profile');
    if (aBtn) aBtn.classList.toggle('active-gold', bmManagerScope === 'all');
    renderBookmarksManagerList();
  }

  function renderBookmarkFolderChips() {
    const strip = document.getElementById('bm-folder-strip');
    if (!strip || !lastState) return;
    const isEn = currentLang === 'en';
    const folders = lastState.profile_bookmark_folders || [];
    const newFolderBtn = document.getElementById('btn-bm-new-folder');
    if (newFolderBtn) newFolderBtn.textContent = isEn ? '📁+ Folder' : '📁+ Thư mục';
    const barNewFolderBtn = document.getElementById('bm-new-folder-bar-btn');
    if (barNewFolderBtn) {
      barNewFolderBtn.title = isEn ? 'Create New Bookmark Folder' : 'Tạo thư mục Dấu trang mới';
    }

    if (bmManagerScope === 'all' || folders.length === 0) {
      strip.style.display = 'none';
      return;
    }
    strip.style.display = 'flex';
    strip.innerHTML = '';

    const allChip = document.createElement('button');
    allChip.type = 'button';
    allChip.className = 'bm-fchip' + (bmFolderFilter === '' ? ' active' : '');
    allChip.textContent = isEn ? 'All' : 'Tất cả';
    allChip.onclick = () => {
      bmFolderFilter = '';
      renderBookmarksManagerList();
    };
    strip.appendChild(allChip);

    folders.forEach(f => {
      const chip = document.createElement('div');
      chip.className = 'bm-fchip' + (bmFolderFilter.toLowerCase() === f.toLowerCase() ? ' active' : '');
      chip.onclick = () => {
        bmFolderFilter = (bmFolderFilter.toLowerCase() === f.toLowerCase()) ? '' : f;
        renderBookmarksManagerList();
      };

      const lbl = document.createElement('span');
      lbl.textContent = `📁 ${f}`;
      chip.appendChild(lbl);

      const ren = document.createElement('button');
      ren.type = 'button';
      ren.className = 'bm-fchip-mini';
      ren.title = isEn ? 'Rename folder' : 'Đổi tên thư mục';
      ren.textContent = '✎';
      ren.onclick = (ev) => {
        ev.stopPropagation();
        window.__bananaOpenFolderModal('rename', f);
      };
      chip.appendChild(ren);

      const del = document.createElement('button');
      del.type = 'button';
      del.className = 'bm-fchip-mini';
      del.title = isEn ? 'Delete folder' : 'Xóa thư mục';
      del.textContent = '✕';
      del.onclick = (ev) => {
        ev.stopPropagation();
        const activeCid = lastState.active_bookmark_container_id || 'personal';
        const fLow = f.toLowerCase();
        const hasBms = (lastState.bookmarks || []).some(b => {
          if ((b.container_id || 'personal') !== activeCid) return false;
          const bf = (b.folder || '').toLowerCase();
          return bf === fLow || bf.startsWith(fLow + '/');
        });
        if (!hasBms) {
          sendCmd({ type: 'delete_bookmark_folder', folder: f, delete_items: false });
          if (bmFolderFilter.toLowerCase() === fLow) bmFolderFilter = '';
        } else {
          window.__bananaOpenFolderModal('delete', f);
        }
      };
      chip.appendChild(del);

      strip.appendChild(chip);
    });
  }

  // ================= ZERO-BLOAT FRECENCY HISTORY PANEL (Ctrl+H / ⌘+Y) =================
  window.__bananaFocusHistorySearch = function() {
    const inp = document.getElementById('history-search-input');
    if (inp) {
      inp.focus();
      inp.select();
    }
  };

  function setHistoryScope(scope) {
    historyScope = scope === 'all' ? 'all' : 'profile';
    const pBtn = document.getElementById('hist-scope-profile-btn');
    const aBtn = document.getElementById('hist-scope-all-btn');
    if (pBtn) pBtn.classList.toggle('active-gold', historyScope === 'profile');
    if (aBtn) aBtn.classList.toggle('active-gold', historyScope === 'all');
    renderHistoryManagerList();
  }

  let confirmClearAllHistTimer = null;
  let waitingClearAllHistConfirm = false;
  function triggerClearAllHistoryConfirm(btn) {
    const isEn = currentLang === 'en';
    if (waitingClearAllHistConfirm) {
      waitingClearAllHistConfirm = false;
      clearTimeout(confirmClearAllHistTimer);
      btn.textContent = isEn ? 'All' : 'Tất cả';
      sendCmd({ type: 'clear_history', scope: 'all' });
    } else {
      waitingClearAllHistConfirm = true;
      btn.textContent = isEn ? 'Confirm?' : 'Xác nhận?';
      clearTimeout(confirmClearAllHistTimer);
      confirmClearAllHistTimer = setTimeout(() => {
        waitingClearAllHistConfirm = false;
        btn.textContent = currentLang === 'en' ? 'All' : 'Tất cả';
      }, 3200);
    }
  }

  function renderHistoryManagerList() {
    const box = document.getElementById('history-manager-list');
    if (!box || !lastState) return;
    const isEn = currentLang === 'en';
    const allHist = lastState.history || [];
    const totalCount = Number(lastState.total_history_count || allHist.length);
    const activeCid = lastState.active_bookmark_container_id || 'personal';
    const containers = lastState.containers || [];
    const activeTab = (lastState.tabs || []).find(t => t.id === lastState.active_tab_id);
    const isPrivateTab = !!(activeTab && activeTab.container_id === 'private');

    const hdr = document.getElementById('hist-count-hdr');
    if (hdr) {
      hdr.textContent = isEn ? `Browsing History (${totalCount})` : `Lịch Sử Duyệt Web (${totalCount})`;
    }
    const privBadge = document.getElementById('hist-privacy-badge');
    if (privBadge) {
      privBadge.textContent = isPrivateTab
        ? (isEn ? 'Private: 0 Recording' : 'Ẩn danh: 0 ghi lịch sử')
        : (isEn ? 'Local Only · 0 Cloud' : 'Lưu nội bộ · 0 Cloud');
    }
    const pProf = containers.find(c => c.id === activeCid) || containers[0];
    const pName = pProf ? (isEn ? pProf.name_en : pProf.name_vi) : activeCid;
    const profHistCnt = allHist.filter(h => (h.container_id || 'personal') === activeCid).length;
    const pBtn = document.getElementById('hist-scope-profile-btn');
    const aBtn = document.getElementById('hist-scope-all-btn');
    if (pBtn) {
      pBtn.textContent = `${pName} (${profHistCnt})`;
      pBtn.classList.toggle('active-gold', historyScope === 'profile');
    }
    if (aBtn) {
      aBtn.textContent = isEn ? `All Profiles (${allHist.length})` : `Tất cả Hồ sơ (${allHist.length})`;
      aBtn.classList.toggle('active-gold', historyScope === 'all');
    }
    const sInp = document.getElementById('history-search-input');
    if (sInp) {
      sInp.placeholder = isEn ? 'Search visited pages by title or domain...' : 'Tìm trang đã xem theo tiêu đề hoặc tên miền...';
    }
    document.getElementById('hist-clear-lbl').textContent = isEn ? 'Clear:' : 'Xóa nhanh:';
    document.getElementById('btn-hist-clr-1h').textContent = isEn ? '1h' : '1 giờ';
    document.getElementById('btn-hist-clr-24h').textContent = isEn ? '24h' : '24 giờ';
    document.getElementById('btn-hist-clr-prof').textContent = isEn ? 'Profile' : 'Hồ sơ này';
    if (!waitingClearAllHistConfirm) {
      document.getElementById('btn-hist-clr-all').textContent = isEn ? 'All' : 'Tất cả';
    }

    const scoped = historyScope === 'all'
      ? allHist
      : allHist.filter(h => (h.container_id || 'personal') === activeCid);
    const q = ((sInp && sInp.value) || '').trim().toLowerCase();
    const filtered = q
      ? scoped.filter(h => `${h.title || ''} ${h.url || ''} ${h.host || ''}`.toLowerCase().includes(q))
      : scoped;

    if (filtered.length === 0) {
      box.innerHTML = `<div style="color:var(--text-dim);padding:10px 4px;font-size:11.5px;line-height:1.45">${
        q
          ? (isEn ? 'No history entries match your search.' : 'Không có lịch sử nào khớp từ khóa.')
          : (isEn
              ? 'No browsing history recorded in this profile yet. Visit any website to unlock smart Omnibox autocomplete!'
              : 'Chưa có lịch sử duyệt web trong Hồ sơ này. Các trang anh ghé thăm sẽ tự động gợi ý thông minh ngay trên thanh địa chỉ!')
      }</div>`;
      return;
    }

    box.innerHTML = '';
    filtered.slice(0, 160).forEach(h => {
      const hCid = h.container_id || 'personal';
      const row = document.createElement('div');
      row.className = 'log-row';
      row.style.alignItems = 'center';
      row.style.justifyContent = 'space-between';
      row.style.cursor = 'pointer';
      row.style.padding = '5px 0';
      row.onclick = () => sendCmd({ type: 'open_bookmark_in_container', container_id: hCid, url: h.url });

      const left = document.createElement('div');
      left.style.display = 'flex';
      left.style.alignItems = 'center';
      left.style.gap = '7px';
      left.style.minWidth = '0';
      left.style.flex = '1';

      left.appendChild(createBookmarkFaviconNode(h.url));

      if (historyScope === 'all') {
        const ownerProf = containers.find(c => c.id === hCid);
        if (ownerProf) {
          const dot = document.createElement('span');
          dot.style.width = '7px';
          dot.style.height = '7px';
          dot.style.borderRadius = '50%';
          dot.style.background = ownerProf.color || '#3B82F6';
          dot.style.flexShrink = '0';
          dot.title = isEn ? ownerProf.name_en : ownerProf.name_vi;
          left.appendChild(dot);
        }
      }

      const textWrap = document.createElement('div');
      textWrap.style.minWidth = '0';
      textWrap.style.flex = '1';
      textWrap.style.overflow = 'hidden';

      const tLine = document.createElement('div');
      tLine.style.fontSize = '12px';
      tLine.style.color = 'var(--text-main)';
      tLine.style.overflow = 'hidden';
      tLine.style.textOverflow = 'ellipsis';
      tLine.style.whiteSpace = 'nowrap';
      tLine.textContent = h.title || h.host || h.url;
      tLine.title = `${h.title}\n${h.url}`;
      textWrap.appendChild(tLine);

      const subLine = document.createElement('div');
      subLine.style.fontSize = '10px';
      subLine.style.fontFamily = 'var(--mono)';
      subLine.style.color = 'var(--text-muted)';
      subLine.style.overflow = 'hidden';
      subLine.style.textOverflow = 'ellipsis';
      subLine.style.whiteSpace = 'nowrap';
      const timeStr = formatDownloadTimestamp(h.last_visited, isEn);
      const cntStr = (h.visit_count || 1) > 1 ? ` · ${h.visit_count}×` : '';
      subLine.textContent = `${h.host || compactUrlForDisplay(h.url)}${cntStr}${timeStr ? ' · ' + timeStr : ''}`;
      textWrap.appendChild(subLine);

      left.appendChild(textWrap);
      row.appendChild(left);

      const delBtn = document.createElement('button');
      delBtn.className = 'c-act-btn';
      delBtn.style.flexShrink = '0';
      delBtn.title = isEn ? 'Delete from history' : 'Xóa mục này khỏi lịch sử';
      delBtn.textContent = '✕';
      delBtn.onclick = (ev) => {
        ev.stopPropagation();
        sendCmd({ type: 'remove_history_item', id: h.id });
      };
      row.appendChild(delBtn);

      box.appendChild(row);
    });
  }

  function renderBookmarksManagerList() {
    const box = document.getElementById('bm-manager-list');
    if (!box || !lastState) return;
    const isEn = currentLang === 'en';
    const all = lastState.bookmarks || [];
    const activeBmCid = lastState.active_bookmark_container_id || 'personal';
    const containers = lastState.containers || [];
    renderBookmarkFolderChips();
    const scoped = bmManagerScope === 'all'
      ? all
      : all.filter(b => {
          if ((b.container_id || 'personal') !== activeBmCid) return false;
          if (!bmFolderFilter) return true;
          const bf = (b.folder || '').toLowerCase();
          const ff = bmFolderFilter.toLowerCase();
          return bf === ff || bf.startsWith(ff + '/');
        });
    const q = ((document.getElementById('bm-search-input') || {}).value || '').trim().toLowerCase();
    const filtered = q
      ? scoped.filter(b => (b.title || '').toLowerCase().includes(q) || (b.url || '').toLowerCase().includes(q) || (b.folder || '').toLowerCase().includes(q))
      : scoped;

    if (filtered.length === 0) {
      box.innerHTML = `<div style="color:var(--text-dim);padding:6px 2px;font-size:11.5px">${
        scoped.length === 0
          ? (isEn
              ? (all.length > 0
                  ? 'No bookmarks in this profile yet. Switch to "All Profiles" above or press Ctrl+D to save pages here!'
                  : 'No bookmarks yet. Click Import on Brave / Chrome above or press Ctrl+D on any site!')
              : (all.length > 0
                  ? 'Hồ sơ này chưa có dấu trang nào. Bấm "Tất cả Hồ sơ" phía trên để tìm xuyên hồ sơ hoặc nhấn Ctrl+D để lưu trang vào Hồ sơ này!'
                  : 'Chưa có dấu trang nào. Bấm Nhập từ Brave / Chrome phía trên hoặc nhấn Ctrl+D trên trang web bất kỳ!'))
          : (isEn ? 'No matching bookmarks found.' : 'Không tìm thấy dấu trang khớp từ khóa.')
      }</div>`;
      return;
    }

    box.innerHTML = '';
    filtered.slice(0, 250).forEach(b => {
      const bCid = b.container_id || 'personal';
      const row = document.createElement('div');
      row.className = 'log-row';
      row.style.alignItems = 'center';
      row.style.justifyContent = 'space-between';
      row.style.cursor = 'pointer';
      row.onclick = () => sendCmd({ type: 'open_bookmark_in_container', container_id: bCid, url: b.url });

      const left = document.createElement('div');
      left.style.overflow = 'hidden';
      left.style.textOverflow = 'ellipsis';
      left.style.display = 'flex';
      left.style.alignItems = 'center';
      left.style.gap = '6px';
      left.style.minWidth = '0';

      if (bmManagerScope === 'all') {
        const ownerProf = containers.find(c => c.id === bCid);
        const pSpan = document.createElement('span');
        const pCol = ownerProf ? ownerProf.color : '#8AB4F8';
        const pName = ownerProf ? (isEn ? ownerProf.name_en : ownerProf.name_vi) : bCid;
        pSpan.style.color = pCol;
        pSpan.style.fontSize = '10px';
        pSpan.style.fontWeight = '600';
        pSpan.style.padding = '1px 5px';
        pSpan.style.borderRadius = '999px';
        pSpan.style.border = `1px solid ${pCol}55`;
        pSpan.style.flexShrink = '0';
        pSpan.textContent = `● ${pName}`;
        left.appendChild(pSpan);
      }

      if (b.folder) {
        const fSpan = document.createElement('span');
        fSpan.style.color = '#F5C518';
        fSpan.style.fontSize = '10px';
        fSpan.style.fontFamily = 'var(--mono)';
        fSpan.style.flexShrink = '0';
        fSpan.textContent = `[${b.folder}]`;
        left.appendChild(fSpan);
      }

      const tSpan = document.createElement('span');
      tSpan.style.color = 'var(--text-main)';
      tSpan.style.fontSize = '12px';
      tSpan.style.overflow = 'hidden';
      tSpan.style.textOverflow = 'ellipsis';
      tSpan.textContent = b.title || b.url;
      tSpan.title = `${b.title}\n${b.url}`;
      left.appendChild(tSpan);

      const acts = document.createElement('div');
      acts.style.display = 'flex';
      acts.style.alignItems = 'center';
      acts.style.gap = '2px';
      acts.style.flexShrink = '0';

      const editBtn = document.createElement('button');
      editBtn.className = 'c-act-btn';
      editBtn.title = isEn ? 'Edit title or move to folder' : 'Sửa tên hoặc chuyển vào Thư mục';
      editBtn.textContent = '✎';
      editBtn.onclick = (ev) => {
        ev.stopPropagation();
        window.__bananaOpenBookmarkEditor(b.id);
      };
      acts.appendChild(editBtn);

      const delBtn = document.createElement('button');
      delBtn.className = 'c-act-btn';
      delBtn.title = isEn ? 'Remove bookmark' : 'Xóa dấu trang';
      delBtn.textContent = '✕';
      delBtn.onclick = (ev) => {
        ev.stopPropagation();
        sendCmd({ type: 'delete_bookmark', id: b.id });
      };
      acts.appendChild(delBtn);

      row.appendChild(left);
      row.appendChild(acts);
      box.appendChild(row);
    });
  }

  function copyMcpConfigSnippet(kind) {
    const isEn = currentLang === 'en';
    if (!lastState || !lastState.mcp) return;
    const txt = kind === 'cli'
      ? (lastState.mcp.claude_cli_command || '')
      : (lastState.mcp.config_json_snippet || '');
    if (!txt) return;
    const onCopied = () => {
      window.__bananaShowToast(kind === 'cli'
        ? (isEn ? '📋 Copied `claude mcp add bab-browser` command!' : '📋 Đã copy lệnh `claude mcp add bab-browser`!')
        : (isEn ? '📋 Copied Bab MCP JSON config for Claude / Cursor / Antigravity!' : '📋 Đã copy cấu hình JSON Bab MCP cho Claude / Cursor / Antigravity!'));
    };
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(txt).then(onCopied).catch(() => {
        const ta = document.createElement('textarea');
        ta.value = txt;
        document.body.appendChild(ta);
        ta.select();
        document.execCommand('copy');
        ta.remove();
        onCopied();
      });
    } else {
      const ta = document.createElement('textarea');
      ta.value = txt;
      document.body.appendChild(ta);
      ta.select();
      document.execCommand('copy');
      ta.remove();
      onCopied();
    }
  }

  function dnsDisplayLabel(mode, isEn) {
    switch ((mode || 'off').toLowerCase()) {
      case 'cloudflare': return '1.1.1.1';
      case 'adguard': return 'AdGuard';
      case 'google': return '8.8.8.8';
      default: return isEn ? 'System' : 'Mặc định';
    }
  }

  window.__bananaApplyState = function(state) {
    lastState = state;
    if (state.platform) {
      const nextMac = state.platform === 'macos';
      if (nextMac !== isMacPlatform) {
        isMacPlatform = nextMac;
        document.body.classList.toggle('is-macos', isMacPlatform);
        applyI18n();
      }
    }
    if (state.language && state.language !== currentLang) {
      currentLang = state.language;
      applyI18n();
    } else {
      const segEn = document.getElementById('seg-lang-en');
      const segVi = document.getElementById('seg-lang-vi');
      if (segEn) segEn.classList.toggle('active', currentLang === 'en');
      if (segVi) segVi.classList.toggle('active', currentLang === 'vi');
    }
    if (state.theme) {
      applyThemeVisuals(state.theme);
    }
    const isEn = currentLang === 'en';

    const isMax = !!state.is_maximized;
    document.body.classList.toggle('is-maximized', isMax);
    const maxBtn = document.getElementById('win-max-btn');
    if (maxBtn) {
      maxBtn.title = isMax ? 'Restore Down' : 'Maximize';
      maxBtn.innerHTML = isMax
        ? '<svg width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1.1"><rect x="0.8" y="2.6" width="6.6" height="6.6" rx="0.8"/><path d="M2.6 2.6V1.2c0-.4.3-.7.7-.7h5.2c.4 0 .7.3.7.7v5.2c0 .4-.3.7-.7.7H7.4"/></svg>'
        : '<svg width="10" height="10" viewBox="0 0 10 10" fill="none" stroke="currentColor" stroke-width="1.15"><rect x="0.7" y="0.7" width="8.6" height="8.6" rx="1"/></svg>';
    }

    const activeTab = state.tabs.find(t => t.id === state.active_tab_id);
    const isLiveWeb = !!(activeTab && activeTab.url !== 'banana://newtab' && !activeTab.hibernated);
    document.body.classList.toggle('live-web', isLiveWeb);

    // Popover / Side Panel visibility & contextual active toolbar icon highlighting
    const deck = document.getElementById('command-deck');
    deck.classList.toggle('open', !!state.deck_open);
    document.body.classList.toggle('deck-open', !!state.deck_open);
    if (!state.deck_open) fromMenu = false;

    const activePane = state.deck_tab || 'menu';
    switchDeckTab(activePane);

    document.getElementById('menu-btn').classList.toggle('active', !!state.deck_open && activePane === 'menu');
    const tabSearchBtn = document.getElementById('tab-search-btn');
    if (tabSearchBtn) {
      tabSearchBtn.classList.toggle('active', !!state.deck_open && activePane === 'tabs');
      tabSearchBtn.title = isMacPlatform
        ? (isEn ? `All Open Tabs (${state.tabs.length}) · ⌘⇧A` : `Danh sách ${state.tabs.length} Tab đang mở · ⌘⇧A`)
        : (isEn ? `All Open Tabs (${state.tabs.length}) · Ctrl+Shift+A` : `Danh sách ${state.tabs.length} Tab đang mở · Ctrl+Shift+A`);
    }
    const menuTabsBadge = document.getElementById('menu-badge-tabs');
    if (menuTabsBadge) menuTabsBadge.textContent = `${state.tabs.length}`;
    document.getElementById('container-picker-btn').classList.toggle('active', !!state.deck_open && activePane === 'containers');
    document.getElementById('dl-toolbar-btn').classList.toggle('active', !!state.deck_open && activePane === 'media');
    document.getElementById('ram-pill').classList.toggle('active', !!state.deck_open && activePane === 'ram');
    document.getElementById('shield-pill').classList.toggle('active', !!state.deck_open && activePane === 'shield');

    const defC = state.containers.find(c => c.id === state.default_container_id) || state.containers[0];

    // Connected Chrome Folder Tabs (Fluid Shrink + Persistent ScrollLeft + Wheel Scroll + Middle-Click Close)
    const strip = document.getElementById('tabs-strip');
    const savedScrollLeft = strip.scrollLeft;
    const activeTabChanged = state.active_tab_id !== prevRenderedActiveTabId;
    const tabAdded = state.tabs.length > prevRenderedTabCount;
    prevRenderedActiveTabId = state.active_tab_id;
    prevRenderedTabCount = state.tabs.length;

    strip.innerHTML = '';
    const activeIdx = state.tabs.findIndex(t => t.id === state.active_tab_id);
    const useCompactTabs = state.tabs.length >= 9;
    let activeTabDomEl = null;

    state.tabs.forEach((t, idx) => {
      const c = state.containers.find(x => x.id === t.container_id) || defC;
      const isActive = t.id === state.active_tab_id;
      const isPinned = !!t.pinned;
      const div = document.createElement('div');
      div.className = 'tab-item'
        + (isActive ? ' active' : '')
        + (isPinned ? ' tab-pinned' : '')
        + (!isPinned && useCompactTabs ? ' tab-compact' : '')
        + (idx === activeIdx - 1 ? ' before-active' : '')
        + (t.hibernated ? ' hibernated' : '');
      div.onclick = () => sendCmd({ type: 'switch_tab', id: t.id });
      div.oncontextmenu = (ev) => {
        ev.preventDefault();
        ev.stopPropagation();
        sendCmd({
          type: 'open_tab_context_menu',
          id: t.id,
          x: Math.round(ev.clientX),
          y: Math.round(ev.clientY)
        });
      };
      div.onmousedown = (ev) => {
        if (ev.button === 1) ev.preventDefault();
      };
      div.onauxclick = (ev) => {
        if (ev.button === 1) {
          ev.preventDefault();
          ev.stopPropagation();
          sendCmd({ type: 'close_tab', id: t.id });
        }
      };
      if (isActive) activeTabDomEl = div;

      const hoverBg = document.createElement('div');
      hoverBg.className = 'tab-hover-bg';
      div.appendChild(hoverBg);

      const curveL = document.createElement('span');
      curveL.className = 'tab-curve-l';
      div.appendChild(curveL);

      const curveR = document.createElement('span');
      curveR.className = 'tab-curve-r';
      div.appendChild(curveR);

      const favWrap = document.createElement('div');
      favWrap.className = 'tab-fav-wrap';
      const fallbackSvg = fallbackSvgForUrl(t.url, t.container_id);
      if (t.favicon_url && (t.favicon_url.startsWith('http://') || t.favicon_url.startsWith('https://') || t.favicon_url.startsWith('data:image/'))) {
        const img = document.createElement('img');
        img.className = 'tab-fav-img';
        img.src = t.favicon_url;
        img.alt = '';
        img.onerror = () => {
          favWrap.innerHTML = fallbackSvg;
          if (c.id !== 'personal') {
            const dot = document.createElement('span');
            dot.className = 'tab-c-dot';
            dot.style.background = c.color;
            favWrap.appendChild(dot);
          }
        };
        favWrap.appendChild(img);
      } else {
        favWrap.innerHTML = fallbackSvg;
      }
      if (c.id !== 'personal') {
        const dot = document.createElement('span');
        dot.className = 'tab-c-dot';
        dot.style.background = c.color;
        favWrap.appendChild(dot);
      }
      div.appendChild(favWrap);

      const tabTitleStr = t.title || (isEn ? 'New Tab' : 'Tab mới');
      const pinNote = isPinned ? (isEn ? '📌 Pinned · ' : '📌 Đã ghim · ') : '';
      const audioNote = t.muted
        ? (isEn ? ' · 🔇 Muted' : ' · 🔇 Đã tắt tiếng')
        : (t.audible ? (isEn ? ' · 🔊 Playing audio' : ' · 🔊 Đang phát âm thanh') : '');
      const rightClickHint = isEn ? '\nRight-click: Pin / Mute / Sleep / Close' : '\nChuột phải: Ghim / Tắt tiếng / Ngủ đông / Đóng';
      div.title = `${pinNote}${tabTitleStr}${audioNote}\n${isEn ? c.name_en : c.name_vi}${c.proxy_badge ? ' · Proxy: ' + c.proxy_badge : ''}${rightClickHint}`;

      if (!isPinned) {
        const title = document.createElement('span');
        title.className = 'tab-title';
        title.textContent = tabTitleStr;
        div.appendChild(title);

        if (c.proxy_badge && !t.hibernated) {
          const pb = document.createElement('span');
          pb.className = 'tab-proxy-pill';
          pb.textContent = 'IP';
          pb.title = `Proxy: ${c.proxy_badge}`;
          div.appendChild(pb);
        }
        if (t.hibernated) {
          const b = document.createElement('span');
          b.className = 'tab-sleep-pill';
          b.textContent = '0MB';
          div.appendChild(b);
        }
      }

      if (t.muted || t.audible) {
        const spkBtn = document.createElement('button');
        spkBtn.type = 'button';
        spkBtn.className = 'tab-audio-btn'
          + (t.muted ? ' is-muted' : '')
          + (isPinned ? ' is-pinned-audio' : '');
        spkBtn.title = t.muted
          ? (isEn ? 'Unmute Tab (Ctrl+M)' : 'Bật lại âm thanh Tab (Ctrl+M)')
          : (isEn ? 'Mute Tab (Ctrl+M)' : 'Tắt tiếng Tab này (Ctrl+M)');
        spkBtn.innerHTML = speakerSvgIcon(!!t.muted, isPinned ? 9 : 11);
        spkBtn.onclick = (ev) => {
          ev.stopPropagation();
          sendCmd({ type: 'toggle_mute_tab', id: t.id });
        };
        div.appendChild(spkBtn);
      }

      if (!isPinned) {
        const closeBtn = document.createElement('button');
        closeBtn.className = 'tab-close';
        closeBtn.innerHTML = '<svg width="10" height="10" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"><line x1="2.5" y1="2.5" x2="9.5" y2="9.5"/><line x1="9.5" y1="2.5" x2="2.5" y2="9.5"/></svg>';
        closeBtn.onclick = (ev) => {
          ev.stopPropagation();
          sendCmd({ type: 'close_tab', id: t.id });
        };
        div.appendChild(closeBtn);
      }
      strip.appendChild(div);
    });

    // Preserve horizontal scroll position across 4s memory telemetry ticks & smoothly reveal newly activated tabs!
    strip.scrollLeft = savedScrollLeft;
    if ((activeTabChanged || tabAdded) && activeTabDomEl) {
      activeTabDomEl.scrollIntoView({ behavior: tabAdded ? 'smooth' : 'nearest', block: 'nearest', inline: 'nearest' });
    }
    requestAnimationFrame(updateTabScrollArrows);
    renderOpenTabsList();

    if (activeTab) {
      const actC = state.containers.find(x => x.id === activeTab.container_id) || defC;
      const ring = document.getElementById('profile-ring');
      ring.style.borderColor = actC.color;
      ring.innerHTML = profileShortCode(actC, isEn);
      const actProxySuffix = actC.proxy_badge ? ` · Proxy: ${actC.proxy_badge}` : '';
      document.getElementById('container-picker-btn').title = isEn
        ? `Active Profile: ${actC.name_en}${actProxySuffix}`
        : `Hồ sơ đang mở: ${actC.name_vi}${actProxySuffix}`;

      document.getElementById('hero-c-dot').style.background = actC.color;
      document.getElementById('hero-c-name').textContent =
        (isEn ? actC.name_en : actC.name_vi) + (actC.proxy_badge ? ' · IP' : '');

      const urlInput = document.getElementById('url-input');
      if (document.activeElement !== urlInput) {
        urlInput.value = activeTab.url === 'banana://newtab' ? '' : activeTab.url;
      }

      const showVideoControls = !!activeTab.has_video || !!activeTab.audio_only;
      const audioPill = document.getElementById('audio-pill');
      const pipPill = document.getElementById('pip-pill');
      audioPill.style.display = showVideoControls ? 'inline-flex' : 'none';
      audioPill.classList.toggle('gold-active', !!activeTab.audio_only);
      if (pipPill) pipPill.style.display = activeTab.has_video ? 'inline-flex' : 'none';

      // Contextual Omnibox Translate Pill: ONLY visible when active tab is currently translated!
      const transOmniBtn = document.getElementById('trans-omni-btn');
      const transLang = (activeTab.translated_lang || '').toUpperCase();
      if (transOmniBtn) {
        transOmniBtn.style.display = transLang ? 'inline-flex' : 'none';
        if (transLang) {
          transOmniBtn.title = isEn
            ? `Page translated → ${transLang} — Click to restore original (${isMacPlatform ? '⌥A' : 'Alt+A'})`
            : `Đang dịch trang → ${transLang} — Bấm để ẩn bản dịch (${isMacPlatform ? '⌥A' : 'Alt+A'})`;
        }
      }
      const mTransVi = document.getElementById('menu-trans-vi');
      const mTransEn = document.getElementById('menu-trans-en');
      if (mTransVi) mTransVi.classList.toggle('active', transLang === 'VI');
      if (mTransEn) mTransEn.classList.toggle('active', transLang === 'EN');

      const isNewTab = activeTab.url === 'banana://newtab' && !activeTab.hibernated;
      const isHib = !!activeTab.hibernated;
      document.getElementById('newtab-stage').classList.toggle('visible', isNewTab);
      document.getElementById('hibernated-stage').classList.toggle('visible', isHib);
      if (isHib) {
        document.getElementById('sleep-title').textContent = `${activeTab.title} (0 MB RAM)`;
        document.getElementById('sleep-url').textContent = activeTab.url;
      }
    }

    // Secure DNS Mode + Shield Metrics
    const dnsMode = (state.secure_dns_mode || 'off').toLowerCase();
    const dnsOn = dnsMode !== 'off';
    const dnsLbl = dnsDisplayLabel(dnsMode, isEn);
    document.getElementById('nt-dns-label').textContent = dnsLbl;
    document.getElementById('nt-dns-chip').classList.toggle('dns-on', dnsOn);
    document.getElementById('shield-pill').classList.toggle('dns-protected', dnsOn);

    document.querySelectorAll('#dns-provider-grid .dns-opt').forEach(btn => {
      btn.classList.toggle('selected', btn.getAttribute('data-dns') === dnsMode);
    });

    const totalBlocked = state.shield.blocked_ads + state.shield.blocked_trackers + state.shield.blocked_phishing + (state.shield.blocked_popups || 0);
    document.getElementById('shield-count').textContent = totalBlocked;
    document.getElementById('shield-pill').title = isEn
      ? `Bab Shield (${state.shield.enabled ? 'ON' : 'Paused'}) · Popups: ${(state.popup_block_mode || 'smart').toUpperCase()} · DNS: ${dnsLbl} · ${totalBlocked} blocked`
      : `Khiên Bab (${state.shield.enabled ? 'Đang bật' : 'Tạm tắt'}) · Pop-up: ${(state.popup_block_mode || 'smart').toUpperCase()} · DNS: ${dnsLbl} · Đã chặn ${totalBlocked}`;
    document.getElementById('tile-blocked').textContent = totalBlocked;

    const menuDnsBadge = document.getElementById('menu-badge-dns');
    if (menuDnsBadge) {
      menuDnsBadge.textContent = dnsOn ? dnsLbl : (state.shield.enabled ? 'ON' : 'OFF');
      menuDnsBadge.classList.toggle('green', state.shield.enabled || dnsOn);
    }

    document.getElementById('sh-stat-ads').textContent = state.shield.blocked_ads;
    document.getElementById('sh-stat-trk').textContent = state.shield.blocked_trackers;
    document.getElementById('sh-stat-prm').textContent = state.shield.stripped_params;
    document.getElementById('sh-stat-phs').textContent = state.shield.blocked_phishing;

    // Smart Popup Shield UI
    const pMode = (state.popup_block_mode || 'smart').toLowerCase();
    const popCount = Number(state.shield.blocked_popups || 0);
    document.getElementById('popup-shield-hdr').textContent = isEn
      ? 'Smart Popup Shield'
      : 'Chặn Pop-up & Bẫy Click';
    document.getElementById('sh-stat-popups-badge').textContent = isEn
      ? `${popCount} blocked`
      : `Đã chặn ${popCount}`;
    document.getElementById('popup-shield-desc').textContent = pMode === 'strict'
      ? (isEn
          ? 'Strict: locks all scripted popups (Google/OAuth logins still pass)'
          : 'Nghiêm ngặt: khóa mọi tab tự nhảy (vẫn giữ đăng nhập Google/OAuth)')
      : (pMode === 'off'
          ? (isEn ? 'Popup blocker paused (ad-domain filter still active)' : 'Đang tạm tắt chặn cửa sổ phụ')
          : (isEn
              ? 'Smart: blocks click-hijacks & auto-popups, allows real links & OAuth'
              : 'Thông minh: chặn bẫy click & tab quảng cáo tự nhảy, giữ link thật & OAuth'));

    document.getElementById('pmode-btn-smart').textContent = isEn ? 'Smart' : 'Thông minh';
    document.getElementById('pmode-btn-strict').textContent = isEn ? 'Strict' : 'Nghiêm ngặt';
    document.getElementById('pmode-btn-off').textContent = isEn ? 'Off' : 'Tắt';
    document.querySelectorAll('#popup-mode-grid button').forEach(btn => {
      const m = btn.getAttribute('data-pmode');
      btn.classList.toggle('active-gold', m === pMode && m !== 'off');
      btn.classList.toggle('active-green', false);
      if (m === 'off' && pMode === 'off') btn.classList.add('active-gold');
    });

    const siteToggleBtn = document.getElementById('btn-popup-site-toggle');
    const curHost = state.active_host || '';
    if (siteToggleBtn) {
      if (curHost) {
        siteToggleBtn.style.display = 'inline-flex';
        const allowed = !!state.active_host_popup_allowed;
        siteToggleBtn.classList.toggle('active-green', allowed);
        siteToggleBtn.textContent = allowed
          ? (isEn ? `✓ Allowed` : `✓ Đã cho phép`)
          : (isEn ? `+ Allow Site` : `+ Cho phép web này`);
        siteToggleBtn.title = allowed
          ? (isEn ? `Popups allowed on ${curHost} — click to block again` : `Đang cho phép Pop-up trên ${curHost} — bấm để chặn lại`)
          : (isEn ? `Allow popups on ${curHost}` : `Cho phép mở Pop-up trên ${curHost}`);
      } else {
        siteToggleBtn.style.display = 'none';
      }
    }

    const bpWrap = document.getElementById('blocked-popups-wrap');
    const bpList = document.getElementById('blocked-popups-list');
    const bpLbl = document.getElementById('blocked-popups-lbl');
    const bpClr = document.getElementById('btn-clear-popups');
    const recentPopups = state.shield.recent_blocked_popups || [];
    if (bpLbl) bpLbl.textContent = isEn ? 'Recently Blocked Popups:' : 'Pop-up vừa chặn gần đây:';
    if (bpClr) bpClr.textContent = isEn ? 'Clear' : 'Xóa';
    if (bpWrap && bpList) {
      if (recentPopups.length === 0) {
        bpWrap.style.display = 'none';
      } else {
        bpWrap.style.display = 'block';
        bpList.innerHTML = '';
        recentPopups.forEach(p => {
          const row = document.createElement('div');
          row.className = 'log-row';
          row.style.alignItems = 'center';
          row.style.justifyContent = 'space-between';
          row.style.gap = '6px';

          const left = document.createElement('span');
          left.style.overflow = 'hidden';
          left.style.textOverflow = 'ellipsis';
          left.style.whiteSpace = 'nowrap';
          left.style.fontSize = '11px';
          left.style.color = '#FCA5A5';
          left.title = p.popup_url;
          left.textContent = `🚫 ${p.popup_host}`;
          row.appendChild(left);

          const acts = document.createElement('div');
          acts.style.display = 'flex';
          acts.style.gap = '4px';
          acts.style.flexShrink = '0';

          const openBtn = document.createElement('button');
          openBtn.type = 'button';
          openBtn.className = 'pill-btn cta-gold';
          openBtn.style.height = '19px';
          openBtn.style.padding = '0 6px';
          openBtn.style.fontSize = '9.5px';
          openBtn.title = p.popup_url;
          openBtn.textContent = isEn ? '↗ Open' : '↗ Mở 1 lần';
          openBtn.onclick = () => sendCmd({ type: 'open_blocked_popup_once', url: p.popup_url });
          acts.appendChild(openBtn);

          if (p.source_host) {
            const alwBtn = document.createElement('button');
            alwBtn.type = 'button';
            alwBtn.className = 'pill-btn';
            alwBtn.style.height = '19px';
            alwBtn.style.padding = '0 6px';
            alwBtn.style.fontSize = '9.5px';
            alwBtn.title = isEn ? `Always allow popups on ${p.source_host}` : `Luôn cho phép Pop-up trên ${p.source_host}`;
            alwBtn.textContent = isEn ? 'Allow' : 'Cho phép';
            alwBtn.onclick = () => sendCmd({ type: 'allow_popup_host', host: p.source_host });
            acts.appendChild(alwBtn);
          }

          row.appendChild(acts);
          bpList.appendChild(row);
        });
      }
    }

    const allowWrap = document.getElementById('popup-allow-wrap');
    const allowList = state.popup_allow_hosts || [];
    if (allowWrap) {
      if (allowList.length === 0) {
        allowWrap.style.display = 'none';
      } else {
        allowWrap.style.display = 'flex';
        allowWrap.innerHTML = '';
        allowList.forEach(h => {
          const chip = document.createElement('button');
          chip.type = 'button';
          chip.className = 'hp-bm-chip';
          chip.style.height = '20px';
          chip.style.fontSize = '10px';
          chip.title = isEn ? 'Click to remove from whitelist' : 'Bấm để xóa khỏi danh sách cho phép';
          chip.textContent = `✓ ${h} ✕`;
          chip.onclick = () => sendCmd({ type: 'remove_popup_host', host: h });
          allowWrap.appendChild(chip);
        });
      }
    }

    const shieldToggle = document.getElementById('btn-toggle-shield');
    shieldToggle.textContent = state.shield.enabled ? (isEn ? 'ENABLED' : 'ĐANG BẬT') : (isEn ? 'PAUSED' : 'TẠM TẮT');
    shieldToggle.classList.toggle('active-green', state.shield.enabled);

    // Malware & Windows Defender SmartScreen + Mark-of-the-Web Guard UI
    const ssOn = state.malware_smartscreen_guard !== false;
    const ssHdr = document.getElementById('smartscreen-hdr');
    const ssDesc = document.getElementById('smartscreen-desc');
    const ssBtn = document.getElementById('btn-toggle-smartscreen');
    if (ssHdr) {
      ssHdr.textContent = isEn ? 'Malware & SmartScreen Guard' : 'Chống Mã Độc & SmartScreen';
    }
    if (ssDesc) {
      ssDesc.textContent = isMacPlatform
        ? (isEn
            ? 'Apple WebKit Evergreen zero-day patches + Gatekeeper quarantine verification on downloaded executables.'
            : ' Tự nhận bản vá bảo mật Apple WebKit hệ thống + kiểm tra chữ ký Gatekeeper cho tệp thực thi tải về.')
        : (isEn
            ? 'OS WebView2 Evergreen zero-day patches + Windows Defender SmartScreen & Mark-of-the-Web scan on downloaded files.'
            : 'Tự nhận bản vá Zero-day từ Microsoft WebView2 + gắn nhãn Mark-of-the-Web cho Windows Defender SmartScreen quét tệp tải về.');
    }
    if (ssBtn) {
      ssBtn.textContent = ssOn ? (isEn ? 'ENABLED' : 'ĐANG BẬT') : (isEn ? 'PAUSED' : 'TẠM TẮT');
      ssBtn.classList.toggle('active-green', ssOn);
    }

    // Bab AI MCP Bridge & Profile-Scoped AI Firewall UI
    if (state.mcp) {
      const mcp = state.mcp;
      const mcpOn = !!mcp.running;
      const mcpBadge = document.getElementById('menu-badge-mcp');
      if (mcpBadge) {
        mcpBadge.textContent = mcpOn ? `ON · :${mcp.port}` : 'OFF';
        mcpBadge.classList.toggle('green', mcpOn);
      }
      const mcpTopPill = document.getElementById('mcp-active-pill');
      if (mcpTopPill) {
        mcpTopPill.style.display = mcpOn ? 'inline-flex' : 'none';
        const unlockedCnt = (state.containers || []).filter(c => !c.incognito && c.ai_allowed).length;
        mcpTopPill.textContent = isEn ? `🤖 MCP (${unlockedCnt})` : `🤖 AI MCP (${unlockedCnt} Hồ sơ)`;
      }
      const mcpHdr = document.getElementById('mcp-status-hdr');
      if (mcpHdr) mcpHdr.textContent = isEn ? '🤖 Bab AI MCP Bridge' : '🤖 Cổng Bab AI Agent (MCP)';
      const mcpSub = document.getElementById('mcp-status-sub');
      if (mcpSub) {
        mcpSub.textContent = isEn
          ? 'Zero-Node.js native Rust MCP server (~85% fewer tokens via Clean Markdown, 256-bit token auth & HTTP 403 Anti-CSRF).'
          : 'Máy chủ MCP gốc bằng Rust (0 cần Node.js, tiết kiệm ~85% Token nhờ Markdown sạch, bảo mật Token 256-bit chống giả mạo).';
      }
      const mcpToggle = document.getElementById('btn-toggle-mcp');
      if (mcpToggle) {
        mcpToggle.textContent = mcpOn ? (isEn ? 'ENABLED' : 'ĐANG BẬT') : (isEn ? 'OFF (Click to Enable)' : 'ĐANG TẮT (Bấm để bật)');
        mcpToggle.classList.toggle('active-green', mcpOn);
      }
      const lblPort = document.getElementById('mcp-lbl-port');
      if (lblPort) lblPort.textContent = isEn ? 'Loopback Socket' : 'Cổng Nội Bộ';
      const valPort = document.getElementById('mcp-val-port');
      if (valPort) {
        valPort.textContent = mcpOn ? `127.0.0.1:${mcp.port}` : (isEn ? 'Closed (0%)' : 'Đã đóng (0%)');
        valPort.style.color = mcpOn ? 'var(--emerald)' : 'var(--text-muted)';
      }
      const lblCalls = document.getElementById('mcp-lbl-calls');
      if (lblCalls) lblCalls.textContent = isEn ? 'AI Calls / Blocked' : 'Lệnh AI / Đã chặn';
      const valCalls = document.getElementById('mcp-val-calls');
      if (valCalls) valCalls.textContent = `${mcp.requests_served || 0} / ${mcp.blocked_unauthorized || 0}`;

      const fwHdr = document.getElementById('mcp-fw-hdr');
      if (fwHdr) fwHdr.textContent = isEn ? '🛡️ Profile AI Firewall' : '🛡️ Tường Lửa Hồ Sơ Cho AI';
      const fwDesc = document.getElementById('mcp-fw-desc');
      if (fwDesc) {
        fwDesc.textContent = isEn
          ? 'AI can ONLY see or control unlocked profiles. Personal & Private profiles stay isolated in Rust.'
          : 'AI CHỈ nhìn thấy và thao tác trên Hồ sơ được mở khóa. Hồ sơ Cá nhân & Ẩn danh được cô lập cứng ở tầng Rust.';
      }
      const createAiBtn = document.getElementById('btn-create-ai-prof');
      if (createAiBtn) createAiBtn.textContent = isEn ? '+ 🤖 AI Worker' : '+ Tạo Hồ sơ AI';
      const cfgHdr = document.getElementById('mcp-cfg-hdr');
      if (cfgHdr) cfgHdr.textContent = isEn ? '1-Click Connect (Claude / Cursor / Antigravity)' : 'Kết Nối 1-Chạm (Claude / Cursor / Antigravity)';
      const copyJsonBtn = document.getElementById('btn-copy-mcp-json');
      if (copyJsonBtn) copyJsonBtn.textContent = isEn ? '📋 Copy MCP JSON' : '📋 Copy cấu hình JSON';
      const copyCliBtn = document.getElementById('btn-copy-mcp-cli');
      if (copyCliBtn) copyCliBtn.textContent = isEn ? '📋 Claude CLI' : '📋 Lệnh Claude CLI';
      const jsonPre = document.getElementById('mcp-json-preview');
      if (jsonPre) jsonPre.textContent = mcp.config_json_snippet || '';

      const fwList = document.getElementById('mcp-profile-firewall-list');
      if (fwList) {
        fwList.innerHTML = '';
        (state.containers || []).forEach(c => {
          const row = document.createElement('div');
          row.style.display = 'flex';
          row.style.alignItems = 'center';
          row.style.justifyContent = 'space-between';
          row.style.gap = '8px';
          row.style.padding = '6px 9px';
          row.style.borderRadius = '8px';
          row.style.background = 'var(--chrome-elev)';
          row.style.border = c.ai_allowed && !c.incognito
            ? '1px solid rgba(52, 211, 153, 0.45)'
            : '1px solid var(--chrome-border)';

          const left = document.createElement('div');
          left.style.display = 'flex';
          left.style.alignItems = 'center';
          left.style.gap = '7px';
          left.style.minWidth = '0';

          const dot = document.createElement('span');
          dot.className = 'c-dot';
          dot.style.background = c.color || '#3B82F6';
          left.appendChild(dot);

          const pName = document.createElement('span');
          pName.style.fontSize = '12px';
          pName.style.fontWeight = '600';
          pName.style.overflow = 'hidden';
          pName.style.textOverflow = 'ellipsis';
          pName.style.whiteSpace = 'nowrap';
          pName.textContent = (isEn ? c.name_en : c.name_vi) + (c.proxy_badge ? ' · IP' : '');
          left.appendChild(pName);
          row.appendChild(left);

          if (c.incognito) {
            const hardLock = document.createElement('span');
            hardLock.style.fontSize = '10.5px';
            hardLock.style.color = 'var(--text-dim)';
            hardLock.textContent = isEn ? '🔒 Hard-Locked' : '🔒 Khóa vĩnh viễn';
            row.appendChild(hardLock);
          } else {
            const btn = document.createElement('button');
            btn.type = 'button';
            btn.className = 'pill-btn' + (c.ai_allowed ? ' active-green' : '');
            btn.style.height = '22px';
            btn.style.padding = '0 9px';
            btn.style.fontSize = '10.5px';
            btn.style.flexShrink = '0';
            btn.textContent = c.ai_allowed
              ? (isEn ? '🤖 AI Allowed' : '🤖 Cho phép AI')
              : (isEn ? '🔒 Locked' : '🔒 Đang khóa AI');
            btn.onclick = () => sendCmd({ type: 'toggle_profile_ai', id: c.id });
            row.appendChild(btn);
          }
          fwList.appendChild(row);
        });
      }
    }

    const logBox = document.getElementById('shield-logs');
    if (state.shield.recent_logs && state.shield.recent_logs.length > 0) {
      logBox.innerHTML = state.shield.recent_logs.map(item => {
        const col = (item.kind === 'PHISHING' || item.kind === 'POPUP') ? '#EF4444' : (item.kind === 'AD' ? 'var(--banana)' : 'var(--emerald)');
        return `<div class="log-row"><span style="color:${col};font-weight:700">[${item.kind}]</span><span style="color:var(--text-main)">${item.host}</span></div>`;
      }).join('');
    }

    // Memory Saver Telemetry (Positive clean metrics — zero misleading negative numbers!)
    const mem = state.memory;
    document.getElementById('ram-mb').textContent = `${mem.total_working_set_mb} MB`;
    document.getElementById('ram-pill').title = isEn
      ? `Memory Saver — Physical RAM: ${mem.total_working_set_mb} MB`
      : `Tiết kiệm bộ nhớ — RAM thực tế: ${mem.total_working_set_mb} MB`;
    document.getElementById('tile-ram').textContent = `${mem.total_working_set_mb} MB`;
    const menuRamBadge = document.getElementById('menu-badge-ram');
    if (menuRamBadge) menuRamBadge.textContent = `${Math.round(mem.total_working_set_mb)} MB`;

    document.getElementById('deck-total-ram').textContent = `${mem.total_working_set_mb} MB`;
    document.getElementById('deck-rust-ram').textContent = isEn
      ? `Rust Native Host: ${mem.rust_shell_mb} MB · ${mem.process_count} OS processes`
      : `Nhân Rust gốc: ${mem.rust_shell_mb} MB · ${mem.process_count} tiến trình`;
    const savedPos = Math.max(0, Number(mem.saved_vs_chrome_mb || 0));
    document.getElementById('deck-saved-ram').textContent = isEn
      ? `⚡ ${savedPos.toFixed(0)} MB lighter`
      : `⚡ Nhẹ hơn ${savedPos.toFixed(0)} MB`;
    document.getElementById('deck-chrome-est').textContent = isEn
      ? `Multi-profile Chromium equivalent: ~${mem.estimated_chrome_mb} MB`
      : `Đa cửa sổ Chrome tương đương: ~${mem.estimated_chrome_mb} MB`;

    document.querySelectorAll('#cap-buttons button').forEach(btn => {
      const val = Number(btn.getAttribute('data-cap'));
      btn.classList.toggle('active-gold', val === mem.gaming_ram_cap_mb);
    });

    // Downloads & Media Grabber
    if (state.media) {
      const m = state.media;
      const detectedCount = (m.active_tab_media || []).length;
      const activeDl = m.active_downloads_count || 0;
      const hasMediaOrDl = detectedCount > 0 || activeDl > 0;

      const mediaPill = document.getElementById('media-pill');
      mediaPill.style.display = detectedCount > 0 ? 'inline-flex' : 'none';
      mediaPill.title = isEn
        ? `${detectedCount} Video/Audio stream(s) ready to download`
        : `Phát hiện ${detectedCount} luồng Video/Nhạc sẵn sàng tải`;

      const dlBtn = document.getElementById('dl-toolbar-btn');
      const dlRingProg = document.getElementById('dl-ring-prog');
      const dlIconWrap = document.getElementById('dl-btn-icon-wrap');

      // Chrome-Style Circular Download Progress Ring + 3.6s Completion Checkmark Flash
      const activeJobs = (m.jobs || []).filter(j => j.status === 'downloading');
      if (activeDl > 0) {
        clearTimeout(dlCompleteFlashTimer);
        dlCompleteFlashing = false;
        const avgPct = activeJobs.length > 0
          ? activeJobs.reduce((acc, j) => acc + Math.max(0, Math.min(100, Number(j.progress_pct || 0))), 0) / activeJobs.length
          : 0;
        dlBtn.classList.add('is-downloading');
        dlBtn.classList.remove('is-dl-complete');
        const isIndet = avgPct <= 4;
        dlBtn.classList.toggle('is-indeterminate', isIndet);
        if (dlRingProg && !isIndet) {
          const circ = 75.4;
          dlRingProg.style.strokeDashoffset = (circ * (1 - Math.min(100, avgPct) / 100)).toFixed(2);
        }
        if (dlIconWrap) dlIconWrap.innerHTML = DL_TRAY_SVG;
        dlBtn.title = isEn
          ? `Downloading (${activeDl} active · ${Math.round(avgPct)}%) — Click to view`
          : `Đang tải xuống (${activeDl} tệp · ${Math.round(avgPct)}%) — Bấm để xem`;
      } else {
        dlBtn.classList.remove('is-downloading', 'is-indeterminate');
        if (prevActiveDlCount > 0) {
          dlCompleteFlashing = true;
          dlBtn.classList.add('is-dl-complete');
          if (dlRingProg) dlRingProg.style.strokeDashoffset = '0';
          if (dlIconWrap) dlIconWrap.innerHTML = DL_CHECK_SVG;
          clearTimeout(dlCompleteFlashTimer);
          dlCompleteFlashTimer = setTimeout(() => {
            dlCompleteFlashing = false;
            dlBtn.classList.remove('is-dl-complete');
            if (dlIconWrap) dlIconWrap.innerHTML = DL_TRAY_SVG;
          }, 3600);
        } else if (!dlCompleteFlashing) {
          dlBtn.classList.remove('is-dl-complete');
          if (dlIconWrap) dlIconWrap.innerHTML = DL_TRAY_SVG;
        }
        dlBtn.title = isEn ? 'Downloads & Media Grabber (Ctrl+J)' : 'Lịch sử Tải về & Bắt Video (Ctrl+J)';
      }
      prevActiveDlCount = activeDl;

      dlBtn.classList.toggle('has-alert', detectedCount > 0 && activeDl === 0 && !dlCompleteFlashing);
      const menuDlBadge = document.getElementById('menu-badge-dl');
      if (menuDlBadge) {
        menuDlBadge.textContent = activeDl > 0 ? `${activeDl} active` : `${(m.jobs || []).length}`;
        menuDlBadge.classList.toggle('gold', hasMediaOrDl);
      }

      document.getElementById('direct-dl-input').placeholder = isEn
        ? 'Paste direct MP4 / MP3 / ZIP URL...'
        : 'Dán link trực tiếp MP4 / MP3 / ZIP...';

      const isMsix = !!state.is_msix_store;
      const ytBox = document.getElementById('ytdlp-controls');
      if (isMsix) {
        ytBox.innerHTML = '';
      } else {
        ytBox.innerHTML = `
          <button class="pill-btn cta-gold" style="height:23px;font-size:10.5px;padding:0 9px" onclick="sendCmd({type:'ytdlp_extract', audio_only:false})">${isEn ? 'Video MP4' : 'Tải Video'}</button>
          <button class="pill-btn active-green" style="height:23px;font-size:10.5px;padding:0 9px" onclick="sendCmd({type:'ytdlp_extract', audio_only:true})">${isEn ? 'Audio' : 'Tách Nhạc'}</button>
        `;
      }

      const detBox = document.getElementById('detected-media-list');
      if (!m.active_tab_media || m.active_tab_media.length === 0) {
        detBox.innerHTML = `<div style="color:var(--text-dim);padding:4px 0;white-space:normal;line-height:1.4">${
          isMsix
            ? (isEn
                ? 'Play any open HTML5 video/audio to capture streams, or paste a direct file URL below.'
                : 'Phát video/nhạc HTML5 trên trang để bắt luồng, hoặc dán link file trực tiếp bên dưới.')
            : (isEn
                ? 'Open any TikTok, YouTube, or HTML5 video page to auto-capture streams.'
                : 'Mở TikTok, YouTube hoặc web video/nhạc HTML5 để tự bắt link.')
        }</div>`;
      } else {
        detBox.innerHTML = '';
        m.active_tab_media.forEach(item => {
          const row = document.createElement('div');
          row.className = 'log-row';
          row.style.alignItems = 'center';
          row.style.justifyContent = 'space-between';

          const left = document.createElement('div');
          left.style.overflow = 'hidden';
          left.style.textOverflow = 'ellipsis';
          const badgeCol = item.kind === 'audio' ? 'var(--emerald)' : 'var(--banana)';
          const resTxt = item.resolution ? ` ${item.resolution}` : '';
          left.innerHTML = `<span style="color:${badgeCol};font-weight:700">[${item.format}${resTxt}]</span> <span style="color:var(--text-main)">${item.title}</span>`;
          row.appendChild(left);

          const actions = document.createElement('div');
          actions.style.display = 'flex';
          actions.style.gap = '4px';
          actions.style.flexShrink = '0';

          if (item.in_page_fetch) {
            const btn = document.createElement('button');
            btn.className = 'pill-btn cta-gold';
            btn.style.height = '22px';
            btn.style.fontSize = '10.5px';
            btn.style.padding = '0 8px';
            btn.textContent = 'MP4';
            btn.onclick = () => sendCmd({
              type: 'in_page_media_download',
              url: item.url,
              title: item.title,
              fallback_url: item.page_permalink || item.url
            });
            actions.appendChild(btn);
          } else if (item.use_ytdlp) {
            const targetUrl = item.page_permalink || item.url;
            const vBtn = document.createElement('button');
            vBtn.className = 'pill-btn cta-gold';
            vBtn.style.height = '22px';
            vBtn.style.fontSize = '10.5px';
            vBtn.style.padding = '0 8px';
            vBtn.textContent = 'MP4';
            vBtn.onclick = () => sendCmd({ type: 'ytdlp_extract_url', url: targetUrl, audio_only: false });

            const aBtn = document.createElement('button');
            aBtn.className = 'pill-btn active-green';
            aBtn.style.height = '22px';
            aBtn.style.fontSize = '10.5px';
            aBtn.style.padding = '0 8px';
            aBtn.textContent = isEn ? 'Audio' : 'Nhạc';
            aBtn.onclick = () => sendCmd({ type: 'ytdlp_extract_url', url: targetUrl, audio_only: true });

            actions.appendChild(vBtn);
            actions.appendChild(aBtn);
          } else {
            const btn = document.createElement('button');
            btn.className = 'pill-btn cta-gold';
            btn.style.height = '22px';
            btn.style.fontSize = '10.5px';
            btn.style.padding = '0 8px';
            btn.textContent = '4x';
            btn.onclick = () => sendCmd({ type: 'start_media_download', url: item.url, title: item.title });
            actions.appendChild(btn);
          }

          row.appendChild(actions);
          detBox.appendChild(row);
        });
      }

      const totalHist = Number(m.total_history_count || (m.jobs || []).length);
      const isCustomDir = !!m.is_custom_downloads_dir;
      const dirLbl = document.getElementById('dl-current-dir-lbl');
      if (dirLbl) {
        dirLbl.textContent = m.downloads_dir || 'Downloads';
        dirLbl.title = m.downloads_dir || 'Downloads';
      }
      const custBadge = document.getElementById('dl-custom-badge');
      if (custBadge) {
        custBadge.style.display = isCustomDir ? 'inline-flex' : 'none';
        custBadge.textContent = isEn ? 'Custom' : 'Tùy chỉnh';
      }
      const rstDirBtn = document.getElementById('btn-reset-dl-dir');
      if (rstDirBtn) rstDirBtn.style.display = isCustomDir ? 'inline-flex' : 'none';

      const histHdr = document.getElementById('dl-history-hdr');
      if (histHdr) {
        histHdr.textContent = isEn
          ? `Download History (${totalHist})`
          : `Lịch Sử Tải Về (${totalHist})`;
      }
      const hasFinishedHistory = (m.jobs || []).some(j => j.status !== 'downloading');
      const clrHistBtn = document.getElementById('btn-clear-dl-history');
      if (clrHistBtn) clrHistBtn.style.display = hasFinishedHistory ? 'inline-flex' : 'none';
      const histFilter = document.getElementById('dl-history-filter');
      if (histFilter) {
        histFilter.style.display = (m.jobs || []).length >= 4 ? 'block' : 'none';
        histFilter.placeholder = isEn ? 'Filter downloaded files...' : 'Lọc tìm nhanh tệp đã tải...';
      }
      renderDownloadHistoryRows();
    }

    // Software Update Badge & Pane
    renderSpeedCards(false);
    const homeToolbarBtn = document.getElementById('btn-toolbar-home');
    if (homeToolbarBtn) {
      homeToolbarBtn.title = state.custom_home_url
        ? (isEn ? `Home: ${state.custom_home_url} (Alt+Home)` : `Trang chủ: ${state.custom_home_url} (Alt+Home)`)
        : (isEn ? 'Banana Speed Dial Home (Alt+Home)' : 'Trang chủ Banana Speed Dial (Alt+Home)');
    }
    if (state.update) {
      const upd = state.update;
      const isMsix = !!state.is_msix_store;
      const updPill = document.getElementById('update-pill');
      const applyBtn = document.getElementById('btn-apply-upd');
      const checkBtn = document.getElementById('btn-check-upd');
      const pinBtn = document.getElementById('btn-pin-desktop');
      const autoBtnEl = document.getElementById('btn-auto-upd');
      const msStoreBtn = document.getElementById('btn-ms-store');
      const chanLbl = document.getElementById('upd-channel-lbl');
      const menuVerBadge = document.getElementById('menu-badge-ver');

      document.getElementById('upd-cur-ver').textContent = `v${upd.current_version}`;
      if (menuVerBadge) menuVerBadge.textContent = `v${upd.current_version}`;

      if (isMsix) {
        updPill.style.display = 'none';
        applyBtn.style.display = 'none';
        if (checkBtn) checkBtn.style.display = 'none';
        if (pinBtn) pinBtn.style.display = 'none';
        if (autoBtnEl) autoBtnEl.style.display = 'none';
        if (msStoreBtn) {
          msStoreBtn.style.display = 'inline-flex';
          msStoreBtn.textContent = isEn ? 'Open in Microsoft Store' : 'Mở trên Microsoft Store';
        }
        if (chanLbl) {
          chanLbl.textContent = isEn
            ? 'Channel: Microsoft Store Evergreen Package (MSIX)'
            : 'Kênh phân phối: Microsoft Store Chính Thức (MSIX)';
        }
        const stMsg = document.getElementById('upd-status-msg');
        stMsg.textContent = isEn
          ? 'Updates are managed and delivered automatically by the Microsoft Store.'
          : 'Phiên bản được quản lý và tự động cập nhật trực tiếp qua Microsoft Store.';
        stMsg.style.color = '#34D399';
      } else {
        if (msStoreBtn) msStoreBtn.style.display = 'none';
        if (checkBtn) checkBtn.style.display = 'inline-flex';
        if (pinBtn) pinBtn.style.display = 'inline-flex';
        if (autoBtnEl) autoBtnEl.style.display = 'inline-flex';
        const isAvail = upd.status === 'update_available';
        updPill.style.display = isAvail ? 'inline-flex' : 'none';
        if (isAvail) {
          updPill.textContent = isEn ? `Update v${upd.latest_version}` : `Bản mới v${upd.latest_version}`;
          if (menuVerBadge) {
            menuVerBadge.textContent = `Update v${upd.latest_version}`;
            menuVerBadge.classList.add('gold');
          }
        } else if (menuVerBadge) {
          menuVerBadge.classList.remove('gold');
        }
        document.getElementById('upd-status-msg').textContent = isEn ? upd.message_en : upd.message_vi;
        document.getElementById('upd-status-msg').style.color =
          isAvail ? 'var(--banana)' : (upd.status === 'up_to_date' ? 'var(--emerald)' : 'var(--text-main)');
        applyBtn.style.display = (isAvail && upd.staged_exe_path) ? 'inline-flex' : 'none';
      }
    }

    const autoBtn = document.getElementById('btn-auto-upd');
    if (autoBtn) {
      const on = state.auto_check_updates !== false;
      autoBtn.textContent = isEn ? `Auto: ${on ? 'ON' : 'OFF'}` : `Tự động: ${on ? 'BẬT' : 'TẮT'}`;
      autoBtn.classList.toggle('active-green', on);
    }

    // Vertical 1-Column Isolated Profile List (with 60fps Drag-and-Drop Reorder, Pin-to-Top & Quick Filter)
    const menuProfBadge = document.getElementById('menu-badge-profiles');
    if (menuProfBadge) menuProfBadge.textContent = `${state.containers.length}`;

    const profSum = document.getElementById('profiles-summary-lbl');
    if (profSum) {
      profSum.textContent = isEn
        ? `${state.containers.length} Profiles · Drag ⠿ to reorder`
        : `${state.containers.length} Hồ sơ · Kéo ⠿ để sắp xếp`;
    }
    const addLbl = document.getElementById('lbl-add-profile');
    if (addLbl) addLbl.textContent = isEn ? 'Add' : 'Thêm';

    const pFilterWrap = document.getElementById('profile-filter-wrap');
    const pSearchInp = document.getElementById('profile-search-input');
    if (pFilterWrap && pSearchInp) {
      pFilterWrap.style.display = state.containers.length >= 6 ? 'block' : 'none';
      pSearchInp.placeholder = isEn
        ? '🔍 Filter profiles (press Enter to open)...'
        : '🔍 Tìm nhanh Hồ sơ (nhấn Enter để mở ngay)...';
    }

    renderProfileCardsList();

    // ================= BOOKMARKS BAR, OMNIBOX STAR, BRAVE IMPORTER & DEFAULT BROWSER =================
    const bms = state.bookmarks || [];
    const activeBmCid = state.active_bookmark_container_id || 'personal';
    const activeBmProf = state.containers.find(c => c.id === activeBmCid) || defC;
    const activeBmProfName = isEn ? activeBmProf.name_en : activeBmProf.name_vi;
    const activeProfCount = Number(state.active_profile_bookmarks_count || 0);
    const barNodes = state.bar_nodes || [];
    const otherCount = Number(state.other_bookmarks_count || 0);
    const profFolders = state.profile_bookmark_folders || [];
    const isCompactBar = !!state.compact_bookmarks_bar;
    const showBmBar = !!state.show_bookmarks_bar && (activeProfCount > 0 || profFolders.length > 0);
    document.body.classList.toggle('has-bm-bar', showBmBar);
    document.body.classList.toggle('bm-compact', isCompactBar);

    const starBtn = document.getElementById('bookmark-star-btn');
    const starSvg = document.getElementById('bookmark-star-svg');
    if (starBtn && starSvg) {
      const starred = !!state.active_tab_bookmarked;
      starBtn.classList.toggle('gold-active', starred);
      starSvg.setAttribute('fill', starred ? '#F5C518' : 'none');
      starSvg.setAttribute('stroke', starred ? '#F5C518' : 'currentColor');
      starBtn.title = isMacPlatform
        ? (isEn ? `Bookmark in ${activeBmProfName} (⌘D)` : `Lưu dấu trang vào Hồ sơ ${activeBmProfName} (⌘D)`)
        : (isEn ? `Bookmark in ${activeBmProfName} (Ctrl+D)` : `Lưu dấu trang vào Hồ sơ ${activeBmProfName} (Ctrl+D)`);
    }

    const menuBmBadge = document.getElementById('menu-badge-bm');
    if (menuBmBadge) menuBmBadge.textContent = `${activeProfCount}`;
    const bmProfDot = document.getElementById('bm-prof-dot');
    if (bmProfDot) bmProfDot.style.background = activeBmProf.color || '#3B82F6';
    const bmAllLbl = document.getElementById('bm-all-lbl');
    if (bmAllLbl) bmAllLbl.textContent = `${activeProfCount}`;
    const bmAllBtn = document.getElementById('bm-all-btn');
    if (bmAllBtn) {
      bmAllBtn.title = isEn
        ? `${activeBmProfName} Bookmarks (${activeProfCount} in this profile · ${bms.length} total)`
        : `Dấu trang Hồ sơ ${activeBmProfName} (${activeProfCount} trang riêng · Tổng ${bms.length} toàn trình duyệt)`;
    }

    const scopeProfBtn = document.getElementById('bm-scope-profile-btn');
    const scopeAllBtn = document.getElementById('bm-scope-all-btn');
    if (scopeProfBtn) {
      scopeProfBtn.textContent = isEn
        ? `${activeBmProfName} (${activeProfCount})`
        : `${activeBmProfName} (${activeProfCount})`;
      scopeProfBtn.classList.toggle('active-gold', bmManagerScope === 'profile');
    }
    if (scopeAllBtn) {
      scopeAllBtn.textContent = isEn
        ? `All Profiles (${bms.length})`
        : `Tất cả Hồ sơ (${bms.length})`;
      scopeAllBtn.classList.toggle('active-gold', bmManagerScope === 'all');
    }

    const bmBarToggleBtn = document.getElementById('btn-toggle-bm-bar');
    if (bmBarToggleBtn) {
      const barOn = !!state.show_bookmarks_bar;
      bmBarToggleBtn.textContent = isEn ? `Bar: ${barOn ? 'ON' : 'OFF'}` : `Thanh: ${barOn ? 'BẬT' : 'TẮT'}`;
      bmBarToggleBtn.classList.toggle('active-green', barOn);
    }
    const bmCompactPaneBtn = document.getElementById('btn-toggle-bm-compact');
    if (bmCompactPaneBtn) {
      bmCompactPaneBtn.textContent = isEn
        ? `Icons: ${isCompactBar ? 'ON' : 'OFF'}`
        : `Thu gọn: ${isCompactBar ? 'BẬT' : 'TẮT'}`;
      bmCompactPaneBtn.classList.toggle('active-gold', isCompactBar);
    }
    const bmCompactBarBtn = document.getElementById('bm-compact-bar-btn');
    if (bmCompactBarBtn) {
      bmCompactBarBtn.classList.toggle('bm-compact-active', isCompactBar);
      bmCompactBarBtn.title = isCompactBar
        ? (isEn ? 'Compact Icon-Only Bar: ON (Click to show page titles)' : 'Chế độ Chỉ hiện Icon: ĐANG BẬT (Bấm để hiện lại tên trang)')
        : (isEn ? 'Switch to Compact Icon-Only Bar (fits 3x more links)' : 'Bật chế độ Thu gọn Chỉ hiện Icon (chứa gấp 3 lần dấu trang)');
    }

    const otherBtn = document.getElementById('bm-other-btn');
    const otherLbl = document.getElementById('bm-other-lbl');
    if (otherBtn && otherLbl) {
      otherBtn.style.display = otherCount > 0 ? 'inline-flex' : 'none';
      otherLbl.textContent = isEn
        ? (isCompactBar ? `${otherCount}` : `Other (${otherCount})`)
        : (isCompactBar ? `${otherCount}` : `Khác (${otherCount})`);
      otherBtn.title = isEn
        ? `Other Bookmarks (${otherCount} items) — Click to open folder menu`
        : `Dấu trang khác (${otherCount} mục) — Bấm để xổ danh sách thư mục`;
    }

    const bmHdr = document.getElementById('bm-saved-count-hdr');
    if (bmHdr) {
      bmHdr.textContent = isEn
        ? `${activeBmProfName} Bookmarks (${activeProfCount})`
        : `Dấu Trang · ${activeBmProfName} (${activeProfCount})`;
    }
    const saveCurBtn = document.getElementById('btn-bm-save-cur');
    if (saveCurBtn) {
      saveCurBtn.textContent = state.active_tab_bookmarked
        ? (isEn ? '★ Saved' : '★ Đã lưu')
        : (isEn ? '+ Bookmark Tab' : '+ Lưu Tab này');
    }

    // Render Grouped Top-Level Bookmarks Bar (`📁 Folders` + Root Links) with Exact-Fit `»` Overflow!
    if (showBmBar) {
      const bmStrip = document.getElementById('bm-strip');
      bmStrip.innerHTML = '';
      cachedBarNodesTotal = barNodes.length;
      const maxDomCandidates = 52; // Even at 26px icon-only width, 52 items > 1500px; rest go straight into `»`!
      barNodes.slice(0, maxDomCandidates).forEach(node => {
        const btn = document.createElement('button');
        if (node.kind === 'folder') {
          btn.className = 'bm-pill bm-folder-pill';
          btn.title = isEn
            ? `Folder: ${node.label} (${node.count} bookmarks) — Click to open dropdown`
            : `Thư mục: ${node.label} (${node.count} dấu trang) — Bấm để xổ menu`;
          btn.onclick = () => openNativeBookmarkPopup(btn, 'folder', node.folder, 0);

          const fIcon = document.createElement('span');
          fIcon.style.display = 'inline-flex';
          fIcon.style.flexShrink = '0';
          fIcon.innerHTML = '<svg width="13" height="13" viewBox="0 0 24 24" fill="rgba(245,197,24,0.2)" stroke="#F5C518" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/></svg>';
          btn.appendChild(fIcon);

          const txt = document.createElement('span');
          txt.className = 'bm-pill-txt';
          txt.textContent = node.label;
          btn.appendChild(txt);

          const chev = document.createElement('span');
          chev.className = 'bm-folder-cnt';
          chev.textContent = '▾';
          btn.appendChild(chev);
        } else {
          btn.className = 'bm-pill' + (isCompactBar ? ' bm-compact-icon' : '');
          btn.title = `${node.label || node.url}\n${node.url}`;
          btn.onclick = () => sendCmd({ type: 'navigate', url: node.url });
          btn.onauxclick = (ev) => {
            if (ev.button === 1) {
              ev.preventDefault();
              const cid = state.default_container_id || 'personal';
              sendCmd({ type: 'new_tab_in_container', container_id: cid });
              setTimeout(() => sendCmd({ type: 'navigate', url: node.url }), 40);
            }
          };
          btn.appendChild(createBookmarkFaviconNode(node.url));
          if (!isCompactBar) {
            const txt = document.createElement('span');
            txt.className = 'bm-pill-txt';
            txt.textContent = node.label || node.url;
            btn.appendChild(txt);
          }
        }
        bmStrip.appendChild(btn);
      });

      recalculateBookmarksBarOverflow();
    }

    // Render Auto-Detected Browsers (Brave, Chrome, Edge, Cốc Cốc, HTML)
    const detBox = document.getElementById('detected-browsers-list');
    if (detBox && state.detected_browsers) {
      detBox.innerHTML = '';
      state.detected_browsers.forEach(src => {
        const row = document.createElement('div');
        row.style.display = 'flex';
        row.style.alignItems = 'center';
        row.style.justifyContent = 'space-between';
        row.style.gap = '8px';
        row.style.padding = '6px 9px';
        row.style.borderRadius = '8px';
        row.style.background = 'var(--chrome-elev)';
        row.style.border = src.id === 'brave' && src.installed ? '1px solid rgba(249,115,22,0.45)' : '1px solid var(--chrome-border)';

        const info = document.createElement('div');
        info.style.minWidth = '0';
        const titleLine = document.createElement('div');
        titleLine.style.fontSize = '12px';
        titleLine.style.fontWeight = '600';
        titleLine.style.color = src.installed ? 'var(--text-main)' : 'var(--text-dim)';
        titleLine.textContent = src.name;
        const subLine = document.createElement('div');
        subLine.style.fontSize = '10.5px';
        subLine.style.color = src.installed ? '#34D399' : '#6B7280';
        subLine.textContent = src.installed
          ? (isEn
              ? `${src.bookmarks_count} bookmarks · ${src.profiles_count} profile(s) detected`
              : `Phát hiện ${src.bookmarks_count} dấu trang · ${src.profiles_count} hồ sơ`)
          : (isEn ? 'Not detected on this PC' : 'Chưa cài trên máy này');
        info.appendChild(titleLine);
        info.appendChild(subLine);

        const impBtn = document.createElement('button');
        impBtn.className = 'pill-btn' + (src.installed ? ' cta-gold' : '');
        impBtn.style.height = '24px';
        impBtn.style.padding = '0 10px';
        impBtn.style.fontSize = '11px';
        impBtn.disabled = !src.installed;
        impBtn.style.opacity = src.installed ? '1' : '0.45';
        impBtn.textContent = isEn ? 'Import' : 'Nhập ngay';
        impBtn.onclick = () => triggerBrowserImport(src.id);

        row.appendChild(info);
        row.appendChild(impBtn);
        detBox.appendChild(row);
      });
    }

    // Search Engine Active Pill & Dynamic Omnibox Placeholder
    const curSe = (state.search_engine || 'google').toLowerCase();
    document.querySelectorAll('#search-engine-grid button').forEach(btn => {
      btn.classList.toggle('active-gold', btn.getAttribute('data-se') === curSe);
    });
    const seName = curSe === 'brave' ? 'Brave' : (curSe === 'duckduckgo' ? 'DuckDuckGo' : (curSe === 'bing' ? 'Bing' : 'Google'));
    const dynPh = isEn ? `Search ${seName} or type a URL` : `Tìm trên ${seName} hoặc nhập địa chỉ web`;
    document.getElementById('url-input').placeholder = dynPh;
    document.getElementById('hero-search-input').placeholder = dynPh;

    const customImpInp = document.getElementById('import-custom-path');
    if (customImpInp) {
      customImpInp.placeholder = isEn
        ? 'Or paste bookmarks.html / User Data folder path...'
        : 'Hoặc dán đường dẫn tệp bookmarks.html / thư mục User Data...';
    }
    const bmSearchInp = document.getElementById('bm-search-input');
    if (bmSearchInp) {
      bmSearchInp.placeholder = isEn
        ? 'Filter bookmarks by title, URL, or folder...'
        : 'Tìm nhanh dấu trang theo tên, URL hoặc thư mục...';
    }

    renderBookmarksManagerList();
    renderHistoryManagerList();

    // Default Browser Status Badges (Menu, About & New Tab Chip)
    const isDef = !!state.is_default_browser;
    const defBadge = document.getElementById('menu-badge-default');
    if (defBadge) {
      defBadge.textContent = isDef ? (isEn ? '✓ Default' : '✓ Mặc định') : '1-Click';
      defBadge.classList.toggle('green', isDef);
      defBadge.classList.toggle('gold', !isDef);
    }
    const updDefBtn = document.getElementById('btn-set-default-upd');
    if (updDefBtn) {
      updDefBtn.innerHTML = isDef
        ? (isEn ? '✓ Default Browser' : '✓ Đã Là Mặc Định')
        : (isEn ? 'Set Default Browser' : 'Đặt Làm Mặc Định');
    }
    const ntBmLbl = document.getElementById('nt-bm-label');
    if (ntBmLbl) {
      ntBmLbl.textContent = activeProfCount > 0
        ? (isEn ? `${activeProfCount} Bookmarks` : `${activeProfCount} Dấu trang`)
        : (bms.length > 0
            ? (isEn ? `0 in ${activeBmProfName} (${bms.length} total)` : `0 ở ${activeBmProfName} (Tổng ${bms.length})`)
            : (isEn ? 'Import Brave / Chrome' : 'Nhập Dấu trang Brave'));
    }
    const ntDefChip = document.getElementById('nt-default-chip');
    const ntDefLbl = document.getElementById('nt-default-label');
    if (ntDefChip && ntDefLbl) {
      ntDefChip.style.display = isDef ? 'none' : 'inline-flex';
      ntDefLbl.textContent = isEn ? 'Set Default' : 'Đặt mặc định';
    }
    scheduleShellMetricsSync();
  };

  function renderProfileCardsList() {
    if (!lastState || !lastState.containers) return;
    if (activeProfileDragId) return;
    const state = lastState;
    const isEn = currentLang === 'en';
    const cGrid = document.getElementById('container-cards-grid');
    if (!cGrid) return;

    const pSearchInp = document.getElementById('profile-search-input');
    const pClearBtn = document.getElementById('profile-search-clear');
    const q = ((pSearchInp && pSearchInp.value) || '').trim().toLowerCase();
    if (pClearBtn) pClearBtn.style.display = q ? 'inline-flex' : 'none';

    const nonIncogIds = state.containers.filter(x => !x.incognito).map(x => x.id);
    const filtered = q
      ? state.containers.filter(c =>
          `${c.name_en || ''} ${c.name_vi || ''} ${c.badge || ''} ${c.proxy_badge || ''}`.toLowerCase().includes(q)
        )
      : state.containers;

    cGrid.innerHTML = '';
    if (filtered.length === 0) {
      cGrid.innerHTML = `<div style="color:var(--text-dim);font-size:12px;padding:12px 4px;text-align:center">${
        isEn ? 'No profiles match your filter.' : 'Không có Hồ sơ nào khớp từ khóa.'
      }</div>`;
      return;
    }

    filtered.forEach(c => {
      const nonIncogIdx = nonIncogIds.indexOf(c.id);
      const canReorder = !c.incognito && !q && nonIncogIds.length > 1;
      const card = document.createElement('div');
      card.className = 'c-card';
      card.setAttribute('data-cid', c.id);
      if (canReorder) card.setAttribute('data-draggable', '1');
      if (c.id === state.default_container_id) card.style.borderColor = c.color;
      card.onclick = () => {
        if (activeProfileDragId) return;
        sendCmd({ type: 'new_tab_in_container', container_id: c.id });
      };

      const label = isEn ? c.name_en : c.name_vi;
      const desc = c.incognito
        ? (isEn ? 'Ephemeral session wiped on exit' : 'Xóa sạch dấu vết ngay khi đóng')
        : (isEn ? 'Isolated cookies & login session' : 'Cookie & đăng nhập tách biệt 100%');

      const topRow = document.createElement('div');
      topRow.className = 'c-card-top';

      const titleWrap = document.createElement('div');
      titleWrap.className = 'c-card-title';

      if (canReorder) {
        const grip = document.createElement('span');
        grip.className = 'c-drag-grip';
        grip.title = isEn ? 'Drag up or down to reorder profile' : 'Giữ chuột kéo lên / xuống để đổi thứ tự';
        grip.innerHTML = '<svg width="11" height="14" viewBox="0 0 12 16" fill="currentColor"><circle cx="3.5" cy="3" r="1.25"/><circle cx="8.5" cy="3" r="1.25"/><circle cx="3.5" cy="8" r="1.25"/><circle cx="8.5" cy="8" r="1.25"/><circle cx="3.5" cy="13" r="1.25"/><circle cx="8.5" cy="13" r="1.25"/></svg>';
        grip.onpointerdown = (ev) => startProfilePointerDrag(ev, card, c.id);
        grip.onclick = (ev) => ev.stopPropagation();
        titleWrap.appendChild(grip);
      }

      const miniRing = document.createElement('span');
      miniRing.className = 'c-mini-ring';
      miniRing.style.borderColor = c.color;
      miniRing.innerHTML = profileShortCode(c, isEn);
      const nameSpan = document.createElement('span');
      nameSpan.style.overflow = 'hidden';
      nameSpan.style.textOverflow = 'ellipsis';
      nameSpan.style.whiteSpace = 'nowrap';
      nameSpan.textContent = label;
      titleWrap.appendChild(miniRing);
      titleWrap.appendChild(nameSpan);
      topRow.appendChild(titleWrap);

      const actRow = document.createElement('div');
      actRow.className = 'c-card-actions';

      if (!c.incognito && nonIncogIds.length > 1) {
        const orderGrp = document.createElement('span');
        orderGrp.className = 'c-order-group';

        if (nonIncogIdx >= 2) {
          const topBtn = document.createElement('button');
          topBtn.type = 'button';
          topBtn.className = 'c-act-btn';
          topBtn.style.minWidth = '20px';
          topBtn.style.padding = '0 3px';
          topBtn.title = isEn ? 'Move to #1 top of list' : 'Đưa nhanh lên đầu danh sách (#1)';
          topBtn.innerHTML = '<svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><line x1="5" y1="4" x2="19" y2="4"/><polyline points="7 13 12 8 17 13"/><line x1="12" y1="8" x2="12" y2="21"/></svg>';
          topBtn.onclick = (ev) => {
            ev.stopPropagation();
            sendCmd({ type: 'move_container_order', id: c.id, delta: 0, to_top: true });
          };
          orderGrp.appendChild(topBtn);
        }

        if (nonIncogIdx > 0) {
          const upBtn = document.createElement('button');
          upBtn.type = 'button';
          upBtn.className = 'c-act-btn';
          upBtn.style.minWidth = '20px';
          upBtn.style.padding = '0 3px';
          upBtn.title = isEn ? 'Move up (Shift+Click to move to top)' : 'Đẩy lên 1 bậc (Giữ Shift + Click để lên đầu)';
          upBtn.innerHTML = '<svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><polyline points="18 15 12 9 6 15"/></svg>';
          upBtn.onclick = (ev) => {
            ev.stopPropagation();
            sendCmd({ type: 'move_container_order', id: c.id, delta: -1, to_top: !!ev.shiftKey });
          };
          orderGrp.appendChild(upBtn);
        }

        if (nonIncogIdx >= 0 && nonIncogIdx < nonIncogIds.length - 1) {
          const dnBtn = document.createElement('button');
          dnBtn.type = 'button';
          dnBtn.className = 'c-act-btn';
          dnBtn.style.minWidth = '20px';
          dnBtn.style.padding = '0 3px';
          dnBtn.title = isEn ? 'Move down' : 'Đẩy xuống 1 bậc';
          dnBtn.innerHTML = '<svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><polyline points="6 9 12 15 18 9"/></svg>';
          dnBtn.onclick = (ev) => {
            ev.stopPropagation();
            sendCmd({ type: 'move_container_order', id: c.id, delta: 1, to_top: false });
          };
          orderGrp.appendChild(dnBtn);
        }

        actRow.appendChild(orderGrp);
      }

      if (!c.incognito) {
        const aiBtn = document.createElement('button');
        aiBtn.className = 'c-act-btn';
        aiBtn.style.width = 'auto';
        aiBtn.style.padding = '0 6px';
        aiBtn.style.fontSize = '10px';
        aiBtn.style.fontWeight = '700';
        aiBtn.style.color = c.ai_allowed ? 'var(--emerald)' : 'var(--text-dim)';
        aiBtn.title = c.ai_allowed
          ? (isEn ? 'AI MCP Allowed in this profile — Click to Lock' : 'Đang mở quyền AI MCP cho Hồ sơ này — Bấm để khóa')
          : (isEn ? 'Locked against AI MCP — Click to allow AI in this profile' : 'Đang khóa AI MCP — Bấm nếu muốn cấp quyền AI cho Hồ sơ này');
        aiBtn.textContent = c.ai_allowed ? '🤖 AI' : '🔒';
        aiBtn.onclick = (ev) => {
          ev.stopPropagation();
          sendCmd({ type: 'toggle_profile_ai', id: c.id });
        };
        actRow.appendChild(aiBtn);

        const editBtn = document.createElement('button');
        editBtn.className = 'c-act-btn';
        editBtn.title = isEn ? 'Edit name, color & HTTP/SOCKS5 Proxy' : 'Sửa tên, màu & gắn Proxy HTTP/SOCKS5';
        editBtn.innerHTML = '<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 20h9"/><path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z"/></svg>';
        editBtn.onclick = (ev) => {
          ev.stopPropagation();
          openProfileEditor(c);
        };
        actRow.appendChild(editBtn);

        const isConfirmClear = pendingCardConfirm && pendingCardConfirm.id === c.id && pendingCardConfirm.action === 'clear';
        const clearBtn = document.createElement('button');
        clearBtn.className = 'c-act-btn' + (isConfirmClear ? ' confirm-warn' : '');
        clearBtn.title = isEn ? 'Clear cookies & log out this profile' : 'Xóa cookie & đăng xuất Hồ sơ này';
        if (isConfirmClear) {
          clearBtn.textContent = isEn ? 'Clear?' : 'Xóa phiên?';
        } else {
          clearBtn.innerHTML = '<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/></svg>';
        }
        clearBtn.onclick = (ev) => {
          ev.stopPropagation();
          if (isConfirmClear) {
            pendingCardConfirm = null;
            sendCmd({ type: 'clear_container_data', id: c.id });
          } else {
            pendingCardConfirm = { id: c.id, action: 'clear' };
            renderProfileCardsList();
            clearTimeout(window.__confirmProfileTimer);
            window.__confirmProfileTimer = setTimeout(() => {
              pendingCardConfirm = null;
              renderProfileCardsList();
            }, 3500);
          }
        };
        actRow.appendChild(clearBtn);
      }

      if (!c.builtin_locked && !c.incognito && c.id !== 'personal' && c.id !== 'private') {
        const isConfirmDel = pendingCardConfirm && pendingCardConfirm.id === c.id && pendingCardConfirm.action === 'delete';
        const delBtn = document.createElement('button');
        delBtn.className = 'c-act-btn' + (isConfirmDel ? ' confirm-del' : '');
        delBtn.title = isEn ? 'Delete profile' : 'Xóa Hồ sơ này';
        if (isConfirmDel) {
          delBtn.textContent = isEn ? 'Delete?' : 'Xóa?';
        } else {
          delBtn.innerHTML = '<svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/></svg>';
        }
        delBtn.onclick = (ev) => {
          ev.stopPropagation();
          if (isConfirmDel) {
            pendingCardConfirm = null;
            sendCmd({ type: 'delete_container', id: c.id });
          } else {
            pendingCardConfirm = { id: c.id, action: 'delete' };
            renderProfileCardsList();
            clearTimeout(window.__confirmProfileTimer);
            window.__confirmProfileTimer = setTimeout(() => {
              pendingCardConfirm = null;
              renderProfileCardsList();
            }, 3500);
          }
        };
        actRow.appendChild(delBtn);
      }

      topRow.appendChild(actRow);
      card.appendChild(topRow);

      const descDiv = document.createElement('div');
      descDiv.className = 'c-card-desc';
      if (canReorder) descDiv.style.paddingLeft = '47px';
      descDiv.textContent = desc;
      card.appendChild(descDiv);

      if (c.proxy_badge) {
        const proxyPill = document.createElement('div');
        proxyPill.className = 'c-proxy-pill';
        if (canReorder) proxyPill.style.marginLeft = '47px';
        proxyPill.textContent = `● ${c.proxy_badge}`;
        proxyPill.title = `Dedicated Proxy: ${c.proxy_badge}`;
        card.appendChild(proxyPill);
      }

      cGrid.appendChild(card);
    });
  }

  // Lock browser chrome shell against accidental Ctrl+Wheel / Trackpad Pinch-Zoom & dynamically report
  // actual rendered DOM chrome height + side-panel width to Rust `relayout()` (immune to OS Text Size 110%..175%!).
  window.addEventListener('wheel', (e) => {
    if (e.ctrlKey) e.preventDefault();
  }, { passive: false });
  window.addEventListener('gesturestart', (e) => e.preventDefault(), { passive: false });
  window.addEventListener('gesturechange', (e) => e.preventDefault(), { passive: false });
  window.addEventListener('keydown', (e) => {
    if ((e.ctrlKey || e.metaKey) && (e.key === '+' || e.key === '-' || e.key === '=' || e.key === '0')) {
      e.preventDefault();
    }
  }, true);

  let lastReportedShellMetricsKey = '';
  let shellMetricsRaf = 0;
  function measureAndSyncShellMetrics() {
    shellMetricsRaf = 0;
    const vw = Math.round(window.innerWidth || 0);
    if (vw < 240) return;
    const navRow = document.querySelector('.nav-row');
    const bmBar = document.getElementById('bookmarks-bar');
    const hasBm = document.body.classList.contains('has-bm-bar');
    const isDeckOpen = document.body.classList.contains('deck-open');

    let topCss = hasBm ? 110 : 82;
    if (hasBm && bmBar && bmBar.offsetParent !== null) {
      const r = bmBar.getBoundingClientRect();
      if (r.bottom > 40) topCss = Math.ceil(r.bottom);
    } else if (navRow) {
      const r = navRow.getBoundingClientRect();
      if (r.bottom > 30) topCss = Math.ceil(r.bottom);
    }
    document.documentElement.style.setProperty('--chrome-top-h', `${topCss}px`);

    let sideCss = 384;
    if (isDeckOpen) {
      let span = 384;
      const railEl = document.querySelector('.side-dock-rail');
      const deckEl = document.getElementById('command-deck');
      if (railEl && railEl.offsetParent !== null) {
        const rr = railEl.getBoundingClientRect();
        if (rr.width > 120) span = Math.max(span, Math.ceil(vw - rr.left));
      }
      if (deckEl && deckEl.offsetParent !== null) {
        const dr = deckEl.getBoundingClientRect();
        if (dr.width > 120) span = Math.max(span, Math.ceil(vw - dr.left + 8));
      }
      sideCss = span;
    }

    const key = `${vw}|${topCss}|${sideCss}|${hasBm ? 1 : 0}|${isDeckOpen ? 1 : 0}`;
    if (key !== lastReportedShellMetricsKey) {
      lastReportedShellMetricsKey = key;
      sendCmd({
        type: 'sync_shell_metrics',
        viewport_w: vw,
        top_css: topCss,
        side_css: sideCss,
        has_bm: hasBm,
        deck_open: isDeckOpen
      });
    }
  }
  function scheduleShellMetricsSync() {
    if (shellMetricsRaf) return;
    shellMetricsRaf = requestAnimationFrame(measureAndSyncShellMetrics);
  }
  window.addEventListener('resize', scheduleShellMetricsSync);
  if (typeof ResizeObserver !== 'undefined') {
    const shellRo = new ResizeObserver(scheduleShellMetricsSync);
    ['.tab-row', '.nav-row', '#bookmarks-bar', '.side-dock-rail', '#command-deck'].forEach(sel => {
      const el = document.querySelector(sel);
      if (el) shellRo.observe(el);
    });
  }

  renderSpeedCards();
  scheduleShellMetricsSync();
</script>
</body>
</html>
"##;
