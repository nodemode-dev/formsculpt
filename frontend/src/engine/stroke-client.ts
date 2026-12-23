import { browserEngine, parseTopology, parseUpdate, type TopologyDelta, type VertexUpdate } from './service';
import type { BrowserEngine, SampleResult } from './browser-engine';
import { keyMessage } from '../io/window-key';

export interface BrushState {
  brush: string;
  radiusPx: number;
  strength: number;
  invert: boolean;
  falloff: string;
  lazy: number;
  symmetry: { x: boolean; y: boolean; z: boolean; radial: number };
  dyntopo: number | null;
  dyntopoSize: number | null;
  dyntopoScreenPx: number | null;
  paint: { color: string; roughness?: number; metalness?: number } | null;
  /** Alpha stamp settings passed through as they are: alpha, alpha_angle (degrees) and alpha_up. */
  alpha: { alpha: string; alpha_angle: number; alpha_up: Vec3 } | null;
  /** dots, roll or spray. */
  stroke: string;
  /** A drawn falloff (weights from the centre to the rim) in place of the named one, or null. */
  falloffCurve: number[] | null;
  /** Pen pressure: its curve (a power) and whether it scales strength and size. */
  pressure: { gamma: number; strength: boolean; size: boolean };
  /** The Layer brush's height cap as a share of the brush radius. */
  layerHeight: number;
  /** Stroke options sent to the engine as they are: spacing, spacing_compensation, offset, jitter, snap_radius. */
  options: Record<string, unknown>;
  /** A world radius that holds whatever the zoom (Constant 3D radius), or null to size the brush in pixels. */
  worldRadius: number | null;
}

export interface StrokeResult {
  id: number;
  dabs: number;
  vertices_changed: number;
  revision: number;
  /** Set when a Layer reset stroke found no active sculpt layer to reset. */
  no_active_layer?: boolean;
  /** Set when the stroke changed the topology (the mesh was renumbered as it ended). */
  topology?: boolean;
  /** Set when a weight brush stroke painted rig weights (engines from 1.44.0). */
  weights?: boolean;
  /** The share of a GNM head's sculpt that was kept when the stroke left adult proportions (engines from 1.57.0). */
  held?: number | null;
}

type Vec3 = [number, number, number];

/** The engine's brush settings for the window's brush state (parse_brush in fsc-commands): what a stroke begins with,
 * and what the Brush reach preview asks about, so the two always agree. */
export function brushArgs(brush: BrushState, worldPerPixel: number, invert: boolean): Record<string, unknown> {
  const radius = Math.max(1e-4, brush.worldRadius ?? brush.radiusPx * worldPerPixel);
  const size = brush.dyntopoScreenPx !== null ? Math.max(1e-5, brush.dyntopoScreenPx * worldPerPixel) : brush.dyntopoSize;
  return { brush: brush.brush, radius, strength: brush.strength, invert: brush.invert !== invert, falloff: brush.falloff, lazy: brush.lazy, symmetry: brush.symmetry, dyntopo: brush.dyntopo, dyntopo_size: size, ...(brush.paint ?? {}), ...(brush.alpha ?? {}), stroke: brush.stroke, ...(brush.falloffCurve ? { falloff_curve: brush.falloffCurve } : {}), pressure_gamma: brush.pressure.gamma, pressure_strength: brush.pressure.strength, pressure_size: brush.pressure.size, ...(brush.brush === 'layer' ? { height: radius * brush.layerHeight } : {}), ...brush.options };
}

/** Browser engine samples allowed in flight; newer pointer moves replace the held one, so a slow dab never queues. */
const MAX_IN_FLIGHT = 2;

export class StrokeClient {
  private socket: WebSocket | null = null;
  private opening: Promise<WebSocket> | null = null;
  private seq = 0;
  private firstSeq = -1;
  private miss = false;
  private live = false;
  /** Browser engine samples sent and not yet answered, and those held back while that is at the limit, which then go
   * to the engine together as one call (as the desktop service batches what queues on its socket). */
  private inFlight = 0;
  private held: Record<string, unknown>[] = [];
  onUpdate: ((update: VertexUpdate) => void) | null = null;
  onEnd: ((result: StrokeResult | null) => void) | null = null;
  onError: ((message: string) => void) | null = null;
  /** A topology change with its delta to apply in place, or null when the whole mesh must be fetched. */
  onTopology: ((objectId: number, delta: TopologyDelta | null) => void) | null = null;
  private objectId = 0;

  private open(): Promise<WebSocket> {
    if (this.socket && this.socket.readyState === WebSocket.OPEN) return Promise.resolve(this.socket);
    if (this.opening) return this.opening;
    this.opening = new Promise((resolve, reject) => {
      const url = `${location.protocol === 'https:' ? 'wss' : 'ws'}://${location.host}/api/engine/stroke`;
      const ws = new WebSocket(url);
      ws.binaryType = 'arraybuffer';
      ws.onopen = () => {
        ws.send(keyMessage());
        this.socket = ws;
        this.opening = null;
        resolve(ws);
      };
      ws.onerror = () => {
        this.opening = null;
        reject(new Error('the stroke channel could not open'));
      };
      ws.onclose = () => {
        if (this.socket === ws) this.socket = null;
      };
      ws.onmessage = (e) => this.receive(e.data);
    });
    return this.opening;
  }

