/**
 * The interface theme: FORM-DARK for new users, the NodeMode setting, the Form family's themes, or dark, light or high contrast here, and
 * translucent panels (the viewport runs under the panel and rail, which turn see-through with a blur; menus, dialogs and
 * floating toolbars too). Kept in this browser and read before first paint by index.html, so nothing flashes.
 */

import { applyFamilyColours, familyBackground, familyThemeId, FAMILY_PROFILES } from './family-themes';

export const THEME_STORE = 'formsculpt.theme';
const NODEMODE_STORE = 'nodemode_ui_settings';

export const FAMILY_THEMES: ReadonlyArray<readonly [string, string]> = [
  ['form-dark', 'FORM-DARK'], ['studio', 'Studio Dark'], ['nodemode-dark', 'NodeMode Dark'], ['light', 'Light theme'], ['github-dark', 'GitHub Dark'],
  ['midnight', 'Midnight Blue'], ['forest', 'Forest'], ['ember', 'Ember'], ['violet', 'Violet Haze'], ['slate', 'Slate'], ['mono', 'Mono Ink'],
  ['sand', 'Sand (light)'], ['ocean', 'Deep Ocean'], ['rose', 'Rose Noir'], ['terminal', 'Terminal Green'], ['high-contrast', 'High Contrast'],
  ['amoled', 'AMOLED Black'], ['paper', 'Paper (light)'], ['mist', 'Mist (light)'], ['sage', 'Sage (light)'], ['blossom', 'Blossom (light)'],
  ['graphite', 'Graphite'], ['dusk', 'Dusk'], ['fjord', 'Fjord'], ['aurora', 'Aurora'], ['cocoa', 'Cocoa'],
];
export const OWN_THEMES: ReadonlyArray<readonly [string, string]> = [
  ['nodemode', 'Follow NodeMode'], ['family', 'Form family theme'], ['dark', 'Dark theme'], ['contrast', 'High contrast'],
];
export const THEME_CHOICES: ReadonlyArray<readonly [string, string]> = [...FAMILY_THEMES, ...OWN_THEMES];
export const DEFAULT_THEME = 'form-dark';
const BUILT_IN = new Set(['nodemode', 'family', 'dark', 'light', 'contrast']);
const NAMES = new Set(THEME_CHOICES.map(([id]) => id));

export type ThemeName = string;
export interface ThemePrefs {
  theme: ThemeName;
  translucent: boolean;
}

export function parseTheme(v: unknown): ThemePrefs {
  const r = v && typeof v === 'object' ? (v as Record<string, unknown>) : {};
  return { theme: typeof r.theme === 'string' && NAMES.has(r.theme) ? r.theme : DEFAULT_THEME, translucent: r.translucent === true };
}

export function accentInk(hex: string): '#000000' | '#ffffff' {
  const h = hex.trim().replace('#', '');
  const full = h.length === 3 ? h.split('').map((c) => c + c).join('') : h.slice(0, 6);
  const n = parseInt(full, 16);
  if (Number.isNaN(n)) return '#ffffff';
  const lin = (c: number): number => { const s = c / 255; return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4; };
  const lum = 0.2126 * lin((n >> 16) & 255) + 0.7152 * lin((n >> 8) & 255) + 0.0722 * lin(n & 255);
  return (lum + 0.05) / 0.05 >= 1.05 / (lum + 0.05) ? '#000000' : '#ffffff';
}

export function loadTheme(): ThemePrefs {
  try {
    return parseTheme(JSON.parse(localStorage.getItem(THEME_STORE) ?? 'null'));
  } catch {
    return parseTheme(null);
  }
}

export function saveTheme(p: ThemePrefs): void {
  try {
    localStorage.setItem(THEME_STORE, JSON.stringify(p));
  } catch {
    // storage blocked; the theme lasts for this session
  }
}

/** Whether NodeMode's own setting is a light theme. */
function nodemodeLight(): boolean {
  try {
    const s = JSON.parse(localStorage.getItem(NODEMODE_STORE) ?? 'null') as { theme?: string } | null;
    return s?.theme === 'light' || s?.theme === 'sand';
  } catch {
    return false;
  }
}

/** Applies a theme to the page: the body's theme classes and the page background behind it. */
export function applyTheme(p: ThemePrefs): void {
  const profile = p.theme === 'family' ? familyThemeId() : !BUILT_IN.has(p.theme) && FAMILY_PROFILES[p.theme] ? p.theme : null;
  const familyLight = applyFamilyColours(profile);
  const light = p.theme === 'light' || familyLight || (p.theme === 'nodemode' && nodemodeLight());
  const body = document.body;
  body.classList.toggle('theme-light', light);
  body.classList.toggle('theme-contrast', p.theme === 'contrast');
  body.classList.toggle('panels-translucent', p.translucent);
  document.documentElement.style.background = profile ? familyBackground(profile) : light ? '#ecebe6' : p.theme === 'contrast' ? '#000000' : '';
  const root = document.documentElement;
  const ink = accentInk(getComputedStyle(root).getPropertyValue('--accent-color'));
  if (root.style.getPropertyValue('--text-on-accent') !== ink) root.style.setProperty('--text-on-accent', ink);
  window.dispatchEvent(new Event(THEME_EVENT));
}

export const THEME_EVENT = 'formsculpt-theme';
