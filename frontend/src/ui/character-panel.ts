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

/** frg-layers' body segments, by their names in the layer records. */
const SEGMENTS: [string, string][] = [
  ['pelvis', 'Pelvis'],
  ['abdomen', 'Abdomen'],
  ['chest', 'Chest'],
  ['neck', 'Neck'],
  ['head', 'Head'],
  ['clavicle_l', 'Left clavicle'],
  ['clavicle_r', 'Right clavicle'],
  ['upper_arm_l', 'Left upper arm'],
  ['upper_arm_r', 'Right upper arm'],
  ['forearm_l', 'Left forearm'],
  ['forearm_r', 'Right forearm'],
  ['hand_l', 'Left hand'],
  ['hand_r', 'Right hand'],
  ['thigh_l', 'Left thigh'],
  ['thigh_r', 'Right thigh'],
  ['shin_l', 'Left shin'],
  ['shin_r', 'Right shin'],
  ['foot_l', 'Left foot'],
  ['foot_r', 'Right foot'],
];

/** One number on a layer, set on both sides where the layer has sides: [key, label, layer, path inside a side or
 * the layer, default, min, max]. */
const LAYER_FIELDS: [string, string, string, string[], number, number, number][] = [
  ['breast_projection', 'Breast projection mm', 'breasts', ['projection_mm'], 0, -40, 60],
  ['breast_lift', 'Breast lift mm', 'breasts', ['lift_mm'], 0, -40, 40],
  ['glute_projection', 'Glute projection mm', 'glutes', ['projection_mm'], 0, -40, 60],
  ['glute_lift', 'Glute lift mm', 'glutes', ['lift_mm'], 0, -40, 40],
  ['upper_arm_width', 'Upper arm width %', 'arm_section', ['upper_arm', 'width_pct'], 100, 70, 140],
  ['forearm_width', 'Forearm width %', 'arm_section', ['forearm', 'width_pct'], 100, 70, 140],
  ['shin_crest', 'Shin crest mm', 'shin_relief', ['crest_mm'], 0, -10, 10],
  ['calf', 'Calf mm', 'shin_relief', ['calf_mm'], 0, -20, 30],
  ['spine_groove', 'Spine groove mm', 'back_surface', ['spine_groove_mm'], 0, -10, 15],
  ['scapula', 'Shoulder blades mm', 'back_surface', ['scapula_mm'], 0, -10, 15],
  ['lumbar', 'Lumbar hollow mm', 'back_surface', ['lumbar_mm'], 0, -15, 20],
  ['arch', 'Foot arch mm', 'foot_profile', ['arch_mm'], 0, -10, 15],
];
const SIDED = new Set(['breasts', 'glutes', 'arm_section', 'shin_relief', 'foot_profile']);

const REGIONS: [string, string][] = [
  ['all', 'Whole body'],
  ['head', 'Head'],
  ['torso', 'Torso'],
  ['arms', 'Arms'],
  ['legs', 'Legs'],
];

type Json = Record<string, any>;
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
  objects(): ObjectSummary[];
}

const SVG = 'http://www.w3.org/2000/svg';
/** The radial pad's corners in its 160 by 140 box: the character, donor A, donor B. */
const CORNERS: [number, number][] = [[80, 12], [12, 128], [148, 128]];

