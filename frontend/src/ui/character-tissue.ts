import { el, setText } from './dom';
import { dispatch, type ObjectSummary } from '../engine/service';
import { onLanguage, t } from './i18n';

/** Buttons: [key, label]. */
const BUTTONS: [string, string][] = [
  ['photo', 'Fit Photo'],
  ['vision', 'Download Face Models'],
  ['anatomy', 'Download Skull'],
  ['tissue', 'Settle Tissue'],
  ['toon', 'Add Stylised Head'],
];

/** The face muscles by id (without the side), with their anatomical names. */
const MUSCLES: [string, string][] = [
  ['buccinator', 'Buccinator'],
  ['corrugator', 'Corrugator supercilii'],
  ['depressor_anguli_oris', 'Depressor anguli oris'],
  ['depressor_labii_inferioris', 'Depressor labii inferioris'],
  ['frontalis_lateral', 'Frontalis, pars lateralis'],
  ['frontalis_medial', 'Frontalis, pars medialis'],
  ['levator_labii_alaeque_nasi', 'Levator labii superioris alaeque nasi'],
  ['levator_labii', 'Levator labii superioris'],
  ['mentalis', 'Mentalis'],
  ['orbicularis_oculi_upper', 'Orbicularis oculi, pars superior'],
  ['orbicularis_oris_lower', 'Orbicularis oris, pars inferior'],
  ['orbicularis_oris_upper', 'Orbicularis oris, pars superior'],
  ['procerus', 'Procerus'],
  ['risorius', 'Risorius'],
  ['zygomaticus_major', 'Zygomaticus major'],
];

const SIDES: [string, string][] = [
  ['l', 'Left'],
  ['r', 'Right'],
];

/** A muscle's name for the list: its anatomical name and side, or its id when the pack has one we do not know. */
function muscleName(id: string): string {
  const side = SIDES.find(([s]) => id.endsWith(`_${s}`));
  const base = side ? id.slice(0, -2) : id;
  const name = MUSCLES.find(([k]) => k === base)?.[1];
  if (!name) return id;
  return side ? `${t(name)} (${t(side[1])})` : t(name);
}

const LABELS: [string, string][] = [
  ['muscle', 'Face muscle'],
  ['amount', 'Muscle amount'],
];

export interface TissueHost {
  run(name: string, args: Record<string, unknown>): Promise<void>;
  refresh(): Promise<void>;
  frame(): void;
  note(text: string): void;
  active(): ObjectSummary | undefined;
}

interface PhotoFit {
  photo: { faces: number; markers: number; error_before_px: number; error_after_px: number; calibration?: { state: string; reason?: string } };
}

/** The Photo and tissue rows of the Character section: fit the face to a photo, contract face muscles, settle the
 * body's soft tissue, and add a stylised head; with the two data packs these need fetched on request. */
export class TissuePanel {
  readonly nodes: HTMLElement[] = [];
  private host: TissueHost = { run: async () => undefined, refresh: async () => undefined, frame: () => undefined, note: () => undefined, active: () => undefined };
  private readonly buttons = new Map<string, HTMLButtonElement>();
  private readonly muscle: HTMLSelectElement;
  private readonly amount: HTMLInputElement;
  private readonly amountValue: HTMLSpanElement;
  private readonly file: HTMLInputElement;
  private readonly status: HTMLParagraphElement;
  private packs: Record<string, boolean | null> = { vision: null, anatomy: null };
  private musclesFor = '';
  private activations: Record<string, number> = {};
  private busy = false;

  attach(host: TissueHost): void {
    this.host = host;
  }

  constructor() {
    this.nodes.push(el('div', 'char-group', 'Photo and tissue'));
    const grid = el('div', 'add-grid two');
    for (const [key, label] of BUTTONS) {
      const b = el('button', 'btn', label);
      b.type = 'button';
      b.disabled = key !== 'toon';
      b.addEventListener('click', () => void this.press(key));
      this.buttons.set(key, b);
      grid.append(b);
    }
    this.nodes.push(grid);
    this.file = el('input');
    Object.assign(this.file, { type: 'file', accept: 'image/png', hidden: true });
    this.file.addEventListener('change', () => void this.fitPhoto());
    this.nodes.push(this.file);
    this.muscle = el('select');
    this.muscle.setAttribute('aria-label', LABELS[0][1]);
    this.muscle.disabled = true;
    this.muscle.addEventListener('change', () => this.paintAmount());
    const row = el('label', 'field');
    row.append(el('span', '', LABELS[0][1]), this.muscle);
    this.nodes.push(row);
    const amountRow = el('label', 'field char-slider');
    this.amount = el('input');
    Object.assign(this.amount, { type: 'range', min: '0', max: '100', step: '1', value: '0', disabled: true });
    this.amount.setAttribute('aria-label', LABELS[1][1]);
    this.amountValue = el('span', 'char-value', '0');
    this.amount.addEventListener('input', () => setText(this.amountValue, this.amount.value));
    this.amount.addEventListener('change', () => this.send('set_face_muscles', { activations: { [this.muscle.value]: Number(this.amount.value) / 100 } }));
    amountRow.append(el('span', '', LABELS[1][1]), this.amount, this.amountValue);
    this.nodes.push(amountRow);
    this.muscleRows.push(row, amountRow);
    this.status = el('p', 'panel-note calm char-status', '');
    this.nodes.push(this.status);
    // The muscle names are composed in the language shown, so a new language lists them again.
    onLanguage(() => {
      this.musclesFor = '';
      this.muscle.dataset.key = '';
      const o = this.host.active();
      void this.sync(o, !!o?.character);
    });
  }

