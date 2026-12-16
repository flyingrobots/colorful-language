import { ColorfulWasmError } from '../../../crates/colorful-wasm/js/colorful-wasm.mjs';
import type { AnalyzerClient, WorkerAnalyzeResponse } from './analysis-controller';

interface WorkerMessage {
  id: number;
  ok: boolean;
  analysis?: WorkerAnalyzeResponse['analysis'];
  syntacticSpans?: WorkerAnalyzeResponse['syntacticSpans'];
  rawJson?: string;
  version?: string | null;
  elapsedMs?: number;
  code?: string;
  message?: string;
}

export function createWorkerClient(): AnalyzerClient {
  const worker = new Worker(new URL('../workers/analyzer.worker.ts', import.meta.url), {
    type: 'module',
  });
  const wasmUrl = new URL(`${import.meta.env.BASE_URL}colorful_wasm.wasm`, window.location.origin).href;

  let nextId = 0;
  let disposed = false;
  let workerError: ColorfulWasmError | null = null;
  const pending = new Map<
    number,
    { resolve: (value: WorkerAnalyzeResponse) => void; reject: (err: unknown) => void }
  >();

  worker.addEventListener('message', (event: MessageEvent<WorkerMessage>) => {
    const payload = event.data;
    const entry = pending.get(payload.id);
    if (!entry) return;
    pending.delete(payload.id);
    if (payload.ok && payload.analysis) {
      entry.resolve({
        analysis: payload.analysis,
        syntacticSpans: payload.syntacticSpans,
        rawJson: payload.rawJson,
        version: payload.version ?? null,
        elapsedMs: payload.elapsedMs,
      });
    } else {
      entry.reject(
        new ColorfulWasmError(payload.code ?? 'E_WORKER', payload.message ?? 'Worker analysis failed'),
      );
    }
  });

  worker.addEventListener('error', (event: ErrorEvent) => {
    const err = new ColorfulWasmError('E_WORKER', event.message || 'Web Worker error');
    workerError = err;
    for (const [, entry] of pending) {
      entry.reject(err);
    }
    pending.clear();
  });

  return {
    analyze(text: string) {
      if (disposed) {
        return Promise.reject(new ColorfulWasmError('E_DISPOSED', 'Worker terminated'));
      }
      if (workerError) {
        return Promise.reject(workerError);
      }
      const id = ++nextId;
      return new Promise<WorkerAnalyzeResponse>((resolve, reject) => {
        pending.set(id, { resolve, reject });
        worker.postMessage({ id, text, wasmUrl });
      });
    },
    dispose() {
      disposed = true;
      for (const [, entry] of pending) {
        entry.reject(new ColorfulWasmError('E_DISPOSED', 'Worker terminated'));
      }
      pending.clear();
      worker.terminate();
    },
  };
}
