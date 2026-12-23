import { tourAgain } from '../dock-tour';
import { onAndroid } from './android';
import type { Commands } from './commands';
import { entryKnown, setEntry } from './desktop-entry';
import { fromHtml, q, setAttr, setHidden, setText } from './dom';
import { FAMILY_PROFILES } from './family-themes';
import { language, languages, onLanguage, setLanguage, t } from './i18n';
import { isLang } from './i18n/langs';
import type { ProvidersPane } from './providers';
import { SettingsWindow } from './settings-window';
import { DEFAULT_THEME, FAMILY_THEMES, OWN_THEMES, THEME_CHOICES, THEME_EVENT } from './theme';
import { canChooseTitlebar } from './titlebar';
import { readScale, setScale, UI_SCALE_EVENT, UI_SCALE_MAX, UI_SCALE_MIN, UI_SCALE_PRESETS } from './ui-scale';

export class PreferencesDialog {
  private readonly frame: SettingsWindow;
  private readonly themes: HTMLElement;
  private readonly themeName: HTMLElement;
  private readonly windowBody: HTMLElement;
  private readonly tourNote: HTMLElement;
  private readonly translucent: HTMLInputElement;
  private readonly layout: HTMLSelectElement;
  private readonly lang: HTMLSelectElement;
  private readonly menus: HTMLInputElement;
  private readonly launch: HTMLInputElement;
  private readonly lastClose: HTMLInputElement;
  private readonly entry: HTMLInputElement;
  private readonly scale: HTMLSelectElement;
  private readonly scaleCustom: HTMLInputElement;

