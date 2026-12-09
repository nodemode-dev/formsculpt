// The sculpting benchmark through the browser engine: the sequence of native/crates/fsc-commands/src/bin/perf.rs,
// timed per step, the median of several runs, as JSON. Loads the module in Node the way the page does: the threaded
// build with a pool of worker threads on shared memory, or the single-thread build.
// Run: node frontend/e2e/wasm_bench.mjs <module> <mt|st> [small|full] [runs] [native.json to compare against]
import { readFileSync } from 'node:fs';
import { availableParallelism } from 'node:os';
import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads';

if (!isMainThread) {
  const { module, memory, top, tls } = workerData;
  const x = (await WebAssembly.instantiate(module, { env: { memory, fsc_now_ms: () => performance.now(), fsc_log: () => {} } })).exports;
  x.__stack_pointer.value = top;
  x.__wasm_init_tls(tls);
  parentPort.postMessage('up');
  x.fsc_thread_wait();
} else {
  const [path, mode = 'st', scene = 'full', runsArg = '3', against] = process.argv.slice(2);
  const levels = scene === 'small' ? 1 : 2;
  const runs = Math.max(1, Number(runsArg) || 3);
  const module = await WebAssembly.compile(readFileSync(path));
  const threads = mode === 'mt' ? Math.min(16, availableParallelism()) : 0;

  const start = async () => {
    const memory = threads ? new WebAssembly.Memory({ initial: 1024, maximum: 65536, shared: true }) : undefined;
    const env = { fsc_now_ms: () => performance.now(), fsc_log: () => {} };
    if (memory) env.memory = memory;
    const x = (await WebAssembly.instantiate(module, { env })).exports;
    const mem = () => memory ?? x.memory;
    x.fsc_init();
    if (threads) {
      const up = [];
      for (let i = 0; i < threads; i++) {
        const sp = x.fsc_alloc(2 << 20);
        const al = Math.max(16, Number(x.__tls_align.value));
        const tl = x.fsc_alloc(Number(x.__tls_size.value) + al);
        const w = new Worker(new URL(import.meta.url), { workerData: { module, memory, top: (sp + (2 << 20)) & ~15, tls: Math.ceil(tl / al) * al } });
        w.unref();
        up.push(new Promise((r) => w.once('message', r)));
      }
      await Promise.all(up);
      x.fsc_threads(threads);
    }
    return { x, mem };
  };

  // One engine per run would start a new pool each time; the threaded build keeps its pool, so one engine serves all
  // runs and each run starts from a new scene.
  const { x, mem } = await start();
  const enc = new TextEncoder();
  const dec = new TextDecoder();
  const held = (b) => {
    const p = x.fsc_alloc(b.length);
    new Uint8Array(mem().buffer, p, b.length).set(b);
    return [p, b.length];
  };
  const out = () => new Uint8Array(mem().buffer, x.fsc_out_ptr(), x.fsc_out_len()).slice();
  const call = (name, args = {}) => {
    const [a, b] = held(enc.encode(name));
    const [c, d] = held(enc.encode(JSON.stringify(args)));
    x.fsc_dispatch(a, b, c, d);
    x.fsc_free(a, b);
    x.fsc_free(c, d);
    const r = JSON.parse(dec.decode(out()));
    if (!r.ok) throw new Error(`${name}: ${JSON.stringify(r.error)}`);
    return r.result;
  };
  const stroke = (id, brush, count, step, y) => {
    const [p, l] = held(enc.encode(JSON.stringify(brush)));
    x.fsc_stroke_begin(id, p, l);
    x.fsc_free(p, l);
    for (let i = 0; i < count; i++) x.fsc_stroke_sample(-0.6 + i * step, y, 5, 0, 0, -1, 1, 0);
    x.fsc_stroke_end();
  };
  const once = () => {
    const steps = [];
    const t = (name, f) => {
      const s = performance.now();
      f();
      steps.push([name, performance.now() - s]);
    };
    call('new_scene');
    let id = 0;
    t('sphere', () => (id = call('add_primitive', { kind: 'sphere', detail: 6 }).object.id));
    for (let k = 0; k < levels; k++) t('subdivide', () => call('subdivide'));
    for (const b of ['draw', 'clay', 'smooth']) t(`stroke ${b}`, () => stroke(id, { brush: b, radius: 0.25, strength: 0.5 }, 60, 0.02, 0.1));
    const [p, l] = held(enc.encode(JSON.stringify({ brush: 'draw', radius: 0.25, strength: 0.5, dyntopo: 0.5 })));
    t('dyntopo pen down', () => x.fsc_stroke_begin(id, p, l));
    x.fsc_free(p, l);
    t('dyntopo stroke', () => {
      for (let i = 0; i < 30; i++) x.fsc_stroke_sample(-0.6 + i * 0.04, -0.2, 5, 0, 0, -1, 1, 0);
    });
    t('dyntopo pen up', () => x.fsc_stroke_end());
    t('mesh payload', () => x.fsc_mesh(id, 0));
    t('view 512', () => call('get_view', { width: 512, height: 512 }));
    t('remesh 128', () => call('remesh_voxel', { resolution: 128 }));
    return steps;
  };
  const all = Array.from({ length: runs }, once);
  const median = (v) => [...v].sort((a, b) => a - b)[Math.floor(v.length / 2)];
  const steps = all[0].map(([step], k) => ({ step, ms: Math.round(median(all.map((r) => r[k][1])) * 10) / 10 }));
  const result = { engine: threads ? 'browser, threaded' : 'browser, single thread', scene, runs, threads, steps };
  console.log(JSON.stringify(result));
  if (against) {
    const native = JSON.parse(readFileSync(against, 'utf8'));
    console.error(`\n${'step'.padEnd(18)}${'native ms'.padStart(12)}${(result.engine + ' ms').padStart(28)}${'ratio'.padStart(8)}`);
    steps.forEach((s, k) => {
      const n = native.steps[k]?.ms ?? NaN;
      console.error(`${s.step.padEnd(18)}${n.toFixed(1).padStart(12)}${s.ms.toFixed(1).padStart(28)}${(s.ms / n).toFixed(2).padStart(8)}`);
    });
  }
  process.exit(0);
}
