import type { Commands } from './commands';
import { entryKnown, setEntry } from './desktop-entry';
import { Dialog } from './dialog';
import { fromHtml, q, setHidden } from './dom';
import { language, languages, onLanguage, setLanguage } from './i18n';
import { isLang } from './i18n/langs';
import { DEFAULT_THEME, THEME_CHOICES } from './theme';
import { canChooseTitlebar } from './titlebar';
import { readScale, setScale, UI_SCALE_EVENT, UI_SCALE_MAX, UI_SCALE_MIN, UI_SCALE_PRESETS } from './ui-scale';

export class PreferencesDialog extends Dialog {
  private readonly theme: HTMLSelectElement;
  private readonly layout: HTMLSelectElement;
  private readonly lang: HTMLSelectElement;
  private readonly menus: HTMLInputElement;
  private readonly launch: HTMLInputElement;
  private readonly lastClose: HTMLInputElement;
  private readonly entry: HTMLInputElement;
  private readonly scale: HTMLSelectElement;
  private readonly scaleCustom: HTMLInputElement;

  constructor(private readonly commands: Commands) {
    super('Preferences', 460);
    const body = fromHtml(`<div class="fs-prefs">
<label class="fs-pref-row"><span>Theme</span><select class="fs-input" data-k="theme"></select></label>
<label class="fs-pref-row"><span>Layout</span><select class="fs-input" data-k="layout"><option value="panel">Panel layout</option><option value="tablet">Tablet Layout</option><option value="zbrush">ZUI Layout</option></select></label>
<div class="fs-pref-row"><span>Interface size</span><span class="fs-pref-scale"><select class="fs-input" data-k="scale" aria-label="Interface size">${UI_SCALE_PRESETS.map((p) => `<option value="${p}">${Math.round(p * 100)}%</option>`).join('')}<option value="custom">Custom</option></select><input class="fs-input" type="number" data-k="scale-custom" min="${UI_SCALE_MIN * 100}" max="${UI_SCALE_MAX * 100}" step="5" aria-label="Custom interface size in percent"><span>%</span></span></div>
<label class="fs-pref-row"><span>Language</span><select class="fs-input" data-k="lang" data-no-i18n></select></label>
<label class="fs-home-check" data-k="menus-row" hidden><input type="checkbox" data-k="menus"><span>Use the desktop's titlebar</span></label>
<label class="fs-home-check"><input type="checkbox" data-k="launch"><span>Show Home Screen at Launch</span></label>
<label class="fs-home-check"><input type="checkbox" data-k="last-close"><span>Show Home Screen When the Last Document Closes</span></label>
<label class="fs-home-check" data-k="entry-row" hidden><input type="checkbox" data-k="entry"><span>Add to the applications menu (AppImage)</span></label>
</div>`);
    this.theme = q(body, '[data-k="theme"]');
    this.layout = q(body, '[data-k="layout"]');
    this.lang = q(body, '[data-k="lang"]');
    this.menus = q(body, '[data-k="menus"]');
    this.launch = q(body, '[data-k="launch"]');
    this.lastClose = q(body, '[data-k="last-close"]');
    this.entry = q(body, '[data-k="entry"]');
    this.scale = q(body, '[data-k="scale"]');
    this.scaleCustom = q(body, '[data-k="scale-custom"]');
    for (const [id, label] of THEME_CHOICES) {
      const o = document.createElement('option');
      o.value = id;
      o.textContent = label;
      this.theme.appendChild(o);
    }
    for (const [code, name] of languages()) {
      const o = document.createElement('option');
      o.value = code;
      o.textContent = name;
      this.lang.appendChild(o);
    }
    this.body.appendChild(body);
    this.theme.addEventListener('change', () => commands.run(`view.theme_${this.theme.value}`));
    this.layout.addEventListener('change', () => this.useLayout(this.layout.value));
    this.lang.addEventListener('change', () => {
      if (isLang(this.lang.value)) void setLanguage(this.lang.value);
    });
    this.menus.addEventListener('change', () => this.flip('view.desktop_titlebar', this.menus));
    this.launch.addEventListener('change', () => this.flip('pref.home_launch', this.launch));
    this.lastClose.addEventListener('change', () => this.flip('pref.home_last_close', this.lastClose));
    this.scale.addEventListener('change', () => {
      if (this.scale.value === 'custom') this.scaleCustom.focus();
      else void setScale(Number(this.scale.value));
    });
    this.scaleCustom.addEventListener('change', () => {
      const n = Number(this.scaleCustom.value);
      if (Number.isFinite(n) && n > 0) void setScale(n / 100);
    });
    document.addEventListener(UI_SCALE_EVENT, () => this.syncScale());
    this.entry.addEventListener('change', () => {
      void setEntry(this.entry.checked).then((s) => {
        if (s) this.entry.checked = s.enabled;
      });
    });
    const keys = this.button('Keyboard Shortcuts', 'ghost', () => {
      this.close();
      commands.run('app.shortcuts');
    });
    keys.classList.add('fs-btn-apart');
    this.button('Providers...', 'ghost', () => {
      this.close();
      commands.run('app.providers');
    });
    this.button('Close', 'primary', () => this.close());
    onLanguage(() => {
      if (this.isOpen) this.sync();
    });
  }

  private checked(id: string): boolean {
    return !!this.commands.get(id)?.checked?.();
  }

  private flip(id: string, box: HTMLInputElement): void {
    if (this.checked(id) !== box.checked) this.commands.run(id);
    box.checked = this.checked(id);
  }

  private current(): string {
    return this.checked('view.zbrush_layout') ? 'zbrush' : this.checked('view.tablet_layout') ? 'tablet' : 'panel';
  }

  private useLayout(want: string): void {
    if (this.current() === want) return;
    if (this.checked('view.zbrush_layout')) this.commands.run('view.zbrush_layout');
    if (want === 'zbrush') this.commands.run('view.zbrush_layout');
    else if ((want === 'tablet') !== this.checked('view.tablet_layout')) this.commands.run('view.tablet_layout');
    this.layout.value = this.current();
  }

  private sync(): void {
    const theme = THEME_CHOICES.find(([n]) => this.checked(`view.theme_${n}`))?.[0] ?? DEFAULT_THEME;
    if (this.theme.value !== theme) this.theme.value = theme;
    if (this.layout.value !== this.current()) this.layout.value = this.current();
    if (this.lang.value !== language()) this.lang.value = language();
    const titlebar = canChooseTitlebar() && !!this.commands.get('view.desktop_titlebar');
    setHidden(q(this.body, '[data-k="menus-row"]'), !titlebar);
    this.menus.checked = titlebar && this.checked('view.desktop_titlebar');
    this.launch.checked = this.checked('pref.home_launch');
    this.lastClose.checked = this.checked('pref.home_last_close');
    const entry = entryKnown();
    setHidden(q(this.body, '[data-k="entry-row"]'), !entry?.appimage);
    this.entry.checked = !!entry?.enabled;
    this.syncScale();
  }

  private syncScale(): void {
    const s = readScale();
    const value = (UI_SCALE_PRESETS as readonly number[]).includes(s) ? String(s) : 'custom';
    if (this.scale.value !== value) this.scale.value = value;
    const percent = String(Math.round(s * 100));
    if (document.activeElement !== this.scaleCustom && this.scaleCustom.value !== percent) this.scaleCustom.value = percent;
  }

  show(): void {
    this.sync();
    this.open(this.theme);
  }
}
