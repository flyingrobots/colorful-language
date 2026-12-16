import type { DocumentAnalysis, SyntacticSpan } from './ir-projection';

export const MAX_INPUT_BYTES: number;

export interface AnalysisError {
  code: string;
  message: string;
}

export interface AnalysisState {
  status: 'idle' | 'loading' | 'analyzing' | 'ready' | 'error';
  analysis: DocumentAnalysis | null;
  syntacticSpans: SyntacticSpan[];
  analyzedText: string | null;
  canonicalJson: string | null;
  error: AnalysisError | null;
  elapsedMs: number | null;
  version: string | null;
  utf8Bytes: number;
  lastRequestId: number;
}

export interface WorkerAnalyzeResponse {
  analysis?: DocumentAnalysis;
  syntacticSpans?: SyntacticSpan[];
  rawJson?: string;
  version?: string | null;
  elapsedMs?: number;
}

export interface AnalyzerClient {
  analyze(text: string): Promise<DocumentAnalysis | WorkerAnalyzeResponse>;
  dispose(): void;
}

export class AnalysisController {
  state: AnalysisState;
  constructor(client: AnalyzerClient, onStateChange?: ((state: AnalysisState) => void) | null);
  analyze(text: string): Promise<AnalysisState>;
  dispose(): void;
}
