// Prototype: the Smooth brush's averaging passes on the GPU through WebGPU compute, for measuring whether moving a
// brush to the GPU pays before the engine is split to do it. It takes the problem as the engine builds it for one dab
// (native/crates/fsc-sculpt/src/stroke.rs, Smooth): the dab's vertices first and then their neighbours outside it,
// each dab vertex's neighbours as indices into that list (offsets and refs), and each vertex's pull (falloff, strength,
// mask, times 0.6). Every pass sets each dab vertex to p + (average of its neighbours - p) * pull from the previous
// pass's positions (Jacobi, as the engine does), ping-ponging between two buffers; all passes go in one submission
// and the dab's positions are read back once. gpu_smooth_bench.py drives it against a CPU reference.

const WGSL = /* wgsl */ `
struct Params { count: u32, total: u32 }
@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(1) var<storage, read> src: array<f32>;
@group(0) @binding(2) var<storage, read_write> dst: array<f32>;
@group(0) @binding(3) var<storage, read> offsets: array<u32>;
@group(0) @binding(4) var<storage, read> refs: array<u32>;
@group(0) @binding(5) var<storage, read> pull: array<f32>;

fn at(i: u32) -> vec3<f32> { return vec3<f32>(src[i * 3u], src[i * 3u + 1u], src[i * 3u + 2u]); }

@compute @workgroup_size(64)
fn pass_(@builtin(global_invocation_id) id: vec3<u32>) {
  let k = id.x;
  if (k >= params.total) { return; }
  let p = at(k);
  var out = p;
  if (k < params.count) {
    let a = offsets[k];
    let b = offsets[k + 1u];
    if (b > a) {
      var sum = vec3<f32>(0.0);
      for (var r = a; r < b; r++) { sum += at(refs[r]); }
      let avg = sum / f32(b - a);
      out = p + (avg - p) * pull[k];
    }
  }
  dst[k * 3u] = out.x;
  dst[k * 3u + 1u] = out.y;
  dst[k * 3u + 2u] = out.z;
}
`;

export class GpuSmooth {
  static async create() {
    if (!globalThis.navigator?.gpu) return null;
    const adapter = await navigator.gpu.requestAdapter();
    if (!adapter) return null;
    const device = await adapter.requestDevice();
    return new GpuSmooth(device);
  }

  constructor(device) {
    this.device = device;
    this.pipeline = device.createComputePipeline({ layout: 'auto', compute: { module: device.createShaderModule({ code: WGSL }), entryPoint: 'pass_' } });
  }

  buffer(data, usage) {
    const b = this.device.createBuffer({ size: Math.max(16, Math.ceil(data.byteLength / 4) * 4), usage, mappedAtCreation: true });
    new data.constructor(b.getMappedRange()).set(data);
    b.unmap();
    return b;
  }

  /** positions: every vertex of the problem (dab first, then outside), 3 floats each; returns the dab's `count`
   * vertices after `passes` passes, and the milliseconds from upload to readback. */
  async run({ positions, offsets, refs, pull, count, passes }) {
    const d = this.device;
    const t0 = performance.now();
    const total = positions.length / 3;
    const S = GPUBufferUsage.STORAGE;
    const a = this.buffer(positions, S | GPUBufferUsage.COPY_SRC);
    const b = this.buffer(positions, S | GPUBufferUsage.COPY_SRC);
    const off = this.buffer(offsets, S);
    const ref = this.buffer(refs.length ? refs : new Uint32Array(1), S);
    const pl = this.buffer(pull, S);
    const params = this.buffer(new Uint32Array([count, total, 0, 0]), GPUBufferUsage.UNIFORM);
    const group = (from, to) => d.createBindGroup({ layout: this.pipeline.getBindGroupLayout(0), entries: [params, from, to, off, ref, pl].map((buffer, binding) => ({ binding, resource: { buffer } })) });
    const groups = [group(a, b), group(b, a)];
    const enc = d.createCommandEncoder();
    for (let i = 0; i < passes; i++) {
      const pass = enc.beginComputePass();
      pass.setPipeline(this.pipeline);
      pass.setBindGroup(0, groups[i % 2]);
      pass.dispatchWorkgroups(Math.ceil(total / 64));
      pass.end();
    }
    const result = passes % 2 === 0 ? a : b;
    const read = d.createBuffer({ size: count * 12, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ });
    enc.copyBufferToBuffer(result, 0, read, 0, count * 12);
    d.queue.submit([enc.finish()]);
    await read.mapAsync(GPUMapMode.READ);
    const out = new Float32Array(read.getMappedRange().slice(0));
    read.unmap();
    for (const x of [a, b, off, ref, pl, params, read]) x.destroy();
    return { positions: out, ms: performance.now() - t0 };
  }
}

/** The engine's passes on the CPU, in f32 as the engine does them, for checking and timing against. */
export function smoothCpu({ positions, offsets, refs, pull, count, passes }) {
  let cur = Float32Array.from(positions);
  let next = Float32Array.from(positions);
  const f = Math.fround;
  const t0 = performance.now();
  for (let i = 0; i < passes; i++) {
    for (let k = 0; k < count; k++) {
      const a = offsets[k];
      const b = offsets[k + 1];
      for (let c = 0; c < 3; c++) {
        const p = cur[k * 3 + c];
        if (b === a) {
          next[k * 3 + c] = p;
          continue;
        }
        let sum = 0;
        for (let r = a; r < b; r++) sum = f(sum + cur[refs[r] * 3 + c]);
        const avg = f(sum / (b - a));
        next[k * 3 + c] = f(p + f(f(avg - p) * pull[k]));
      }
    }
    [cur, next] = [next, cur];
  }
  return { positions: cur.slice(0, count * 3), ms: performance.now() - t0 };
}

/** A smoothing problem on a bumpy n by n grid: the dab is the disc of radius `radius` cells at its centre. */
export function gridProblem(n, radius, passes) {
  const id = (x, y) => y * n + x;
  const c = (n - 1) / 2;
  const inDab = (x, y) => (x - c) ** 2 + (y - c) ** 2 <= radius * radius;
  const dab = [];
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) if (inDab(x, y)) dab.push(id(x, y));
  const local = new Map(dab.map((v, k) => [v, k]));
  const all = [...dab];
  const offsets = [0];
  const refs = [];
  for (const v of dab) {
    const x = v % n;
    const y = Math.floor(v / n);
    for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [-1, -1]]) {
      const w = id(x + dx, y + dy);
      if (!local.has(w)) {
        local.set(w, all.length);
        all.push(w);
      }
      refs.push(local.get(w));
    }
    offsets.push(refs.length);
  }
  const positions = new Float32Array(all.length * 3);
  all.forEach((v, k) => {
    const x = v % n;
    const y = Math.floor(v / n);
    positions.set([x / n, y / n, Math.fround(0.02 * Math.sin(x * 1.7) * Math.cos(y * 2.3))], k * 3);
  });
  const pull = new Float32Array(dab.length);
  dab.forEach((v, k) => {
    const d = Math.hypot((v % n) - c, Math.floor(v / n) - c) / radius;
    pull[k] = Math.fround(Math.fround(Math.max(0, 1 - d * d) * 0.5) * 0.6);
  });
  return { positions, offsets: Uint32Array.from(offsets), refs: Uint32Array.from(refs), pull, count: dab.length, passes };
}
