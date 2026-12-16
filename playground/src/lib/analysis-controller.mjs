export const MAX_INPUT_BYTES = 200_000;

const encoder = new TextEncoder();

export class AnalysisController {
  constructor(client, onStateChange = null) {
    this.client = client;
    this.onStateChange = onStateChange;
    this.seq = 0;
    this.state = {
      status: 'idle',
      analysis: null,
      syntacticSpans: [],
      analyzedText: null,
      canonicalJson: null,
      error: null,
      elapsedMs: null,
      version: null,
      utf8Bytes: 0,
      lastRequestId: 0,
    };
  }

  _update(patch) {
    this.state = { ...this.state, ...patch };
    if (this.onStateChange) {
      this.onStateChange(this.state);
    }
    return this.state;
  }

  async analyze(text) {
    const requestId = ++this.seq;
    const utf8Bytes = encoder.encode(text).length;

    if (utf8Bytes > MAX_INPUT_BYTES) {
      return this._update({
        status: 'error',
        analysis: null,
        syntacticSpans: [],
        analyzedText: null,
        canonicalJson: null,
        elapsedMs: null,
        utf8Bytes,
        lastRequestId: requestId,
        error: {
          code: 'E_OVERSIZED',
          message: `Input is ${utf8Bytes.toLocaleString()} UTF-8 bytes, exceeding the ${MAX_INPUT_BYTES.toLocaleString()}-byte playground limit.`,
        },
      });
    }

    this._update({
      status: 'analyzing',
      error: null,
      utf8Bytes,
      lastRequestId: requestId,
    });

    const started = typeof performance !== 'undefined' ? performance.now() : Date.now();
    try {
      const result = await this.client.analyze(text);
      if (requestId !== this.seq) {
        return this.state;
      }
      const ended = typeof performance !== 'undefined' ? performance.now() : Date.now();
      const analysis = result && result.analysis ? result.analysis : result;
      const elapsedMs =
        typeof result?.elapsedMs === 'number' ? result.elapsedMs : Math.max(0, ended - started);

      return this._update({
        status: 'ready',
        analysis,
        syntacticSpans: Array.isArray(result?.syntacticSpans) ? result.syntacticSpans : [],
        analyzedText: text,
        canonicalJson: typeof result?.rawJson === 'string' ? result.rawJson : null,
        error: null,
        elapsedMs,
        version: result?.version ?? this.state.version,
        lastRequestId: requestId,
      });
    } catch (err) {
      if (requestId !== this.seq) {
        return this.state;
      }
      const code = err && typeof err === 'object' && 'code' in err && err.code ? String(err.code) : 'E_UNKNOWN';
      const message = err instanceof Error ? err.message : String(err);
      return this._update({
        status: 'error',
        analysis: null,
        syntacticSpans: [],
        analyzedText: null,
        canonicalJson: null,
        elapsedMs: null,
        lastRequestId: requestId,
        error: { code, message },
      });
    }
  }

  dispose() {
    this.client?.dispose?.();
  }
}
