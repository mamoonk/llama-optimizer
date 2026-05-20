import { createContext, useContext, useState, type ReactNode } from "react";

export interface AnalyzedModelData {
  path: string;
  name: string;
  context_length: number;
  gpu_layers: number;
  batch_size: number;
  embedding_dim?: number;
  architecture?: string;
}

interface AppCtx {
  analyzedModel: AnalyzedModelData | null;
  setAnalyzedModel: (data: AnalyzedModelData | null) => void;
}

const Ctx = createContext<AppCtx>({
  analyzedModel: null,
  setAnalyzedModel: () => {},
});

export function AppProvider({ children }: { children: ReactNode }) {
  const [analyzedModel, setAnalyzedModel] = useState<AnalyzedModelData | null>(null);
  return <Ctx.Provider value={{ analyzedModel, setAnalyzedModel }}>{children}</Ctx.Provider>;
}

export function useAppContext() {
  return useContext(Ctx);
}