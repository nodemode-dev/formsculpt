import { setClass, setHidden, setTitle } from './dom';
import { icon } from './icons';
import { t } from './i18n';

export type TitlebarMode = 'own' | 'desktop' | 'mac' | 'none';

const inTauri = (): boolean => '__TAURI_INTERNALS__' in window;
const EDGES = ['North', 'South', 'East', 'West', 'NorthEast', 'NorthWest', 'SouthEast', 'SouthWest'] as const;

/** How the main window is framed, decided by the shell when it built the window (window.__FORMSCULPT_TITLEBAR__). */
export function titlebarMode(): TitlebarMode {
  if (!inTauri()) return 'none';
  if (/Mac/.test(navigator.platform)) return 'mac';
  return (window as Window & { __FORMSCULPT_TITLEBAR__?: string }).__FORMSCULPT_TITLEBAR__ === 'desktop' ? 'desktop' : 'own';
}

export const canChooseTitlebar = (): boolean => inTauri() && /Linux/.test(navigator.platform) && !/Android/.test(navigator.userAgent);

type Win = ReturnType<typeof import('@tauri-apps/api/window').getCurrentWindow>;

/** formsculpt's own window buttons on Linux and Windows: minimise, maximise or restore, close, and resize edges. */
export class CaptionButtons {
  private readonly box = document.createElement('div');
  private win: Promise<Win> | null = null;
  private mode: TitlebarMode = titlebarMode();
  private maximized = false;
  private seen = false;

  constructor() {
    this.box.className = 'fs-caption';
    this.box.setAttribute('data-no-i18n', '');
    this.box.innerHTML =
      `<button class="fs-caption-btn" type="button" data-cap="min">${icon('capMin', 16)}</button>` +
      `<button class="fs-caption-btn" type="button" data-cap="max"><span data-ic="max">${icon('capMax', 16)}</span><span data-ic="restore" hidden>${icon('capRestore', 16)}</span></button>` +
      `<button class="fs-caption-btn is-close" type="button" data-cap="close">${icon('close', 16)}</button>`;
    this.label('min', 'Minimize');
    this.label('max', 'Maximize');
    this.label('close', 'Close');
    document.body.append(this.box);
    if (this.mode === 'own' || this.mode === 'desktop') this.edges();
    this.box.addEventListener('click', (e) => {
      const b = e.target instanceof Element ? e.target.closest<HTMLElement>('[data-cap]') : null;
      if (b) void this.act(b.dataset.cap ?? '');
    });
    window.addEventListener('resize', () => { if (this.mode === 'own') void this.look(); });
    if (this.mode === 'own') void this.look();
  }

  get desktop(): boolean {
    return this.mode === 'desktop';
  }

  async useDesktopTitlebar(on: boolean): Promise<void> {
    if (!canChooseTitlebar() || (this.mode !== 'own' && this.mode !== 'desktop')) return;
    try {
      const core = await import('@tauri-apps/api/core');
      const got = await core.invoke<{ mode: TitlebarMode }>('titlebar_set', { desktop: on });
      if (got.mode === 'own' || got.mode === 'desktop') this.mode = got.mode;
    } catch {
      return;
    }
    const root = document.documentElement;
    setClass(root, 'has-desktop-titlebar', this.mode === 'desktop');
    setClass(root, 'has-caption-buttons', this.mode === 'own');
    if (this.mode === 'own') void this.look();
  }

  private label(cap: string, text: string): void {
    const b = this.box.querySelector<HTMLElement>(`[data-cap="${cap}"]`);
    if (!b) return;
    setTitle(b, t(text));
    b.setAttribute('aria-label', t(text));
  }

  private edges(): void {
    const box = document.createElement('div');
    box.className = 'fs-edges';
    box.setAttribute('aria-hidden', 'true');
    for (const edge of EDGES) {
      const grip = document.createElement('div');
      grip.className = 'fs-edge';
      grip.dataset.edge = edge;
      grip.addEventListener('mousedown', (e) => {
        if (e.button !== 0 || this.mode !== 'own' || this.maximized) return;
        e.preventDefault();
        void this.use((w) => w.startResizeDragging(edge));
      });
      box.append(grip);
    }
    document.body.append(box);
  }

  private async use<T>(run: (w: Win) => Promise<T>): Promise<T | undefined> {
    try {
      this.win ??= import('@tauri-apps/api/window').then((m) => m.getCurrentWindow());
      return await run(await this.win);
    } catch {
      return undefined;
    }
  }

  private async act(what: string): Promise<void> {
    if (what === 'min') await this.use((w) => w.minimize());
    else if (what === 'max') {
      await this.use((w) => w.toggleMaximize());
      await this.look();
    } else if (what === 'close') await this.use((w) => w.close());
  }

  private async look(): Promise<void> {
    const now = !!(await this.use((w) => w.isMaximized()));
    if (now === this.maximized && this.seen) return;
    this.seen = true;
    this.maximized = now;
    setClass(document.documentElement, 'is-maximized', now);
    const b = this.box.querySelector<HTMLElement>('[data-cap="max"]');
    const max = b?.querySelector<HTMLElement>('[data-ic="max"]');
    const restore = b?.querySelector<HTMLElement>('[data-ic="restore"]');
    if (max) setHidden(max, now);
    if (restore) setHidden(restore, !now);
    this.label('max', now ? 'Restore' : 'Maximize');
  }
}
