import { el, setAttr, setText } from './dom';
import { dispatch, type ObjectSummary } from '../engine/service';
import { t } from './i18n';
import { EyesPanel } from './character-eyes';
import { PartsPanel } from './character-parts';
import { LookPanel } from './character-look';
import { HairPanel } from './character-hair';
import { TissuePanel } from './character-tissue';
import { DnaPanel } from './character-dna';
import { addArgs, BaseMeshDialog, BASES, hasExpressions, hasMouth, hasSliders, packName, packsOf, PacksDialog, PackShelf, size } from './character-bases';
import { HeadPanel } from './character-head';
import { PosePanel } from './character-pose';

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

const POSES: [string, string][] = [
  ['', 'Neutral'],
  ['smile', 'Smile'],
  ['grin', 'Grin'],
  ['frown', 'Frown'],
  ['surprise', 'Surprise'],
  ['fear', 'Fear'],
  ['anger', 'Anger'],
  ['disgust', 'Disgust'],
  ['sadness', 'Sadness'],
  ['contempt', 'Contempt'],
  ['kiss', 'Kiss'],
  ['blow', 'Blow'],
  ['wide_open', 'Wide open'],
  ['squint', 'Squint'],
  ['blink', 'Blink'],
  ['wink_left', 'Wink left'],
  ['wink_right', 'Wink right'],
  ['pout', 'Pout'],
  ['sneer_left', 'Sneer left'],
];

/** frg-facesolve's jaw edits: [field, label, min, max]. */
const JAW: [string, string, number, number][] = [
  ['open_deg', 'Jaw open deg', -2, 20],
  ['forward_mm', 'Jaw forward mm', -6, 6],
  ['side_mm', 'Jaw sideways mm', -5, 5],
  ['width_mm', 'Jaw width mm', -16, 16],
  ['angle_height_mm', 'Jaw angle height mm', -10, 10],
  ['chin_forward_mm', 'Chin forward mm', -10, 10],
  ['chin_height_mm', 'Chin height mm', -10, 10],
  ['chin_width_mm', 'Chin width mm', -10, 10],
];

const RADIUS: [string, string] = ['radius_mm', 'Precision radius mm'];

interface FaceState {
  expression: Record<string, number>;
  jaw: Record<string, number>;
  fair: number;
}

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

/** What get_character gives that the section shows. */
interface CharacterState {
  sliders: Record<string, number> | null;
  layers: Json | null;
  blend: { self: Json; donors: { weights: Json }[] } | null;
  face: Partial<FaceState> | null;
  eyes: Json | null;
  parts: Json | null;
  look: Json | null;
  level: number;
  levels: number | null;
  pose: { last: Json | null } | null;
  pose_kinds: string[];
  gnm: Json | null;
  ellie: Json | null;
}

/** What a base must have for a row to show. */
type Needs = 'sliders' | 'expressions' | 'mouth' | 'levels' | 'groom';

export interface CharacterHost {
  run(name: string, args: Record<string, unknown>): Promise<void>;
  /** A command that only moves what is drawn (no undo step): the scene's meshes are redrawn, nothing else. */
  preview(name: string, args: Record<string, unknown>): Promise<void>;
  /** Frames the active object in the view, as the other Add buttons do, or a box. */
  frame(box?: { min: Point; max: Point }): void;
  /** Reads the scene and every panel again, after a command dispatched without run. */
  refresh(): Promise<void>;
  note(text: string): void;
  active(): ObjectSummary | undefined;
  projector(): (p: Point) => [number, number] | null;
  save(blob: Blob, name: string): void;
  objects(): ObjectSummary[];
  ray(clientX: number, clientY: number): { origin: Point; dir: Point } | null;
}

const sub3 = (a: Point, b: Point): Point => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const dot3 = (a: Point, b: Point): number => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];

