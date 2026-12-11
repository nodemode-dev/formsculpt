import { inShell } from './desktop-shell';
import { t } from './i18n';
import { toast } from './toast';

export interface EntryStatus { outcome: string; appimage: boolean; enabled: boolean; path: string }

let known: EntryStatus | null = null;

async function ask(cmd: string, args?: Record<string, unknown>): Promise<EntryStatus | null> {
  if (!inShell()) return null;
  try {
    const { invoke } = await import('@tauri-apps/api/core');
    known = await invoke<EntryStatus>(cmd, args);
  } catch {
    return known;
  }
  return known;
}

export const entryKnown = (): EntryStatus | null => known;

export const setEntry = (on: boolean): Promise<EntryStatus | null> => ask('desktop_entry_set', { on });

export async function announceEntry(): Promise<void> {
  const status = await ask('desktop_entry_status');
  if (status?.outcome !== 'added') return;
  toast(t('FormSculpt was added to your applications menu. You can remove it now or turn this off at any time in Preferences.'), 'info', { label: t('Remove'), run: () => void setEntry(false) });
}
