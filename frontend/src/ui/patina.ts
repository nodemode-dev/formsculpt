import { dispatch } from '../engine/service';
import { PatinaWindow, type PatinaMaps, type PatinaShape } from '../patina/patina-window';
import { overlayRoot } from './dialog';
import { t } from './i18n';
import { toast } from './toast';

export interface PatinaDeps {
  /** The active object's id and how far across it is, or null when there is none. */
  active: () => { id: number; size: number } | null;
  /** Called after the scene or the brush alphas changed. */
  changed: () => Promise<void>;
  alpha: (name: string) => void;
}

const said = (words: string, values: Record<string, string>): string => words.replace(/\{(\w+)\}/g, (all, name: string) => values[name] ?? all);

export function patinaWindow(deps: PatinaDeps): (tab: 'materials' | 'shapes') => void {
  let win: PatinaWindow | null = null;
  const ask = async <T>(name: string, args: Record<string, unknown>): Promise<T> => {
    const reply = await dispatch<T>(name, args);
    if (!reply.ok) throw new Error(reply.error.message);
    return reply.result;
  };

  const cover = async (made: PatinaMaps, numbers: Record<string, number>): Promise<string> => {
    const on = deps.active();
    if (!on) throw new Error(t('Choose an object first.'));
    const done = await ask<{ coarse: boolean }>('formmaterials_apply', {
      id: on.id, material: made.id, size: made.pixels, relief: numbers.relief ?? 1, ...(numbers.repeats ? { tile: on.size / numbers.repeats } : {}),
    });
    await deps.changed();
    return said(t(done.coarse ? '{name} is on the object. For sharper relief, undo, subdivide the object and put it on again.' : '{name} is on the object.'), { name: made.title });
  };

  const brush = async (made: PatinaMaps): Promise<string> => {
    if (!made.maps.height) throw new Error(t('This material has no height.'));
    const loaded = await ask<{ name: string }>('alpha_load', { name: made.title.slice(0, 64), path: `${made.folder}/${made.maps.height}`, size: Math.min(1024, made.pixels) });
    deps.alpha(loaded.name);
    return said(t('{name} is a brush alpha now.'), { name: made.title });
  };

  const bring = async (made: PatinaShape): Promise<string> => {
    await ask('formmaterials_shape', { shape: made.file.replace(/\.glb$/, ''), wear: made.wear });
    await deps.changed();
    return said(t('{name} is in the scene.'), { name: made.title });
  };

  return (tab) => {
    win ??= new PatinaWindow({
      overlay: overlayRoot,
      request: (path, init) => fetch(path, init),
      toast,
      t,
      numbers: [
        { id: 'repeats', label: 'Repeats', min: 0.1, max: 200, step: 0.5 },
        { id: 'relief', label: 'Relief', min: -10, max: 10, step: 0.1, value: 1 },
      ],
      materials: [
        { id: 'object', label: 'Put on the active object', before: async () => (deps.active() ? '' : t('Choose an object first.')), run: cover },
        { id: 'alpha', label: 'Add as a brush alpha', run: brush },
      ],
      shapes: [{ id: 'scene', label: 'Add to the scene', run: bring }],
    });
    void win.open(tab);
  };
}
