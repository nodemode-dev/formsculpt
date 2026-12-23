import { el, setText } from './dom';
import { dispatch, type ObjectSummary } from '../engine/service';
import { hasSliders, type PackShelf } from './character-bases';
import { Dialog } from './dialog';
import { onLanguage, t } from './i18n';

/** The library's kinds of pose, in the order shown. */
const KINDS: [string, string][] = [
  ['full', 'Whole body'],
  ['hands', 'Hands'],
  ['face', 'Face'],
  ['eyes', 'Eyes'],
  ['mouth', 'Mouth'],
  ['hair', 'Hair'],
];

const HANDS: [string, string][] = [
  ['both', 'Both hands'],
  ['left', 'Left hand'],
  ['right', 'Right hand'],
];

/** The library's pose names, listed so they are translated; the mouth shapes (Aa, Ee, Oo) stay as they are. */
export const POSE_NAMES: [string, string][] = [
  ['angry', 'Angry'],
  ['annoyed', 'Annoyed'],
  ['awkward', 'Awkward'],
  ['cheerful', 'Cheerful'],
  ['claw', 'Claw'],
  ['closed', 'Closed'],
  ['concerned', 'Concerned'],
  ['content', 'Content'],
  ['default', 'Default'],
  ['excited', 'Excited'],
  ['fist', 'Fist'],
  ['fist_2', 'Fist 2'],
  ['narrow', 'Narrow'],
  ['relaxed', 'Relaxed'],
  ['relaxed_2', 'Relaxed 2'],
  ['scared', 'Scared'],
  ['scared_2', 'Scared 2'],
  ['smile_closed', 'Smile, closed'],
  ['smile_closed_2', 'Smile, closed 2'],
  ['smile_open', 'Smile, open'],
  ['spread', 'Spread'],
  ['squeeze', 'Squeeze'],
  ['squint', 'Squint'],
  ['suspicious', 'Suspicious'],
  ['waving', 'Waving'],
  ['whistle', 'Whistle'],
];

interface Pose {
  id: string;
  name: string;
  category: string;
}

interface Taken {
  id: string;
  amount: number;
  mirrored: boolean;
  hands: string;
}

export interface PoseHost {
  run(name: string, args: Record<string, unknown>): Promise<void>;
  refresh(): Promise<void>;
  note(text: string): void;
  active(): ObjectSummary | undefined;
}

const option = (value: string, text: string): HTMLOptionElement => Object.assign(el('option', '', text), { value });

/** Asks before MHR's pose correctives go on, with the warning exactly as the engine gives it. */
class CorrectivesDialog extends Dialog {
  private readonly text = el('p', 'fs-note', '');
  private answer: ((yes: boolean) => void) | null = null;

  constructor() {
    super('Pose correctives', 440);
    this.text.setAttribute('translate', 'no');
    this.body.append(this.text);
    this.button('Cancel', 'ghost', () => this.finish(false));
    this.button('Turn On', 'primary', () => this.finish(true));
    this.onClose = () => this.finish(false);
  }

  ask(warning: string): Promise<boolean> {
    setText(this.text, warning);
    this.open();
    return new Promise((resolve) => {
      this.answer = resolve;
    });
  }

  private finish(yes: boolean): void {
    const answer = this.answer;
    this.answer = null;
    this.close();
    answer?.(yes);
  }
}

/** The Pose rows of the Character section: a library pose by kind, its amount, mirrored, on one hand or both, and
 * back to rest. Kinds a base cannot take are not offered. */
export class PosePanel {
  readonly nodes: HTMLElement[] = [];
  private host: PoseHost = { run: async () => undefined, refresh: async () => undefined, note: () => undefined, active: () => undefined };
  private shelf: PackShelf | null = null;
  private readonly kind = el('select');
  private readonly pose = el('select');
  private readonly hands = el('select');
  private readonly amount = el('input');
  private readonly amountValue = el('span', 'char-value', '100');
  private readonly mirrored = el('input');
  private readonly rest = el('button', 'btn', 'Rest Pose');
  private readonly download = el('button', 'btn', 'Download Poses');
  private readonly correctives = el('input');
  private readonly correctivesRow: HTMLLabelElement;
  private readonly status = el('p', 'panel-note calm char-status', '');
  private readonly handsRow: HTMLLabelElement;
  private readonly mirrorRow: HTMLLabelElement;
  private poses: Pose[] = [];
  private listedFor = '';
  private takenFor = '';
  private last: Taken | null = null;
  private busy = false;
  private asking: CorrectivesDialog | null = null;

  attach(host: PoseHost, shelf: PackShelf): void {
    this.host = host;
    this.shelf = shelf;
  }

