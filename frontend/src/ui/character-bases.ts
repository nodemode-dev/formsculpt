import { el, setText } from './dom';
import { dispatch } from '../engine/service';
import { Dialog } from './dialog';
import { t } from './i18n';

/** Every Character base in the order offered (the first is the default) with its English name. */
export const BASES: [string, string][] = [
  ['female', 'Female, realistic'],
  ['male', 'Male, realistic'],
  ['female_stylized', 'Female, stylized'],
  ['male_stylized', 'Male, stylized'],
  ['mhr', 'MHR'],
  ['mhr_lod0', 'MHR LOD 0'],
  ['mpfb2', 'MPFB2'],
  ['gnm', 'GNM Head'],
  ['ellie', 'Ellie'],
  ['ellie_short', 'Ellie, short hair'],
];

/** add_character's arguments for a choice in the list. */
export const addArgs = (choice: string): Record<string, unknown> => (choice === 'ellie_short' ? { base: 'ellie', hair: 'short' } : { base: choice });

/** The data packs by the name character_pack uses, with what each is. */
const PACKS: [string, string][] = [
  ['basemeshes', 'Human Base Meshes'],
  ['groom', 'Hair library'],
  ['poses', 'Pose library'],
  ['bodies', 'MHR and MPFB2 bodies'],
  ['gnm', 'GNM Head model'],
  ['ellie', 'Ellie, dressed and rigged'],
  ['anatomy', 'Skull for facial tissue'],
  ['vision', 'Face models for photos'],
];

export interface Pack {
  library: string;
  bytes: number;
  installed: boolean;
}

/** The packs a base is made from; the hair library comes with every base that grows hair. */
export function packsOf(base: string): string[] {
  if (base.startsWith('ellie')) return ['ellie'];
  if (base === 'gnm') return ['gnm', 'groom'];
  return [hasSliders(base) ? 'bodies' : 'basemeshes', 'groom'];
}

export const hasSliders = (base: string): boolean => base.startsWith('mhr') || base === 'mpfb2';
export const hasExpressions = (base: string): boolean => base.startsWith('mhr') || base === 'gnm';
export const hasMouth = (base: string): boolean => hasSliders(base) || base === 'gnm';

export const packName = (library: string): string => t(PACKS.find(([k]) => k === library)?.[1] ?? library);

export const size = (bytes: number): string => (bytes < 1e6 ? `${Math.round(bytes / 1024)} KB` : `${Math.round(bytes / 1e6)} MB`);

/** What is on this computer, read once and kept in step by the panel's own downloads and removals. */
export class PackShelf {
  private packs: Pack[] | null = null;
  onChange: (() => void)[] = [];

  async read(): Promise<Pack[]> {
    if (!this.packs) {
      const reply = await dispatch<{ packs: Pack[] }>('character_pack', { action: 'list' });
      this.packs = reply.ok ? reply.result.packs : [];
    }
    return this.packs;
  }

  has(library: string): boolean {
    return this.packs?.find((p) => p.library === library)?.installed ?? false;
  }

  missing(libraries: string[]): Pack[] {
    return (this.packs ?? []).filter((p) => libraries.includes(p.library) && !p.installed);
  }

  /** Downloads or removes one pack; the error's text when it failed. */
  async change(library: string, action: 'download' | 'remove'): Promise<string | null> {
    const reply = await dispatch<{ installed: boolean }>('character_pack', { library, action });
    const pack = this.packs?.find((p) => p.library === library);
    if (reply.ok && pack) pack.installed = reply.result.installed;
    this.onChange.forEach((f) => f());
    return reply.ok ? null : reply.error.message;
  }
}

/** Character Packs: each data pack with its size, downloaded only when its button is pressed, and removed again. */
export class PacksDialog extends Dialog {
  private readonly rows = new Map<string, { button: HTMLButtonElement; meta: HTMLSpanElement }>();
  private readonly status = el('p', 'fs-note', '');

  constructor(private readonly shelf: PackShelf) {
    super('Character Packs', 480);
    this.body.append(el('p', 'fs-note', 'Each pack is downloaded once, only when you ask, and checked before it is used. Characters already in your scene stay as they are when a pack is removed.'));
    const list = el('div', 'fs-list');
    for (const [library, label] of PACKS) {
      const row = el('div', 'char-pack');
      const button = el('button', 'btn', 'Download');
      button.type = 'button';
      button.addEventListener('click', () => void this.press(library));
      const meta = el('span', 'fs-list-meta', '');
      row.append(el('span', 'fs-list-name', label), meta, button);
      this.rows.set(library, { button, meta });
      list.append(row);
    }
    this.body.append(list, this.status);
    this.button('Close', 'primary', () => this.close());
    shelf.onChange.push(() => void this.paint());
  }

  show(): void {
    setText(this.status, '');
    void this.paint().then(() => this.open());
  }

