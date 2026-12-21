import { el, setAttr, setText } from './dom';
import { dispatch, type ObjectSummary } from '../engine/service';
import { t } from './i18n';

/** frg-look's iris structures, by pattern number. */
const PATTERNS: [string, string][] = [
  ['0', 'Crypts'],
  ['1', 'Dense crypts'],
  ['2', 'Smooth'],
  ['3', 'Furrowed'],
];

const SPREADS: [string, string][] = [
  ['radial', 'Radial'],
  ['sectoral', 'Sectoral'],
  ['speckled', 'Speckled'],
];

/** The eye material's sliders: [key, label, path, min, max, scale] (the slider shows the value times scale). */
const FIELDS: [string, string, [string, string], number, number, number][] = [
  ['blend', 'Second colour', ['iris', 'blend'], 0, 100, 100],
  ['ring', 'Limbal ring', ['iris', 'limbal_ring_size'], 60, 85, 100],
  ['saturation', 'Iris saturation', ['iris', 'saturation'], 0, 400, 100],
  ['detail', 'Iris detail', ['iris', 'shadow_detail'], 0, 100, 100],
  ['dilation', 'Pupil size', ['pupil', 'dilation'], 85, 120, 100],
  ['cornea', 'Cornea size', ['cornea', 'size'], 145, 185, 1000],
  ['vessels', 'Vessels', ['sclera', 'vascularity'], 0, 200, 100],
];

const GAZE: [string, string, number][] = [
  ['yaw', 'Look left', 30],
  ['pitch', 'Look up', 25],
];

const SELECTS: [string, string][] = [
  ['pattern', 'Iris pattern'],
  ['spread', 'Colour spread'],
];

const SVG = 'http://www.w3.org/2000/svg';
const PAD_W = 160;
const PAD_H = 96;

type Json = Record<string, any>;

interface EyesState {
  look: Json;
  objects: (number | null)[];
  gaze: { left: [number, number]; right: [number, number] };
}

export interface EyesHost {
  run(name: string, args: Record<string, unknown>): Promise<void>;
  preview(name: string, args: Record<string, unknown>): Promise<void>;
  note(text: string): void;
  active(): ObjectSummary | undefined;
}

/** The Eyes rows of the Character section: add, the iris palette pad (click the main colour, Shift-click the
 * second), pattern, spread and material sliders, the gaze, and a preview of seeded eye motion. Every row exists from
 * the start at a fixed size and is patched in place. */
export class EyesPanel {
  readonly nodes: HTMLElement[] = [];
  private host: EyesHost = { run: async () => undefined, preview: async () => undefined, note: () => undefined, active: () => undefined };
  private readonly add: HTMLButtonElement;
  private readonly preview: HTMLButtonElement;
  private readonly pattern: HTMLSelectElement;
  private readonly spread: HTMLSelectElement;
  private readonly seed: HTMLInputElement;
  private readonly sliders = new Map<string, { range: HTMLInputElement; value: HTMLSpanElement }>();
  private readonly gaze = new Map<string, { range: HTMLInputElement; value: HTMLSpanElement }>();
  private readonly image: SVGImageElement;
  private readonly dots: SVGCircleElement[] = [];
  private readonly needEyes: (HTMLInputElement | HTMLSelectElement | HTMLButtonElement)[] = [];
  private readonly status: HTMLParagraphElement;
  private state: EyesState | null = null;
  private paletteLoaded = false;
  private playing = false;
  private busy = false;

  attach(host: EyesHost): void {
    this.host = host;
  }

