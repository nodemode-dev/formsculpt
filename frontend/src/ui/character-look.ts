import { el, setText } from './dom';
import { dispatch, type ObjectSummary } from '../engine/service';
import { t } from './i18n';

const PRESETS: [string, string][] = [
  ['', 'Custom'],
  ['fair', 'Fair'],
  ['light', 'Light'],
  ['medium', 'Medium'],
  ['olive', 'Olive'],
  ['brown', 'Brown'],
  ['deep', 'Deep'],
];

const KINDS: [string, string][] = [
  ['foundation', 'Foundation'],
  ['concealer', 'Concealer'],
  ['blush', 'Blush'],
  ['contour', 'Contour'],
  ['highlight', 'Highlight'],
  ['bronzer', 'Bronzer'],
  ['eyeshadow', 'Eyeshadow'],
  ['eyeliner', 'Eyeliner'],
  ['brow_tint', 'Brow tint'],
  ['lipstick', 'Lipstick'],
  ['lip_gloss', 'Lip gloss'],
];

/** Skin sliders: [key, label, group, field, min, max, scale]. */
const SKIN: [string, string, string, string, number, number, number][] = [
  ['melanin', 'Melanin', 'pigment', 'melanin', 0, 50, 100],
  ['blood', 'Blood', 'pigment', 'hemoglobin', 1, 100, 1000],
  ['flush', 'Flush', 'modifiers', 'flush', 0, 100, 100],
  ['sun', 'Sun', 'modifiers', 'sun', 0, 100, 100],
  ['patches', 'Freckles', 'modifiers', 'patches', 0, 100, 100],
  ['oil', 'Skin oil', 'modifiers', 't_zone_oil', 0, 100, 100],
  ['subsurface', 'Subsurface', 'subsurface', 'scale', 0, 500, 100],
];

const LABELS: [string, string][] = [
  ['preset', 'Skin preset'],
  ['kind', 'Makeup'],
  ['color', 'Makeup colour'],
  ['opacity', 'Makeup opacity'],
];

type Json = Record<string, any>;

export interface LookHost {
  run(name: string, args: Record<string, unknown>): Promise<void>;
  note(text: string): void;
  active(): ObjectSummary | undefined;
  save(blob: Blob, name: string): void;
}

const fromHex = (h: string): number[] => [1, 3, 5].map((i) => Math.pow(parseInt(h.slice(i, i + 2), 16) / 255, 2.2));

/** The Skin and Makeup rows of the Character section: a preset, seven skin sliders, a makeup layer to add (kind,
 * colour, opacity), clear, and the look record for FormShot. Fixed rows, patched in place. */
export class LookPanel {
  readonly nodes: HTMLElement[] = [];
  private host: LookHost = { run: async () => undefined, note: () => undefined, active: () => undefined, save: () => undefined };
  private readonly preset: HTMLSelectElement;
  private readonly kind: HTMLSelectElement;
  private readonly color: HTMLInputElement;
  private readonly opacity: HTMLInputElement;
  private readonly sliders = new Map<string, { range: HTMLInputElement; value: HTMLSpanElement }>();
  private readonly controls: (HTMLInputElement | HTMLSelectElement | HTMLButtonElement)[] = [];
  private readonly layers: HTMLParagraphElement;
  private busy = false;

  attach(host: LookHost): void {
    this.host = host;
  }

