import { el, setText } from './dom';
import { dispatch, type ObjectSummary } from '../engine/service';
import { t } from './i18n';

/** The form3d-groom library's brow and lash styles by id, with their English names. */
const BROWS: [string, string][] = [
  ['natural', 'Natural'],
  ['straight', 'Straight'],
  ['soft_arch', 'Soft arch'],
  ['high_arch', 'High arch'],
  ['bold', 'Bold'],
  ['thin', 'Thin'],
  ['feathered', 'Feathered'],
  ['angular', 'Angular'],
  ['rounded', 'Rounded'],
  ['tapered', 'Tapered'],
  ['sparse', 'Sparse'],
  ['bushy', 'Bushy'],
];

const LASHES: [string, string][] = [
  ['natural', 'Natural'],
  ['long', 'Long'],
  ['short', 'Short'],
  ['curled', 'Curled'],
  ['dramatic', 'Dramatic'],
  ['sparse', 'Sparse'],
  ['wispy', 'Wispy'],
  ['straight', 'Straight'],
];

/** Sliders: [key, label, command, path, min, max, scale]. */
const SLIDERS: [string, string, string, string[], number, number, number][] = [
  ['size', 'Tooth size', 'set_mouth', ['size'], 85, 115, 100],
  ['whiteness', 'Tooth lightness', 'set_mouth', ['teeth', 'lightness'], 0, 100, 100],
  ['yellow', 'Tooth warmth', 'set_mouth', ['teeth', 'yellow'], 0, 100, 100],
  ['gums', 'Gum redness', 'set_mouth', ['gums', 'redness'], 0, 100, 100],
  ['coating', 'Tongue coating', 'set_mouth', ['tongue', 'coating'], 0, 100, 100],
  ['lines', 'Lip lines', 'set_lips', ['lips', 'furrow_depth'], 0, 100, 100],
  ['wet', 'Lip wetness', 'set_lips', ['lips', 'wetness'], 0, 100, 100],
  ['brow_melanin', 'Brow colour', 'set_brows', ['melanin'], 0, 100, 100],
  ['lash_melanin', 'Lash colour', 'set_lashes', ['melanin'], 0, 100, 100],
];

const PICKS: [string, string][] = [
  ['brows', 'Brow style'],
  ['lashes', 'Lash style'],
];

type Json = Record<string, any>;

export interface PartsHost {
  run(name: string, args: Record<string, unknown>): Promise<void>;
  note(text: string): void;
  active(): ObjectSummary | undefined;
}

const toHex = (c: number[]): string => '#' + c.map((x) => Math.round(Math.pow(Math.min(1, Math.max(0, x)), 1 / 2.2) * 255).toString(16).padStart(2, '0')).join('');
const fromHex = (h: string): number[] => [1, 3, 5].map((i) => Math.pow(parseInt(h.slice(i, i + 2), 16) / 255, 2.2));

/** The Mouth, Lips, Brows and Lashes rows of the Character section. Every row exists from the start, disabled until
 * there is a character (and, for the brows and lashes, the groom library), and is patched in place. */
export class PartsPanel {
  readonly nodes: HTMLElement[] = [];
  /** The rows only a base with a mouth has. */
  readonly mouthNodes: HTMLElement[] = [];
  private host: PartsHost = { run: async () => undefined, note: () => undefined, active: () => undefined };
  private readonly buttons = new Map<string, HTMLButtonElement>();
  private readonly sliders = new Map<string, { range: HTMLInputElement; value: HTMLSpanElement }>();
  private readonly picks = new Map<string, HTMLSelectElement>();
  private lipColor: HTMLInputElement = el('input');
  private readonly status: HTMLParagraphElement;
  private state: Json | null = null;
  private groom: boolean | null = null;
  private busy = false;

  /** Whether the groom library is on this computer. */
  get groomReady(): boolean {
    return this.groom === true;
  }

  attach(host: PartsHost): void {
    this.host = host;
  }

