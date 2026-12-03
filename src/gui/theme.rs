//! Design system AMOLED — paleta referencial do master prompt.

pub const CSS: &str = r#"
window {
    background-color: #08090B;
    color: #F4F5F7;
    font-family: "Inter", "Geist", "Noto Sans", sans-serif;
    font-size: 13px;
}

.m808-sidebar {
    background-color: #111318;
    border-right: 1px solid #272B35;
    min-width: 210px;
}

.m808-sidebar row {
    padding: 10px 14px;
    border-radius: 8px;
    color: #9298A5;
}

.m808-sidebar row:hover { background-color: #181B22; color: #F4F5F7; }
.m808-sidebar row:selected { background-color: #181B22; color: #F4F5F7; }

.m808-header {
    background-color: #111318;
    border-bottom: 1px solid #272B35;
    padding: 10px 18px;
}

.m808-card {
    background-color: #111318;
    border: 1px solid #272B35;
    border-radius: 14px;
    padding: 18px;
}

.m808-card-elevated {
    background-color: #181B22;
    border: 1px solid #272B35;
    border-radius: 10px;
    padding: 14px;
}

.m808-title { font-size: 22px; font-weight: 700; color: #F4F5F7; }
.m808-header-title { font-size: 12px; font-weight: 700; color: #F4F5F7; }
.m808-subtitle { font-size: 13px; color: #9298A5; }
.m808-value { font-size: 28px; font-weight: 700; color: #F4F5F7; }
.m808-muted { color: #9298A5; }
.m808-accent { color: #A78BFA; font-weight: 600; }
.m808-success { color: #34D399; }
.m808-warning { color: #FBBF24; }
.m808-error { color: #F87171; }

.m808-badge {
    border-radius: 999px;
    padding: 3px 10px;
    font-size: 11px;
    font-weight: 600;
    background-color: #181B22;
    color: #9298A5;
}

.m808-badge-ok { background-color: rgba(52, 211, 153, 0.12); color: #34D399; }
.m808-badge-warn { background-color: rgba(251, 191, 36, 0.12); color: #FBBF24; }
.m808-badge-off { background-color: rgba(248, 113, 113, 0.12); color: #F87171; }

button.m808-primary {
    background-color: #8B5CF6;
    color: #ffffff;
    border-radius: 8px;
    padding: 8px 16px;
    font-weight: 600;
}
button.m808-primary:hover { background-color: #A78BFA; }
button.m808-primary:disabled { background-color: #272B35; color: #9298A5; }

.m808-stage {
    background-color: #181B22;
    border: 1px solid #272B35;
    border-radius: 10px;
    padding: 12px;
}

.m808-page { padding: 22px 26px; }
"#;

pub const ACCENT: &str = "#8B5CF6";
pub const ACCENT_HOVER: &str = "#A78BFA";
