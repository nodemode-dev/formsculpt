// The browser engine: native/crates/fsc-wasm built to /engine/fsc_engine.wasm (./formsculpt engine wasm). The same
// command registry, mesh payloads and live strokes as the engine service, run in the page with no service behind it.
// Its C ABI: input is copied into memory from fsc_alloc and freed after the call; each call leaves its result in one
// output buffer read through fsc_out_ptr and fsc_out_len. Never touches the DOM. Runs inside the engine worker
// (engine-worker.ts); the threaded build's pool threads are engine-thread.ts workers on the same shared memory.

interface Exports {
  /** Absent from the threaded build, which imports its shared memory. */
  memory?: WebAssembly.Memory;
  fsc_threads?(n: number): number;
  __tls_size?: WebAssembly.Global;
  __tls_align?: WebAssembly.Global;
  fsc_init(): void;
  fsc_alloc(len: number): number;
  fsc_free(ptr: number, len: number): void;
  fsc_out_ptr(): number;
  fsc_out_len(): number;
  fsc_version(): void;
  fsc_catalogue(): void;
  fsc_dispatch(name: number, nameLen: number, args: number, argsLen: number): void;
  fsc_mesh(id: number, smooth: number): number;
  fsc_stroke_begin(id: number, settings: number, len: number): number;
  fsc_stroke_sample(ox: number, oy: number, oz: number, dx: number, dy: number, dz: number, pressure: number, tilt: number): number;
  fsc_stroke_samples(samples: number, len: number): number;
  fsc_stroke_end(): void;
  fsc_save(): number;
  fsc_open(data: number, len: number): void;
  fsc_import(name: number, nameLen: number, data: number, len: number): void;
  /** Absent from browser engines built before 0.92.0, which import without options. */
  fsc_import_with?(name: number, nameLen: number, data: number, len: number, opts: number, optsLen: number): void;
  fsc_export(name: number, nameLen: number, ids: number, idsLen: number): number;
  fsc_maps(id: number): number;
  fsc_boolean_preview(a: number, b: number, op: number): number;
  fsc_triplanar_preview?(id: number, resolution: number): number;
}

export interface WasmReply {
  ok: boolean;
  result?: unknown;
  error?: { code: string; message: string };
}

/** What a pool thread's worker needs to join: the module, the shared memory and where its stack and thread-local
 * block are. */
export interface ThreadStart {
  module: WebAssembly.Module;
  memory: WebAssembly.Memory;
  stackTop: number;
  tls: number;
}

/** The threaded build's linked memory limits (setup/engine_wasm): 64 MiB to start, up to 4 GiB. */
const SHARED_PAGES = 1024;
const MAX_PAGES = 65536;
const THREAD_STACK = 2 << 20;

const enc = new TextEncoder();
const dec = new TextDecoder();

/** The 64-bit build's addresses and lengths are i64, which JavaScript passes as BigInt: per export, the arguments that
 * are addresses or lengths, and whether the result is one. */
const WIDE: Record<string, [number[], boolean]> = {
  fsc_alloc: [[0], true],
  fsc_free: [[0, 1], false],
  fsc_out_ptr: [[], true],
  fsc_out_len: [[], true],
  fsc_dispatch: [[0, 1, 2, 3], false],
  fsc_stroke_begin: [[1, 2], false],
  fsc_stroke_samples: [[0, 1], false],
  fsc_open: [[0, 1], false],
  fsc_import: [[0, 1, 2, 3], false],
  fsc_import_with: [[0, 1, 2, 3, 4, 5], false],
  fsc_export: [[0, 1, 2, 3], false],
};

/** The 64-bit build's exports with numbers in and out, as the 32-bit build's. */
function widen(raw: Record<string, unknown>): Exports {
  const out: Record<string, unknown> = { ...raw };
  for (const [name, [wide, result]] of Object.entries(WIDE)) {
    const f = raw[name] as ((...a: unknown[]) => unknown) | undefined;
    if (!f) continue;
    out[name] = (...args: number[]): unknown => {
      const r = f(...args.map((a, i) => (wide.includes(i) ? BigInt(a) : a)));
      return result ? Number(r) : r;
    };
  }
  return out as unknown as Exports;
}

export class WasmEngine {
  /** The last panic message, when the module stopped. */
  lastPanic = '';
  /** Pool threads besides the engine's own, 0 for the single-thread build. */
  threads = 0;
  private dead = false;

  private constructor(
    private readonly x: Exports,
    private readonly memory: WebAssembly.Memory,
  ) {}