/** Where a ray meets the plane through `at` facing `normal`. */
function onPlane(ray: { origin: Point; dir: Point }, at: Point, normal: Point): Point | null {
  const d = dot3(ray.dir, normal);
  if (Math.abs(d) < 1e-9) return null;
  const t = dot3(sub3(at, ray.origin), normal) / d;
  return [ray.origin[0] + ray.dir[0] * t, ray.origin[1] + ray.dir[1] * t, ray.origin[2] + ray.dir[2] * t];
}

const SVG = 'http://www.w3.org/2000/svg';
/** The triangle pad's corners in its 160 by 140 box: the character, donor A, donor B. */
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

/** The Character section: base, add, the base meshes and data packs, poses, the 30 sliders in their five groups, reset,
 * the FormFabric hand-off and detach. Every row exists from the start; the ones the active character's base (or, with
 * none, the base picked) does not have are left out, and values, ranges and enabled states are patched in place. */
export class CharacterPanel {
  readonly nodes: HTMLElement[] = [];
  private readonly base: HTMLSelectElement;
  private readonly status: HTMLParagraphElement;
  private readonly shelf = new PackShelf();
  private packs: PacksDialog | null = null;
  private meshes: BaseMeshDialog | null = null;
  private readonly level: HTMLSelectElement;
  private readonly needs = new Map<Needs, HTMLElement[]>();
  private readonly poses = new PosePanel();
  private readonly head = new HeadPanel();
  private state: CharacterState | null = null;
  private controlsRead = false;
  private readonly needCharacter: HTMLButtonElement[] = [];
  private readonly inputs = new Map<string, { range: HTMLInputElement; value: HTMLSpanElement; control: Control }>();
  private busy = false;
  private shownFor = '';

  private host: CharacterHost = { run: async () => undefined, preview: async () => undefined, frame: () => undefined, refresh: async () => undefined, note: () => undefined, active: () => undefined, projector: () => () => null, save: () => undefined, objects: () => [], ray: () => null };
  private readonly editFace: HTMLInputElement;
  private readonly pose: HTMLSelectElement;
  private readonly poseAmount: HTMLInputElement;
  private readonly fairRange: HTMLInputElement;
  private readonly handleRadius: HTMLInputElement;
  private readonly jawInputs = new Map<string, HTMLInputElement>();
  private face: FaceState = { expression: {}, jaw: {}, fair: 0 };
  private markers: { name: string; position: Point }[] = [];
  private markersFor = '';
  /** A marker or precision drag in progress: where it started on screen and in the scene. */
  private drag: { marker: string | null; from: [number, number]; at: Point; to: [number, number] } | null = null;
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
  private readonly eyes = new EyesPanel();
  private eyesState: Json | null = null;
  private readonly parts = new PartsPanel();
  private partsState: Json | null = null;
  private readonly look = new LookPanel();
  private lookState: Json | null = null;
  private readonly hair = new HairPanel();
  private readonly tissue = new TissuePanel();
  private readonly dna = new DnaPanel();

  /** The scene view the section acts through, given once it exists (the shell is built first). */
  attach(host: CharacterHost): void {
    this.host = host;
    this.eyes.attach(host);
    this.parts.attach(host);
    this.look.attach(host);
    this.hair.attach(host);
    this.tissue.attach(host);
    this.dna.attach(host);
    this.head.attach(host);
    this.poses.attach(host, this.shelf);
    this.shelf.onChange.push(() => this.paintStatus());
  }

  /** The rows pushed since `from` are for bases that have `what`. */
  private only(what: Needs, from: number): void {
    this.needs.set(what, [...(this.needs.get(what) ?? []), ...this.nodes.slice(from)]);
  }