  private send(command: string, args: Record<string, unknown>): void {
    const o = this.host.active();
    if (!o?.character || this.busy) return;
    this.busy = true;
    void this.host.run(command, { id: o.id, ...args }).finally(() => {
      this.busy = false;
    });
  }

  private async press(key: string): Promise<void> {
    if (key === 'toon') {
      const before = this.host.active()?.id;
      await this.host.run('add_stylised_head', {});
      if (this.host.active()?.id !== before) this.host.frame();
      return;
    }
    if (key === 'photo') return this.file.click();
    if (key === 'tissue') return this.send('settle_body_tissue', {});
    setText(this.status, t('Downloading...'));
    const reply = await dispatch<{ installed: boolean }>('character_pack', { library: key, action: 'download' });
    this.packs[key] = reply.ok && reply.result.installed;
    if (!reply.ok) this.host.note(reply.error.message);
    setText(this.status, '');
    this.musclesFor = '';
    await this.sync(this.host.active(), !!this.host.active()?.character);
  }

  private async fitPhoto(): Promise<void> {
    const f = this.file.files?.[0];
    this.file.value = '';
    if (!f) return;
    const bytes = new Uint8Array(await f.arrayBuffer());
    let bin = '';
    for (let i = 0; i < bytes.length; i += 0x8000) bin += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
    const o = this.host.active();
    if (!o?.character || this.busy) return;
    this.busy = true;
    setText(this.status, t('Fitting the face to the photo...'));
    try {
      // The result is told here: how well the face fitted, or why it could not be.
      const reply = await dispatch<PhotoFit>('fit_photo', { id: o.id, png_base64: btoa(bin) });
      if (reply.ok) {
        const p = reply.result.photo;
        const fitted = t('A starting point from the photo, not a likeness: {markers} markers, off by {before} px before and {after} px after').replace('{markers}', String(p.markers)).replace('{before}', p.error_before_px.toFixed(1)).replace('{after}', p.error_after_px.toFixed(1));
        const refused = p.calibration?.state === 'refused' ? ` ${t('The landmark calibration was not used')} (${p.calibration.reason ?? ''})` : '';
        setText(this.status, fitted + refused);
      } else if (reply.error.code === 'no_face_found') {
        setText(this.status, t('No face was found in the photo; use a clear front view of a neutral face'));
      } else {
        setText(this.status, `${t('The photo could not be fitted')} (${reply.error.message})`);
      }
      await this.host.refresh();
    } finally {
      this.busy = false;
    }
  }

  /** Leaves out what the character's base cannot do: a photo fit needs a face of the sliders' bodies or GNM's, tissue
   * and muscles a slider body. */
  offer(photo: boolean, sliders: boolean): void {
    for (const key of ['photo', 'vision']) this.buttons.get(key)!.classList.toggle('char-off', !photo);
    for (const key of ['tissue', 'anatomy']) this.buttons.get(key)!.classList.toggle('char-off', !sliders);
    for (const n of this.muscleRows) n.classList.toggle('char-off', !sliders);
    this.muscular = sliders;
  }

  private readonly muscleRows: HTMLElement[] = [];
  private muscular = true;

  private paintAmount(): void {
    const v = String(Math.round((this.activations[this.muscle.value] ?? 0) * 100));
    if (this.amount.value !== v && document.activeElement !== this.amount) this.amount.value = v;
    setText(this.amountValue, this.amount.value);
  }

  async sync(o: ObjectSummary | undefined, on: boolean): Promise<void> {
    for (const lib of ['vision', 'anatomy']) {
      if (this.packs[lib] === null) {
        const reply = await dispatch<{ installed: boolean }>('character_pack', { library: lib, action: 'status' });
        this.packs[lib] = reply.ok && reply.result.installed;
      }
    }
    this.buttons.get('vision')!.disabled = this.packs.vision !== false;
    this.buttons.get('anatomy')!.disabled = this.packs.anatomy !== false;
    this.buttons.get('photo')!.disabled = !on || !this.packs.vision;
    this.buttons.get('tissue')!.disabled = !on;
    const key = on && o && this.packs.anatomy && this.muscular ? `${o.id}:${o.revision}` : '';
    if (key !== this.musclesFor) {
      this.musclesFor = key;
      let names: string[] = [];
      this.activations = {};
      if (key && o) {
        const reply = await dispatch<{ muscles: string[]; activations: Record<string, number> }>('list_face_muscles', { id: o.id });
        if (this.musclesFor !== key) return;
        if (reply.ok) {
          names = reply.result.muscles;
          this.activations = reply.result.activations ?? {};
        }
      }
      const list = names.join('\n');
      if (this.muscle.dataset.key !== list) {
        const keep = this.muscle.value;
        this.muscle.replaceChildren(...names.map((n) => Object.assign(el('option', '', muscleName(n)), { value: n })));
        if (names.includes(keep)) this.muscle.value = keep;
        this.muscle.dataset.key = list;
      }
      this.muscle.disabled = this.amount.disabled = !names.length;
      this.paintAmount();
    }
  }
}