  /** Loads and starts the module, or returns null when it is not there or cannot run. With `threads` above 0 the
   * module is the threaded build: its memory is shared, and each pool thread is a worker from `spawn`, given the
   * compiled module, the memory and its own stack top and thread-local block. The workers are started and waiting
   * before the pool is built (see native/crates/fsc-wasm/src/threads.rs). */
  static async load(url = '/engine/fsc_engine.wasm', threads = 0, spawn?: (start: ThreadStart) => Promise<void>): Promise<WasmEngine | null> {
    try {
      const response = await fetch(url, { cache: 'no-cache' });
      if (!response.ok) return null;
      const module = await WebAssembly.compile(await response.arrayBuffer());
      const shared = threads > 0 && spawn ? new WebAssembly.Memory({ initial: SHARED_PAGES, maximum: MAX_PAGES, shared: true }) : undefined;
      let engine: WasmEngine | null = null;
      const imports = {
        env: {
          ...(shared ? { memory: shared } : {}),
          fsc_now_ms: (): number => performance.now(),
          fsc_log: (ptr: number | bigint, len: number | bigint): void => {
            if (engine) engine.lastPanic = dec.decode(new Uint8Array(engine.memory.buffer, Number(ptr), Number(len)).slice());
          },
        },
      };
      const instance = await WebAssembly.instantiate(module, imports);
      const x = url.endsWith('64.wasm') ? widen(instance.exports) : (instance.exports as unknown as Exports);
      const memory = shared ?? x.memory;
      if (!memory) return null;
      engine = new WasmEngine(x, memory);
      x.fsc_init();
      if (shared && spawn) {
        if (!x.fsc_threads || !x.__tls_size || !x.__tls_align) return null;
        const align = Math.max(16, Number(x.__tls_align.value));
        const size = Number(x.__tls_size.value);
        const started: Promise<void>[] = [];
        for (let i = 0; i < threads; i++) {
          const stack = x.fsc_alloc(THREAD_STACK);
          const tls = x.fsc_alloc(size + align);
          started.push(spawn({ module, memory: shared, stackTop: (stack + THREAD_STACK) & ~15, tls: Math.ceil(tls / align) * align }));
        }
        await Promise.all(started);
        if (x.fsc_threads(threads) !== 0) return null;
        engine.threads = threads;
      }
      return engine;
    } catch {
      return null;
    }
  }

  /** A copy of the output buffer in its own ArrayBuffer (the next call replaces the output, and memory can grow). */
  private out(): Uint8Array<ArrayBuffer> {
    const copy = new Uint8Array(this.x.fsc_out_len());
    copy.set(new Uint8Array(this.memory.buffer, this.x.fsc_out_ptr(), copy.length));
    return copy;
  }

  private outText(): string {
    return dec.decode(this.out());
  }

  /** Runs `f` with each of `inputs` copied into the module's memory as (pointer, length), then frees them. */
  private with<T>(inputs: Uint8Array[], f: (...args: number[]) => T): T {
    if (this.dead) throw new Error(`the browser engine stopped${this.lastPanic ? `: ${this.lastPanic}` : ''}; reload the page`);
    const held = inputs.map((bytes) => {
      const ptr = this.x.fsc_alloc(bytes.length);
      new Uint8Array(this.memory.buffer, ptr, bytes.length).set(bytes);
      return [ptr, bytes.length] as const;
    });
    try {
      return f(...held.flat());
    } catch (err) {
      // A panic traps the module; its state can no longer be trusted.
      this.dead = true;
      throw new Error(`the browser engine stopped${this.lastPanic ? `: ${this.lastPanic}` : ` (${String(err)})`}; reload the page`);
    } finally {
      if (!this.dead) for (const [ptr, len] of held) this.x.fsc_free(ptr, len);
    }
  }

  private failed(): WasmReply {
    try {
      return { ok: false, error: JSON.parse(this.outText()) as { code: string; message: string } };
    } catch {
      return { ok: false, error: { code: 'engine', message: this.outText() } };
    }
  }

  version(): string {
    return this.with([], () => {
      this.x.fsc_version();
      return this.outText();
    });
  }

  catalogue(): unknown {
    return this.with([], () => {
      this.x.fsc_catalogue();
      return JSON.parse(this.outText());
    });
  }

  dispatch(name: string, args: Record<string, unknown>): WasmReply {
    try {
      return this.with([enc.encode(name), enc.encode(JSON.stringify(args))], (np, nl, ap, al) => {
        this.x.fsc_dispatch(np, nl, ap, al);
        return JSON.parse(this.outText()) as WasmReply;
      });
    } catch (err) {
      return { ok: false, error: { code: 'engine_stopped', message: String((err as Error).message ?? err) } };
    }
  }

  /** The FSCM payload of an object, or null when there is no such object. */
  mesh(id: number, smooth: number): ArrayBuffer | null {
    return this.with([], () => (this.x.fsc_mesh(id, smooth) === 0 ? this.out().buffer : null));
  }