  constructor(private readonly tapeLines: SVGPathElement, private readonly markerDots: SVGPathElement) {
    this.nodes.push(el('h2', 'gap', 'Character'));
    this.base = el('select');
    this.base.setAttribute('aria-label', 'Base');
    for (const [value, text] of BASES) {
      const option = el('option', '', text);
      option.value = value;
      this.base.append(option);
    }
    this.base.addEventListener('change', () => {
      this.paintStatus();
      this.paintNeeds();
    });
    const baseRow = el('label', 'field char-base');
    baseRow.append(el('span', '', 'Base'), this.base);
    this.nodes.push(baseRow);
    const grid = el('div', 'add-grid two');
    const add = this.button(el('button', 'btn', 'Add Character'), () => void this.add());
    const meshes = this.button(el('button', 'btn', 'Base Meshes...'), () => void this.openMeshes());
    const packs = this.button(el('button', 'btn', 'Character Packs...'), () => {
      this.packs ??= new PacksDialog(this.shelf);
      this.packs.show();
    });
    const reset = this.button(el('button', 'btn', 'Reset Sliders'), () => void this.onCharacter((id) => this.host.run('set_body_shape', { id, reset: true })));
    const send = this.button(el('button', 'btn', 'Send to FormFabric'), () => void this.onCharacter((id) => this.host.run('gof_send', { id, target: 'formfabric' })));
    const detach = this.button(el('button', 'btn', 'Detach Character'), () => void this.onCharacter((id) => this.host.run('detach_character', { id })));
    this.needCharacter.push(reset, send, detach);
    grid.append(add, meshes, packs, send, detach, reset);
    this.needs.set('sliders', [reset]);
    this.nodes.push(grid);
    this.status = el('p', 'panel-note calm char-hint char-base-status', '');
    this.nodes.push(this.status);
    this.level = el('select');
    this.level.setAttribute('aria-label', 'Detail level');
    this.level.addEventListener('change', () => void this.onCharacter((id) => this.host.run('set_character_level', { id, level: Number(this.level.value) })));
    let from = this.nodes.length;
    this.nodes.push(this.row('Detail level', this.level));
    this.only('levels', from);
    this.nodes.push(...this.head.nodes, ...this.poses.nodes);
    from = this.nodes.length;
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
    this.only('sliders', from);

    from = this.nodes.length;
    this.nodes.push(el('div', 'char-group', 'Face'));
    this.only('expressions', from);
    from = this.nodes.length;
    this.editFace = el('input');
    this.editFace.type = 'checkbox';
    this.editFace.setAttribute('aria-label', 'Edit face');
    this.editFace.addEventListener('change', () => {
      this.markersFor = '';
      void this.sync();
    });
    this.needCharacterInputs.push(this.editFace);
    this.nodes.push(this.row('Edit face', this.editFace));
    this.nodes.push(el('p', 'panel-note calm char-hint', 'Drag a marker to sculpt the face; Shift moves it in depth; Ctrl-drag on the head adds a precision handle'));
    const [, radiusLabel] = RADIUS;
    this.handleRadius = this.number(radiusLabel, '22', '4', '90', '1');
    this.nodes.push(this.row(radiusLabel, this.handleRadius));
    this.only('sliders', from);
    from = this.nodes.length;
    this.pose = el('select');
    this.pose.setAttribute('aria-label', 'Expression');
    for (const [value, text] of POSES) {
      const option = el('option', '', text);
      option.value = value;
      this.pose.append(option);
    }
    this.needCharacterInputs.push(this.pose);
    this.nodes.push(this.row('Expression', this.pose));
    const amountRow = el('label', 'field char-slider');
    this.poseAmount = el('input');
    Object.assign(this.poseAmount, { type: 'range', min: '0', max: '100', step: '1', value: '100', disabled: true });
    this.poseAmount.setAttribute('aria-label', 'Expression amount');
    const amountValue = el('span', 'char-value', '100');
    this.poseAmount.addEventListener('input', () => setText(amountValue, this.poseAmount.value));
    const sendPose = (): void => {
      const pose = this.pose.value;
      void this.onCharacter((id) => this.host.run('set_expression', pose ? { id, pose, amount: Number(this.poseAmount.value) / 100 } : { id, reset: true }));
    };
    this.pose.addEventListener('change', sendPose);
    this.poseAmount.addEventListener('change', sendPose);
    this.needCharacterInputs.push(this.poseAmount);
    amountRow.append(el('span', '', 'Expression amount'), this.poseAmount, amountValue);
    this.nodes.push(amountRow);
    this.only('expressions', from);
    from = this.nodes.length;
    for (const [key, label, min, max] of JAW) {
      const n = this.number(label, '0', String(min), String(max), '0.5');
      n.addEventListener('change', () => {
        const v = Number(n.value);
        if (Number.isFinite(v)) void this.onCharacter((id) => this.host.run('edit_jaw', { id, [key]: v }));
      });
      this.jawInputs.set(key, n);
      this.nodes.push(this.row(label, n));
    }
    const fairRow = el('label', 'field char-slider');
    this.fairRange = el('input');
    Object.assign(this.fairRange, { type: 'range', min: '0', max: '100', step: '1', value: '0', disabled: true });
    this.fairRange.setAttribute('aria-label', 'Face fairing');
    const fairValue = el('span', 'char-value', '0');
    this.fairRange.addEventListener('input', () => setText(fairValue, this.fairRange.value));
    this.fairRange.addEventListener('change', () => void this.onCharacter((id) => this.host.run('fair_face', { id, strength: Number(this.fairRange.value) / 100 })));
    this.needCharacterInputs.push(this.fairRange);
    fairRow.append(el('span', '', 'Face fairing'), this.fairRange, fairValue);
    this.nodes.push(fairRow);
    const faceGrid = el('div', 'add-grid two');
    const resetFace = this.button(el('button', 'btn', 'Reset Face'), () => void this.onCharacter((id) => this.host.run('reset_face', { id })));
    this.needCharacter.push(resetFace);
    faceGrid.append(resetFace);
    this.nodes.push(faceGrid);
    this.only('sliders', from);
    from = this.nodes.length;
    this.nodes.push(...this.eyes.nodes, ...this.parts.nodes, ...this.hair.nodes, ...this.look.nodes);
    this.only('groom', from);
    this.nodes.push(...this.tissue.nodes, ...this.dna.nodes);
    this.needs.set('mouth', this.parts.mouthNodes);
    for (const n of this.nodes) n.classList.add('char');
    this.paintNeeds();
  }

