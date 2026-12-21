import { el, setAttr, setText } from './dom';
import { dispatch, type ObjectSummary } from '../engine/service';
import { t } from './i18n';

/** The body sliders' English names by lowercased id (the pack's own names, Frame said as Skeletal frame because
 * the window already uses Frame for the view), shown and translated here. */
const NAMES: [string, string][] = [
  ['height', 'Height'],
  ['age', 'Age'],
  ['form', 'Body form'],
  ['frame', 'Skeletal frame'],
  ['fullness', 'Body fat'],
  ['muscle', 'Muscle'],
  ['torsolength', 'Torso length'],
  ['shoulders', 'Shoulder width'],
  ['shoulderslope', 'Shoulder slope'],
  ['chest', 'Chest depth'],
  ['bust', 'Bust'],
  ['waist', 'Waist'],
  ['hips', 'Hips'],
  ['belly', 'Belly'],
  ['leglength', 'Leg length'],
  ['thighs', 'Thighs'],
  ['calves', 'Calves'],
  ['glutes', 'Glutes'],
  ['legshape', 'Leg alignment'],
  ['footlength', 'Foot length'],
  ['armlength', 'Arm length'],
  ['upperarms', 'Upper arms'],
  ['forearms', 'Forearms'],
  ['handsize', 'Hand size'],
  ['fingerlength', 'Finger length'],
  ['headsize', 'Head size'],
  ['necklength', 'Neck length'],
  ['neckgirth', 'Neck girth'],
  ['facelength', 'Face length'],
  ['jaw', 'Jaw width'],
];

const HINTS: [string, string][] = [
  ['height', 'Standing height, crown to floor'],
  ['age', 'Adult age; never below 18'],
  ['form', 'Skeletal and soft-tissue proportions'],
  ['frame', 'Bone width and robustness'],
  ['fullness', 'Soft tissue over the whole body'],
  ['muscle', 'Muscle mass and definition'],
  ['torsolength', 'Neck base to hip, with legs adjusted to keep height'],
  ['shoulders', 'Clavicle span'],
  ['shoulderslope', 'Angle from neck to shoulder'],
  ['chest', 'Rib cage front to back'],
  ['bust', 'Breast volume and projection'],
  ['waist', 'Waist girth'],
  ['hips', 'Pelvis width'],
  ['belly', 'Abdomen projection'],
  ['leglength', 'Hip to floor, with torso adjusted to keep height'],
  ['thighs', 'Thigh girth'],
  ['calves', 'Calf girth'],
  ['glutes', 'Buttock volume and projection'],
  ['legshape', 'Knee alignment'],
  ['footlength', 'Heel to toe'],
  ['armlength', 'Shoulder to wrist'],
  ['upperarms', 'Upper-arm girth'],
  ['forearms', 'Forearm girth'],
  ['handsize', 'Palm and finger scale'],
  ['fingerlength', 'Finger length against the palm'],
  ['headsize', 'Head scale against the body'],
  ['necklength', 'Neck base to skull'],
  ['neckgirth', 'Neck thickness'],
  ['facelength', 'Brow to chin'],
  ['jaw', 'Jaw width at the angle'],
];

const GROUPS: [string, string][] = [
  ['body', 'Body'],
  ['torso', 'Torso'],
  ['legs', 'Legs'],
  ['arms', 'Arms'],
  ['head', 'Head and neck'],
];

/** Slider ids in table order with their group; ranges are the table's, patched in when the pack is read. */
const ORDER: [string, string, number, number, number][] = [
  ['height', 'body', 145, 210, 173], ['age', 'body', 18, 90, 30], ['form', 'body', -100, 100, 0], ['frame', 'body', -100, 100, 0], ['fullness', 'body', -100, 100, 0], ['muscle', 'body', -100, 100, 0],
  ['torsoLength', 'torso', -100, 100, 0], ['shoulders', 'torso', -100, 100, 0], ['shoulderSlope', 'torso', -100, 100, 0], ['chest', 'torso', -100, 100, 0], ['bust', 'torso', -100, 100, 0], ['waist', 'torso', -100, 100, 0], ['hips', 'torso', -100, 100, 0], ['belly', 'torso', -100, 100, 0],
  ['legLength', 'legs', -100, 100, 0], ['thighs', 'legs', -100, 100, 0], ['calves', 'legs', -100, 100, 0], ['glutes', 'legs', -100, 100, 0], ['legShape', 'legs', -100, 100, 0], ['footLength', 'legs', -100, 100, 0],
  ['armLength', 'arms', -100, 100, 0], ['upperArms', 'arms', -100, 100, 0], ['forearms', 'arms', -100, 100, 0], ['handSize', 'arms', -100, 100, 0], ['fingerLength', 'arms', -100, 100, 0],
  ['headSize', 'head', -100, 100, 0], ['neckLength', 'head', -100, 100, 0], ['neckGirth', 'head', -100, 100, 0], ['faceLength', 'head', -100, 100, 0], ['jaw', 'head', -100, 100, 0],
];

