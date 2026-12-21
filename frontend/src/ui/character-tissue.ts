import { el, setText } from './dom';
import { dispatch, type ObjectSummary } from '../engine/service';
import { t } from './i18n';

/** Buttons: [key, label]. */
const BUTTONS: [string, string][] = [
  ['photo', 'Fit Photo'],
  ['vision', 'Download Face Models'],
  ['anatomy', 'Download Skull'],
  ['tissue', 'Settle Tissue'],
  ['toon', 'Add Stylised Head'],
];

const LABELS: [string, string][] = [
  ['muscle', 'Face muscle'],
  ['amount', 'Muscle amount'],
];

export interface TissueHost {
  run(name: string, args: Record<string, unknown>): Promise<void>;
  note(text: string): void;
  active(): ObjectSummary | undefined;
}

/** The Photo and tissue rows of the Character section: fit the face to a photo, contract face muscles, settle the
 * body's soft tissue, and add a stylised head; with the two data packs these need fetched on request. */
export class TissuePanel {
  readonly nodes: HTMLElement[] = [];
  private host: TissueHost = { run: async () => undefined, note: () => undefined, active: () => undefined };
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
    this.status = el('p', 'panel-note calm', '');
    this.nodes.push(this.status);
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
    if (key === 'toon') return void this.host.run('add_stylised_head', {});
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
    this.send('fit_photo', { png_base64: btoa(bin) });
  }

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
    const key = on && o && this.packs.anatomy ? `${o.id}:${o.revision}` : '';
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
        this.muscle.replaceChildren(...names.map((n) => Object.assign(el('option', '', n), { value: n })));
        if (names.includes(keep)) this.muscle.value = keep;
        this.muscle.dataset.key = list;
      }
      this.muscle.disabled = this.amount.disabled = !names.length;
      this.paintAmount();
    }
  }
}
