// The page's side of the browser engine: every call goes to engine-worker.ts and comes back as a promise, so the
// window keeps drawing and taking input while the engine works, as it does with the engine service. Calls are
// answered in the order they are made. Never touches the DOM.

import type { WasmReply } from './wasm';

interface Answer {
  id: number;
  ok: boolean;
  value?: unknown;
  message?: string;
  panic?: string;
}

export type SampleResult = { hit: boolean; topology: boolean; update: ArrayBuffer | null; error?: string };

export class BrowserEngine {
  /** The last panic message, when the engine stopped. */
  lastPanic = '';
  /** Pool threads the engine runs commands on besides its own (0: the single-thread build). */
  threads = 0;
  private versionText = '';
  private dead = '';
  private next = 1;
  private readonly waiting = new Map<number, { resolve: (v: unknown) => void; reject: (e: Error) => void }>();

  private constructor(private readonly worker: Worker) {
    worker.onmessage = (e: MessageEvent<Answer>) => {
      const { id, ok, value, message, panic } = e.data;
      const call = this.waiting.get(id);
      if (!call) return;
      this.waiting.delete(id);
      if (panic) this.lastPanic = panic;
      if (ok) call.resolve(value);
      else call.reject(new Error(message ?? 'the browser engine failed'));
    };
    worker.onerror = (e) => this.stop(e.message || 'the browser engine stopped; reload the page');
  }

  /** Starts the engine worker and its module, or returns null when the module is not there or cannot run. `wide`
   * loads the 64-bit build (memory past 4 GiB, single thread, about a tenth slower; ./formsculpt engine wasm64). */
  static async load(wide = false): Promise<BrowserEngine | null> {
    let worker: Worker;
    try {
      worker = new Worker(new URL('./engine-worker.ts', import.meta.url), { type: 'module' });
    } catch {
      return null;
    }
    const engine = new BrowserEngine(worker);
    const threads = wide ? 0 : Math.max(0, Math.min(16, navigator.hardwareConcurrency || 1));
    const urls = [new URL(wide ? '/engine/fsc_engine64.wasm' : '/engine/fsc_engine.wasm', location.href).href, new URL('/engine/fsc_engine_mt.wasm', location.href).href];
    const loaded = await engine.call<{ version: string; threads: number } | null>('load', [...urls, threads > 1 ? threads : 0]).catch(() => null);
    if (!loaded) {
      worker.terminate();
      return null;
    }
    engine.versionText = loaded.version;
    engine.threads = loaded.threads;
    return engine;
  }

  private stop(message: string): void {
    this.dead = message;
    for (const call of this.waiting.values()) call.reject(new Error(message));
    this.waiting.clear();
  }

  private call<T>(op: string, args: unknown[] = []): Promise<T> {
    if (this.dead) return Promise.reject(new Error(this.dead));
    const id = this.next++;
    return new Promise<T>((resolve, reject) => {
      this.waiting.set(id, { resolve: resolve as (v: unknown) => void, reject });
      this.worker.postMessage({ id, op, args });
    });
  }

  version(): string {
    return this.versionText;
  }

  catalogue(): Promise<unknown> {
    return this.call('catalogue');
  }

  dispatch(name: string, args: Record<string, unknown>): Promise<WasmReply> {
    return this.call<WasmReply>('dispatch', [name, args]).catch((err: Error) => ({ ok: false, error: { code: 'engine_stopped', message: err.message } }));
  }

  /** The FSCM payload of an object, or null when there is no such object. */
  mesh(id: number, smooth: number): Promise<ArrayBuffer | null> {
    return this.call('mesh', [id, smooth]);
  }

  /** Starts a live stroke; null, or the refusal's message. */
  strokeBegin(id: number, settings: Record<string, unknown>): Promise<string | null> {
    return this.call('strokeBegin', [id, settings]);
  }

  strokeSample(origin: number[], dir: number[], pressure: number, tilt: number): Promise<SampleResult> {
    return this.call('strokeSample', [origin, dir, pressure, tilt]);
  }

  strokeSamples(samples: [number[], number[], number, number][]): Promise<SampleResult> {
    return this.call('strokeSamples', [samples]);
  }

  strokeEnd(): Promise<WasmReply> {
    return this.call('strokeEnd');
  }

  /** The scene as .fsc bytes, or the error's message. */
  save(): Promise<Uint8Array | string> {
    return this.call('save');
  }

  open(bytes: Uint8Array): Promise<WasmReply> {
    return this.call('open', [bytes]);
  }

  /** Imports a mesh file; options are import_mesh's (scale, up_axis, merge). */
  importFile(name: string, bytes: Uint8Array, options: Record<string, unknown> = {}): Promise<WasmReply> {
    return this.call('importFile', [name, bytes, options]);
  }

  /** A file of the given name's format from the chosen objects (every visible one when null), or the error's message. */
  exportFile(name: string, ids: number[] | null, options: Record<string, unknown> = {}): Promise<Uint8Array | string> {
    return this.call('exportFile', [name, ids, options]);
  }

  /** The live boolean preview of two objects as an FSCM payload, or the refusal's message. */
  booleanPreview(a: number, b: number, op: string): Promise<ArrayBuffer | string> {
    return this.call('booleanPreview', [a, b, op]);
  }

  /** A triplanar's solid as its masks stand, as an FSCM payload, or the refusal's message. */
  triplanarPreview(id: number, resolution: number): Promise<ArrayBuffer | string> {
    return this.call('triplanarPreview', [id, resolution]);
  }

  /** An object's baked maps as a zip, or the error's message. */
  maps(id: number): Promise<Uint8Array | string> {
    return this.call('maps', [id]);
  }
}
