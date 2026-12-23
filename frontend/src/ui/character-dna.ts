import { el, setText } from './dom';
import { Dialog } from './dialog';
import { dispatch, type ObjectSummary } from '../engine/service';
import { t } from './i18n';

/** The warning shown before each import and each export, as the engine checks it: [operation, English]. */
const WARNINGS: [string, string][] = [
  ['import', 'You are importing files made with Epic Games\' MetaHuman. Their use is governed by Epic\'s licence, not ours. You are responsible for having the right to use them, and for anything you make or share with them. Nothing from these files is included in or sent by this app.'],
  ['export', 'You are exporting with templates made with Epic Games\' MetaHuman. Their use is governed by Epic\'s licence, not ours. You are responsible for having the right to use them, and for anything you make or share with them. Nothing from these files is included in or sent by this app.'],
];

const BUTTONS: [string, string][] = [
  ['import', 'Import MetaHuman DNA'],
  ['export', 'Export MetaHuman DNA'],
];

const CHOICES: [string, string][] = [
  ['cancel', 'Cancel'],
  ['accept', 'Accept'],
];

export interface DnaHost {
  run(name: string, args: Record<string, unknown>): Promise<void>;
  refresh(): Promise<void>;
  note(text: string): void;
  active(): ObjectSummary | undefined;
  save(blob: Blob, name: string): void;
}

/** The warning pop-out: the translated text, accepted or not, every time. */
class WarningDialog extends Dialog {
  private readonly text = el('p', 'fs-note');
  private done: ((ok: boolean) => void) | null = null;

  constructor() {
    super('', 480);
    this.body.append(this.text);
    this.button(CHOICES[0][1], 'ghost', () => this.finish(false));
    this.button(CHOICES[1][1], 'primary', () => this.finish(true));
    this.onClose = () => this.finish(false);
  }

  ask(title: string, english: string): Promise<boolean> {
    this.setTitle(title);
    setText(this.text, t(english));
    return new Promise((resolve) => {
      this.done = resolve;
      this.open();
    });
  }

  private finish(ok: boolean): void {
    const fn = this.done;
    this.done = null;
    fn?.(ok);
    this.close();
  }
}

const toBase64 = async (f: File): Promise<string> => {
  const bytes = new Uint8Array(await f.arrayBuffer());
  let bin = '';
  for (let i = 0; i < bytes.length; i += 0x8000) bin += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(bin);
};

/** The MetaHuman DNA rows of the Character section: bring a DNA file the person chose into the scene, or write the
 * active object into a DNA template they supply, each behind the warning they accept that time. */
export class DnaPanel {
  readonly nodes: HTMLElement[] = [];
  private host: DnaHost = { run: async () => undefined, refresh: async () => undefined, note: () => undefined, active: () => undefined, save: () => undefined };
  private readonly buttons = new Map<string, HTMLButtonElement>();
  private readonly mesh: HTMLInputElement;
  private readonly file: HTMLInputElement;
  private readonly status: HTMLParagraphElement;
  private dialog: WarningDialog | null = null;
  private pending: { op: string; english: string } | null = null;
  private busy = false;

  attach(host: DnaHost): void {
    this.host = host;
  }

  constructor() {
    this.nodes.push(el('div', 'char-group', 'MetaHuman DNA'));
    const grid = el('div', 'add-grid two');
    for (const [key, label] of BUTTONS) {
      const b = el('button', 'btn', label);
      b.type = 'button';
      b.disabled = key === 'export';
      b.addEventListener('click', () => void this.press(key));
      this.buttons.set(key, b);
      grid.append(b);
    }
    this.nodes.push(grid);
    const row = el('label', 'field');
    this.mesh = el('input');
    Object.assign(this.mesh, { type: 'number', min: '0', max: '999', step: '1', value: '0' });
    this.mesh.setAttribute('aria-label', 'DNA mesh');
    row.append(el('span', '', 'DNA mesh'), this.mesh);
    this.nodes.push(row);
    this.status = el('p', 'panel-note calm char-status', '');
    this.nodes.push(this.status);
    this.file = el('input');
    Object.assign(this.file, { type: 'file', accept: '.dna', hidden: true });
    this.file.addEventListener('change', () => void this.picked());
    this.nodes.push(this.file);
  }

  private async press(key: string): Promise<void> {
    if (this.busy) return;
    const english = WARNINGS.find(([op]) => op === key)?.[1] ?? '';
    const title = BUTTONS.find(([op]) => op === key)?.[1] ?? '';
    this.dialog ??= new WarningDialog();
    if (!(await this.dialog.ask(title, english))) return;
    this.pending = { op: key, english };
    this.file.click();
  }

  private async picked(): Promise<void> {
    const f = this.file.files?.[0];
    this.file.value = '';
    const job = this.pending;
    this.pending = null;
    if (!f || !job) return;
    const mesh = Math.max(0, Math.floor(Number(this.mesh.value) || 0));
    this.busy = true;
    setText(this.status, '');
    // A refusal is told here, next to the DNA rows: the translated reason, then the file's own detail.
    const refused = (lead: string, detail: string): void => setText(this.status, `${lead} (${detail})`);
    try {
      const data = await toBase64(f);
      if (job.op === 'import') {
        const reply = await dispatch<unknown>('import_dna', { dna_base64: data, accepted_warning: job.english, meshes: [mesh] });
        if (!reply.ok) refused(t('This file could not be used as a MetaHuman DNA file'), reply.error.message);
        await this.host.refresh();
        return;
      }
      const o = this.host.active();
      if (!o) return;
      const reply = await dispatch<{ dna_base64: string }>('export_dna', { id: o.id, template_base64: data, mesh, accepted_warning: job.english });
      if (!reply.ok) return refused(t('The shape could not be written into this DNA template'), reply.error.message);
      const bytes = Uint8Array.from(atob(reply.result.dna_base64), (c) => c.charCodeAt(0));
      this.host.save(new Blob([bytes], { type: 'application/octet-stream' }), `${o.name.replace(/[^A-Za-z0-9_-]+/g, '_') || 'head'}.dna`);
    } finally {
      this.busy = false;
    }
  }

  sync(o: ObjectSummary | undefined): void {
    this.buttons.get('export')!.disabled = !o || !!o.character;
  }
}
