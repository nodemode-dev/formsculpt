import { el, setText } from './dom';
import { dispatch, type ObjectSummary } from '../engine/service';

/** The groom library's hairstyles by id, with their English names. */
const STYLES: [string, string][] = [
  ['buzz', 'Buzz cut'],
  ['crew', 'Crew cut'],
  ['side_part_taper', 'Side-part taper'],
  ['pixie', 'Pixie with swept fringe'],
  ['textured_crop', 'Textured crop'],
  ['slicked_back', 'Slicked back'],
  ['curly_top_fade', 'Curly top, faded sides'],
  ['bob_blunt', 'Blunt bob with bangs'],
  ['bob_a_line', 'A-line bob'],
  ['lob_wavy', 'Wavy lob'],
  ['shoulder_straight', 'Shoulder-length straight'],
  ['shoulder_waves', 'Shoulder-length waves'],
  ['long_straight', 'Long straight, centre part'],
  ['long_waves', 'Long waves, side part'],
  ['long_curls', 'Long curls'],
  ['afro', 'Rounded afro'],
  ['short_coils', 'Short coils'],
  ['shag', 'Layered shag, curtain bangs'],
  ['ponytail_high', 'High ponytail'],
  ['ponytail_low', 'Low ponytail'],
  ['low_bun', 'Low bun'],
  ['top_knot', 'Top knot'],
  ['locs', 'Shoulder locs'],
  ['undercut', 'Undercut, swept top'],
  ['mullet', 'Mullet'],
  ['curtain_mid', 'Mid-length curtain bangs'],
];

/** Sliders: [key, label, min, max, start]. */
const SLIDERS: [string, string, number, number, number][] = [
  ['melanin', 'Hair colour', 0, 100, 50],
  ['density', 'Hair density', 5, 100, 35],
  ['curl', 'Curl size', 2, 40, 10],
  ['trim', 'Trim amount', 5, 100, 30],
  ['stiffness', 'Hair stiffness', 0, 100, 50],
  ['damping', 'Hair damping', 1, 30, 8],
  ['wind', 'Wind', 0, 150, 0],
];

/** Dynamics and export buttons: [key, label]. */
const RUNS: [string, string][] = [
  ['settle', 'Settle Hair'],
  ['shake', 'Shake Test'],
  ['still', 'Clear Dynamics'],
  ['abc', 'Export Alembic'],
  ['fgroom', 'Export .fgroom'],
];

/** Grooming tools: [key, label]. */
const TOOLS: [string, string][] = [
  ['curl', 'Curl'],
  ['trim', 'Trim Ends'],
  ['gather', 'Gather'],
  ['soften', 'Soften'],
  ['lighten', 'Lighten Tips'],
  ['undo', 'Undo Groom Edit'],
  ['remove', 'Remove Hair'],
];

type Json = Record<string, any>;

export interface HairHost {
  run(name: string, args: Record<string, unknown>): Promise<void>;
  active(): ObjectSummary | undefined;
  note(text: string): void;
  save(blob: Blob, name: string): void;
}

/** The Hair rows of the Character section: the hairstyle library, colour and density, and grooming tools that add
 * edit records (curl, trim, gather, soften, lighten tips) or take the last one back. Fixed rows, patched in place. */
export class HairPanel {
  readonly nodes: HTMLElement[] = [];
  private host: HairHost = { run: async () => undefined, active: () => undefined, note: () => undefined, save: () => undefined };
  private readonly style: HTMLSelectElement;
  private readonly sliders = new Map<string, { range: HTMLInputElement; value: HTMLSpanElement }>();
  private readonly tools = new Map<string, HTMLButtonElement>();
  private busy = false;

  attach(host: HairHost): void {
    this.host = host;
  }

  constructor() {
    this.nodes.push(el('div', 'char-group', 'Hair'));
    this.style = el('select');
    this.style.setAttribute('aria-label', 'Hairstyle');
    this.style.append(Object.assign(el('option', '', 'None'), { value: '' }));
    for (const [value, text] of STYLES) this.style.append(Object.assign(el('option', '', text), { value }));
    this.style.disabled = true;
    this.style.addEventListener('change', () => this.send('set_hairstyle', this.style.value ? { style: this.style.value } : { remove: true }));
    const row = el('label', 'field');
    row.append(el('span', '', 'Hairstyle'), this.style);
    this.nodes.push(row);
    for (const [key, label, min, max, start] of SLIDERS) {
      const r = el('label', 'field char-slider');
      const range = el('input');
      Object.assign(range, { type: 'range', min: String(min), max: String(max), step: '1', value: String(start), disabled: true });
      range.setAttribute('aria-label', label);
      const value = el('span', 'char-value', range.value);
      range.addEventListener('input', () => setText(value, range.value));
      if (key === 'melanin' || key === 'density') range.addEventListener('change', () => this.send('set_hairstyle', { [key]: Number(range.value) / 100 }));
      r.append(el('span', '', label), range, value);
      this.sliders.set(key, { range, value });
      this.nodes.push(r);
    }
    const grid = el('div', 'add-grid two');
    for (const [key, label] of TOOLS) {
      const b = el('button', 'btn', label);
      b.type = 'button';
      b.disabled = true;
      b.addEventListener('click', () => this.tool(key));
      this.tools.set(key, b);
      grid.append(b);
    }
    this.nodes.push(grid);
    const runs = el('div', 'add-grid two');
    for (const [key, label] of RUNS) {
      const b = el('button', 'btn', label);
      b.type = 'button';
      b.disabled = true;
      b.addEventListener('click', () => void this.runKey(key));
      this.tools.set(key, b);
      runs.append(b);
    }
    this.nodes.push(runs);
  }

