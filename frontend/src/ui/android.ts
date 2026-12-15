import { t } from './i18n';

export type FormFactor = 'desktop' | 'tablet' | 'phone';

interface Platform { os?: string; form?: string; keyboard?: boolean }
export interface AndroidBridge {
  save(token: string, path: string, name: string, mime: string): void;
  termuxProbe(token: string): void;
  termuxAllow(token: string): void;
  termuxStart(token: string, id: string): void;
}

type Holder = Window & {
  __FORM_PLATFORM__?: Platform;
  FormsculptAndroid?: AndroidBridge;
  __formsculptAndroidDone?: (token: string, text: string) => void;
  __formsculptOpen?: (paths: string[]) => void;
};

const holder = window as Holder;
const waiting = new Map<string, (text: string) => void>();
let serial = 0;

export const onAndroid = (): boolean => holder.__FORM_PLATFORM__?.os === 'android';

/** desktop with a mouse on a wide window (DeX, Chromebooks), tablet from 600dp, phone below. */
export function formFactor(): FormFactor {
  const form = holder.__FORM_PLATFORM__?.form;
  return form === 'desktop' || form === 'tablet' ? form : 'phone';
}

export const bridge = (): AndroidBridge | null => (onAndroid() ? holder.FormsculptAndroid ?? null : null);

export function ask(send: (token: string) => void, limit = 120000): Promise<string> {
  const token = `t${++serial}`;
  return new Promise<string>((resolve) => {
    const timer = window.setTimeout(() => {
      waiting.delete(token);
      resolve('');
    }, limit);
    waiting.set(token, (text) => {
      window.clearTimeout(timer);
      resolve(text);
    });
    send(token);
  });
}

const MIME: Record<string, string> = {
  fsc: 'application/x-formsculpt', glb: 'model/gltf-binary', gltf: 'model/gltf+json', obj: 'model/obj', stl: 'model/stl', '3mf': 'model/3mf',
  ply: 'model/x-ply', usda: 'model/vnd.usda', fbx: 'application/octet-stream', png: 'image/png', zip: 'application/zip', json: 'application/json',
};

/** Android: a file made in the window goes into the app's Exports folder, then to Android's save sheet. The answer is
 * the name it was saved under, or empty when the person cancelled or it failed. */
export async function saveToDevice(blob: Blob, name: string): Promise<string> {
  const b = bridge();
  if (!b) return '';
  const staged = await fetch(`/api/android/stage?name=${encodeURIComponent(name)}`, { method: 'POST', body: blob });
  if (!staged.ok) return '';
  const { path } = (await staged.json()) as { path?: unknown };
  if (typeof path !== 'string') return '';
  const ext = name.includes('.') ? name.split('.').pop()!.toLowerCase() : '';
  return ask((token) => b.save(token, path, name, MIME[ext] ?? 'application/octet-stream'));
}

/** Sets up what the Android app calls into: files shared to formsculpt, the bridge's answers and the form factor. */
export function startAndroid(open: (paths: string[]) => void): void {
  if (!onAndroid()) return;
  const root = document.documentElement;
  holder.__formsculptAndroidDone = (token, text) => {
    const done = waiting.get(token);
    waiting.delete(token);
    done?.(text);
  };
  holder.__formsculptOpen = (paths) => {
    if (Array.isArray(paths)) open(paths.filter((p) => typeof p === 'string'));
  };
  window.addEventListener('form-platform', () => {
    const form = formFactor();
    if (root.getAttribute('data-form') !== form) root.setAttribute('data-form', form);
  });
}

/** What the viewport draws with on Android: formsculpt's renderer is WebGL2; WebGPU, when the WebView has it, is reported. */
export async function gpuNote(): Promise<string> {
  if (!onAndroid()) return '';
  const gpu = (navigator as Navigator & { gpu?: { requestAdapter(): Promise<unknown> } }).gpu;
  const webgpu = gpu ? !!(await gpu.requestAdapter().catch(() => null)) : false;
  return webgpu
    ? t('This WebView offers WebGPU; formsculpt draws with WebGL2, its only renderer. Remeshing, booleans, baking and path renders run on the device and take longer than on a computer.')
    : t('formsculpt draws with WebGL2 here. Remeshing, booleans, baking and path renders run on the device and take longer than on a computer.');
}