function barycentric(x: number, y: number): [number, number, number] {
  const [[ax, ay], [bx, by], [cx, cy]] = CORNERS;
  const d = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy);
  let a = ((by - cy) * (x - cx) + (cx - bx) * (y - cy)) / d;
  let b = ((cy - ay) * (x - cx) + (ax - cx) * (y - cy)) / d;
  a = Math.max(0, a);
  b = Math.max(0, b);
  let c = Math.max(0, 1 - a - b);
  const s = a + b + c;
  return [a / s, b / s, c / s];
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

  private host: CharacterHost = { run: async () => undefined, note: () => undefined, active: () => undefined, projector: () => () => null, save: () => undefined, objects: () => [] };
  private readonly segment: HTMLSelectElement;
  private readonly segmentScale: HTMLInputElement[] = [];
  private readonly layerInputs = new Map<string, HTMLInputElement>();
  private readonly keepHeight: HTMLInputElement;
  private readonly region: HTMLSelectElement;
  private readonly donorPick: HTMLSelectElement[] = [];
  private readonly padDot: SVGCircleElement;
  private readonly needCharacterInputs: (HTMLInputElement | HTMLSelectElement)[] = [];
  private layers: Json = {};
  /** Pad weights per region for the character, donor A and donor B. */
  private pad: Record<string, [number, number, number]> = {};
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

    this.nodes.push(el('div', 'char-group', 'Body layers'));
    this.segment = el('select');
    this.segment.setAttribute('aria-label', 'Segment');
    for (const [value, text] of SEGMENTS) {
      const option = el('option', '', text);
      option.value = value;
      this.segment.append(option);
    }
    this.segment.addEventListener('change', () => this.paintLayers());
    this.nodes.push(this.row('Segment', this.segment));
    for (const [key, label] of [['length_pct', 'Length %'], ['width_pct', 'Width %'], ['depth_pct', 'Depth %']]) {
      const n = this.number(label, '100', '50', '160', '1');
      n.addEventListener('change', () => {
        const seg = this.segment.value;
        const segments = { ...(this.layers.proportions?.segments ?? {}) };
        segments[seg] = { ...(segments[seg] ?? {}), [key]: Number(n.value) };
        void this.sendLayers({ proportions: { ...(this.layers.proportions ?? {}), segments } });
      });
      this.segmentScale.push(n);
      this.nodes.push(this.row(label, n));
    }
    for (const [key, label, layer, path, def, min, max] of LAYER_FIELDS) {
      const n = this.number(label, String(def), String(min), String(max), '0.5');
      n.addEventListener('change', () => {
        const value = Number(n.value);
        if (!Number.isFinite(value)) return;
        const set = (into: Json): Json => {
          const out = { ...into };
          if (path.length === 2) out[path[0]] = { ...(out[path[0]] ?? {}), [path[1]]: value };
          else out[path[0]] = value;
          return out;
        };
        const own: Json = this.layers[layer] ?? {};
        void this.sendLayers({ [layer]: SIDED.has(layer) ? { left: set(own.left ?? {}), right: set(own.right ?? {}) } : set(own) });
      });
      this.layerInputs.set(key, n);
      this.nodes.push(this.row(label, n));
    }
    this.keepHeight = el('input');
    this.keepHeight.type = 'checkbox';
    this.keepHeight.setAttribute('aria-label', 'Keep height');
    this.keepHeight.addEventListener('change', () => void this.sendLayers({ keep_height: this.keepHeight.checked }));
    this.needCharacterInputs.push(this.keepHeight);
    this.nodes.push(this.row('Keep height', this.keepHeight));
    const layerGrid = el('div', 'add-grid two');
    const resetLayers = this.button(el('button', 'btn', 'Reset Layers'), () => void this.onCharacter((id) => this.host.run('edit_body_layers', { id, reset: true })));
    this.needCharacter.push(resetLayers);
    layerGrid.append(resetLayers);
    this.nodes.push(layerGrid);

    this.nodes.push(el('div', 'char-group', 'Body blend'));
    this.region = el('select');
    this.region.setAttribute('aria-label', 'Region');
    for (const [value, text] of REGIONS) {
      const option = el('option', '', text);
      option.value = value;
      this.region.append(option);
    }
    this.region.addEventListener('change', () => this.paintPad());
    this.nodes.push(this.row('Region', this.region));
    for (const label of ['Donor A', 'Donor B']) {
      const pick = el('select');
      pick.setAttribute('aria-label', label);
      pick.append(Object.assign(el('option', '', 'None'), { value: '' }));
      this.donorPick.push(pick);
      this.needCharacterInputs.push(pick);
      this.nodes.push(this.row(label, pick));
    }
    const padBox = el('div', 'char-pad');
    const svg = document.createElementNS(SVG, 'svg');
    svg.setAttribute('viewBox', '0 0 160 140');
    svg.setAttribute('aria-label', 'Body blend');
    const tri = document.createElementNS(SVG, 'path');
    tri.setAttribute('class', 'char-pad-area');
    tri.setAttribute('d', `M${CORNERS.map((c) => c.join(',')).join('L')}Z`);
    this.padDot = document.createElementNS(SVG, 'circle');
    this.padDot.setAttribute('class', 'char-pad-dot');
    this.padDot.setAttribute('r', '6');
    svg.append(tri, this.padDot);
    const labels = el('div', 'char-pad-labels');
    labels.append(el('span', 'top', 'This body'), el('span', 'left', 'Donor A'), el('span', 'right', 'Donor B'));
    padBox.append(svg, labels);
    let dragging = false;
    const place = (e: PointerEvent): [number, number, number] => {
      const r = svg.getBoundingClientRect();
      const w = barycentric(((e.clientX - r.left) / r.width) * 160, ((e.clientY - r.top) / r.height) * 140);
      this.putDot(w);
      return w;
    };
    svg.addEventListener('pointerdown', (e) => {
      if (!this.host.active()?.character || this.donorPick.every((p) => p.value === '')) return;
      dragging = true;
      svg.setPointerCapture(e.pointerId);
      place(e);
    });
    svg.addEventListener('pointermove', (e) => {
      if (dragging) place(e);
    });
    svg.addEventListener('pointerup', (e) => {
      if (!dragging) return;
      dragging = false;
      const w = place(e);
      for (const r of this.region.value === 'all' ? ['head', 'torso', 'arms', 'legs'] : [this.region.value]) this.pad[r] = w;
      void this.sendBlend();
    });
    this.nodes.push(padBox);
    const blendGrid = el('div', 'add-grid two');
    const clearBlend = this.button(el('button', 'btn', 'Clear Blend'), () => void this.onCharacter((id) => this.host.run('blend_bodies', { id, clear: true })));
    this.needCharacter.push(clearBlend);
    blendGrid.append(clearBlend);
    this.nodes.push(blendGrid);
  }

  private row(label: string, control: HTMLInputElement | HTMLSelectElement): HTMLLabelElement {
    const row = el('label', 'field');
    row.append(el('span', '', label), control);
    return row;
  }

  private number(label: string, value: string, min: string, max: string, step: string): HTMLInputElement {
    const n = el('input');
    Object.assign(n, { type: 'number', value, min, max, step, disabled: true });
    n.setAttribute('aria-label', label);
    this.needCharacterInputs.push(n);
    return n;
  }

  private async sendLayers(layers: Json): Promise<void> {
    await this.onCharacter((id) => this.host.run('edit_body_layers', { id, layers }));
  }

  private async sendBlend(): Promise<void> {
    const regions = ['head', 'torso', 'arms', 'legs'];
    const weight = (k: number): Json => Object.fromEntries(regions.map((r) => [r, (this.pad[r] ?? [1, 0, 0])[k]]));
    const donors = this.donorPick.map((p, k) => ({ id: Number(p.value), weight: weight(k + 1) })).filter((d) => d.id > 0);
    if (!donors.length) return;
    await this.onCharacter((id) => this.host.run('blend_bodies', { id, donors, self: weight(0) }));
  }

  private putDot(w: [number, number, number]): void {
    const x = CORNERS.reduce((s, c, k) => s + c[0] * w[k], 0);
    const y = CORNERS.reduce((s, c, k) => s + c[1] * w[k], 0);
    setAttr(this.padDot, 'cx', x.toFixed(1));
    setAttr(this.padDot, 'cy', y.toFixed(1));
  }

  private paintPad(): void {
    const r = this.region.value === 'all' ? 'torso' : this.region.value;
    this.putDot(this.pad[r] ?? [1, 0, 0]);
  }

  /** Writes the active character's layers into the inputs; a field the person is typing in keeps its text. */
  private paintLayers(): void {
    const put = (n: HTMLInputElement, v: unknown, def: number): void => {
      const text = String(typeof v === 'number' ? v : def);
      if (n.value !== text && document.activeElement !== n) n.value = text;
    };
    const seg: Json = this.layers.proportions?.segments?.[this.segment.value] ?? {};
    ['length_pct', 'width_pct', 'depth_pct'].forEach((k, i) => put(this.segmentScale[i], seg[k], 100));
    for (const [key, , layer, path, def] of LAYER_FIELDS) {
      const own: Json = (SIDED.has(layer) ? this.layers[layer]?.left : this.layers[layer]) ?? {};
      put(this.layerInputs.get(key)!, path.length === 2 ? own[path[0]]?.[path[1]] : own[path[0]], def);
    }
    this.keepHeight.checked = !!this.layers.keep_height;
  }

  /** The donor lists: the other Characters on the active one's base, rewritten only when they change. */
  private paintDonors(o: ObjectSummary | undefined): void {
    const others = o?.character ? this.host.objects().filter((x) => x.id !== o.id && x.character?.base === o.character?.base) : [];
    const key = others.map((x) => `${x.id}:${x.name}`).join('\n');
    for (const pick of this.donorPick) {
      if (pick.dataset.key === key) continue;
      const keep = pick.value;
      pick.replaceChildren(Object.assign(el('option', '', 'None'), { value: '' }), ...others.map((x) => Object.assign(el('option', '', x.name), { value: String(x.id) })));
      pick.value = others.some((x) => String(x.id) === keep) ? keep : '';
      pick.dataset.key = key;
    }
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
    this.paintDonors(o);
    const key = on && o ? `${o.id}:${o.revision}` : '';
    if (key !== this.shownFor) {
      this.shownFor = key;
      let values: Record<string, number> = {};
      this.layers = {};
      this.pad = {};
      if (on && o) {
        const reply = await dispatch<{ sliders: Record<string, number> | null; layers: Json | null; blend: { self: Json; donors: { weights: Json }[] } | null }>('get_character', { id: o.id });
        if (this.shownFor !== key) return;
        values = (reply.ok && reply.result.sliders) || {};
        this.layers = (reply.ok && reply.result.layers) || {};
        const blend = reply.ok ? reply.result.blend : null;
        if (blend) {
          for (const r of ['head', 'torso', 'arms', 'legs']) {
            const w: [number, number, number] = [blend.self[r] ?? 0, blend.donors[0]?.weights[r] ?? 0, blend.donors[1]?.weights[r] ?? 0];
            const s = w[0] + w[1] + w[2] || 1;
            this.pad[r] = [w[0] / s, w[1] / s, w[2] / s];
          }
        }
      }
      this.paintLayers();
      this.paintPad();
      for (const n of this.needCharacterInputs) n.disabled = !on;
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
