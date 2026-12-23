import { VERSION } from '../version';
import { comboOf, formatKeys, soloModifier, type Commands } from './commands';
import { Dialog } from './dialog';
import { fromHtml, patchList, q, setDisabled, setText } from './dom';
import { t } from './i18n';
import { thirdPartyNotices } from './notices';
import { dispatch } from '../engine/service';
import { persistShortcuts } from './prefs';

export class ShortcutsDialog extends Dialog {
  private readonly search = fromHtml<HTMLInputElement>(`<input class="fs-input" type="search" placeholder="${t('Search commands')}" aria-label="${t('Search shortcuts')}" spellcheck="false" autocomplete="off">`);
  private readonly list = fromHtml('<div class="fs-list fs-keys-list" aria-label="Keyboard shortcuts"></div>');
  private readonly note = fromHtml('<div class="fs-shortcuts-note" role="status"></div>');
  private capturing: string | null = null;
  /** The modifier pressed alone while capturing, which becomes the binding if it comes up with nothing in between. */
  private solo: string | null = null;
  private pending: { id: string; combo: string } | null = null;
  private focusId: string | null = null;

  constructor(private readonly commands: Commands) {
    super('Keyboard Shortcuts', 640);
    this.body.append(this.search, this.note, this.list);
    this.search.addEventListener('input', () => this.render());
    this.button('Reset All', 'ghost', () => {
      this.commands.resetKeys();
      this.save();
      this.say('');
      this.render();
    });
    this.button('Close', 'primary', () => this.close());
    window.addEventListener('keydown', (e) => this.capture(e), true);
    window.addEventListener('keyup', (e) => this.captureUp(e), true);
  }

  show(): void {
    this.capturing = null;
    this.pending = null;
    this.focusId = null;
    this.say('');
    this.search.value = '';
    this.render();
    this.open(this.search);
  }

  private save(): void {
    persistShortcuts(this.commands);
  }

  private say(text: string, actions: HTMLElement[] = []): void {
    const first = this.note.firstElementChild as HTMLElement | null;
    if (!text) {
      if (first) this.note.replaceChildren();
      return;
    }
    const span = first ?? fromHtml('<span></span>');
    setText(span, text);
    this.note.replaceChildren(span, ...actions);
  }

  private capture(e: KeyboardEvent): void {
    if (!this.capturing || !this.isOpen) return;
    e.preventDefault();
    e.stopPropagation();
    const combo = comboOf(e);
    if (!combo) {
      this.solo = e.repeat ? this.solo : soloModifier(e) || null;
      return;
    }
    this.solo = null;
    this.take(combo, e.key === 'Escape');
  }

  /** A modifier pressed and let go alone (Shift, Ctrl, Alt or Cmd) is the binding itself. */
  private captureUp(e: KeyboardEvent): void {
    if (!this.capturing || !this.isOpen) return;
    const name = soloModifier(e);
    if (!name || this.solo !== name) return;
    e.preventDefault();
    e.stopPropagation();
    this.solo = null;
    this.take(name, false);
  }

  private take(combo: string, escape: boolean): void {
    const id = this.capturing;
    if (!id) return;
    this.capturing = null;
    if (escape) {
      this.say('');
      this.render();
      return;
    }
    const other = this.commands.forCombo(combo);
    if (other && other.id !== id) {
      this.pending = { id, combo };
      const re = fromHtml<HTMLButtonElement>(`<button type="button" class="fs-btn fs-btn-ghost">${t('Reassign')}</button>`);
      const no = fromHtml<HTMLButtonElement>(`<button type="button" class="fs-btn fs-btn-ghost">${t('Cancel')}</button>`);
      re.addEventListener('click', () => {
        const p = this.pending;
        this.pending = null;
        if (p) {
          this.commands.setKeys(p.id, [p.combo]);
          this.save();
        }
        this.say('');
        this.render();
      });
      no.addEventListener('click', () => {
        this.pending = null;
        this.say('');
        this.render();
      });
      this.say(`${formatKeys(combo)} ${t('is used by')} ${t(this.commands.label(other))}. `, [re, no]);
      this.render();
      return;
    }
    this.commands.setKeys(id, [combo]);
    this.save();
    this.say('');
    this.render();
  }

