//! Studio's icons: Lucide's outline set (ISC licence, lucide.dev; see LICENSE below), drawn
//! in place of OpenCode's own while the Studio theme is on, through Rune's icon swap. Generated
//! from lucide-static 0.468.0; each maps one OpenCode icon name to its closest Lucide icon.
//!
//! Lucide ISC licence: Copyright (c) for portions of Lucide are held by Cole Bemis 2013-2022 as
//! part of Feather (MIT). All other copyright (c) for Lucide are held by Lucide Contributors 2022.
//! Permission to use, copy, modify, and/or distribute this software for any purpose with or without
//! fee is hereby granted, provided that the above copyright notice and this permission notice appear
//! in all copies. THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES.

use rune::Icon;

/// Lucide's 2-unit stroke, thinned to Codex's weight at 16 pt.
macro_rules! lucide {
    ($id:ident, $name:literal, $body:literal) => {
        static $id: Icon = Icon { name: $name, view: 24.0, body: concat!(r#"<g fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">"#, $body, "</g>") };
    };
}

lucide!(CHEVRON_DOWN, "studio-chevron-down", r#"<path d="m6 9 6 6 6-6"/>"#);
lucide!(CHEVRON_RIGHT, "studio-chevron-right", r#"<path d="m9 18 6-6-6-6"/>"#);
lucide!(CHEVRON_LEFT, "studio-chevron-left", r#"<path d="m15 18-6-6 6-6"/>"#);
lucide!(PLUS, "studio-plus", r#"<path d="M5 12h14"/> <path d="M12 5v14"/>"#);
lucide!(PLUS_SMALL, "studio-plus-small", r#"<path d="M5 12h14"/> <path d="M12 5v14"/>"#);
lucide!(FOLDER, "studio-folder", r#"<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/>"#);
lucide!(CHECK, "studio-check", r#"<path d="M20 6 9 17l-5-5"/>"#);
lucide!(CHECK_SMALL, "studio-check-small", r#"<path d="M20 6 9 17l-5-5"/>"#);
lucide!(MAGNIFYING_GLASS, "studio-magnifying-glass", r#"<circle cx="11" cy="11" r="8"/> <path d="m21 21-4.3-4.3"/>"#);
lucide!(GLOBE, "studio-globe", r#"<circle cx="12" cy="12" r="10"/> <path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"/> <path d="M2 12h20"/>"#);
lucide!(CLOSE, "studio-close", r#"<path d="M18 6 6 18"/> <path d="m6 6 12 12"/>"#);
lucide!(XMARK_SMALL, "studio-xmark-small", r#"<path d="M18 6 6 18"/> <path d="m6 6 12 12"/>"#);
lucide!(OUTLINE_XMARK, "studio-outline-xmark", r#"<path d="M18 6 6 18"/> <path d="m6 6 12 12"/>"#);
lucide!(DIALOG_CLOSE, "studio-dialog-close", r#"<path d="M18 6 6 18"/> <path d="m6 6 12 12"/>"#);
lucide!(TOAST_CLOSE, "studio-toast-close", r#"<path d="M18 6 6 18"/> <path d="m6 6 12 12"/>"#);
lucide!(WARNING, "studio-warning", r#"<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"/> <path d="M12 9v4"/> <path d="M12 17h.01"/>"#);
lucide!(OUTLINE_DOTS, "studio-outline-dots", r#"<circle cx="12" cy="12" r="1"/> <circle cx="19" cy="12" r="1"/> <circle cx="5" cy="12" r="1"/>"#);
lucide!(OUTLINE_COPY, "studio-outline-copy", r#"<rect width="14" height="14" x="8" y="8" rx="2" ry="2"/> <path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>"#);
lucide!(COPY, "studio-copy", r#"<rect width="14" height="14" x="8" y="8" rx="2" ry="2"/> <path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>"#);
lucide!(SERVER, "studio-server", r#"<rect width="20" height="8" x="2" y="2" rx="2" ry="2"/> <rect width="20" height="8" x="2" y="14" rx="2" ry="2"/> <line x1="6" x2="6.01" y1="6" y2="6"/> <line x1="6" x2="6.01" y1="18" y2="18"/>"#);
lucide!(LOCK, "studio-lock", r#"<rect width="18" height="11" x="3" y="11" rx="2" ry="2"/> <path d="M7 11V7a5 5 0 0 1 10 0v4"/>"#);
lucide!(OUTLINE_WORKTREE, "studio-outline-worktree", r#"<path d="M9 20H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H20a2 2 0 0 1 2 2v5"/> <circle cx="13" cy="12" r="2"/> <path d="M18 19c-2.8 0-5-2.2-5-5v8"/> <circle cx="20" cy="19" r="2"/>"#);
lucide!(OUTLINE_HEXAGONAL_WARNING, "studio-outline-hexagonal-warning", r#"<path d="M12 16h.01"/> <path d="M12 8v4"/> <path d="M15.312 2a2 2 0 0 1 1.414.586l4.688 4.688A2 2 0 0 1 22 8.688v6.624a2 2 0 0 1-.586 1.414l-4.688 4.688a2 2 0 0 1-1.414.586H8.688a2 2 0 0 1-1.414-.586l-4.688-4.688A2 2 0 0 1 2 15.312V8.688a2 2 0 0 1 .586-1.414l4.688-4.688A2 2 0 0 1 8.688 2z"/>"#);
lucide!(EDIT, "studio-edit", r#"<path d="M12 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7"/> <path d="M18.375 2.625a1 1 0 0 1 3 3l-9.013 9.014a2 2 0 0 1-.853.505l-2.873.84a.5.5 0 0 1-.62-.62l.84-2.873a2 2 0 0 1 .506-.852z"/>"#);
lucide!(BRANCH, "studio-branch", r#"<line x1="6" x2="6" y1="3" y2="15"/> <circle cx="18" cy="6" r="3"/> <circle cx="6" cy="18" r="3"/> <path d="M18 9a9 9 0 0 1-9 9"/>"#);
lucide!(ARROW_LEFT, "studio-arrow-left", r#"<path d="m12 19-7-7 7-7"/> <path d="M19 12H5"/>"#);
lucide!(ARROW_RIGHT, "studio-arrow-right", r#"<path d="M5 12h14"/> <path d="m12 5 7 7-7 7"/>"#);
lucide!(TERMINAL, "studio-terminal", r#"<path d="m7 11 2-2-2-2"/> <path d="M11 13h4"/> <rect width="18" height="18" x="3" y="3" rx="2" ry="2"/>"#);
lucide!(CONSOLE, "studio-console", r#"<polyline points="4 17 10 11 4 5"/> <line x1="12" x2="20" y1="19" y2="19"/>"#);
lucide!(OUTLINE_CONSOLE, "studio-outline-console", r#"<polyline points="4 17 10 11 4 5"/> <line x1="12" x2="20" y1="19" y2="19"/>"#);
lucide!(TERMINAL_TAB, "studio-terminal-tab", r#"<polyline points="4 17 10 11 4 5"/> <line x1="12" x2="20" y1="19" y2="19"/>"#);
lucide!(ARROW_UP, "studio-arrow-up", r#"<path d="m5 12 7-7 7 7"/> <path d="M12 19V5"/>"#);
lucide!(ARROW_DOWN, "studio-arrow-down", r#"<path d="M12 5v14"/> <path d="m19 12-7 7-7-7"/>"#);
lucide!(RESET, "studio-reset", r#"<path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/> <path d="M3 3v5h5"/>"#);
lucide!(OUTLINE_EYE, "studio-outline-eye", r#"<path d="M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0"/> <circle cx="12" cy="12" r="3"/>"#);
lucide!(OUTLINE_EYE_SLASH, "studio-outline-eye-slash", r#"<path d="M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.747 10.747 0 0 1-1.444 2.49"/> <path d="M14.084 14.158a3 3 0 0 1-4.242-4.242"/> <path d="M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143"/> <path d="m2 2 20 20"/>"#);
lucide!(EYE_OFF, "studio-eye-off", r#"<path d="M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.747 10.747 0 0 1-1.444 2.49"/> <path d="M14.084 14.158a3 3 0 0 1-4.242-4.242"/> <path d="M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143"/> <path d="m2 2 20 20"/>"#);
lucide!(MONITOR, "studio-monitor", r#"<rect width="20" height="14" x="2" y="3" rx="2"/> <line x1="8" x2="16" y1="21" y2="21"/> <line x1="12" x2="12" y1="17" y2="21"/>"#);
lucide!(KEYBOARD, "studio-keyboard", r#"<path d="M10 8h.01"/> <path d="M12 12h.01"/> <path d="M14 8h.01"/> <path d="M16 12h.01"/> <path d="M18 8h.01"/> <path d="M6 8h.01"/> <path d="M7 16h10"/> <path d="M8 12h.01"/> <rect width="20" height="16" x="2" y="4" rx="2"/>"#);
lucide!(FOLDER_ADD_LEFT, "studio-folder-add-left", r#"<path d="M12 10v6"/> <path d="M9 13h6"/> <path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/>"#);
lucide!(SETTINGS_GEAR, "studio-settings-gear", r#"<path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z"/> <circle cx="12" cy="12" r="3"/>"#);
lucide!(REVIEW, "studio-review", r#"<path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/> <path d="M9 10h6"/> <path d="M12 13V7"/> <path d="M9 17h6"/>"#);
lucide!(OUTLINE_UNDO, "studio-outline-undo", r#"<path d="M9 14 4 9l5-5"/> <path d="M4 9h10.5a5.5 5.5 0 0 1 5.5 5.5a5.5 5.5 0 0 1-5.5 5.5H11"/>"#);
lucide!(OUTLINE_ARROW_UP_RIGHT, "studio-outline-arrow-up-right", r#"<path d="M7 7h10v10"/> <path d="M7 17 17 7"/>"#);
lucide!(ARROW_UP_RIGHT, "studio-arrow-up-right", r#"<path d="M7 7h10v10"/> <path d="M7 17 17 7"/>"#);
lucide!(EXTENSIONS, "studio-extensions", r#"<path d="M15.39 4.39a1 1 0 0 0 1.68-.474 2.5 2.5 0 1 1 3.014 3.015 1 1 0 0 0-.474 1.68l1.683 1.682a2.414 2.414 0 0 1 0 3.414L19.61 15.39a1 1 0 0 1-1.68-.474 2.5 2.5 0 1 0-3.014 3.015 1 1 0 0 1 .474 1.68l-1.683 1.682a2.414 2.414 0 0 1-3.414 0L8.61 19.61a1 1 0 0 0-1.68.474 2.5 2.5 0 1 1-3.014-3.015 1 1 0 0 0 .474-1.68l-1.683-1.682a2.414 2.414 0 0 1 0-3.414L4.39 8.61a1 1 0 0 1 1.68.474 2.5 2.5 0 1 0 3.014-3.015 1 1 0 0 1-.474-1.68l1.683-1.682a2.414 2.414 0 0 1 3.414 0z"/>"#);
lucide!(CODE_LINES, "studio-code-lines", r#"<path d="m18 16 4-4-4-4"/> <path d="m6 8-4 4 4 4"/> <path d="m14.5 4-5 16"/>"#);
lucide!(SLIDERS, "studio-sliders", r#"<line x1="21" x2="14" y1="4" y2="4"/> <line x1="10" x2="3" y1="4" y2="4"/> <line x1="21" x2="12" y1="12" y2="12"/> <line x1="8" x2="3" y1="12" y2="12"/> <line x1="21" x2="16" y1="20" y2="20"/> <line x1="12" x2="3" y1="20" y2="20"/> <line x1="14" x2="14" y1="2" y2="6"/> <line x1="8" x2="8" y1="10" y2="14"/> <line x1="16" x2="16" y1="18" y2="22"/>"#);
lucide!(OUTLINE_SLIDERS, "studio-outline-sliders", r#"<line x1="21" x2="14" y1="4" y2="4"/> <line x1="10" x2="3" y1="4" y2="4"/> <line x1="21" x2="12" y1="12" y2="12"/> <line x1="8" x2="3" y1="12" y2="12"/> <line x1="21" x2="16" y1="20" y2="20"/> <line x1="12" x2="3" y1="20" y2="20"/> <line x1="14" x2="14" y1="2" y2="6"/> <line x1="8" x2="8" y1="10" y2="14"/> <line x1="16" x2="16" y1="18" y2="22"/>"#);
lucide!(REFRESH, "studio-refresh", r#"<path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/> <path d="M21 3v5h-5"/> <path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/> <path d="M8 16H3v5"/>"#);
lucide!(OUTLINE_TRASH, "studio-outline-trash", r#"<path d="M3 6h18"/> <path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/> <path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/> <line x1="10" x2="10" y1="11" y2="17"/> <line x1="14" x2="14" y1="11" y2="17"/>"#);
lucide!(OUTLINE_EXPAND, "studio-outline-expand", r#"<polyline points="15 3 21 3 21 9"/> <polyline points="9 21 3 21 3 15"/> <line x1="21" x2="14" y1="3" y2="10"/> <line x1="3" x2="10" y1="21" y2="14"/>"#);
lucide!(OUTLINE_BRAIN, "studio-outline-brain", r#"<path d="M12 5a3 3 0 1 0-5.997.125 4 4 0 0 0-2.526 5.77 4 4 0 0 0 .556 6.588A4 4 0 1 0 12 18Z"/> <path d="M12 5a3 3 0 1 1 5.997.125 4 4 0 0 1 2.526 5.77 4 4 0 0 1-.556 6.588A4 4 0 1 1 12 18Z"/> <path d="M15 13a4.5 4.5 0 0 1-3-4 4.5 4.5 0 0 1-3 4"/> <path d="M17.599 6.5a3 3 0 0 0 .399-1.375"/> <path d="M6.003 5.125A3 3 0 0 0 6.401 6.5"/> <path d="M3.477 10.896a4 4 0 0 1 .585-.396"/> <path d="M19.938 10.5a4 4 0 0 1 .585.396"/> <path d="M6 18a4 4 0 0 1-1.967-.516"/> <path d="M19.967 17.484A4 4 0 0 1 18 18"/>"#);
lucide!(BRAIN, "studio-brain", r#"<path d="M12 5a3 3 0 1 0-5.997.125 4 4 0 0 0-2.526 5.77 4 4 0 0 0 .556 6.588A4 4 0 1 0 12 18Z"/> <path d="M12 5a3 3 0 1 1 5.997.125 4 4 0 0 1 2.526 5.77 4 4 0 0 1-.556 6.588A4 4 0 1 1 12 18Z"/> <path d="M15 13a4.5 4.5 0 0 1-3-4 4.5 4.5 0 0 1-3 4"/> <path d="M17.599 6.5a3 3 0 0 0 .399-1.375"/> <path d="M6.003 5.125A3 3 0 0 0 6.401 6.5"/> <path d="M3.477 10.896a4 4 0 0 1 .585-.396"/> <path d="M19.938 10.5a4 4 0 0 1 .585.396"/> <path d="M6 18a4 4 0 0 1-1.967-.516"/> <path d="M19.967 17.484A4 4 0 0 1 18 18"/>"#);
lucide!(MENU, "studio-menu", r#"<line x1="4" x2="20" y1="12" y2="12"/> <line x1="4" x2="20" y1="6" y2="6"/> <line x1="4" x2="20" y1="18" y2="18"/>"#);
lucide!(LAYOUT_RIGHT, "studio-layout-right", r#"<rect width="18" height="18" x="3" y="3" rx="2"/> <path d="M15 3v18"/>"#);
lucide!(LAYOUT_LEFT, "studio-layout-left", r#"<rect width="18" height="18" x="3" y="3" rx="2"/> <path d="M9 3v18"/>"#);
lucide!(HELP, "studio-help", r#"<circle cx="12" cy="12" r="10"/> <path d="M9.09 9a3 3 0 0 1 5.83 1c0 2-3 3-3 3"/> <path d="M12 17h.01"/>"#);
lucide!(FORK, "studio-fork", r#"<circle cx="12" cy="18" r="3"/> <circle cx="6" cy="6" r="3"/> <circle cx="18" cy="6" r="3"/> <path d="M18 9v2c0 .6-.4 1-1 1H7c-.6 0-1-.4-1-1V9"/> <path d="M12 12v3"/>"#);
lucide!(FILE_TREE, "studio-file-tree", r#"<path d="M20 10a1 1 0 0 0 1-1V6a1 1 0 0 0-1-1h-2.5a1 1 0 0 1-.8-.4l-.9-1.2A1 1 0 0 0 15 3h-2a1 1 0 0 0-1 1v5a1 1 0 0 0 1 1Z"/> <path d="M20 21a1 1 0 0 0 1-1v-3a1 1 0 0 0-1-1h-2.9a1 1 0 0 1-.88-.55l-.42-.85a1 1 0 0 0-.92-.6H13a1 1 0 0 0-1 1v5a1 1 0 0 0 1 1Z"/> <path d="M3 5a2 2 0 0 0 2 2h3"/> <path d="M3 3v13a2 2 0 0 0 2 2h3"/>"#);
lucide!(PANEL_FILETREE, "studio-panel-filetree", r#"<path d="M20 10a1 1 0 0 0 1-1V6a1 1 0 0 0-1-1h-2.5a1 1 0 0 1-.8-.4l-.9-1.2A1 1 0 0 0 15 3h-2a1 1 0 0 0-1 1v5a1 1 0 0 0 1 1Z"/> <path d="M20 21a1 1 0 0 0 1-1v-3a1 1 0 0 0-1-1h-2.9a1 1 0 0 1-.88-.55l-.42-.85a1 1 0 0 0-.92-.6H13a1 1 0 0 0-1 1v5a1 1 0 0 0 1 1Z"/> <path d="M3 5a2 2 0 0 0 2 2h3"/> <path d="M3 3v13a2 2 0 0 0 2 2h3"/>"#);
lucide!(FILE_DOCUMENT, "studio-file-document", r#"<path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/> <path d="M14 2v4a2 2 0 0 0 2 2h4"/> <path d="M10 9H8"/> <path d="M16 13H8"/> <path d="M16 17H8"/>"#);
lucide!(CUBE, "studio-cube", r#"<path d="M21 8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16Z"/> <path d="m3.3 7 8.7 5 8.7-5"/> <path d="M12 22V12"/>"#);
lucide!(CODE, "studio-code", r#"<polyline points="16 18 22 12 16 6"/> <polyline points="8 6 2 12 8 18"/>"#);
lucide!(CODE_SLASH, "studio-code-slash", r#"<polyline points="16 18 22 12 16 6"/> <polyline points="8 6 2 12 8 18"/>"#);
lucide!(CIRCLE_BAN_SIGN, "studio-circle-ban-sign", r#"<circle cx="12" cy="12" r="10"/> <path d="m4.9 4.9 14.2 14.2"/>"#);
lucide!(BRANCH_OUT, "studio-branch-out", r#"<path d="M6 3v12"/> <path d="M18 9a3 3 0 1 0 0-6 3 3 0 0 0 0 6z"/> <path d="M6 21a3 3 0 1 0 0-6 3 3 0 0 0 0 6z"/> <path d="M15 6a9 9 0 0 0-9 9"/> <path d="M18 15v6"/> <path d="M21 18h-6"/>"#);
lucide!(ARROW_UNDO_DOWN, "studio-arrow-undo-down", r#"<path d="M3 7v6h6"/> <path d="M21 17a9 9 0 0 0-9-9 9 9 0 0 0-6 2.3L3 13"/>"#);
lucide!(TEXT_WRAP, "studio-text-wrap", r#"<line x1="3" x2="21" y1="6" y2="6"/> <path d="M3 12h15a3 3 0 1 1 0 6h-4"/> <polyline points="16 16 14 18 16 20"/> <line x1="3" x2="10" y1="18" y2="18"/>"#);
lucide!(SQUARE_ARROW_TOP_RIGHT, "studio-square-arrow-top-right", r#"<path d="M21 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h6"/> <path d="m21 3-9 9"/> <path d="M15 3h6v6"/>"#);
lucide!(SHARE, "studio-share", r#"<path d="M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8"/> <polyline points="16 6 12 2 8 6"/> <line x1="12" x2="12" y1="2" y2="15"/>"#);
lucide!(PROVIDERS, "studio-providers", r#"<path d="M12 22v-5"/> <path d="M9 8V2"/> <path d="M15 8V2"/> <path d="M18 8v5a4 4 0 0 1-4 4h-4a4 4 0 0 1-4-4V8Z"/>"#);
lucide!(MODELS, "studio-models", r#"<rect width="16" height="16" x="4" y="4" rx="2"/> <rect width="6" height="6" x="9" y="9" rx="1"/> <path d="M15 2v2"/> <path d="M15 20v2"/> <path d="M2 15h2"/> <path d="M2 9h2"/> <path d="M20 15h2"/> <path d="M20 9h2"/> <path d="M9 2v2"/> <path d="M9 20v2"/>"#);
lucide!(OUTLINE_PHOTO, "studio-outline-photo", r#"<rect width="18" height="18" x="3" y="3" rx="2" ry="2"/> <circle cx="9" cy="9" r="2"/> <path d="m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21"/>"#);
lucide!(OUTLINE_MAGNIFIER_PLUS, "studio-outline-magnifier-plus", r#"<circle cx="11" cy="11" r="8"/> <line x1="21" x2="16.65" y1="21" y2="16.65"/> <line x1="11" x2="11" y1="8" y2="14"/> <line x1="8" x2="14" y1="11" y2="11"/>"#);
lucide!(OUTLINE_MAGNIFIER_MINUS, "studio-outline-magnifier-minus", r#"<circle cx="11" cy="11" r="8"/> <line x1="21" x2="16.65" y1="21" y2="16.65"/> <line x1="8" x2="14" y1="11" y2="11"/>"#);
lucide!(OUTLINE_CODE_BRACKETS, "studio-outline-code-brackets", r#"<path d="M8 3H7a2 2 0 0 0-2 2v5a2 2 0 0 1-2 2 2 2 0 0 1 2 2v5c0 1.1.9 2 2 2h1"/> <path d="M16 21h1a2 2 0 0 0 2-2v-5c0-1.1.9-2 2-2a2 2 0 0 1-2-2V5a2 2 0 0 0-2-2h-1"/>"#);
lucide!(NOTIFICATIONS, "studio-notifications", r#"<path d="M10.268 21a2 2 0 0 0 3.464 0"/> <path d="M3.262 15.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673C19.41 13.956 18 12.499 18 8A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326"/>"#);
lucide!(INFO, "studio-info", r#"<circle cx="12" cy="12" r="10"/> <path d="M12 16v-4"/> <path d="M12 8h.01"/>"#);
lucide!(FLASK, "studio-flask", r#"<path d="M14 2v6a2 2 0 0 0 .245.96l5.51 10.08A2 2 0 0 1 18 22H6a2 2 0 0 1-1.755-2.96l5.51-10.08A2 2 0 0 0 10 8V2"/> <path d="M6.453 15h11.094"/> <path d="M8.5 2h7"/>"#);
lucide!(DOWNLOAD, "studio-download", r#"<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/> <polyline points="7 10 12 15 17 10"/> <line x1="12" x2="12" y1="15" y2="3"/>"#);
lucide!(TITLEBAR_DOWNLOAD, "studio-titlebar-download", r#"<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/> <polyline points="7 10 12 15 17 10"/> <line x1="12" x2="12" y1="15" y2="3"/>"#);
lucide!(CIRCLE_CHECK, "studio-circle-check", r#"<circle cx="12" cy="12" r="10"/> <path d="m9 12 2 2 4-4"/>"#);
lucide!(CIRCLE_XMARK, "studio-circle-xmark", r#"<circle cx="12" cy="12" r="10"/> <path d="m15 9-6 6"/> <path d="m9 9 6 6"/>"#);
lucide!(BULLET_LIST, "studio-bullet-list", r#"<path d="M3 12h.01"/> <path d="M3 18h.01"/> <path d="M3 6h.01"/> <path d="M8 12h13"/> <path d="M8 18h13"/> <path d="M8 6h13"/>"#);
lucide!(ARROW_DOWN_TO_LINE, "studio-arrow-down-to-line", r#"<path d="M12 17V3"/> <path d="m6 11 6 6 6-6"/> <path d="M19 21H5"/>"#);
lucide!(APPEARANCE, "studio-appearance", r#"<circle cx="13.5" cy="6.5" r=".5" fill="currentColor"/> <circle cx="17.5" cy="10.5" r=".5" fill="currentColor"/> <circle cx="8.5" cy="7.5" r=".5" fill="currentColor"/> <circle cx="6.5" cy="12.5" r=".5" fill="currentColor"/> <path d="M12 2C6.5 2 2 6.5 2 12s4.5 10 10 10c.926 0 1.648-.746 1.648-1.688 0-.437-.18-.835-.437-1.125-.29-.289-.438-.652-.438-1.125a1.64 1.64 0 0 1 1.668-1.668h1.996c3.051 0 5.555-2.503 5.555-5.554C21.965 6.012 17.461 2 12 2z"/>"#);
lucide!(CLOCK, "studio-clock", r#"<circle cx="12" cy="12" r="10"/> <polyline points="12 6 12 12 16 14"/>"#);
lucide!(SESSIONS_STACK, "studio-sessions-stack", r#"<path d="M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8"/> <path d="M3 10a2 2 0 0 1 .709-1.528l7-5.999a2 2 0 0 1 2.582 0l7 5.999A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>"#);
lucide!(DRAFT_PENCIL, "studio-draft-pencil", r#"<path d="M12 20h9"/> <path d="M16.376 3.622a1 1 0 0 1 3.002 3.002L7.368 18.635a2 2 0 0 1-.855.506l-2.872.838a.5.5 0 0 1-.62-.62l.838-2.872a2 2 0 0 1 .506-.854z"/> <path d="m15 5 3 3"/>"#);
lucide!(OUTLINE_MIC, "studio-outline-mic", r#"<path d="M12 2a3 3 0 0 0-3 3v7a3 3 0 0 0 6 0V5a3 3 0 0 0-3-3Z"/> <path d="M19 10v2a7 7 0 0 1-14 0v-2"/> <line x1="12" x2="12" y1="19" y2="22"/>"#);
lucide!(OUTLINE_QUOTE, "studio-outline-quote", r#"<path d="M16 3a2 2 0 0 0-2 2v6a2 2 0 0 0 2 2 1 1 0 0 1 1 1v1a2 2 0 0 1-2 2 1 1 0 0 0-1 1v2a1 1 0 0 0 1 1 6 6 0 0 0 6-6V5a2 2 0 0 0-2-2z"/> <path d="M5 3a2 2 0 0 0-2 2v6a2 2 0 0 0 2 2 1 1 0 0 1 1 1v1a2 2 0 0 1-2 2 1 1 0 0 0-1 1v2a1 1 0 0 0 1 1 6 6 0 0 0 6-6V5a2 2 0 0 0-2-2z"/>"#);
lucide!(PIN, "studio-pin", r#"<path d="M12 17v5"/> <path d="M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z"/>"#);
lucide!(STAR, "studio-star", r#"<path d="M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.123 2.123 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.123 2.123 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.122 2.122 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.122 2.122 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.122 2.122 0 0 0 1.597-1.16z"/>"#);
lucide!(COMMENT, "studio-comment", r#"<path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/>"#);
lucide!(CHEVRON_GRABBER_VERTICAL, "studio-chevron-grabber-vertical", r#"<path d="m7 15 5 5 5-5"/> <path d="m7 9 5-5 5 5"/>"#);
lucide!(SELECT_CHEVRON, "studio-select-chevron", r#"<path d="m6 9 6 6 6-6"/>"#);
lucide!(PANEL_FILTER_SEARCH, "studio-panel-filter-search", r#"<path d="M3 6h18"/> <path d="M7 12h10"/> <path d="M10 18h4"/>"#);
lucide!(ARCHIVE, "studio-archive", r#"<rect width="20" height="5" x="2" y="3" rx="1"/> <path d="M4 8v11a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8"/> <path d="M10 12h4"/>"#);
lucide!(LINK, "studio-link", r#"<path d="M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71"/> <path d="M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"/>"#);
lucide!(ATTACHMENT, "studio-attachment", r#"<path d="M13.234 20.252 21 12.3"/> <path d="m16 6-8.414 8.586a2 2 0 0 0 0 2.828 2 2 0 0 0 2.828 0l8.414-8.586a4 4 0 0 0 0-5.656 4 4 0 0 0-5.656 0l-8.415 8.585a6 6 0 1 0 8.486 8.486"/>"#);
lucide!(IMAGE, "studio-image", r#"<rect width="18" height="18" x="3" y="3" rx="2" ry="2"/> <circle cx="9" cy="9" r="2"/> <path d="m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21"/>"#);
lucide!(TRASH, "studio-trash", r#"<path d="M3 6h18"/> <path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/> <path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/> <line x1="10" x2="10" y1="11" y2="17"/> <line x1="14" x2="14" y1="11" y2="17"/>"#);
lucide!(STATUS, "studio-status", r#"<rect width="20" height="8" x="2" y="2" rx="2" ry="2"/> <rect width="20" height="8" x="2" y="14" rx="2" ry="2"/> <line x1="6" x2="6.01" y1="6" y2="6"/> <line x1="6" x2="6.01" y1="18" y2="18"/>"#);
lucide!(OUTLINE_GLOBE, "studio-outline-globe", r#"<circle cx="12" cy="12" r="10"/> <path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"/> <path d="M2 12h20"/>"#);
lucide!(PHOTO, "studio-photo", r#"<rect width="18" height="18" x="3" y="3" rx="2" ry="2"/> <circle cx="9" cy="9" r="2"/> <path d="m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21"/>"#);
lucide!(LAYOUT_LEFT_FULL, "studio-layout-left-full", r#"<rect width="18" height="18" x="3" y="3" rx="2"/> <path d="M9 3v18"/>"#);
lucide!(LAYOUT_RIGHT_FULL, "studio-layout-right-full", r#"<rect width="18" height="18" x="3" y="3" rx="2"/> <path d="M15 3v18"/>"#);
lucide!(REVIEW_SPLIT, "studio-review-split", r#"<rect width="18" height="18" x="3" y="3" rx="2"/> <path d="M12 3v18"/>"#);
lucide!(REVIEW_UNIFIED, "studio-review-unified", r#"<rect width="18" height="18" x="3" y="3" rx="2"/> <path d="M3 12h18"/>"#);
lucide!(REVIEW_EXPAND_LINES, "studio-review-expand-lines", r#"<path d="M12 22v-6"/> <path d="M12 8V2"/> <path d="M4 12H2"/> <path d="M10 12H8"/> <path d="M16 12h-2"/> <path d="M22 12h-2"/> <path d="m15 19-3 3-3-3"/> <path d="m15 5-3-3-3 3"/>"#);
lucide!(REVIEW_COLLAPSE_LINES, "studio-review-collapse-lines", r#"<path d="M12 22v-6"/> <path d="M12 8V2"/> <path d="M4 12H2"/> <path d="M10 12H8"/> <path d="M16 12h-2"/> <path d="M22 12h-2"/> <path d="m15 19-3-3-3 3"/> <path d="m15 5-3 3-3-3"/>"#);
lucide!(SIDEBAR_MUTED, "studio-sidebar-muted", r#"<path d="M10.268 21a2 2 0 0 0 3.464 0"/> <path d="M17 17H4a1 1 0 0 1-.74-1.673C4.59 13.956 6 12.499 6 8a6 6 0 0 1 .258-1.742"/> <path d="m2 2 20 20"/> <path d="M8.668 3.01A6 6 0 0 1 18 8c0 2.687.77 4.653 1.707 6.05"/>"#);
lucide!(SIDEBAR_SPEAKER, "studio-sidebar-speaker", r#"<path d="M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298z"/> <path d="M16 9a5 5 0 0 1 0 6"/> <path d="M19.364 18.364a9 9 0 0 0 0-12.728"/>"#);
lucide!(LINE_COMMENT_PLUS, "studio-line-comment-plus", r#"<path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"/> <path d="M12 7v6"/> <path d="M9 10h6"/>"#);
lucide!(OUTLINE_ARROW_TO_CORNER_TOP_RIGHT, "studio-outline-arrow-to-corner-top-right", r#"<path d="M21 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h6"/> <path d="m21 3-9 9"/> <path d="M15 3h6v6"/>"#);
lucide!(VIEWPORT_ROTATE, "studio-viewport-rotate", r#"<path d="M21 12a9 9 0 1 1-9-9c2.52 0 4.93 1 6.74 2.74L21 8"/> <path d="M21 3v5h-5"/>"#);

/// The Studio icon drawn for `icon`, or `None` to keep OpenCode's own.
pub(crate) fn swap(icon: &Icon) -> Option<&'static Icon> {
    Some(match icon.name {
        "chevron-down" => &CHEVRON_DOWN,
        "chevron-right" => &CHEVRON_RIGHT,
        "chevron-left" => &CHEVRON_LEFT,
        "plus" => &PLUS,
        "plus-small" => &PLUS_SMALL,
        "folder" => &FOLDER,
        "check" => &CHECK,
        "check-small" => &CHECK_SMALL,
        "magnifying-glass" => &MAGNIFYING_GLASS,
        "globe" => &GLOBE,
        "close" => &CLOSE,
        "xmark-small" => &XMARK_SMALL,
        "outline-xmark" => &OUTLINE_XMARK,
        "dialog-close" => &DIALOG_CLOSE,
        "toast-close" => &TOAST_CLOSE,
        "warning" => &WARNING,
        "outline-dots" => &OUTLINE_DOTS,
        "outline-copy" => &OUTLINE_COPY,
        "copy" => &COPY,
        "server" => &SERVER,
        "lock" => &LOCK,
        "outline-worktree" => &OUTLINE_WORKTREE,
        "outline-hexagonal-warning" => &OUTLINE_HEXAGONAL_WARNING,
        "edit" => &EDIT,
        "branch" => &BRANCH,
        "arrow-left" => &ARROW_LEFT,
        "arrow-right" => &ARROW_RIGHT,
        "terminal" => &TERMINAL,
        "console" => &CONSOLE,
        "outline-console" => &OUTLINE_CONSOLE,
        "terminal-tab" => &TERMINAL_TAB,
        "arrow-up" => &ARROW_UP,
        "arrow-down" => &ARROW_DOWN,
        "reset" => &RESET,
        "outline-eye" => &OUTLINE_EYE,
        "outline-eye-slash" => &OUTLINE_EYE_SLASH,
        "eye-off" => &EYE_OFF,
        "monitor" => &MONITOR,
        "keyboard" => &KEYBOARD,
        "folder-add-left" => &FOLDER_ADD_LEFT,
        "settings-gear" => &SETTINGS_GEAR,
        "review" => &REVIEW,
        "outline-undo" => &OUTLINE_UNDO,
        "outline-arrow-up-right" => &OUTLINE_ARROW_UP_RIGHT,
        "arrow-up-right" => &ARROW_UP_RIGHT,
        "extensions" => &EXTENSIONS,
        "code-lines" => &CODE_LINES,
        "sliders" => &SLIDERS,
        "outline-sliders" => &OUTLINE_SLIDERS,
        "refresh" => &REFRESH,
        "outline-trash" => &OUTLINE_TRASH,
        "outline-expand" => &OUTLINE_EXPAND,
        "outline-brain" => &OUTLINE_BRAIN,
        "brain" => &BRAIN,
        "menu" => &MENU,
        "layout-right" => &LAYOUT_RIGHT,
        "layout-left" => &LAYOUT_LEFT,
        "help" => &HELP,
        "fork" => &FORK,
        "file-tree" => &FILE_TREE,
        "panel-filetree" => &PANEL_FILETREE,
        "file-document" => &FILE_DOCUMENT,
        "cube" => &CUBE,
        "code" => &CODE,
        "code-slash" => &CODE_SLASH,
        "circle-ban-sign" => &CIRCLE_BAN_SIGN,
        "branch-out" => &BRANCH_OUT,
        "arrow-undo-down" => &ARROW_UNDO_DOWN,
        "text-wrap" => &TEXT_WRAP,
        "square-arrow-top-right" => &SQUARE_ARROW_TOP_RIGHT,
        "share" => &SHARE,
        "providers" => &PROVIDERS,
        "models" => &MODELS,
        "outline-photo" => &OUTLINE_PHOTO,
        "outline-magnifier-plus" => &OUTLINE_MAGNIFIER_PLUS,
        "outline-magnifier-minus" => &OUTLINE_MAGNIFIER_MINUS,
        "outline-code-brackets" => &OUTLINE_CODE_BRACKETS,
        "notifications" => &NOTIFICATIONS,
        "info" => &INFO,
        "flask" => &FLASK,
        "download" => &DOWNLOAD,
        "titlebar-download" => &TITLEBAR_DOWNLOAD,
        "circle-check" => &CIRCLE_CHECK,
        "circle-xmark" => &CIRCLE_XMARK,
        "bullet-list" => &BULLET_LIST,
        "arrow-down-to-line" => &ARROW_DOWN_TO_LINE,
        "appearance" => &APPEARANCE,
        "clock" => &CLOCK,
        "sessions-stack" => &SESSIONS_STACK,
        "draft-pencil" => &DRAFT_PENCIL,
        "outline-mic" => &OUTLINE_MIC,
        "outline-quote" => &OUTLINE_QUOTE,
        "pin" => &PIN,
        "star" => &STAR,
        "comment" => &COMMENT,
        "chevron-grabber-vertical" => &CHEVRON_GRABBER_VERTICAL,
        "select-chevron" => &SELECT_CHEVRON,
        "panel-filter-search" => &PANEL_FILTER_SEARCH,
        "archive" => &ARCHIVE,
        "link" => &LINK,
        "attachment" => &ATTACHMENT,
        "image" => &IMAGE,
        "trash" => &TRASH,
        "status" => &STATUS,
        "outline-globe" => &OUTLINE_GLOBE,
        "photo" => &PHOTO,
        "layout-left-full" => &LAYOUT_LEFT_FULL,
        "layout-right-full" => &LAYOUT_RIGHT_FULL,
        "review-split" => &REVIEW_SPLIT,
        "review-unified" => &REVIEW_UNIFIED,
        "review-expand-lines" => &REVIEW_EXPAND_LINES,
        "review-collapse-lines" => &REVIEW_COLLAPSE_LINES,
        "sidebar-muted" => &SIDEBAR_MUTED,
        "sidebar-speaker" => &SIDEBAR_SPEAKER,
        "line-comment-plus" => &LINE_COMMENT_PLUS,
        "outline-arrow-to-corner-top-right" => &OUTLINE_ARROW_TO_CORNER_TOP_RIGHT,
        "viewport-rotate" => &VIEWPORT_ROTATE,
        _ => return None,
    })
}