  /** With Edit face on: a press within 8 pixels of a marker drags it (Shift: in depth), and a Ctrl-press on the
   * head drags a new precision handle from there. True when it took the press, so no stroke starts. */
  pointerDown(e: PointerEvent): boolean {
    const o = this.host.active();
    if (!this.editFace.checked || !o?.character || this.busy) return false;
    const project = this.host.projector();
    let marker: { name: string; position: Point } | null = null;
    let near = 8;
    for (const m of this.markers) {
      const q = project(m.position);
      const d = q ? Math.hypot(q[0] - e.offsetX, q[1] - e.offsetY) : Infinity;
      if (d < near) {
        near = d;
        marker = m;
      }
    }
    if (!marker && !e.ctrlKey) return false;
    const from: [number, number] = [e.clientX, e.clientY];
    const start = (at: Point): void => {
      this.drag = { marker: marker?.name ?? null, from, at, to: from };
      const move = (ev: PointerEvent): void => {
        if (this.drag) this.drag.to = [ev.clientX, ev.clientY];
      };
      const up = (ev: PointerEvent): void => {
        window.removeEventListener('pointermove', move);
        window.removeEventListener('pointerup', up);
        void this.endDrag(ev);
      };
      window.addEventListener('pointermove', move);
      window.addEventListener('pointerup', up);
    };
    if (marker) {
      start(marker.position);
      return true;
    }
    const ray = this.host.ray(e.clientX, e.clientY);
    if (!ray) return false;
    void dispatch<{ hit: boolean; id?: number; point?: Point }>('pick', { origin: ray.origin, direction: ray.dir }).then((r) => {
      if (r.ok && r.result.hit && r.result.id === o.id && r.result.point) start(r.result.point);
    });
    return true;
  }