  /** Starts a live stroke; null, or the refusal's message. */
  strokeBegin(id: number, settings: Record<string, unknown>): string | null {
    return this.with([enc.encode(JSON.stringify(settings))], (p, l) => (this.x.fsc_stroke_begin(id, p, l) === 0 ? null : (this.failed().error?.message ?? 'stroke refused')));
  }

  strokeSample(origin: number[], dir: number[], pressure: number, tilt: number): { hit: boolean; topology: boolean; update: ArrayBuffer | null; error?: string } {
    return this.with([], () => {
      const flags = this.x.fsc_stroke_sample(origin[0], origin[1], origin[2], dir[0], dir[1], dir[2], pressure, tilt);
      if (flags < 0) return { hit: false, topology: false, update: null, error: this.failed().error?.message };
      const update = this.out();
      return { hit: (flags & 1) === 1, topology: (flags & 2) === 2, update: update.length > 16 ? update.buffer : null };
    });
  }

  /** Samples held while the engine was busy, as one call with one update: each is origin, direction, pressure, tilt. */
  strokeSamples(samples: [number[], number[], number, number][]): { hit: boolean; topology: boolean; update: ArrayBuffer | null; error?: string } {
    const packed = new Float32Array(samples.length * 8);
    samples.forEach(([o, d, pressure, tilt], k) => packed.set([o[0], o[1], o[2], d[0], d[1], d[2], pressure, tilt], k * 8));
    return this.with([new Uint8Array(packed.buffer)], (p, l) => {
      const flags = this.x.fsc_stroke_samples(p, l);
      if (flags < 0) return { hit: false, topology: false, update: null, error: this.failed().error?.message };
      const update = this.out();
      return { hit: (flags & 1) === 1, topology: (flags & 2) === 2, update: update.length > 16 ? update.buffer : null };
    });
  }

  strokeEnd(): WasmReply {
    return this.with([], () => {
      this.x.fsc_stroke_end();
      return JSON.parse(this.outText()) as WasmReply;
    });
  }

  /** The scene as .fsc bytes, or the error's message. */
  save(): Uint8Array | string {
    return this.with([], () => (this.x.fsc_save() === 0 ? this.out() : (this.failed().error?.message ?? 'save failed')));
  }

  open(bytes: Uint8Array): WasmReply {
    return this.with([bytes], (p, l) => {
      this.x.fsc_open(p, l);
      return JSON.parse(this.outText()) as WasmReply;
    });
  }

  /** Imports a mesh file; options are import_mesh's (scale, up_axis, merge). */
  importFile(name: string, bytes: Uint8Array, options: Record<string, unknown> = {}): WasmReply {
    return this.with([enc.encode(name), bytes, enc.encode(JSON.stringify(options))], (np, nl, dp, dl, op, ol) => {
      if (this.x.fsc_import_with) this.x.fsc_import_with(np, nl, dp, dl, op, ol);
      else this.x.fsc_import(np, nl, dp, dl);
      return JSON.parse(this.outText()) as WasmReply;
    });
  }

  /** A file of the given name's format from the chosen objects (every visible one when null), with export_mesh's
   * options (scale, up_axis, triangulate), or the error's message. */
  exportFile(name: string, ids: number[] | null, options: Record<string, unknown> = {}): Uint8Array | string {
    const args = JSON.stringify(ids ? { ...options, ids } : options);
    return this.with([enc.encode(name), enc.encode(args)], (np, nl, ip, il) => (this.x.fsc_export(np, nl, ip, il) === 0 ? this.out() : (this.failed().error?.message ?? 'export failed')));
  }

  /** The live boolean preview of two objects as an FSCM payload, or the refusal's message. */
  booleanPreview(a: number, b: number, op: string): ArrayBuffer | string {
    const code = ['union', 'difference', 'intersection'].indexOf(op);
    return this.with([], () => (this.x.fsc_boolean_preview(a, b, code) === 0 ? this.out().buffer : (this.failed().error?.message ?? 'boolean failed')));
  }

  /** A triplanar's solid as its masks stand, as an FSCM payload, or the refusal's message (an older engine build
   * without the export says so). */
  triplanarPreview(id: number, resolution: number): ArrayBuffer | string {
    const run = this.x.fsc_triplanar_preview;
    if (!run) return 'this engine build has no triplanar preview';
    return this.with([], () => (run(id, resolution) === 0 ? this.out().buffer : (this.failed().error?.message ?? 'triplanar preview failed')));
  }

  /** An object's baked maps as a zip, or the error's message. */
  maps(id: number): Uint8Array | string {
    return this.with([], () => (this.x.fsc_maps(id) === 0 ? this.out() : (this.failed().error?.message ?? 'no maps')));
  }
}
