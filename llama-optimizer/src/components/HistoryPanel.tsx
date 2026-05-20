import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  BarChart, Bar, XAxis, YAxis, Tooltip, ResponsiveContainer,
} from "recharts";
import type { SessionSummary, FullSession } from "../types";

export default function HistoryPanel() {
  const [sessions, setSessions] = useState<SessionSummary[]>([]);
  const [selected, setSelected] = useState<FullSession | null>(null);
  const [loading, setLoading] = useState(true);

  const loadList = async () => {
    setLoading(true);
    try {
      const list = await invoke<SessionSummary[]>("list_benchmark_sessions");
      setSessions(list);
    } catch { /* DB may not exist yet */ }
    setLoading(false);
  };

  useEffect(() => { loadList(); }, []);

  const handleSelect = async (id: number) => {
    try {
      const session = await invoke<FullSession>("load_benchmark_session", { sessionId: id });
      setSelected(session);
    } catch { /* ignore */ }
  };

  const handleDelete = async (id: number) => {
    try {
      await invoke("delete_benchmark_session", { sessionId: id });
      if (selected?.id === id) setSelected(null);
      loadList();
    } catch { /* ignore */ }
  };

  const chartData = (selected?.results ?? [])
    .filter((r) => r.success && r.output)
    .map((r) => ({
      name: r.config_label.slice(0, 16),
      tg: r.output!.tg_avg,
      pp: r.output!.pp_avg,
    }));

  return (
    <div className="history-panel">
      <h1>History</h1>

      <section className="card">
        <h2>Saved Sessions</h2>
        {loading ? (
          <p style={{ fontSize: 13, color: "var(--text-muted)" }}>Loading...</p>
        ) : sessions.length === 0 ? (
          <p style={{ fontSize: 13, color: "var(--text-muted)" }}>No saved sessions yet. Run benchmarks and save them to see history here.</p>
        ) : (
          <table className="result-table">
            <thead>
              <tr>
                <th>Model</th>
                <th>Mode</th>
                <th>Results</th>
                <th>Date</th>
                <th>Actions</th>
              </tr>
            </thead>
            <tbody>
              {sessions.map((s) => (
                <tr key={s.id}>
                  <td className="cell-mono">{s.model_name}</td>
                  <td>{s.mode}</td>
                  <td>{s.success_count}/{s.result_count}</td>
                  <td style={{ fontSize: 12, color: "var(--text-muted)" }}>{s.created_at.replace("T", " ").slice(0, 19)}</td>
                  <td>
                    <button className="btn-sm" onClick={() => handleSelect(s.id)}>View</button>
                    <button className="btn-sm btn-sm-danger" onClick={() => handleDelete(s.id)} style={{ marginLeft: 6 }}>Delete</button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>

      {selected && (
        <>
          <section className="card">
            <h2>Session Details</h2>
            <div className="grid-2col">
              <div><strong>Model:</strong> {selected.model_path}</div>
              <div><strong>Mode:</strong> {selected.mode}</div>
              <div><strong>Date:</strong> {selected.created_at.replace("T", " ").slice(0, 19)}</div>
              <div><strong>Results:</strong> {selected.results.filter((r) => r.success).length}/{selected.results.length} passed</div>
            </div>
          </section>

          {selected.results.length > 0 && (
            <section className="card">
              <h2>Results</h2>
              <table className="result-table">
                <thead>
                  <tr><th>Config</th><th>Status</th><th>tg_avg</th><th>pp_avg</th><th>Duration</th></tr>
                </thead>
                <tbody>
                  {selected.results.map((r) => (
                    <tr key={r.config_label + r.duration_ms}>
                      <td className="cell-mono">{r.config_label.slice(0, 22)}</td>
                      <td>{r.success ? <span style={{ color: "var(--green)" }}>OK</span> : <span style={{ color: "var(--red)" }}>FAIL</span>}</td>
                      <td>{r.output ? r.output.tg_avg.toFixed(1) : "—"}</td>
                      <td>{r.output ? r.output.pp_avg.toFixed(1) : "—"}</td>
                      <td>{(r.duration_ms / 1000).toFixed(1)}s</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </section>
          )}

          {chartData.length > 1 && (
            <section className="card">
              <h2>Comparison</h2>
              <ResponsiveContainer width="100%" height={250}>
                <BarChart data={chartData} margin={{ top: 20, right: 30, left: 20, bottom: 5 }}>
                  <XAxis dataKey="name" tick={{ fontSize: 10, fill: "var(--text-muted)" }} />
                  <YAxis tick={{ fontSize: 11, fill: "var(--text-muted)" }} />
                  <Tooltip contentStyle={{ background: "var(--surface)", border: "1px solid var(--border)", borderRadius: 6, fontSize: 13 }} />
                  <Bar dataKey="tg" fill="var(--accent)" name="tg_avg (t/s)" />
                  <Bar dataKey="pp" fill="var(--green)" name="pp_avg (t/s)" />
                </BarChart>
              </ResponsiveContainer>
            </section>
          )}

          {selected.optimization && (
            <section className="card">
              <h2>Optimization Result</h2>
              <div className="grid-2col">
                <div><strong>Best Score:</strong> {(selected.optimization.best.score * 100).toFixed(1)}%</div>
                <div><strong>Configs Ranked:</strong> {selected.optimization.ranked.length}</div>
              </div>
            </section>
          )}
        </>
      )}
    </div>
  );
}
