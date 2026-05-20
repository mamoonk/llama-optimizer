import { useState } from "react";
import { ThemeProvider } from "./ThemeContext";
import { AppProvider } from "./AppContext";
import HardwarePanel from "./components/HardwarePanel";
import ModelAnalyzer from "./components/ModelAnalyzer";
import BenchmarkRunner from "./components/BenchmarkRunner";
import OptimizerPanel from "./components/OptimizerPanel";
import CommandGenPanel from "./components/CommandGenPanel";
import HistoryPanel from "./components/HistoryPanel";
import ModelBrowser from "./components/ModelBrowser";
import TerminalPanel from "./components/TerminalPanel";
import HelpPanel from "./components/HelpPanel";
import AboutPanel from "./components/AboutPanel";
import SettingsPanel from "./components/SettingsPanel";
import "./App.css";

type Tab = "hardware" | "analyzer" | "benchmark" | "optimizer" | "commands" | "terminal" | "history" | "models" | "settings" | "help" | "about";

function AppInner() {
  const [tab, setTab] = useState<Tab>("hardware");

  return (
    <div className="app">
      <nav className="sidebar">
        <h1 className="logo">LLM Tune</h1>
        <div className="nav-main">
          <button
            className={`nav-btn ${tab === "hardware" ? "active" : ""}`}
            onClick={() => setTab("hardware")}
          >
            System Hardware
          </button>
          <button
            className={`nav-btn ${tab === "analyzer" ? "active" : ""}`}
            onClick={() => setTab("analyzer")}
          >
            Model Analyzer
          </button>
          <button
            className={`nav-btn ${tab === "benchmark" ? "active" : ""}`}
            onClick={() => setTab("benchmark")}
          >
            Benchmark Runner
          </button>
          <button
            className={`nav-btn ${tab === "optimizer" ? "active" : ""}`}
            onClick={() => setTab("optimizer")}
          >
            Optimizer
          </button>
          <button
            className={`nav-btn ${tab === "commands" ? "active" : ""}`}
            onClick={() => setTab("commands")}
          >
            Command Generator
          </button>
          <button
            className={`nav-btn ${tab === "terminal" ? "active" : ""}`}
            onClick={() => setTab("terminal")}
          >
            Terminal
          </button>
          <button
            className={`nav-btn ${tab === "history" ? "active" : ""}`}
            onClick={() => setTab("history")}
          >
            History
          </button>
          <button
            className={`nav-btn ${tab === "models" ? "active" : ""}`}
            onClick={() => setTab("models")}
          >
            Model Browser
          </button>
        </div>
        <div className="nav-bottom">
          <button
            className={`nav-btn ${tab === "settings" ? "active" : ""}`}
            onClick={() => setTab("settings")}
          >
            Settings
          </button>
          <button
            className={`nav-btn ${tab === "help" ? "active" : ""}`}
            onClick={() => setTab("help")}
          >
            Help
          </button>
          <button
            className={`nav-btn ${tab === "about" ? "active" : ""}`}
            onClick={() => setTab("about")}
          >
            About
          </button>
        </div>
      </nav>
      <main className="content">
        {tab === "hardware" && <HardwarePanel />}
        {tab === "analyzer" && <ModelAnalyzer />}
        {tab === "benchmark" && <BenchmarkRunner />}
        {tab === "optimizer" && <OptimizerPanel />}
        {tab === "commands" && <CommandGenPanel />}
        {tab === "terminal" && <TerminalPanel />}
        {tab === "history" && <HistoryPanel />}
        {tab === "models" && <ModelBrowser />}
        {tab === "settings" && <SettingsPanel />}
        {tab === "help" && <HelpPanel />}
        {tab === "about" && <AboutPanel />}
      </main>
    </div>
  );
}

function App() {
  return (
    <ThemeProvider>
      <AppProvider>
        <AppInner />
      </AppProvider>
    </ThemeProvider>
  );
}

export default App;