  private async paint(): Promise<void> {
    for (const p of await this.shelf.read()) {
      const row = this.rows.get(p.library);
      if (!row) continue;
      setText(row.meta, size(p.bytes));
      setText(row.button, t(p.installed ? 'Remove' : 'Download'));
    }
  }

  private async press(library: string): Promise<void> {
    const removing = this.shelf.has(library);
    for (const { button } of this.rows.values()) button.disabled = true;
    setText(this.status, removing ? t('Removing...') : t('Downloading {pack}...').replace('{pack}', packName(library)));
    const failed = await this.shelf.change(library, removing ? 'remove' : 'download');
    setText(this.status, failed ?? '');
    for (const { button } of this.rows.values()) button.disabled = false;
  }
}

interface MeshEntry {
  id: string;
  name: string;
  category: string;
  style: string;
  description: string;
  shapes: { name: string; depicts: string | null }[];
  character: string | null;
  levels: number[] | number;
  png_base64?: string;
}

/** The kinds of base mesh, in the order shown. */
const KINDS: [string, string][] = [
  ['body', 'Bodies'],
  ['head', 'Heads'],
  ['hand', 'Hands'],
  ['foot', 'Feet'],
  ['eye', 'Eyes'],
  ['jaw', 'Teeth and gums'],
  ['skull', 'Skulls'],
  ['skeleton', 'Skeletons'],
];

/** The shapes of the generic head. The child heads say so, and are heads alone: no body takes them. */
const SHAPES: [string, string][] = [
  ['male_realistic', 'Generic head, male'],
  ['female_realistic', 'Generic head, female'],
  ['kid_realistic', 'Child head, realistic'],
  ['male_toon', 'Generic head, male cartoon'],
  ['female_toon', 'Generic head, female cartoon'],
  ['kid_anime', 'Child head, anime'],
  ['animal_toon', 'Generic head, animal'],
  ['orc', 'Generic head, orc'],
  ['monkey', 'Generic head, monkey'],
];

/** Base Meshes: Blender Studio's meshes with their pictures. A body becomes a Character; anything else an ordinary
 * object to sculpt. A head with shapes offers each shape as a card of its own. */
export class BaseMeshDialog extends Dialog {
  private readonly grid = el('div', 'char-meshes');
  private readonly status = el('p', 'fs-note', '');
  private filled = false;
  private busy = false;

  constructor(private readonly pick: (entry: { character: string | null; mesh: string; shape: string | null; name: string }) => Promise<void>) {
    super('Base Meshes', 860);
    this.scrim.querySelector('.fs-dialog')?.classList.add('char-meshes-dialog');
    this.body.append(el('p', 'fs-note', 'Human Base Meshes by Blender Studio, CC0. A body is added as a Character with a rig; everything else as an object to sculpt.'), this.grid, this.status);
    this.button('Close', 'primary', () => this.close());
  }

  async show(): Promise<string | null> {
    if (!this.filled) {
      const reply = await dispatch<{ entries: MeshEntry[] }>('list_base_meshes', { thumbnails: true });
      if (!reply.ok) return reply.error.message;
      this.fill(reply.result.entries);
      this.filled = true;
    }
    setText(this.status, '');
    this.open();
    return null;
  }

  private fill(entries: MeshEntry[]): void {
    const known = new Set(KINDS.map(([k]) => k));
    const kinds: [string, string][] = [...KINDS, ...[...new Set(entries.map((e) => e.category))].filter((k) => !known.has(k)).map((k): [string, string] => [k, k[0].toUpperCase() + k.slice(1)])];
    for (const [kind, label] of kinds) {
      const of = entries.filter((e) => e.category === kind);
      if (!of.length) continue;
      this.grid.append(el('div', 'char-group char-meshes-kind', t(label)));
      for (const e of of) {
        this.card(e, e.id === 'head-stylized' ? t('Child head, stylized') : e.name, null);
        for (const s of e.shapes) {
          const name = SHAPES.find(([k]) => k === s.name)?.[1];
          this.card(e, name ? t(name) : `${e.name}, ${s.name.replace(/_/g, ' ')}`, s.name);
        }
      }
    }
  }

  private card(e: MeshEntry, name: string, shape: string | null): void {
    const b = el('button', 'char-mesh');
    b.type = 'button';
    b.title = e.description;
    const img = el('img');
    // A body that becomes a Character shows the head and shoulders it is added with; the rest their own picture.
    const src = e.character && !shape ? `/characters/${e.character}.webp` : `data:image/png;base64,${e.png_base64 ?? ''}`;
    Object.assign(img, { alt: '', draggable: false, width: 128, height: 128, src });
    b.append(img, el('span', '', name));
    b.addEventListener('click', () => void this.choose(e, name, shape));
    this.grid.append(b);
  }

  private async choose(e: MeshEntry, name: string, shape: string | null): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    setText(this.status, t('Adding {name}...').replace('{name}', name));
    try {
      await this.pick({ character: shape ? null : e.character, mesh: e.id, shape, name });
      this.close();
    } finally {
      this.busy = false;
      setText(this.status, '');
    }
  }
}