  constructor() {
    const groups: [string, string, string[]][] = [
      ['mouth', 'Mouth', ['size', 'whiteness', 'yellow', 'gums', 'coating']],
      ['lips', 'Lips', ['lines', 'wet']],
      ['brows', 'Brows', ['brow_melanin']],
      ['lashes', 'Lashes', ['lash_melanin']],
    ];
    for (const [, title, keys] of groups) {
      const from = this.nodes.length;
      this.nodes.push(el('div', 'char-group', title));
      const grid = el('div', 'add-grid two');
      if (title === 'Mouth') grid.append(this.button('mouth', el('button', 'btn', 'Add Mouth'), () => this.send('set_mouth', {})));
      if (title === 'Lips') grid.append(this.button('lips', el('button', 'btn', 'Paint Lips'), () => this.send('set_lips', {})));
      if (title === 'Brows') grid.append(this.button('groom', el('button', 'btn', 'Download Groom Library'), () => void this.fetchGroom()), this.button('brows_off', el('button', 'btn', 'Remove Brows'), () => this.send('set_brows', { remove: true })));
      if (title === 'Lashes') grid.append(this.button('lashes_off', el('button', 'btn', 'Remove Lashes'), () => this.send('set_lashes', { remove: true })));
      this.nodes.push(grid);
      if (title === 'Brows' || title === 'Lashes') {
        const [key, label] = PICKS[title === 'Brows' ? 0 : 1];
        const s = el('select');
        s.setAttribute('aria-label', label);
        s.append(Object.assign(el('option', '', 'None'), { value: '' }));
        for (const [value, text] of key === 'brows' ? BROWS : LASHES) s.append(Object.assign(el('option', '', text), { value }));
        s.disabled = true;
        s.addEventListener('change', () => this.send(key === 'brows' ? 'set_brows' : 'set_lashes', s.value ? { style: s.value } : { remove: true }));
        this.picks.set(key, s);
        const row = el('label', 'field');
        row.append(el('span', '', label), s);
        this.nodes.push(row);
      }
      for (const [k, label, command, path, min, max, scale] of SLIDERS) {
        if (!keys.includes(k)) continue;
        const row = el('label', 'field char-slider');
        const range = el('input');
        Object.assign(range, { type: 'range', min: String(min), max: String(max), step: '1', value: String(min), disabled: true });
        range.setAttribute('aria-label', label);
        const value = el('span', 'char-value', range.value);
        range.addEventListener('input', () => setText(value, range.value));
        range.addEventListener('change', () => {
          const v = Number(range.value) / scale;
          this.send(command, path.length === 2 ? { [path[0]]: { [path[1]]: v } } : { [path[0]]: v });
        });
        row.append(el('span', '', label), range, value);
        this.sliders.set(k, { range, value });
        this.nodes.push(row);
      }
      if (title === 'Lips') {
        this.lipColor = el('input');
        Object.assign(this.lipColor, { type: 'color', value: toHex([0.42, 0.16, 0.15]), disabled: true });
        this.lipColor.setAttribute('aria-label', 'Lip colour');
        this.lipColor.addEventListener('change', () => this.send('set_lips', { color: fromHex(this.lipColor.value) }));
        const row = el('label', 'field');
        row.append(el('span', '', 'Lip colour'), this.lipColor);
        this.nodes.push(row);
      }
      if (title === 'Mouth') this.mouthNodes.push(...this.nodes.slice(from));
    }
    this.status = el('p', 'panel-note calm char-status', '');
    this.nodes.push(this.status);
  }

  private button(key: string, b: HTMLButtonElement, click: () => void): HTMLButtonElement {
    b.type = 'button';
    b.disabled = true;
    b.addEventListener('click', click);
    this.buttons.set(key, b);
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

  private async fetchGroom(): Promise<void> {
    const b = this.buttons.get('groom')!;
    b.disabled = true;
    setText(this.status, t('Downloading the groom library...'));
    const reply = await dispatch<{ installed: boolean }>('character_pack', { library: 'groom', action: 'download' });
    this.groom = reply.ok && reply.result.installed;
    if (!reply.ok) this.host.note(reply.error.message);
    this.paint(this.host.active(), !!this.host.active()?.character);
  }

  async sync(o: ObjectSummary | undefined, on: boolean, parts: Json | null): Promise<void> {
    if (!this.groom) {
      const reply = await dispatch<{ installed: boolean }>('character_pack', { library: 'groom', action: 'status' });
      this.groom = reply.ok && reply.result.installed;
    }
    this.state = on ? parts : null;
    this.paint(o, on);
  }

  private paint(o: ObjectSummary | undefined, on: boolean): void {
    const p = this.state ?? {};
    const has = (x: Json | null | undefined, key: string): boolean => !!x && (Array.isArray(x[key]) ? x[key].some((i: unknown) => i !== null) : x[key] !== null && x[key] !== undefined);
    const mouth = has(p.mouth, 'objects');
    const brows = has(p.brows, 'object');
    const lashes = has(p.lashes, 'object');
    this.buttons.get('mouth')!.disabled = !on || mouth;
    this.buttons.get('lips')!.disabled = !on;
    this.buttons.get('groom')!.disabled = this.groom !== false;
    this.buttons.get('brows_off')!.disabled = !brows;
    this.buttons.get('lashes_off')!.disabled = !lashes;
    for (const [key, s] of this.picks) {
      s.disabled = !on || !this.groom;
      const v = (key === 'brows' ? (brows ? p.brows.style : '') : lashes ? p.lashes.style : '') as string;
      if (s.value !== v) s.value = v;
    }
    const value = (path: string[], command: string): number | undefined => {
      const root = command === 'set_mouth' ? p.mouth : command === 'set_lips' ? p.lips?.params && { lips: p.lips.params } : command === 'set_brows' ? p.brows : p.lashes;
      const v = path.reduce<any>((x, k) => (x == null ? undefined : x[k]), root);
      return typeof v === 'number' ? v : undefined;
    };
    for (const [k, , command, path, min, , scale] of SLIDERS) {
      const row = this.sliders.get(k)!;
      const enabled = on && (command === 'set_mouth' ? mouth : command === 'set_lips' ? !!p.lips : command === 'set_brows' ? brows : lashes);
      row.range.disabled = !enabled;
      const v = value(path, command);
      const shown = String(v === undefined ? (command.endsWith('brows') || command.endsWith('lashes') ? 50 : min) : Math.round(v * scale));
      if (row.range.value !== shown && document.activeElement !== row.range) row.range.value = shown;
      setText(row.value, row.range.value);
    }
    this.lipColor.disabled = !on || !p.lips;
    if (p.lips?.color) {
      const hex = toHex(p.lips.color);
      if (this.lipColor.value !== hex) this.lipColor.value = hex;
    }
    setText(this.status, !o?.character ? '' : this.groom === false ? t('Brows and lashes need the groom library (100 KB, downloaded once)') : '');
  }
}