  warm(): void {
    if (browserEngine()) return;
    void this.open().catch(() => undefined);
  }

  private receive(data: unknown): void {
    if (data instanceof ArrayBuffer) {
      const delta = parseTopology(data);
      if (delta) {
        this.onTopology?.(this.objectId, delta);
        return;
      }
      const update = parseUpdate(data);
      if (update) this.onUpdate?.(update);
      return;
    }
    let msg: { type: string; seq?: number; hit?: boolean; topology?: boolean; delta?: boolean; result?: { ok: boolean; result: StrokeResult | null }; message?: string };
    try {
      msg = JSON.parse(String(data));
    } catch {
      return;
    }
    // With a delta the topology change arrives as the next binary message; without one the mesh is fetched again.
    if (msg.type === 'sample' && msg.topology && !msg.delta) this.onTopology?.(this.objectId, null);
    if (msg.type === 'sample' && msg.seq === this.firstSeq && msg.hit === false) this.miss = true;
    else if (msg.type === 'end') this.onEnd?.(msg.result?.ok ? msg.result.result : null);
    else if (msg.type === 'error') this.onError?.(msg.message ?? 'stroke error');
  }

  /** With the browser engine there is no socket: each message goes to the engine worker, which answers in order, as
   * the socket does. */
  private sendLocal(engine: BrowserEngine, payload: Record<string, unknown>, flush = false): void {
    const failed = (err: Error): void => {
      this.live = false;
      this.onError?.(String(err.message ?? err));
    };
    if (payload.type === 'sample' && !flush && payload.seq !== this.firstSeq && this.inFlight >= MAX_IN_FLIGHT) {
      this.held.push(payload);
      return;
    }
    if (payload.type === 'end' && this.held.length > 0) this.sendHeld(engine, failed);
    if (payload.type === 'begin') {
      this.held = [];
      void engine.strokeBegin(payload.id as number, payload.brush as Record<string, unknown>).then((refused) => {
        if (!refused) return;
        this.live = false;
        this.onError?.(refused);
      }, failed);
    } else if (payload.type === 'sample') {
      const seq = payload.seq;
      this.inFlight += 1;
      const settled = (): void => {
        this.inFlight -= 1;
        if (this.held.length > 0) this.sendHeld(engine, failed);
      };
      void engine
        .strokeSample(payload.origin as number[], payload.dir as number[], payload.pressure as number, payload.tilt as number)
        .then((r) => {
          if (r.error) return;
          if (seq === this.firstSeq && !r.hit) this.miss = true;
          this.applySample(r);
        }, failed)
        .finally(settled);
    } else if (payload.type === 'end') {
      void engine.strokeEnd().then((reply) => this.onEnd?.(reply.ok ? (reply.result as StrokeResult | null) : null), failed);
    }
  }

  /** Sends every held sample to the engine as one call, with one update back for all of them. */
  private sendHeld(engine: BrowserEngine, failed: (err: Error) => void): void {
    const batch = this.held;
    this.held = [];
    this.inFlight += 1;
    void engine
      .strokeSamples(batch.map((p): [number[], number[], number, number] => [p.origin as number[], p.dir as number[], p.pressure as number, p.tilt as number]))
      .then((r) => {
        if (!r.error) this.applySample(r);
      }, failed)
      .finally(() => {
        this.inFlight -= 1;
        if (this.held.length > 0) this.sendHeld(engine, failed);
      });
  }

  private applySample(r: SampleResult): void {
    if (r.topology) {
      this.onTopology?.(this.objectId, r.update ? parseTopology(r.update) : null);
      return;
    }
    const update = r.update ? parseUpdate(r.update) : null;
    if (update) this.onUpdate?.(update);
  }

  private send(payload: Record<string, unknown>): void {
    const engine = browserEngine();
    if (engine) {
      this.sendLocal(engine, payload);
      return;
    }
    void this.open()
      .then((ws) => ws.send(JSON.stringify(payload)))
      .catch((err: Error) => this.onError?.(err.message));
  }

  begin(objectId: number, brush: BrushState, worldPerPixel: number, invert: boolean, origin: Vec3, dir: Vec3, pressure: number, tilt = 0): void {
    this.miss = false;
    this.live = true;
    this.objectId = objectId;
    this.send({ type: 'begin', id: objectId, brush: brushArgs(brush, worldPerPixel, invert) });
    this.firstSeq = ++this.seq;
    this.send({ type: 'sample', seq: this.firstSeq, origin, dir, pressure, tilt });
  }

  /** `tilt` is the pen's lean in radians from the screen's up (turns the brush alpha); 0 for a mouse. */
  move(origin: Vec3, dir: Vec3, pressure: number, tilt = 0): void {
    if (!this.live) return;
    this.send({ type: 'sample', seq: ++this.seq, origin, dir, pressure, tilt });
  }

  end(): void {
    if (!this.live) return;
    this.live = false;
    this.send({ type: 'end' });
  }

  missed(): boolean {
    return this.miss;
  }

  active(): boolean {
    return this.live;
  }
}