  private async runKey(key: string): Promise<void> {
    const o = this.host.active();
    if (!o?.character) return;
    if (key === 'abc' || key === 'fgroom') {
      if (this.busy) return;
      const reply = await dispatch<{ base64: string }>('export_hair', { id: o.id, format: key });
      if (!reply.ok) return this.host.note(reply.error.message);
      const bytes = Uint8Array.from(atob(reply.result.base64), (c) => c.charCodeAt(0));
      this.host.save(new Blob([bytes], { type: 'application/octet-stream' }), `${o.name.replace(/[^A-Za-z0-9_-]+/g, '_') || 'character'}_hair.${key}`);
      return;
    }
    const b = this.tools.get(key) ?? null;
    if (key === 'still') return this.send('simulate_hair', { clear: true }, b);
    const params = { stiffness: this.value('stiffness') / 100, damping: this.value('damping') / 100, wind: this.value('wind') / 100 };
    this.send('simulate_hair', { test: key, params }, b);
  }

  private value(key: string): number {
    return Number(this.sliders.get(key)!.range.value);
  }

  private tool(key: string): void {
    const edit: Json | null =
      key === 'curl' ? { op: 'curl', curl: { radius: this.value('curl') / 1000, frequency: 12 }, variance: 0.3 }
      : key === 'trim' ? { op: 'trim', amount: this.value('trim') / 100 }
      : key === 'gather' ? { op: 'refine', gather: 0.5 }
      : key === 'soften' ? { op: 'refine', soften: 0.5 }
      : key === 'lighten' ? { op: 'tint', zone: 'tip', colour: [0.75, 0.62, 0.45], amount: 0.4 }
      : null;
    const b = this.tools.get(key) ?? null;
    if (key === 'remove') this.send('set_hairstyle', { remove: true }, b);
    else if (key === 'undo') this.send('groom_hair', { undo_last: true }, b);
    else if (edit) this.send('groom_hair', { edit }, b);
  }

  /** Steps pressed while another runs, in order, each with the button that asked for it. */
  private readonly queue: { command: string; args: Json; button: HTMLButtonElement | null }[] = [];

  /** Runs a step now, or after the ones already running and waiting; its button shows busy until it is done. */
  private send(command: string, args: Json, button: HTMLButtonElement | null = null): void {
    const o = this.host.active();
    if (!o?.character) return;
    button?.setAttribute('aria-busy', 'true');
    this.queue.push({ command, args: { id: o.id, ...args }, button });
    if (!this.busy) void this.pump();
  }

  private async pump(): Promise<void> {
    this.busy = true;
    try {
      for (let job = this.queue.shift(); job; job = this.queue.shift()) {
        try {
          await this.host.run(job.command, job.args);
        } finally {
          if (!this.queue.some((q) => q.button === job!.button)) job.button?.removeAttribute('aria-busy');
        }
      }
    } finally {
      this.busy = false;
    }
  }

  sync(on: boolean, hair: Json | null, groom: boolean): void {
    const has = on && !!hair && hair.object !== null && hair.object !== undefined;
    this.style.disabled = !on || !groom;
    const v = has ? String(hair!.style) : '';
    if (this.style.value !== v) this.style.value = v;
    for (const [key, , min, , start] of SLIDERS) {
      const row = this.sliders.get(key)!;
      row.range.disabled = !has;
      const src = key === 'melanin' ? hair?.melanin : key === 'density' ? hair?.density : undefined;
      const shown = String(typeof src === 'number' ? Math.round(src * 100) : has ? (document.activeElement === row.range ? row.range.value : row.range.value) : start);
      if (row.range.value !== shown && document.activeElement !== row.range) row.range.value = String(Math.max(min, Number(shown)));
      setText(row.value, row.range.value);
    }
    for (const [key, b] of this.tools) b.disabled = !has || (key === 'undo' && !(hair?.edits > 0));
  }
}