  constructor() {
    this.nodes.push(el('div', 'char-group', 'Skin'));
    this.preset = this.select(LABELS[0][1], PRESETS);
    this.preset.addEventListener('change', () => {
      if (this.preset.value) this.send('set_skin', { preset: this.preset.value });
    });
    for (const [key, label, group, field, min, max, scale] of SKIN) {
      const row = el('label', 'field char-slider');
      const range = el('input');
      Object.assign(range, { type: 'range', min: String(min), max: String(max), step: '1', value: String(min), disabled: true });
      range.setAttribute('aria-label', label);
      const value = el('span', 'char-value', range.value);
      range.addEventListener('input', () => setText(value, range.value));
      range.addEventListener('change', () => this.send('set_skin', { [group]: { [field]: Number(range.value) / scale } }));
      row.append(el('span', '', label), range, value);
      this.sliders.set(key, { range, value });
      this.controls.push(range);
      this.nodes.push(row);
    }
    this.nodes.push(el('div', 'char-group', 'Makeup'));
    this.kind = this.select(LABELS[1][1], KINDS);
    this.color = el('input');
    Object.assign(this.color, { type: 'color', value: '#9a3b3b', disabled: true });
    this.color.setAttribute('aria-label', LABELS[2][1]);
    this.controls.push(this.color);
    const colorRow = el('label', 'field');
    colorRow.append(el('span', '', LABELS[2][1]), this.color);
    this.nodes.push(colorRow);
    const opacityRow = el('label', 'field char-slider');
    this.opacity = el('input');
    Object.assign(this.opacity, { type: 'range', min: '0', max: '100', step: '1', value: '60', disabled: true });
    this.opacity.setAttribute('aria-label', LABELS[3][1]);
    const opacityValue = el('span', 'char-value', '60');
    this.opacity.addEventListener('input', () => setText(opacityValue, this.opacity.value));
    this.controls.push(this.opacity);
    opacityRow.append(el('span', '', LABELS[3][1]), this.opacity, opacityValue);
    this.nodes.push(opacityRow);
    const grid = el('div', 'add-grid two');
    const add = this.button(el('button', 'btn', 'Add Layer'), () => this.send('set_makeup', { add: { kind: this.kind.value, color: fromHex(this.color.value), opacity: Number(this.opacity.value) / 100 } }));
    const clear = this.button(el('button', 'btn', 'Clear Makeup'), () => this.send('set_makeup', { clear: true }));
    const out = this.button(el('button', 'btn', 'Export Look'), () => void this.exportLook());
    grid.append(add, clear, out);
    this.nodes.push(grid);
    this.layers = el('p', 'panel-note calm', '');
    this.nodes.push(this.layers);
  }

  private select(label: string, options: [string, string][]): HTMLSelectElement {
    const s = el('select');
    s.setAttribute('aria-label', label);
    for (const [value, text] of options) s.append(Object.assign(el('option', '', text), { value }));
    s.disabled = true;
    this.controls.push(s);
    const row = el('label', 'field');
    row.append(el('span', '', label), s);
    this.nodes.push(row);
    return s;
  }

  private button(b: HTMLButtonElement, click: () => void): HTMLButtonElement {
    b.type = 'button';
    b.disabled = true;
    b.addEventListener('click', click);
    this.controls.push(b);
    return b;
  }

  private send(command: string, args: Json): void {
    const o = this.host.active();
    if (!o?.character || this.busy) return;
    this.busy = true;
    void this.host.run(command, { id: o.id, ...args }).finally(() => {
      this.busy = false;
    });
  }

  private async exportLook(): Promise<void> {
    const o = this.host.active();
    if (!o?.character) return;
    const reply = await dispatch<{ record: Json }>('export_look', { id: o.id });
    if (!reply.ok) return this.host.note(reply.error.message);
    this.host.save(new Blob([JSON.stringify(reply.result.record, null, 1)], { type: 'application/json' }), `${o.name.replace(/[^A-Za-z0-9_-]+/g, '_') || 'character'}_look.json`);
  }

  sync(o: ObjectSummary | undefined, on: boolean, look: Json | null): void {
    for (const c of this.controls) c.disabled = !on;
    const l = on ? look : null;
    for (const [key, , group, field, min, , scale] of SKIN) {
      const row = this.sliders.get(key)!;
      const v = l?.[group]?.[field];
      const shown = String(typeof v === 'number' ? Math.round(v * scale) : min);
      if (row.range.value !== shown && document.activeElement !== row.range) row.range.value = shown;
      setText(row.value, row.range.value);
    }
    if (document.activeElement !== this.preset) this.preset.value = '';
    const names = (l?.makeup ?? []).map((m: Json) => t(KINDS.find(([k]) => k === m.kind)?.[1] ?? m.kind));
    setText(this.layers, o?.character && names.length ? names.join(' · ') : '');
  }
}
