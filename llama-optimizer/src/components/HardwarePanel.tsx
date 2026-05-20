import { useState, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import {
  BarChart, Bar, XAxis, YAxis, Tooltip, ResponsiveContainer, PieChart, Pie, Cell, Legend,
} from "recharts";
import type { HardwareInfo } from "../types";

const COLORS = ["var(--accent)", "var(--green)", "var(--orange)", "var(--red)"];

function formatVram(bytes: number): string {
  if (bytes === 0) return "N/A";
  return `${(bytes / 1_000_000_000).toFixed(1)} GB`;
}

const FEATURE_DESCRIPTIONS: Record<string, string> = {
  AVX: "128-bit SIMD for float/int ops",
  "AVX2": "256-bit SIMD (integer) – key for LLM inference speed",
  AVX512: "512-bit SIMD – fastest vector ops on supported CPUs",
  FMA: "Fused multiply-add – faster dot products",
  AMX: "Advanced Matrix Extensions – tile matrix ops (Sapphire Rapids)",
  AMX_BF16: "AMX BF16 tile matrix multiply",
  AMX_INT8: "AMX INT8 tile matrix multiply",
  SSE: "128-bit SIMD (legacy)",
  SSE2: "128-bit SIMD with integer support",
  SSE3: "128-bit SIMD with horizontal ops",
  SSSE3: "Supplemental SSE3 – shuffle/alignment",
  "SSE4.1": "SSE4.1 – dot product, blend",
  "SSE4.2": "SSE4.2 – string/text processing, CRC32, POPCNT",
  "SSE4a": "AMD SSE4 – masked min/max, LZCNT",
  POPCNT: "Population count – bit count instruction",
  LZCNT: "Leading zero count – used in optimizations",
  BMI1: "Bit Manipulation Insns 1 – ANDN, BEXTR, etc.",
  BMI2: "Bit Manipulation Insns 2 – BZHI, MULX, PDEP, PEXT",
  ADX: "Multi-precision add-carry – big integer math",
  AES: "AES-NI – hardware AES encryption",
  SHA: "SHA-1/SHA-256 hardware acceleration",
  RDRAND: "On-chip hardware random number generator",
  RDSEED: "On-chip seed generator for RNG",
  MMX: "Legacy 64-bit SIMD",
  "3DNow!": "AMD 3DNow! – legacy 3D SIMD",
  TBM: "Trailing Bit Manipulation (AMD)",
  XOP: "AMD eXtended Operations",
  F16C: "FP16 conversion instructions",
  CLFLUSH: "Cache line flush",
  CLFLUSHOPT: "Cache line flush optimized",
  CLWB: "Cache line write back",
  MOVBE: "Move big-endian – endian conversion",
  PCLMULQDQ: "Carry-less multiply for GHASH",
  XSAVE: "Save/restore processor state",
  OSXSAVE: "OS-enabled XSAVE",
  PCID: "Process context IDs – TLB efficiency",
  INVPCID: "Invalidate PCID – TLB management",
  RDTSCP: "Read timestamp counter (serialized)",
  SGX: "Software Guard Extensions – enclave memory",
  IBRS: "Indirect branch restricted speculation (Spectre v2)",
  STIBP: "Single-thread indirect branch predictor",
  SSBD: "Speculative store bypass disable",
  VMX: "Intel Virtual Machine Extensions",
  SVM: "AMD Secure Virtual Machine",
  "VT-x": "Intel virtualization technology",
  "AMD-V": "AMD virtualization",
  SMAP: "Supervisor Mode Access Prevention",
  SMEP: "Supervisor Mode Execution Prevention",
  UMIP: "User-mode instruction prevention",
  PKU: "Protection Keys for Userspace",
  CET_IBT: "Control-flow Enforcement – indirect branch tracking",
  CET_SS: "Control-flow Enforcement – shadow stack",
};

function FeatureBadge({ name }: { name: string }) {
  const desc = FEATURE_DESCRIPTIONS[name] ?? `ISA feature: ${name}`;
  return <span className="badge" data-tooltip={desc}>{name}</span>;
}

function LoadingSpinner() {
  return (
    <div className="scan-loading">
      <div className="spinner" />
      <div className="scan-loading-text">
        <strong>Please wait while I scan your system...</strong>
        <span>Detecting CPU, GPU, memory, storage, and runtime environment</span>
      </div>
    </div>
  );
}

export default function HardwarePanel() {
  const [hw, setHw] = useState<HardwareInfo | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const handleScan = useCallback(async () => {
    setLoading(true);
    setError(null);
    setHw(null);
    try {
      const data = await invoke<HardwareInfo>("scan_hardware");
      setHw(data);
    } catch (err) {
      setError(String(err));
    } finally {
      setLoading(false);
    }
  }, []);

  if (loading) {
    return (
      <div className="hardware-dashboard">
        <h1>System Hardware</h1>
        <section className="card scan-card">
          <LoadingSpinner />
        </section>
      </div>
    );
  }

  if (!hw) {
    return (
      <div className="hardware-dashboard">
        <h1>System Hardware</h1>
        <section className="card scan-card">
          <p style={{ marginBottom: 16, fontSize: 14, color: "var(--text-muted)", textAlign: "center" }}>
            Scan your system to detect CPU, GPU, memory, storage, and available runtimes.
          </p>
          <div style={{ display: "flex", justifyContent: "center" }}>
            <button onClick={handleScan} className="btn-primary btn-large">
              Scan Hardware
            </button>
          </div>
          {error && <p className="error-text" style={{ textAlign: "center", marginTop: 12 }}>{error}</p>}
        </section>
      </div>
    );
  }

  const memPct = hw.memory.total_gb > 0 ? ((hw.memory.used_bytes / hw.memory.total_bytes) * 100).toFixed(0) : "0";

  const memChartData = [
    { name: "Used", GB: +(hw.memory.total_gb - hw.memory.available_gb).toFixed(1) },
    { name: "Free", GB: +hw.memory.available_gb.toFixed(1) },
  ];

  const storageChartData = hw.storage.map((d) => ({
    name: d.mount_point,
    Used: +(d.total_gb - d.available_gb).toFixed(1),
    Free: +d.available_gb.toFixed(1),
  }));

  const gpuChartData = hw.gpus.map((g) => ({
    name: g.model.length > 20 ? g.model.slice(0, 18) + "..." : g.model,
    VRAM: +(g.vram_bytes / 1_000_000_000).toFixed(1),
  }));

  return (
    <div className="hardware-dashboard">
      <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", marginBottom: 4 }}>
        <h1 style={{ margin: 0 }}>System Hardware</h1>
        <button onClick={handleScan} className="btn-sm" style={{ fontSize: 12 }}>Rescan</button>
      </div>

      <section className="card">
        <h2>CPU</h2>
        <div className="grid-2col">
          <div><strong>Model:</strong> {hw.cpu.brand || hw.cpu.model_name}</div>
          <div><strong>Vendor:</strong> {hw.cpu.vendor}</div>
          <div><strong>Cores:</strong> {hw.cpu.physical_cores} physical / {hw.cpu.logical_cores} logical</div>
          <div><strong>Arch:</strong> {hw.cpu.architecture}</div>
          <div><strong>L1 Cache:</strong> {hw.cpu.l1_cache || "N/A"}</div>
          <div><strong>L2 Cache:</strong> {hw.cpu.l2_cache || "N/A"}</div>
          <div><strong>L3 Cache:</strong> {hw.cpu.l3_cache || "N/A"}</div>
          <div><strong>Base Freq:</strong> {hw.cpu.base_frequency_mhz ? `${hw.cpu.base_frequency_mhz} MHz` : "N/A"}</div>
        </div>
        <div className="features-list">
          <strong>Features:</strong>
          <div className="badge-group">
            {hw.cpu.features.map((f) => <FeatureBadge key={f} name={f} />)}
          </div>
        </div>
      </section>

      <section className="card">
        <h2>GPU{hw.gpus.length > 1 ? "s" : ""}</h2>
        {hw.gpus.map((gpu, i) => (
          <div key={i} className="gpu-entry">
            <div className="grid-2col">
              <div><strong>Model:</strong> {gpu.model}</div>
              <div><strong>Vendor:</strong> {gpu.vendor}</div>
              <div><strong>VRAM:</strong> {formatVram(gpu.vram_bytes)}</div>
              <div><strong>Driver:</strong> {gpu.driver_version}</div>
              <div><strong>Backend:</strong> {gpu.backend}</div>
              {gpu.compute_capability && <div><strong>Compute Cap:</strong> {gpu.compute_capability}</div>}
            </div>
          </div>
        ))}
        {gpuChartData.length > 0 && (
          <div style={{ marginTop: 12 }}>
            <ResponsiveContainer width="100%" height={180}>
              <BarChart data={gpuChartData}>
                <XAxis dataKey="name" tick={{ fontSize: 11, fill: "var(--text-muted)" }} />
                <YAxis tick={{ fontSize: 11, fill: "var(--text-muted)" }} unit=" GB" />
                <Tooltip contentStyle={{ background: "var(--surface)", border: "1px solid var(--border)", borderRadius: 6, fontSize: 13 }} />
                <Bar dataKey="VRAM" fill="var(--accent)" radius={[4, 4, 0, 0]} />
              </BarChart>
            </ResponsiveContainer>
          </div>
        )}
      </section>

      <section className="card">
        <h2>Memory</h2>
        <div className="grid-2col">
          <div><strong>Total:</strong> {hw.memory.total_gb} GB</div>
          <div><strong>Available:</strong> {hw.memory.available_gb} GB</div>
          <div><strong>Used:</strong> {memPct}%</div>
          {hw.memory.bandwidth_gbs && <div><strong>Bandwidth:</strong> ~{hw.memory.bandwidth_gbs.toFixed(1)} GB/s</div>}
        </div>
        <div className="bar-container" style={{ marginBottom: 12 }}>
          <div className="bar-fill mem-bar" style={{ width: `${memPct}%` }} />
        </div>
        <ResponsiveContainer width="100%" height={160}>
          <PieChart>
            <Pie data={memChartData} dataKey="GB" nameKey="name" cx="50%" cy="50%" innerRadius={40} outerRadius={70}>
              {memChartData.map((_, i) => <Cell key={i} fill={COLORS[i]} />)}
            </Pie>
            <Tooltip contentStyle={{ background: "var(--surface)", border: "1px solid var(--border)", borderRadius: 6 }} />
            <Legend wrapperStyle={{ fontSize: 12 }} />
          </PieChart>
        </ResponsiveContainer>
      </section>

      <section className="card">
        <h2>Storage</h2>
        {hw.storage.map((disk, i) => (
          <div key={i} className="disk-entry">
            <div className="grid-2col">
              <div><strong>Mount:</strong> {disk.mount_point}</div>
              <div><strong>Type:</strong> {disk.is_ssd ? "SSD" : "HDD"}</div>
              <div><strong>Size:</strong> {disk.total_gb} GB</div>
              <div><strong>Free:</strong> {disk.available_gb} GB</div>
              <div><strong>FS:</strong> {disk.file_system}</div>
            </div>
            <div className="bar-container">
              <div className="bar-fill mem-bar" style={{ width: `${((disk.total_gb - disk.available_gb) / disk.total_gb * 100).toFixed(0)}%` }} />
            </div>
          </div>
        ))}
        {storageChartData.length > 0 && (
          <div style={{ marginTop: 12 }}>
            <ResponsiveContainer width="100%" height={180}>
              <BarChart data={storageChartData} layout="vertical">
                <XAxis type="number" tick={{ fontSize: 11, fill: "var(--text-muted)" }} unit=" GB" />
                <YAxis type="category" dataKey="name" tick={{ fontSize: 11, fill: "var(--text-muted)" }} width={80} />
                <Tooltip contentStyle={{ background: "var(--surface)", border: "1px solid var(--border)", borderRadius: 6, fontSize: 13 }} />
                <Bar dataKey="Free" fill="var(--green)" stackId="s" radius={[0, 0, 0, 0]} />
                <Bar dataKey="Used" fill="var(--accent)" stackId="s" radius={[4, 4, 0, 0]} />
              </BarChart>
            </ResponsiveContainer>
          </div>
        )}
      </section>

      <section className="card">
        <h2>Runtime Detection</h2>
        <div className="grid-2col">
          <div><strong>OS:</strong> {hw.runtime.os.name} {hw.runtime.os.version}</div>
          <div><strong>Kernel:</strong> {hw.runtime.os.kernel}</div>
          <div><strong>Arch:</strong> {hw.runtime.os.arch}</div>
          {hw.runtime.cuda ? (
            <div><strong>CUDA:</strong> v{hw.runtime.cuda.version} ({hw.runtime.cuda.device_count} device(s))</div>
          ) : <div><strong>CUDA:</strong> Not detected</div>}
          {hw.runtime.rocm ? (
            <div><strong>ROCm:</strong> v{hw.runtime.rocm.version}</div>
          ) : <div><strong>ROCm:</strong> Not detected</div>}
          <div><strong>Vulkan:</strong> {hw.runtime.vulkan ? "Available" : "Not detected"}</div>
          <div><strong>Metal:</strong> {hw.runtime.metal ? "Available" : "Not detected"}</div>
        </div>
      </section>
    </div>
  );
}