  private async endDrag(e: PointerEvent): Promise<void> {
    const d = this.drag;
    this.drag = null;
    const o = this.host.active();
    if (!d || !o?.character) return;
    const a = this.host.ray(d.from[0], d.from[1]);
    const b = this.host.ray(e.clientX, e.clientY);
    if (!a || !b) return;
    const p = onPlane(a, d.at, a.dir);
    const q = onPlane(b, d.at, a.dir);
    if (!p || !q) return;
    let delta = sub3(q, p);
    if (Math.hypot(...delta) < 1e-7) return;
    if (d.marker) {
      if (e.shiftKey) delta = [0, 0, Math.hypot(...delta) * (e.clientY < d.from[1] ? 1 : -1)];
      await this.onCharacter((id) => this.host.run('drag_face_marker', { id, marker: d.marker, delta, depth_only: e.shiftKey }));
    } else {
      await this.onCharacter((id) => this.host.run('face_precision', { id, action: 'add', point: d.at, offset: delta, radius_mm: Number(this.handleRadius.value) || 22 }));
    }
  }

  private async syncMarkers(o: ObjectSummary | undefined, on: boolean): Promise<void> {
    const key = on && o && this.editFace.checked ? `${o.id}:${o.revision}` : '';
    if (key === this.markersFor) return;
    this.markersFor = key;
    let marks: { name: string; position: Point }[] = [];
    let handles: Point[] = [];
    if (key && o) {
      const reply = await dispatch<{ markers: { name: string; position: Point | null }[]; handles?: { position: Point | null }[] }>('list_face_markers', { id: o.id });
      if (this.markersFor !== key) return;
      if (reply.ok) {
        marks = reply.result.markers.filter((m): m is { name: string; position: Point } => !!m.position);
        handles = (reply.result.handles ?? []).map((h) => h.position).filter((p): p is Point => !!p);
      }
    }
    this.markers = marks;
    this.handles = handles;
    this.draw();
  }

  /** The precision handles' places on the shown mesh, drawn as small squares with the markers. */
  private handles: Point[] = [];

  /** Writes the face state into the expression, jaw and fairing controls in place. */
  private paintFace(): void {
    const names = Object.keys(this.face.expression);
    const pose = names.length === 0 ? '' : this.pose.value;
    if (this.pose.value !== pose) this.pose.value = pose;
    for (const [key, n] of this.jawInputs) {
      const v = String(this.face.jaw[key] ?? 0);
      if (n.value !== v && document.activeElement !== n) n.value = v;
    }
    const fair = String(Math.round((this.face.fair ?? 0) * 100));
    if (this.fairRange.value !== fair) this.fairRange.value = fair;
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
    this.drawMarkers();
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

  /** The face markers as dots while Edit face is on, and a line from a dragged marker or handle to the pointer. */
  private drawMarkers(): void {
    if (!this.editFace.checked || !this.host.active()?.character || !this.markers.length) {
      setAttr(this.markerDots, 'visibility', 'hidden');
      return;
    }
    const project = this.host.projector();
    const dot = (q: [number, number], r: number): string => `M${(q[0] - r).toFixed(1)},${q[1].toFixed(1)}a${r},${r} 0 1,0 ${2 * r},0a${r},${r} 0 1,0 ${-2 * r},0`;
    let d = '';
    for (const m of this.markers) {
      const q = project(m.position);
      if (q) d += dot(q, 4);
    }
    for (const h of this.handles) {
      const q = project(h);
      if (q) d += `M${(q[0] - 3).toFixed(1)},${(q[1] - 3).toFixed(1)}h6v6h-6z`;
    }
    const drag = this.drag;
    const start = drag ? project(drag.at) : null;
    if (drag && start) {
      const rect = this.markerDots.ownerSVGElement?.getBoundingClientRect();
      const end: [number, number] = rect ? [drag.to[0] - rect.left, drag.to[1] - rect.top] : start;
      d += `M${start[0].toFixed(1)},${start[1].toFixed(1)}L${end[0].toFixed(1)},${end[1].toFixed(1)}` + dot(end, 3);
    }
    setAttr(this.markerDots, 'd', d);
    setAttr(this.markerDots, 'visibility', 'visible');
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
    // The tapes are drawn as they arrive, not at the view's next move.
    this.draw();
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

  /** Downloads the packs a base needs that are not here yet, one after another; false when one failed. */
  private async fetchPacks(libraries: string[]): Promise<boolean> {
    await this.shelf.read();
    for (const p of this.shelf.missing(libraries)) {
      setText(this.status, t('Downloading {pack}...').replace('{pack}', packName(p.library)));
      const failed = await this.shelf.change(p.library, 'download');
      if (failed) {
        this.host.note(failed);
        this.paintStatus();
        return false;
      }
    }
    return true;
  }

  private async add(base = this.base.value): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      if (!(await this.fetchPacks(packsOf(base)))) return;
      setText(this.status, t('Adding {name}...').replace('{name}', t(BASES.find(([k]) => k === base)?.[1] ?? base)));
      await this.addAndFrame('add_character', addArgs(base));
    } finally {
      this.busy = false;
      this.paintStatus();
    }
  }