  constructor(private readonly commands: Commands, private readonly providers: ProvidersPane | null) {
    this.themes = fromHtml(`<div class="fs-prefs"><div class="fs-swatches" role="group" aria-label="Theme">${FAMILY_THEMES.map(([id, label]) => `<button class="fs-swatch-theme" type="button" data-theme-id="${id}" aria-pressed="false" aria-label="${label}" title="${label}" style="background:${FAMILY_PROFILES[id][1]};border-color:${FAMILY_PROFILES[id][3]}"></button>`).join('')}</div>
<p class="fs-pw-note fs-swatch-name" role="status" data-no-i18n></p>
<h3 class="fs-pw-looks">More looks</h3>
<div class="fs-provider-line">${OWN_THEMES.map(([id, label]) => `<button class="fs-btn fs-btn-sm" type="button" data-theme-id="${id}" aria-pressed="false">${label}</button>`).join('')}</div>
<label class="fs-home-check"><input type="checkbox" data-k="translucent"><span>Translucent panels</span></label></div>`);
    this.themeName = q(this.themes, '.fs-swatch-name');
    const homeBody = fromHtml(`<div class="fs-prefs">
<label class="fs-home-check"><input type="checkbox" data-k="launch"><span>Show Home Screen at Launch</span></label>
<label class="fs-home-check"><input type="checkbox" data-k="last-close"><span>Show Home Screen When the Last Document Closes</span></label>
</div>`);
    const agentsBody = fromHtml(`<div class="fs-prefs"><div class="fs-pw-line"><span>Agent dock tour</span><button class="fs-btn" type="button">Show agent dock tour again</button></div><p class="fs-pw-note" role="status" data-no-i18n></p></div>`);
    this.tourNote = q(agentsBody, '.fs-pw-note');
    const keysBody = fromHtml(`<div class="fs-pw-line"><button class="fs-btn" type="button">Keyboard Shortcuts</button></div>`);
    const body = fromHtml(`<div class="fs-prefs">
<label class="fs-pref-row"><span>Layout</span><select class="fs-input" data-k="layout"><option value="panel">Panel layout</option><option value="tablet">Tablet Layout</option><option value="zbrush">ZUI Layout</option></select></label>
<div class="fs-pref-row"><span>Interface size</span><span class="fs-pref-scale"><select class="fs-input" data-k="scale" aria-label="Interface size">${UI_SCALE_PRESETS.map((p) => `<option value="${p}">${Math.round(p * 100)}%</option>`).join('')}<option value="custom">Custom</option></select><input class="fs-input" type="number" data-k="scale-custom" min="${UI_SCALE_MIN * 100}" max="${UI_SCALE_MAX * 100}" step="5" aria-label="Custom interface size in percent"><span>%</span></span></div>
<label class="fs-pref-row"><span>Language</span><select class="fs-input" data-k="lang" data-no-i18n></select></label>
<label class="fs-home-check" data-k="menus-row" hidden><input type="checkbox" data-k="menus"><span>Use the desktop's titlebar</span></label>
<label class="fs-home-check" data-k="entry-row" hidden><input type="checkbox" data-k="entry"><span>Add to the applications menu (AppImage)</span></label>
</div>`);
    this.windowBody = body;
    this.translucent = q(this.themes, '[data-k="translucent"]');
    this.layout = q(body, '[data-k="layout"]');
    this.lang = q(body, '[data-k="lang"]');
    this.menus = q(body, '[data-k="menus"]');
    this.launch = q(homeBody, '[data-k="launch"]');
    this.lastClose = q(homeBody, '[data-k="last-close"]');
    this.entry = q(body, '[data-k="entry"]');
    this.scale = q(body, '[data-k="scale"]');
    this.scaleCustom = q(body, '[data-k="scale-custom"]');
    for (const [code, name] of languages()) {
      const o = document.createElement('option');
      o.value = code;
      o.textContent = name;
      this.lang.appendChild(o);
    }
    this.frame = new SettingsWindow([
      { id: 'theme', title: 'Theme', glyph: 'mask', body: this.themes },
      { id: 'window', title: 'Window', glyph: 'window', body },
      { id: 'home', title: 'Home', glyph: 'home', body: homeBody },
      ...(providers && !onAndroid() ? [{ id: 'agents', title: 'Agents', glyph: 'agent', body: agentsBody }] : []),
      ...(providers ? [{ id: 'providers', title: 'Assistant', glyph: 'agentChat', body: providers.element }] : []),
      { id: 'keys', title: 'Keyboard Shortcuts', glyph: 'keyboard', body: keysBody },
    ]);
    this.frame.onOpen = () => {
      this.sync();
      setText(this.tourNote, '');
      this.providers?.load();
    };
    this.themes.addEventListener('click', (e) => {
      const id = (e.target as Element).closest<HTMLElement>('[data-theme-id]')?.dataset.themeId;
      if (id) commands.run(`view.theme_${id}`);
    });
    window.addEventListener(THEME_EVENT, () => this.syncTheme());
    this.translucent.addEventListener('change', () => this.flip('view.translucent', this.translucent));
    q(agentsBody, 'button').addEventListener('click', () => {
      if (tourAgain()) this.frame.close();
      else setText(this.tourNote, t('The tour starts the next time you open the agent dock.'));
    });
    q(keysBody, 'button').addEventListener('click', () => {
      this.frame.close();
      commands.run('app.shortcuts');
    });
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
    onLanguage(() => {
      if (this.frame.isOpen) this.sync();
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

  private syncTheme(): void {
    const theme = THEME_CHOICES.find(([n]) => this.checked(`view.theme_${n}`))?.[0] ?? DEFAULT_THEME;
    for (const b of Array.from(this.themes.querySelectorAll<HTMLElement>('[data-theme-id]'))) setAttr(b, 'aria-pressed', String(b.dataset.themeId === theme));
    setText(this.themeName, t(THEME_CHOICES.find(([n]) => n === theme)?.[1] ?? ''));
    this.translucent.checked = this.checked('view.translucent');
  }

  private sync(): void {
    this.syncTheme();
    if (this.layout.value !== this.current()) this.layout.value = this.current();
    if (this.lang.value !== language()) this.lang.value = language();
    const titlebar = canChooseTitlebar() && !!this.commands.get('view.desktop_titlebar');
    setHidden(q(this.windowBody, '[data-k="menus-row"]'), !titlebar);
    this.menus.checked = titlebar && this.checked('view.desktop_titlebar');
    this.launch.checked = this.checked('pref.home_launch');
    this.lastClose.checked = this.checked('pref.home_last_close');
    const entry = entryKnown();
    setHidden(q(this.windowBody, '[data-k="entry-row"]'), !entry?.appimage);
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

  show(section = ''): void {
    this.frame.open(section);
  }
}
