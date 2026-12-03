//! Tema inspirado no software original: cinza escuro, vermelho e branco.

pub const CSS: &str = r#"
window, .m808-window {
    background-color: #141414;
    color: #f2f2f2;
    font-family: "Inter", "Noto Sans", sans-serif;
    font-size: 12px;
}

.m808-topbar {
    background-color: #1a1a1a;
    border-bottom: 1px solid #333;
    padding: 6px 14px;
}

.m808-emblem {
    border: 2px solid #4a4a4a;
    border-radius: 50%;
    padding: 5px;
    margin: 0 12px;
}

.m808-rgb-title {
    color: #e60012;
    font-size: 26px;
    font-weight: 800;
    font-style: italic;
}

.m808-gaming {
    color: #ffffff;
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 2px;
}

.m808-header-title { color: #f2f2f2; font-weight: 700; }

.m808-tabs {
    background-color: #1a1a1a;
    padding: 4px 8px 0 8px;
}

.m808-tab, .m808-profile {
    background-color: #202020;
    color: #f2f2f2;
    border: 1px solid #e60012;
    border-radius: 0;
    padding: 6px 14px;
    font-weight: 700;
}
.m808-tab:hover, .m808-profile:hover { background-color: #3a1013; }
.m808-tab:checked, .m808-profile:checked {
    background-color: #e60012;
    color: #ffffff;
}

.m808-card, .m808-card-elevated {
    background-color: #262626;
    border: 1px solid #3a3a3a;
    border-radius: 3px;
    padding: 14px;
}

.m808-title { font-size: 18px; font-weight: 700; color: #ffffff; }
.m808-subtitle { font-size: 11px; color: #bdbdbd; }
.m808-muted { color: #8a8a8a; font-size: 11px; }
.m808-value { font-size: 26px; font-weight: 700; color: #ffffff; }
.m808-accent { color: #ff4b57; font-weight: 700; }
.m808-success { color: #34d399; }
.m808-warning { color: #fbbF24; }
.m808-error { color: #ff6b6b; }

.m808-badge {
    border-radius: 0;
    padding: 3px 10px;
    font-size: 10px;
    font-weight: 700;
    background-color: #303030;
    color: #bdbdbd;
}
.m808-badge-ok { background-color: #2d1b1d; color: #ff6b6b; }
.m808-badge-warn { background-color: #3b2f13; color: #fbc02d; }
.m808-badge-off { background-color: #302020; color: #ff8a8a; }

button.m808-primary {
    background-color: #e60012;
    color: #ffffff;
    border-radius: 0;
    border: 1px solid #ff4b57;
    padding: 6px 18px;
    font-weight: 700;
}
button.m808-primary:hover { background-color: #ff1b2d; }
button.m808-primary:disabled { background-color: #3a3a3a; color: #8a8a8a; border-color: #555; }

.m808-stage {
    background-color: #1f1f1f;
    border: 1px solid #444;
    border-radius: 0;
    padding: 10px;
}

.m808-page { padding: 12px 16px; }

.m808-bottom {
    background-color: #1a1a1a;
    border-top: 1px solid #333;
    padding: 8px 12px;
}
"#;

pub const ACCENT: &str = "#E60012";
pub const ACCENT_HOVER: &str = "#FF1B2D";