  private async addAndFrame(command: string, args: Record<string, unknown>): Promise<void> {
    const before = this.host.active()?.id;
    await this.host.run(command, args);
    const now = this.host.active();
    if (!now || now.id === before) return;
    // A new character is met face to face; F frames all of it.
    const reply = now.character ? await dispatch<{ face_box: { min: Point; max: Point } | null }>('get_character', { id: now.id }) : null;
    this.host.frame((reply?.ok && reply.result.face_box) || undefined);
  }

  private async openMeshes(): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      if (!(await this.fetchPacks(['basemeshes']))) return;
    } finally {
      this.busy = false;
      this.paintStatus();
    }
    this.meshes ??= new BaseMeshDialog(async (e) => {
      if (e.character) {
        this.base.value = e.character;
        await this.add(e.character);
      } else await this.addAndFrame('add_base_mesh', { mesh: e.mesh, name: e.name, ...(e.shape ? { shapes: { [e.shape]: 1 } } : {}) });
    });
    const failed = await this.meshes.show();
    if (failed) this.host.note(failed);
  }

  private async readControls(): Promise<void> {
    if (this.controlsRead || !this.shelf.has('bodies')) return;
    const reply = await dispatch<{ sliders: Control[] }>('list_body_controls', {});
    if (!reply.ok) return;
    this.controlsRead = true;
    for (const c of reply.result.sliders) {
      const row = this.inputs.get(c.id);
      if (!row) continue;
      row.control = c;
      setAttr(row.range, 'min', String(c.min));
      setAttr(row.range, 'max', String(c.max));
    }
  }

  private paintStatus(): void {
    const missing = this.shelf.missing(packsOf(this.base.value));
    const text = missing.length
      ? t('Adding this character downloads {packs} once').replace('{packs}', missing.map((p) => `${packName(p.library)} (${size(p.bytes)})`).join(', '))
      : this.host.active()?.character ? '' : t('Select a Character to shape it');
    setText(this.status, text);
  }

  /** Leaves out the rows the active character's base (or the one picked, with none active) does not have. */
  private paintNeeds(): void {
    const base = this.host.active()?.character?.base ?? this.base.value;
    const has: Record<Needs, boolean> = {
      sliders: hasSliders(base),
      expressions: hasExpressions(base),
      mouth: hasMouth(base),
      levels: (this.state?.levels ?? 0) > 0,
      groom: !base.startsWith('ellie'),
    };
    const off = new Map<HTMLElement, boolean>();
    for (const [what, nodes] of this.needs) for (const n of nodes) off.set(n, (off.get(n) ?? false) || !has[what]);
    for (const [n, hidden] of off) n.classList.toggle('char-off', hidden);
    this.tissue.offer(hasSliders(base) || base === 'gnm', hasSliders(base));
  }

  /** The levels a base mesh character has, 0 its authored cage. */
  private paintLevel(): void {
    const top = this.state?.levels ?? 0;
    if (this.level.dataset.top !== String(top)) {
      this.level.dataset.top = String(top);
      this.level.replaceChildren(...Array.from({ length: top + 1 }, (_, i) => Object.assign(el('option', '', String(i)), { value: String(i) })));
    }
    const v = String(this.state?.level ?? 0);
    if (this.level.value !== v) this.level.value = v;
    this.level.disabled = !this.state;
  }

  /** Follows the active object after a refresh: the sliders take a character's values (read again only when its
   * revision moves) and are enabled; with no character they rest at their defaults, disabled. */
  async sync(): Promise<void> {
    await this.shelf.read();
    await this.readControls();
    const o = this.host.active();
    const base = o?.character?.base ?? '';
    const on = !!o?.character && o.character.fits && (!hasSliders(base) || this.shelf.has('bodies'));
    const shaped = on && hasSliders(base);
    for (const b of this.needCharacter) b.disabled = !o?.character;
    this.paintDonors(o);
    const key = on && o ? `${o.id}:${o.revision}` : '';
    if (key !== this.shownFor) {
      this.shownFor = key;
      let values: Record<string, number> = {};
      this.layers = {};
      this.pad = {};
      if (on && o) {
        const reply = await dispatch<CharacterState>('get_character', { id: o.id });
        if (this.shownFor !== key) return;
        this.state = reply.ok ? reply.result : null;
        values = (reply.ok && reply.result.sliders) || {};
        this.eyesState = reply.ok ? reply.result.eyes : null;
        this.partsState = reply.ok ? reply.result.parts : null;
        this.lookState = reply.ok ? reply.result.look : null;
        this.layers = (reply.ok && reply.result.layers) || {};
        const face = reply.ok ? reply.result.face : null;
        this.face = { expression: this.state?.gnm?.expression ?? face?.expression ?? {}, jaw: face?.jaw ?? {}, fair: face?.fair ?? 0 };
        const blend = reply.ok ? reply.result.blend : null;
        if (blend) {
          for (const r of ['head', 'torso', 'arms', 'legs']) {
            const w: [number, number, number] = [blend.self[r] ?? 0, blend.donors[0]?.weights[r] ?? 0, blend.donors[1]?.weights[r] ?? 0];
            const s = w[0] + w[1] + w[2] || 1;
            this.pad[r] = [w[0] / s, w[1] / s, w[2] / s];
          }
        }
      }
      if (!on) {
        this.face = { expression: {}, jaw: {}, fair: 0 };
        this.eyesState = null;
        this.partsState = null;
        this.lookState = null;
        this.state = null;
      }
      this.paintNeeds();
      this.paintLevel();
      this.head.sync(this.state?.gnm ?? null, this.state?.ellie ?? null);
      this.paintLayers();
      this.paintPad();
      this.paintFace();
      for (const n of this.needCharacterInputs) n.disabled = !on;
      for (const { range, value, control } of this.inputs.values()) {
        const v = String(Math.round(values[control.id] ?? control.default));
        if (range.value !== v) range.value = v;
        setText(value, v);
        range.disabled = !shaped;
      }
    }
    await this.syncMeasures(o, shaped);
    await this.syncMarkers(o, shaped);
    await this.poses.sync(o, on, (this.state?.pose?.last ?? null) as Parameters<PosePanel['sync']>[2], this.state?.pose_kinds ?? []);
    await this.eyes.sync(o, on, this.eyesState as Parameters<EyesPanel['sync']>[2]);
    await this.parts.sync(o, on, this.partsState);
    this.look.sync(o, on, this.lookState);
    this.hair.sync(on, this.partsState?.hair ?? null, this.parts.groomReady);
    await this.tissue.sync(o, on);
    this.dna.sync(o);
    this.paintStatus();
  }
}
