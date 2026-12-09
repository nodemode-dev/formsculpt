// The browser engine's own thread: holds the WasmEngine so commands and strokes never run on the page's main thread.
// The first message loads it (the threaded build when the page is cross-origin isolated, else the single-thread one);
// each later message is one engine call, answered in order with its result, byte results transferred.

import { WasmEngine, type ThreadStart } from './wasm';

interface Call {
  id: number;
  op: string;
  args: unknown[];
}

const OPS = new Set(['catalogue', 'dispatch', 'mesh', 'strokeBegin', 'strokeSample', 'strokeSamples', 'strokeEnd', 'save', 'open', 'importFile', 'exportFile', 'booleanPreview', 'triplanarPreview', 'maps']);

const scope = self as unknown as { onmessage: ((e: MessageEvent<Call>) => void) | null; postMessage(m: unknown, transfer?: Transferable[]): void; crossOriginIsolated?: boolean };
const helpers: Worker[] = [];
let engine: WasmEngine | null = null;

function spawn(start: ThreadStart): Promise<void> {
  return new Promise((resolve, reject) => {
    const worker = new Worker(new URL('./engine-thread.ts', import.meta.url), { type: 'module' });
    helpers.push(worker);
    worker.onmessage = (e: MessageEvent<string>) => {
      worker.onmessage = null;
      if (e.data === 'up') resolve();
      else reject(new Error('a browser engine thread did not start'));
    };
    worker.onerror = () => reject(new Error('a browser engine thread did not start'));
    worker.postMessage(start);
  });
}

async function load(url: string, threadedUrl: string, threads: number): Promise<WasmEngine | null> {
  if (threads > 0 && scope.crossOriginIsolated && typeof SharedArrayBuffer !== 'undefined') {
    const threaded = await WasmEngine.load(threadedUrl, threads, spawn);
    if (threaded) return threaded;
    for (const worker of helpers.splice(0)) worker.terminate();
  }
  return WasmEngine.load(url);
}

function transferables(value: unknown): Transferable[] {
  if (value instanceof ArrayBuffer) return [value];
  if (value instanceof Uint8Array && value.buffer instanceof ArrayBuffer) return [value.buffer];
  const update = (value as { update?: unknown } | null)?.update;
  return update instanceof ArrayBuffer ? [update] : [];
}

scope.onmessage = (e) => {
  const { id, op, args } = e.data;
  if (op === 'load') {
    void load(args[0] as string, args[1] as string, args[2] as number).then((loaded) => {
      engine = loaded;
      scope.postMessage({ id, ok: true, value: loaded ? { version: loaded.version(), threads: loaded.threads } : null });
    });
    return;
  }
  try {
    if (!engine || !OPS.has(op)) throw new Error(`the browser engine has no ${op}`);
    const value = (engine as unknown as Record<string, (...a: unknown[]) => unknown>)[op](...args);
    scope.postMessage({ id, ok: true, value }, transferables(value));
  } catch (err) {
    scope.postMessage({ id, ok: false, message: String((err as Error).message ?? err), panic: engine?.lastPanic ?? '' });
  }
};