/** frg-measure's fourteen tapes by name, with their English labels. */
const TAPES: [string, string][] = [
  ['height', 'Height'],
  ['shoulder_width', 'Shoulder width'],
  ['inseam', 'Inseam'],
  ['shoulder_height', 'Shoulder height'],
  ['neck', 'Neck girth'],
  ['chest', 'Chest girth'],
  ['waist', 'Waist girth'],
  ['hip', 'Hip girth'],
  ['arm_length', 'Arm length'],
  ['upper_arm', 'Upper arm girth'],
  ['thigh', 'Thigh girth'],
  ['calf', 'Calf girth'],
  ['wrist', 'Wrist girth'],
  ['head', 'Head girth'],
];

type Point = [number, number, number];

interface Measured {
  tapes: { tape: string; cm: number; pinned_cm: number | null }[];
  fat: number;
  csv: string;
  lines?: { tape: string; points: Point[] }[];
}

const word = (table: [string, string][], id: string): string => table.find(([k]) => k === id.toLowerCase())?.[1] ?? id;

interface Control {
  id: string;
  min: number;
  max: number;
  default: number;
}

interface PackStatus {
  installed: boolean;
}

export interface CharacterHost {
  run(name: string, args: Record<string, unknown>): Promise<void>;
  note(text: string): void;
  active(): ObjectSummary | undefined;
  projector(): (p: Point) => [number, number] | null;
  save(blob: Blob, name: string): void;
}

/** The Character section: base, add, the body pack, the 30 sliders in their five groups, reset, the FormFabric
 * hand-off and detach. Every row exists from the start at a fixed height; values, ranges and enabled states are
 * patched in place, so nothing moves when a character is picked or the pack arrives. */
export class CharacterPanel {
  readonly nodes: HTMLElement[] = [];
  private readonly base: HTMLSelectElement;
  private readonly status: HTMLParagraphElement;
  private readonly download: HTMLButtonElement;
  private readonly needCharacter: HTMLButtonElement[] = [];
  private readonly inputs = new Map<string, { range: HTMLInputElement; value: HTMLSpanElement; control: Control }>();
  private installed: boolean | null = null;
  private busy = false;
  private shownFor = '';

  private host: CharacterHost = { run: async () => undefined, note: () => undefined, active: () => undefined, projector: () => () => null, save: () => undefined };
  private readonly tapeRows = new Map<string, { value: HTMLInputElement; pin: HTMLInputElement }>();
  private readonly fatRange: HTMLInputElement;
  private readonly fatValue: HTMLSpanElement;
  private readonly showTapes: HTMLInputElement;
  private readonly needMeasured: HTMLButtonElement[] = [];
  private measuredFor = '';
  private measured: Measured | null = null;

  /** The scene view the section acts through, given once it exists (the shell is built first). */
  attach(host: CharacterHost): void {
    this.host = host;
  }