  constructor() {
    this.nodes.push(el('div', 'char-group', 'Pose'));
    const row = (label: string, control: HTMLElement): HTMLLabelElement => {
      const r = el('label', 'field');
      control.setAttribute('aria-label', label);
      r.append(el('span', '', label), control);
      this.nodes.push(r);
      return r;
    };
    row(ROWS[0][1], this.kind);
    row(ROWS[1][1], this.pose);
    const slider = el('label', 'field char-slider');
    Object.assign(this.amount, { type: 'range', min: '0', max: '100', step: '1', value: '100', disabled: true });
    this.amount.setAttribute('aria-label', 'Pose amount');
    slider.append(el('span', '', 'Pose amount'), this.amount, this.amountValue);
    this.nodes.push(slider);
    for (const [value, text] of HANDS) this.hands.append(option(value, text));
    this.handsRow = row(ROWS[2][1], this.hands);
    Object.assign(this.mirrored, { type: 'checkbox', disabled: true });
    this.mirrorRow = row(ROWS[3][1], this.mirrored);
    const grid = el('div', 'add-grid two');
    for (const b of [this.rest, this.download]) Object.assign(b, { type: 'button', disabled: true });
    grid.append(this.rest, this.download);
    this.nodes.push(grid);
    Object.assign(this.correctives, { type: 'checkbox' });
    this.correctivesRow = row(ROWS[4][1], this.correctives);
    this.nodes.push(this.status);
    for (const s of [this.kind, this.pose, this.hands]) s.disabled = true;
    this.kind.addEventListener('change', () => this.fillPoses());
    this.pose.addEventListener('change', () => this.send());
    this.hands.addEventListener('change', () => this.send());
    this.mirrored.addEventListener('change', () => this.send());
    this.amount.addEventListener('input', () => setText(this.amountValue, this.amount.value));
    this.amount.addEventListener('change', () => this.send());
    this.rest.addEventListener('click', () => this.run('rest_pose', {}));
    this.download.addEventListener('click', () => void this.fetch());
    this.correctives.addEventListener('change', () => void this.setCorrectives());
    onLanguage(() => {
      this.listedFor = '';
      this.takenFor = '';
    });
  }

  private run(command: string, args: Record<string, unknown>): void {
    const o = this.host.active();
    if (!o?.character || this.busy) return;
    this.busy = true;
    void this.host.run(command, { id: o.id, ...args }).finally(() => {
      this.busy = false;
    });
  }

  private send(): void {
    if (!this.pose.value) return;
    const hands = this.kind.value === 'hands';
    this.run('apply_pose', { pose: this.pose.value, amount: Number(this.amount.value) / 100, ...(hands ? { hands: this.hands.value } : { mirrored: this.mirrored.checked }) });
  }

  private async fetch(): Promise<void> {
    this.download.disabled = true;
    setText(this.status, t('Downloading the poses...'));
    const failed = await this.shelf?.change('poses', 'download');
    if (failed) this.host.note(failed);
    this.listedFor = '';
    const o = this.host.active();
    await this.sync(o, !!o?.character, null, []);
    await this.host.refresh();
  }

  private async setCorrectives(): Promise<void> {
    const on = this.correctives.checked;
    let args: Record<string, unknown> = { on };
    if (on) {
      this.correctives.checked = false;
      const now = await dispatch<{ warning: string }>('pose_correctives', {});
      if (!now.ok) return this.host.note(now.error.message);
      this.asking ??= new CorrectivesDialog();
      if (!(await this.asking.ask(now.result.warning))) return;
      args = { on, accepted_warning: now.result.warning };
    }
    const reply = await dispatch<{ on: boolean }>('pose_correctives', args);
    if (!reply.ok) return this.host.note(reply.error.message);
    this.correctives.checked = reply.result.on;
    await this.host.refresh();
  }

  private fillPoses(): void {
    const of = this.poses.filter((p) => p.category === this.kind.value);
    this.pose.replaceChildren(option('', t('None')), ...of.map((p) => option(p.id, t(p.name))));
    this.pose.value = this.last && of.some((p) => p.id === this.last?.id) ? this.last.id : '';
    this.handsRow.classList.toggle('char-off', this.kind.value !== 'hands');
    this.mirrorRow.classList.toggle('char-off', this.kind.value === 'hands');
  }

  /** Follows the active character: its base's kinds and poses, and the last pose it took. */
  async sync(o: ObjectSummary | undefined, on: boolean, last: Taken | null, kinds: string[]): Promise<void> {
    const base = o?.character?.base ?? '';
    const ready = on && (base === 'ellie' || (this.shelf?.has('poses') ?? false));
    this.correctivesRow.classList.toggle('char-off', !hasSliders(base) || base === 'mpfb2');
    this.rest.disabled = !on;
    this.download.classList.toggle('char-off', base === 'ellie' || (this.shelf?.has('poses') ?? false));
    this.download.disabled = false;
    if (kinds.length || !on) this.last = last;
    const key = ready ? base : '';
    if (key !== this.listedFor) {
      this.listedFor = key;
      this.poses = [];
      if (ready && o) {
        const reply = await dispatch<{ poses: Pose[]; categories: string[] }>('list_poses', { id: o.id });
        if (this.listedFor !== key) return;
        if (reply.ok) this.poses = reply.result.poses;
        const have = new Set(this.poses.map((p) => p.category));
        const keep = this.kind.value;
        this.kind.replaceChildren(...KINDS.filter(([k]) => have.has(k)).map(([k, text]) => option(k, t(text))));
        if (have.has(keep)) this.kind.value = keep;
      }
      this.takenFor = '';
    }
    const taken = JSON.stringify([o?.id, this.last]);
    if (taken !== this.takenFor) {
      this.takenFor = taken;
      const shown = this.poses.find((p) => p.id === this.last?.id);
      if (shown) this.kind.value = shown.category;
      const amount = String(Math.round((this.last?.amount ?? 1) * 100));
      if (document.activeElement !== this.amount) this.amount.value = amount;
      setText(this.amountValue, this.amount.value);
      this.mirrored.checked = this.last?.mirrored ?? false;
      this.hands.value = this.last?.hands || 'both';
      this.fillPoses();
    }
    for (const c of [this.kind, this.pose, this.hands, this.amount, this.mirrored]) c.disabled = !ready;
    setText(this.status, on && !ready ? t('The pose library is not on this computer yet (220 KB, downloaded once)') : '');
  }
}

const ROWS: [string, string][] = [
  ['kind', 'Pose kind'],
  ['pose', 'Library pose'],
  ['hands', 'On'],
  ['mirrored', 'Mirrored'],
  ['correctives', 'Pose correctives'],
];