  private render(): void {
    const needle = this.search.value.trim().toLowerCase();
    const rows = this.commands
      .all()
      .map((c) => ({ id: c.id, label: t(this.commands.label(c)).replace(/\.\.\.$/, ''), keys: (c.keys ?? []).map(formatKeys).join(', ') }))
      .filter((r) => r.label && (!needle || r.label.toLowerCase().includes(needle) || r.keys.toLowerCase().includes(needle) || r.id.includes(needle)))
      .sort((a, b) => a.label.localeCompare(b.label));
    patchList(this.list, rows, {
      key: (r) => r.id,
      create: (r) => {
        const n = fromHtml(`<div class="fs-list-row fs-keys-row"><span class="fs-list-name"></span><span class="fs-list-meta"></span><button type="button" class="fs-btn fs-btn-ghost">${t('Change')}</button><button type="button" class="fs-btn fs-btn-ghost">${t('Remove')}</button></div>`);
        n.dataset.command = r.id;
        const [change, remove] = [...n.querySelectorAll('button')] as HTMLButtonElement[];
        change.addEventListener('click', () => {
          this.capturing = r.id;
          this.focusId = r.id;
          this.pending = null;
          this.say('');
          this.render();
        });
        remove.addEventListener('click', () => {
          this.focusId = r.id;
          this.commands.setKeys(r.id, []);
          this.save();
          this.render();
        });
        this.fillRow(n, r);
        return n;
      },
      update: (n, r) => this.fillRow(n, r),
    });
    const btn = this.focusId ? (this.list.querySelector(`.fs-keys-row[data-command="${CSS.escape(this.focusId)}"] button`) as HTMLButtonElement | null) : null;
    if (btn && !btn.parentElement?.contains(document.activeElement)) btn.focus();
  }

  private fillRow(n: HTMLElement, r: { id: string; label: string; keys: string }): void {
    setText(q(n, '.fs-list-name'), r.label);
    setText(q(n, '.fs-list-meta'), this.capturing === r.id ? t('Press the new keys, or a modifier key alone (Esc cancels)') : r.keys || t('none'));
    const [change, remove] = [...n.querySelectorAll('button')] as HTMLButtonElement[];
    if (change.getAttribute('aria-label') !== `${t('Change')} ${r.label}`) {
      change.setAttribute('aria-label', `${t('Change')} ${r.label}`);
      remove.setAttribute('aria-label', `${t('Remove')} ${r.label}`);
    }
    setDisabled(remove, !r.keys);
  }
}

const CC_BY = 'https://creativecommons.org/licenses/by/4.0/';

/** Who made the characters, meshes and poses the data packs hold, shown word for word in every language. */
const CREDITS: { before: string; link?: string; after?: string }[] = [
  { before: 'Human Base Meshes by Blender Studio, CC0 1.0' },
  { before: 'Poses: Ellie Pose Library v2.0.0 by Blender Studio, © Blender Foundation, ', link: CC_BY, after: '; retargeted onto our bodies by NodeAgentc, Inc.' },
  { before: 'Ellie from Sprite Fright, © Blender Foundation / Blender Studio, ', link: CC_BY, after: '; converted to glTF and given a bodysuit by NodeAgentc, Inc.' },
  { before: 'GNM Head, © 2026 Google LLC, Apache-2.0; its tongue adapted from meshes © 2022 Salvador Medina, MIT' },
];

export class AboutDialog extends Dialog {
  constructor() {
    super('About formsculpt', 480);
    this.fillCredits();
    this.body.appendChild(fromHtml(`<div class="fs-about-title"><img src="/formsculpt-logo.png" width="28" height="28" alt="" draggable="false"><span>formsculpt ${VERSION}</span></div>`));
    this.body.appendChild(fromHtml('<p class="fs-note" translate="no">by nodemode.ai</p>'));
    this.body.appendChild(fromHtml(`<p class="fs-note">${t('3D sculpting and modeling in the NodeMode design system.')}</p>`));
    this.body.appendChild(fromHtml(`<p class="fs-note">${t('Apache License 2.0. Copyright 2026 nodemode-ai.')}</p>`));
    this.body.appendChild(this.credits);
    this.body.appendChild(thirdPartyNotices());
    this.button('Close', 'primary', () => this.close());
  }

