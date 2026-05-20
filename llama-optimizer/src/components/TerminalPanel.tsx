import { useState, useRef, useEffect, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { CliOutput, CliFinished } from "../types";

export default function TerminalPanel() {
  const [command, setCommand] = useState("");
  const [args, setArgs] = useState("");
  const [lines, setLines] = useState<CliOutput[]>([]);
  const [running, setRunning] = useState(false);
  const [finished, setFinished] = useState<CliFinished | null>(null);
  const [error, setError] = useState<string | null>(null);
  const outputRef = useRef<HTMLDivElement>(null);
  const unlistenRef = useRef<UnlistenFn | null>(null);
  const abortIdRef = useRef(Date.now().toString());

  useEffect(() => {
    return () => { unlistenRef.current?.(); };
  }, []);

  useEffect(() => {
    if (outputRef.current) {
      outputRef.current.scrollTop = outputRef.current.scrollHeight;
    }
  }, [lines]);

  const runCommand = useCallback(async () => {
    if (!command.trim()) return;
    setRunning(true);
    setFinished(null);
    setError(null);
    setLines([]);
    abortIdRef.current = Date.now().toString();

    const unlistenOut = await listen<CliOutput>("cli-output", (event) => {
      setLines((prev) => [...prev, event.payload]);
    });

    const unlistenFin = await listen<CliFinished>("cli-finished", (event) => {
      setFinished(event.payload);
      setRunning(false);
    });

    unlistenRef.current = () => { unlistenOut(); unlistenFin(); };

    const argList = args
      .split(/\s+/)
      .map((s) => s.trim())
      .filter((s) => s.length > 0);

    try {
      await invoke("run_cli_command", {
        command,
        args: argList,
        abortId: abortIdRef.current,
      });
    } catch (err) {
      setError(String(err));
      setRunning(false);
    }
  }, [command, args]);

  const stopCommand = useCallback(async () => {
    try {
      await invoke("abort_cli_command", { abortId: abortIdRef.current });
    } catch {}
  }, []);

  const clearOutput = () => {
    setLines([]);
    setFinished(null);
    setError(null);
  };

  return (
    <div className="terminal-panel">
      <h1>CLI Terminal</h1>

      <section className="card">
        <h2>Command</h2>
        <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
          <input
            type="text"
            value={command}
            onChange={(e) => setCommand(e.target.value)}
            placeholder="Program path (e.g. C:\llama\llama-cli.exe)"
            className="text-input"
            disabled={running}
          />
          <input
            type="text"
            value={args}
            onChange={(e) => setArgs(e.target.value)}
            placeholder="Arguments (e.g. -m model.gguf -p 'Hello' -n 256)"
            className="text-input"
            disabled={running}
          />
          <div style={{ display: "flex", gap: 8 }}>
            <button onClick={runCommand} disabled={running || !command.trim()} className="btn-primary">
              {running ? "Running..." : "Run"}
            </button>
            <button onClick={stopCommand} disabled={!running} className="btn-primary" style={{ background: "var(--red)" }}>
              Stop
            </button>
            <button onClick={clearOutput} className="btn-sm">
              Clear
            </button>
          </div>
        </div>
      </section>

      {error && <p className="error-text">{error}</p>}

      <section className="card" style={{ flex: 1 }}>
        <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", marginBottom: 8 }}>
          <h2 style={{ margin: 0 }}>Output</h2>
          {lines.length > 0 && (
            <span style={{ fontSize: 12, color: "var(--text-muted)" }}>{lines.length} lines</span>
          )}
        </div>
        <div
          ref={outputRef}
          className="terminal-output"
        >
          {lines.length === 0 && !running && (
            <span style={{ color: "var(--text-muted)", fontSize: 13 }}>Output will appear here...</span>
          )}
          {lines.map((l, i) => (
            <div
              key={i}
              className={`terminal-line ${l.is_error ? "terminal-error" : ""}`}
            >
              {l.line || " "}
            </div>
          ))}
          {running && (
            <div className="terminal-line" style={{ color: "var(--accent)" }}>▌</div>
          )}
        </div>
        {finished && (
          <div style={{ marginTop: 8, fontSize: 13, color: finished.exit_code === 0 ? "var(--green)" : "var(--red)" }}>
            Process exited with code {finished.exit_code} in {finished.elapsed_secs.toFixed(1)}s
          </div>
        )}
      </section>
    </div>
  );
}