  constructor(private readonly tapeLines: SVGPathElement) {
    this.nodes.push(el('h2', 'gap', 'Character'));
    this.base = el('select');
    this.base.setAttribute('aria-label', 'Base');
    for (const [value, text] of [['mhr', 'MHR'], ['mhr_lod0', 'MHR LOD 0'], ['mpfb2', 'MPFB2']]) {
      const option = el('option', '', text);
      option.value = value;
      this.base.append(option);
    }
    const baseRow = el('label', 'field');
    baseRow.append(el('span', '', 'Base'), this.base);
    this.nodes.push(baseRow);
    const grid = el('div', 'add-grid two');
    const add = this.button(el('button', 'btn', 'Add Character'), () => void this.add());
    this.download = this.button(el('button', 'btn', 'Download Bodies'), () => void this.fetchPack());
    const reset = this.button(el('button', 'btn', 'Reset Sliders'), () => void this.onCharacter((id) => this.host.run('set_body_shape', { id, reset: true })));
    const send = this.button(el('button', 'btn', 'Send to FormFabric'), () => void this.onCharacter((id) => this.host.run('gof_send', { id, target: 'formfabric' })));
    const detach = this.button(el('button', 'btn', 'Detach Character'), () => void this.onCharacter((id) => this.host.run('detach_character', { id })));
    this.needCharacter.push(reset, send, detach);
    grid.append(add, this.download, reset, send, detach);
    this.nodes.push(grid);
    this.status = el('p', 'panel-note calm', '');
    this.nodes.push(this.status);
    for (const [gid, gname] of GROUPS) {
      this.nodes.push(el('div', 'char-group', gname));
      for (const [id, group, min, max, def] of ORDER) {
        if (group !== gid) continue;
        const row = el('label', 'field char-slider');
        const range = el('input');
        range.type = 'range';
        Object.assign(range, { min: String(min), max: String(max), step: '1', value: String(def), disabled: true });
        range.setAttribute('aria-label', word(NAMES, id));
        const value = el('span', 'char-value', String(def));
        row.title = word(HINTS, id);
        row.append(el('span', '', word(NAMES, id)), range, value);
        range.addEventListener('input', () => setText(value, range.value));
        range.addEventListener('change', () => void this.onCharacter((oid) => this.host.run('set_body_shape', { id: oid, sliders: { [id]: Number(range.value) } })));
        this.inputs.set(id, { range, value, control: { id, min, max, default: def } });
        this.nodes.push(row);
      }
    }
    this.nodes.push(el('div', 'char-group', 'Measurements'));
    for (const [tape, label] of TAPES) {
      const row = el('label', 'field char-tape');
      const value = el('input');
      Object.assign(value, { type: 'number', min: '1', max: '299', step: '0.1', disabled: true });
      value.setAttribute('aria-label', label);
      const pin = el('input');
      Object.assign(pin, { type: 'checkbox', disabled: true });
      pin.setAttribute('aria-label', 'Pin');
      value.addEventListener('change', () => {
        const cm = Number(value.value);
        if (Number.isFinite(cm) && cm > 0) void this.onCharacter((id) => this.host.run('pin_measurement', { id, pins: { [tape]: cm } }));
      });
      pin.addEventListener('change', () => void this.onCharacter((id) => this.host.run('pin_measurement', { id, pins: { [tape]: pin.checked ? Number(value.value) : null } })));
      row.append(el('span', '', label), value, pin);
      this.tapeRows.set(tape, { value, pin });
      this.nodes.push(row);
    }
    const fatRow = el('label', 'field char-slider');
    this.fatRange = el('input');
    Object.assign(this.fatRange, { type: 'range', min: '-100', max: '100', step: '1', value: '0', disabled: true });
    this.fatRange.setAttribute('aria-label', 'Fat adjustment');
    this.fatValue = el('span', 'char-value', '0');
    fatRow.setAttribute('title', 'Soft tissue added or taken away with the height, shoulder height, neck and pinned tapes held');
    this.fatRange.addEventListener('input', () => setText(this.fatValue, this.fatRange.value));
    this.fatRange.addEventListener('change', () => void this.onCharacter((id) => this.host.run('adjust_fat', { id, value: Number(this.fatRange.value) })));
    fatRow.append(el('span', '', 'Fat adjustment'), this.fatRange, this.fatValue);
    this.nodes.push(fatRow);
    const tapeRow = el('label', 'field');
    this.showTapes = el('input');
    this.showTapes.type = 'checkbox';
    this.showTapes.setAttribute('aria-label', 'Show tapes');
    this.showTapes.addEventListener('change', () => {
      this.measuredFor = '';
      void this.sync();
    });
    tapeRow.append(el('span', '', 'Show tapes'), this.showTapes);
    this.nodes.push(tapeRow);
    const measureGrid = el('div', 'add-grid two');
    const clear = this.button(el('button', 'btn', 'Clear Pins'), () => void this.onCharacter((id) => this.host.run('pin_measurement', { id, clear: true })));
    const csv = this.button(el('button', 'btn', 'Export CSV'), () => {
      const o = this.host.active();
      if (this.measured && o) this.host.save(new Blob([this.measured.csv], { type: 'text/csv' }), `${o.name.replace(/[^A-Za-z0-9_-]+/g, '_') || 'character'}_measurements.csv`);
    });
    this.needMeasured.push(clear, csv);
    measureGrid.append(clear, csv);
    this.nodes.push(measureGrid);
  }

  /** Draws the active character's tapes over the view while Show tapes is on, one path, attributes only. */
  draw(): void {
    const lines = this.showTapes.checked && this.host.active()?.character ? this.measured?.lines : undefined;
    if (!lines?.length) {
      setAttr(this.tapeLines, 'visibility', 'hidden');
      return;
    }
    const project = this.host.projector();
    let d = '';
    for (const line of lines) {
      let first = true;
      for (const p of line.points) {
        const q = project(p);
        if (!q) {
          first = true;
          continue;
        }
        d += `${first ? 'M' : 'L'}${q[0].toFixed(1)},${q[1].toFixed(1)}`;
        first = false;
      }
    }
    setAttr(this.tapeLines, 'd', d);
    setAttr(this.tapeLines, 'visibility', 'visible');
  }