  constructor() {
    this.nodes.push(el('div', 'char-group', 'Eyes'));
    const grid = el('div', 'add-grid two');
    this.add = this.button(el('button', 'btn', 'Add Eyes'), () => void this.onCharacter((id) => this.host.run('add_eyes', { id })));
    this.preview = this.button(el('button', 'btn', 'Preview Eye Motion'), () => void this.play());
    this.needEyes.push(this.preview);
    grid.append(this.add, this.preview);
    this.nodes.push(grid);
    this.status = el('p', 'panel-note calm char-status', '');
    this.nodes.push(this.status);

    const pad = el('div', 'eye-pad');
    const svg = document.createElementNS(SVG, 'svg');
    svg.setAttribute('viewBox', `0 0 ${PAD_W} ${PAD_H}`);
    svg.setAttribute('aria-label', 'Iris palette');
    this.image = document.createElementNS(SVG, 'image');
    this.image.setAttribute('width', String(PAD_W));
    this.image.setAttribute('height', String(PAD_H));
    this.image.setAttribute('preserveAspectRatio', 'none');
    svg.append(this.image);
    for (const second of [false, true]) {
      const dot = document.createElementNS(SVG, 'circle');
      dot.setAttribute('class', second ? 'eye-pad-dot second' : 'eye-pad-dot');
      dot.setAttribute('r', '5');
      dot.setAttribute('visibility', 'hidden');
      this.dots.push(dot);
      svg.append(dot);
    }
    svg.addEventListener('pointerdown', (e) => {
      if (!this.state) return;
      const r = svg.getBoundingClientRect();
      const u = Math.min(1, Math.max(0, (e.clientX - r.left) / r.width));
      const v = Math.min(1, Math.max(0, 1 - (e.clientY - r.top) / r.height));
      const which = e.shiftKey ? 'secondary' : 'primary';
      this.putDot(e.shiftKey ? 1 : 0, [u, v]);
      void this.send({ iris: { [which]: [Number(u.toFixed(3)), Number(v.toFixed(3))] } });
    });
    pad.append(svg);
    this.nodes.push(pad);
    this.nodes.push(el('p', 'panel-note calm char-hint', 'Click the palette for the iris colour; Shift-click for the second colour'));

    this.pattern = this.select(SELECTS[0][1], PATTERNS, (v) => void this.send({ iris: { pattern: Number(v) } }));
    this.spread = this.select(SELECTS[1][1], SPREADS, (v) => void this.send({ iris: { blend_method: v } }));
    for (const [key, label, path, min, max, scale] of FIELDS) {
      const row = this.range(label, min, max, (n) => void this.send({ [path[0]]: { [path[1]]: n / scale } }));
      this.sliders.set(key, row);
    }
    this.seed = el('input');
    Object.assign(this.seed, { type: 'number', min: '0', max: '99999', step: '1', value: '0', disabled: true });
    this.seed.setAttribute('aria-label', 'Iris seed');
    this.seed.addEventListener('change', () => {
      const n = Math.round(Number(this.seed.value));
      if (Number.isFinite(n) && n >= 0) void this.send({ seed: n });
    });
    this.needEyes.push(this.seed);
    const seedRow = el('label', 'field');
    seedRow.append(el('span', '', 'Iris seed'), this.seed);
    this.nodes.push(seedRow);
    for (const [key, label, limit] of GAZE) {
      const row = this.range(label, -limit, limit, () => void this.sendGaze());
      this.gaze.set(key, row);
    }
  }

  private button(b: HTMLButtonElement, click: () => void): HTMLButtonElement {
    b.type = 'button';
    b.addEventListener('click', click);
    return b;
  }

  private select(label: string, options: [string, string][], change: (v: string) => void): HTMLSelectElement {
    const s = el('select');
    s.setAttribute('aria-label', label);
    for (const [value, text] of options) {
      const o = el('option', '', text);
      o.value = value;
      s.append(o);
    }
    s.disabled = true;
    s.addEventListener('change', () => change(s.value));
    this.needEyes.push(s);
    const row = el('label', 'field');
    row.append(el('span', '', label), s);
    this.nodes.push(row);
    return s;
  }

  private range(label: string, min: number, max: number, change: (n: number) => void): { range: HTMLInputElement; value: HTMLSpanElement } {
    const row = el('label', 'field char-slider');
    const range = el('input');
    Object.assign(range, { type: 'range', min: String(min), max: String(max), step: '1', value: String(Math.max(min, 0)), disabled: true });
    range.setAttribute('aria-label', label);
    const value = el('span', 'char-value', range.value);
    range.addEventListener('input', () => setText(value, range.value));
    range.addEventListener('change', () => change(Number(range.value)));
    this.needEyes.push(range);
    row.append(el('span', '', label), range, value);
    this.nodes.push(row);
    return { range, value };
  }

  private putDot(k: number, uv: [number, number] | undefined): void {
    const dot = this.dots[k];
    if (!uv) {
      setAttr(dot, 'visibility', 'hidden');
      return;
    }
    setAttr(dot, 'cx', (uv[0] * PAD_W).toFixed(1));
    setAttr(dot, 'cy', ((1 - uv[1]) * PAD_H).toFixed(1));
    setAttr(dot, 'visibility', 'visible');
  }