  private readonly credits = fromHtml('<div class="fs-credits" translate="no" data-no-i18n></div>');
  private readonly anatomy = fromHtml<HTMLParagraphElement>('<p class="fs-note" hidden></p>');

  private fillCredits(): void {
    for (const c of CREDITS) {
      const p = fromHtml<HTMLParagraphElement>('<p class="fs-note"></p>');
      p.append(c.before);
      if (c.link) {
        const a = document.createElement('a');
        Object.assign(a, { href: c.link, target: '_blank', rel: 'noopener', textContent: 'CC-BY' });
        p.append(a, c.after ?? '');
      }
      this.credits.append(p);
    }
    setText(this.anatomy, 'Facial tissue: BodyParts3D, © The Database Center for Life Science licensed under CC Attribution 4.0 International');
    this.credits.append(this.anatomy);
  }

  /** Opens once the data packs on this computer are known, so a pack's credit line (BodyParts3D's, which its
   * licence asks for wherever the skull is used) is in place before the dialog shows. */
  show(): void {
    void dispatch<{ installed: boolean }>('character_pack', { library: 'anatomy', action: 'status' })
      .then((r) => {
        const on = r.ok && r.result.installed;
        this.anatomy.hidden = !on;
      })
      .catch(() => undefined)
      .finally(() => this.open());
  }
}

export class PromptDialog extends Dialog {
  private readonly field = fromHtml<HTMLInputElement>('<input class="fs-input" type="text" spellcheck="false" autocomplete="off">');
  private readonly ok: HTMLButtonElement;
  private done: ((value: string | null) => void) | null = null;

  constructor() {
    super('Name', 380);
    this.body.append(this.field);
    this.button('Cancel', 'ghost', () => this.finish(null));
    this.ok = this.button('OK', 'primary', () => this.finish(this.field.value.trim() || null));
    this.field.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') {
        e.preventDefault();
        this.finish(this.field.value.trim() || null);
      }
    });
    this.onClose = () => this.finish(null);
  }

  ask(title: string, value: string, okLabel = 'OK'): Promise<string | null> {
    this.setTitle(title);
    setText(this.ok, t(okLabel));
    this.field.value = value;
    return new Promise((resolve) => {
      this.done = resolve;
      this.open(this.field);
      this.field.select();
    });
  }

  private finish(value: string | null): void {
    const fn = this.done;
    this.done = null;
    fn?.(value);
    this.close();
  }
}

export class ChoiceDialog extends Dialog {
  private readonly lead = fromHtml<HTMLElement>('<p class="fs-note"></p>');
  private readonly pick = fromHtml<HTMLSelectElement>('<select class="fs-input" data-no-i18n></select>');
  private readonly ok: HTMLButtonElement;
  private done: ((value: string | null) => void) | null = null;

  constructor() {
    super('', 460);
    this.body.append(this.lead, this.pick);
    this.button('Cancel', 'ghost', () => this.finish(null));
    this.ok = this.button('OK', 'primary', () => this.finish(this.pick.value || null));
    this.pick.addEventListener('keydown', (e) => {
      if (e.key === 'Enter') {
        e.preventDefault();
        this.finish(this.pick.value || null);
      }
    });
    this.onClose = () => this.finish(null);
  }

  ask(title: string, lead: string, label: string, options: ReadonlyArray<readonly [string, string]>, chosen: string, okLabel: string): Promise<string | null> {
    this.setTitle(title);
    setText(this.lead, t(lead));
    this.pick.setAttribute('aria-label', t(label));
    this.pick.replaceChildren(
      ...options.map(([value, text]) => {
        const o = fromHtml<HTMLOptionElement>('<option></option>');
        o.value = value;
        o.textContent = text;
        return o;
      }),
    );
    this.pick.value = chosen;
    setText(this.ok, t(okLabel));
    return new Promise((resolve) => {
      this.done = resolve;
      this.open(this.pick);
    });
  }

  private finish(value: string | null): void {
    const fn = this.done;
    this.done = null;
    fn?.(value);
    this.close();
  }
}