  /** The active character's tapes, fetched again when its revision moves or Show tapes changes, patched in place. */
  private async syncMeasures(o: ObjectSummary | undefined, on: boolean): Promise<void> {
    const key = on && o ? `${o.id}:${o.revision}:${this.showTapes.checked}` : '';
    if (key === this.measuredFor) return;
    this.measuredFor = key;
    let m: Measured | null = null;
    if (on && o) {
      const reply = await dispatch<Measured>('body_measurements', { id: o.id, lines: this.showTapes.checked });
      if (this.measuredFor !== key) return;
      m = reply.ok ? reply.result : null;
    }
    this.measured = m;
    for (const [tape, row] of this.tapeRows) {
      const r = m?.tapes.find((x) => x.tape === tape);
      const v = r ? r.cm.toFixed(1) : '';
      if (row.value.value !== v && document.activeElement !== row.value) row.value.value = v;
      row.pin.checked = r?.pinned_cm !== null && r?.pinned_cm !== undefined;
      row.value.disabled = row.pin.disabled = !m;
    }
    const fat = String(Math.round(m?.fat ?? 0));
    if (this.fatRange.value !== fat) this.fatRange.value = fat;
    setText(this.fatValue, fat);
    this.fatRange.disabled = !m;
    for (const b of this.needMeasured) b.disabled = !m;
  }

  private button(b: HTMLButtonElement, click: () => void): HTMLButtonElement {
    b.type = 'button';
    b.addEventListener('click', click);
    return b;
  }

  private async onCharacter(fn: (id: number) => Promise<void>): Promise<void> {
    const o = this.host.active();
    if (!o?.character || this.busy) return;
    this.busy = true;
    try {
      await fn(o.id);
    } finally {
      this.busy = false;
    }
  }

  /** Downloads the bodies once (the service fetches and checks them), then reads the slider ranges. */
  private async fetchPack(): Promise<boolean> {
    if (this.installed) return true;
    this.download.disabled = true;
    setText(this.status, t('Downloading the bodies...'));
    const reply = await dispatch<PackStatus>('character_pack', { action: 'download' });
    this.installed = reply.ok && reply.result.installed;
    if (!reply.ok) this.host.note(reply.error.message);
    await this.readControls();
    this.paintStatus();
    return this.installed;
  }

  private async add(): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      if (await this.fetchPack()) await this.host.run('add_character', { base: this.base.value });
    } finally {
      this.busy = false;
    }
  }

  private async readControls(): Promise<void> {
    if (!this.installed) return;
    const reply = await dispatch<{ sliders: Control[] }>('list_body_controls', {});
    if (!reply.ok) return;
    for (const c of reply.result.sliders) {
      const row = this.inputs.get(c.id);
      if (!row) continue;
      row.control = c;
      setAttr(row.range, 'min', String(c.min));
      setAttr(row.range, 'max', String(c.max));
    }
  }

  private paintStatus(): void {
    const o = this.host.active();
    setText(this.status, this.installed === false ? t('The bodies are not on this computer yet (144 MB, downloaded once)') : o?.character ? '' : t('Select a Character to shape it'));
    this.download.disabled = this.installed !== false;
  }

  /** Follows the active object after a refresh: the sliders take a character's values (read again only when its
   * revision moves) and are enabled; with no character they rest at their defaults, disabled. */
  async sync(): Promise<void> {
    if (this.installed === null) {
      const reply = await dispatch<PackStatus>('character_pack', { action: 'status' });
      this.installed = reply.ok && reply.result.installed;
      await this.readControls();
    }
    const o = this.host.active();
    const on = !!o?.character && o.character.fits && this.installed === true;
    for (const b of this.needCharacter) b.disabled = !o?.character;
    const key = on && o ? `${o.id}:${o.revision}` : '';
    if (key !== this.shownFor) {
      this.shownFor = key;
      let values: Record<string, number> = {};
      if (on && o) {
        const reply = await dispatch<{ sliders: Record<string, number> | null }>('get_character', { id: o.id });
        if (this.shownFor !== key) return;
        values = (reply.ok && reply.result.sliders) || {};
      }
      for (const { range, value, control } of this.inputs.values()) {
        const v = String(Math.round(values[control.id] ?? control.default));
        if (range.value !== v) range.value = v;
        setText(value, v);
        range.disabled = !on;
      }
    }
    await this.syncMeasures(o, on);
    this.paintStatus();
  }
}