  private async onCharacter(fn: (id: number) => Promise<void>): Promise<void> {
    const o = this.host.active();
    if (!o?.character || this.busy || this.playing) return;
    this.busy = true;
    try {
      await fn(o.id);
    } finally {
      this.busy = false;
    }
  }

  private async send(look: Json): Promise<void> {
    await this.onCharacter((id) => this.host.run('set_eye_material', { id, ...look }));
  }

  private async sendGaze(): Promise<void> {
    const yaw = Number(this.gaze.get('yaw')!.range.value);
    const pitch = Number(this.gaze.get('pitch')!.range.value);
    await this.onCharacter((id) => this.host.run('set_gaze', { id, yaw, pitch }));
  }

  /** Six seconds of seeded eye motion played on the eyes as previews (no undo steps), then the kept gaze again. */
  private async play(): Promise<void> {
    const o = this.host.active();
    const kept = this.state?.gaze;
    if (!o?.character || !kept || this.playing || this.busy) return;
    const reply = await dispatch<{ frames: { t: number; left: { yaw: number; pitch: number }; right: { yaw: number; pitch: number } }[] }>('generate_eye_motion', { id: o.id, seconds: 6, fps: 12, seed: Math.round(Number(this.seed.value)) || 1 });
    if (!reply.ok) {
      this.host.note(reply.error.message);
      return;
    }
    this.playing = true;
    setText(this.preview, t('Playing...'));
    try {
      const frames = reply.result.frames;
      const start = performance.now();
      // A frame the engine cannot reach in time is skipped for the one due now, so a slow engine plays fewer frames
      // over the same six seconds instead of falling behind.
      for (let i = 0; i < frames.length; ) {
        const wait = start + frames[i].t * 1000 - performance.now();
        if (wait > 0) await new Promise((r) => setTimeout(r, wait));
        const f = frames[i];
        await this.host.preview('set_gaze', { id: o.id, left: [f.left.yaw, f.left.pitch], right: [f.right.yaw, f.right.pitch], preview: true });
        const now = (performance.now() - start) / 1000;
        i++;
        while (i < frames.length - 1 && frames[i + 1].t <= now) i++;
      }
    } finally {
      await this.host.run('set_gaze', { id: o.id, left: kept.left, right: kept.right, preview: true });
      this.playing = false;
      setText(this.preview, t('Preview Eye Motion'));
    }
  }

  private async loadPalette(): Promise<void> {
    if (this.paletteLoaded) return;
    this.paletteLoaded = true;
    const reply = await dispatch<{ png_base64: string }>('iris_palette', { width: PAD_W, height: PAD_H });
    if (reply.ok) this.image.setAttribute('href', `data:image/png;base64,${reply.result.png_base64}`);
    else this.paletteLoaded = false;
  }

  /** Follows the active character (its get_character reply), patching every control in place. */
  async sync(o: ObjectSummary | undefined, on: boolean, eyes: EyesState | null): Promise<void> {
    await this.loadPalette();
    this.state = on && eyes && eyes.objects.some((x) => x !== null) ? eyes : null;
    const has = !!this.state;
    this.add.disabled = !on || has;
    for (const n of this.needEyes) n.disabled = !has || this.playing;
    setText(this.status, !o?.character ? '' : has ? '' : t('This character has no eyes yet'));
    const look = this.state?.look ?? {};
    this.putDot(0, look.iris?.primary);
    this.putDot(1, look.iris?.secondary);
    const pattern = String(look.iris?.pattern ?? 0);
    if (this.pattern.value !== pattern) this.pattern.value = pattern;
    const spread = String(look.iris?.blend_method ?? 'radial');
    if (this.spread.value !== spread) this.spread.value = spread;
    for (const [key, , path, min, , scale] of FIELDS) {
      const row = this.sliders.get(key)!;
      const v = look[path[0]]?.[path[1]];
      const shown = String(typeof v === 'number' ? Math.round(v * scale) : min);
      if (row.range.value !== shown && document.activeElement !== row.range) row.range.value = shown;
      setText(row.value, row.range.value);
    }
    const seed = String(look.seed ?? 0);
    if (this.seed.value !== seed && document.activeElement !== this.seed) this.seed.value = seed;
    if (!this.playing) {
      const g = this.state?.gaze.left ?? [0, 0];
      GAZE.forEach(([key], k) => {
        const row = this.gaze.get(key)!;
        const shown = String(Math.round(g[k]));
        if (row.range.value !== shown && document.activeElement !== row.range) row.range.value = shown;
        setText(row.value, row.range.value);
      });
    }
  }
}
