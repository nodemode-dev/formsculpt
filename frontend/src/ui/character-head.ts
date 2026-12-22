import { el, setText } from './dom';
import type { ObjectSummary } from '../engine/service';
import { t } from './i18n';

type Json = Record<string, any>;

/** GNM's own class labels for its face sampler. */
const GENDERS: [string, string][] = [
  ['female', 'Female'],
  ['male', 'Male'],
];
const GROUPS: [string, string][] = [
  ['asian', 'Asian'],
  ['black', 'Black'],
  ['middle_eastern', 'Middle Eastern'],
  ['white', 'White'],
];

const ROWS: [string, string][] = [
  ['gender', 'Sampler class'],
  ['group', 'Sampler group'],
  ['seed', 'Face number'],
];

/** How many of the head's components get a slider: they come in the order they matter. */
const SHAPES = 8;

const GARMENTS: [string, string][] = [
  ['jacket', 'Denim jacket'],
  ['shorts', 'Shorts'],
  ['boots', 'Boots and socks'],
  ['handkerchief', 'Neckerchief'],
  ['fannypack', 'Waist bag'],
  ['watch', 'Watch'],
  ['earrings', 'Earrings'],
];

export interface HeadHost {
  run(name: string, args: Record<string, unknown>): Promise<void>;
  active(): ObjectSummary | undefined;
}

/** What only one base has: a GNM head's identity (faces drawn from its sampler, its first shape components) and
 * Ellie's garments. The rows show while a character on that base is active. */
export class HeadPanel {
  readonly nodes: HTMLElement[] = [];
  private host: HeadHost = { run: async () => undefined, active: () => undefined };
  private readonly gnm: HTMLElement[] = [];
  private readonly ellie: HTMLElement[] = [];
  private readonly picks = new Map<string, HTMLSelectElement>();
  private readonly seed = el('input');
  private readonly shapes: { range: HTMLInputElement; value: HTMLSpanElement }[] = [];
  private readonly garments = new Map<string, HTMLInputElement>();
  private components: string[] = [];
  private busy = false;

  attach(host: HeadHost): void {
    this.host = host;
  }

  constructor() {
    const row = (into: HTMLElement[], label: string, control: HTMLElement): void => {
      const r = el('label', 'field');
      control.setAttribute('aria-label', label);
      r.append(el('span', '', label), control);
      into.push(r);
    };
    this.gnm.push(el('div', 'char-group', 'Head identity'));
    this.gnm.push(el('p', 'panel-note calm char-hint', 'Draw a face from the GNM sampler. The class and group are its own rough labels; every face is kept adult.'));
    for (const [key, options] of [['gender', GENDERS], ['group', GROUPS]] as const) {
      const s = el('select');
      for (const [value, text] of options) s.append(Object.assign(el('option', '', text), { value }));
      this.picks.set(key, s);
      row(this.gnm, ROWS.find(([k]) => k === key)![1], s);
    }
    Object.assign(this.seed, { type: 'number', min: '0', max: '999999', step: '1', value: '1' });
    row(this.gnm, ROWS[2][1], this.seed);
    const grid = el('div', 'add-grid two');
    const button = (b: HTMLButtonElement, click: () => void): void => {
      b.type = 'button';
      b.addEventListener('click', click);
      grid.append(b);
    };
    button(el('button', 'btn', 'Draw Face'), () => this.draw());
    button(el('button', 'btn', 'Next Face'), () => {
      this.seed.value = String((Number(this.seed.value) || 0) + 1);
      this.draw();
    });
    button(el('button', 'btn', 'Mean Face'), () => this.send('set_head_identity', { reset: true }));
    this.gnm.push(grid);
    for (let i = 0; i < SHAPES; i++) {
      const r = el('label', 'field char-slider');
      const range = el('input');
      Object.assign(range, { type: 'range', min: '-30', max: '30', step: '1', value: '0' });
      const value = el('span', 'char-value', '0');
      range.addEventListener('input', () => setText(value, range.value));
      range.addEventListener('change', () => {
        const name = this.components[i];
        if (name) this.send('set_head_identity', { components: { [name]: Number(range.value) / 10 } });
      });
      const label = el('span', '', `${t('Head shape')} ${i + 1}`);
      range.setAttribute('aria-label', `${t('Head shape')} ${i + 1}`);
      r.append(label, range, value);
      this.shapes.push({ range, value });
      this.gnm.push(r);
    }
    this.ellie.push(el('div', 'char-group', "Ellie's Garments"));
    for (const [key, label] of GARMENTS) {
      const worn = el('input');
      worn.type = 'checkbox';
      worn.addEventListener('change', () => this.send('show_garment', { garment: key, worn: worn.checked }));
      this.garments.set(key, worn);
      row(this.ellie, label, worn);
    }
    this.nodes.push(...this.gnm, ...this.ellie);
    for (const n of this.nodes) n.classList.add('char-off');
  }

  private draw(): void {
    this.send('set_head_identity', { sample: { gender: this.picks.get('gender')!.value, ethnicity: this.picks.get('group')!.value, seed: Math.max(0, Math.round(Number(this.seed.value) || 0)) } });
  }

  private send(command: string, args: Json): void {
    const o = this.host.active();
    if (!o?.character || this.busy) return;
    this.busy = true;
    void this.host.run(command, { id: o.id, ...args }).finally(() => {
      this.busy = false;
    });
  }

  sync(gnm: Json | null, ellie: Json | null): void {
    for (const n of this.gnm) n.classList.toggle('char-off', !gnm);
    for (const n of this.ellie) n.classList.toggle('char-off', !ellie);
    if (gnm) {
      this.components = gnm.components ?? [];
      this.shapes.forEach(({ range, value }, i) => {
        const v = String(Math.round((gnm.identity?.[this.components[i]] ?? 0) * 10));
        if (range.value !== v && document.activeElement !== range) range.value = v;
        setText(value, range.value);
      });
    }
    for (const g of ellie?.garments ?? []) {
      const box = this.garments.get(g.id);
      if (!box) continue;
      box.checked = g.worn;
      box.disabled = !g.present;
    }
  }
}
