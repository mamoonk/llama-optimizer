import { useTheme } from "../ThemeContext";

export default function SettingsPanel() {
  const { theme, toggle } = useTheme();

  return (
    <div className="settings-panel">
      <h1>Settings</h1>

      <section className="card">
        <h2>Appearance</h2>
        <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between" }}>
          <div>
            <div style={{ fontWeight: 600, marginBottom: 2 }}>Theme</div>
            <div style={{ fontSize: 13, color: "var(--text-muted)" }}>Switch between dark and light mode</div>
          </div>
          <button className="btn-primary" onClick={toggle} style={{ minWidth: 100 }}>
            {theme === "dark" ? "☀️ Light" : "🌙 Dark"}
          </button>
        </div>
      </section>
    </div>
  );
}