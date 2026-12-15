import { Dialog } from './dialog';
import { fromHtml, patchList, q, setDisabled, setHidden, setText } from './dom';
import { t } from './i18n';

export interface Provider { id: string; kind: 'preset' | 'custom'; name: string; base_url: string; model: string; key_ref: string }
export interface Preset { id: string; name: string; base_url: string; local: boolean }
export interface KeyView { id: string; present: boolean; last4: string | null; kept: 'keychain' | 'file' | null; error: string | null }
export interface ProviderState { providers: { active: string; list: Provider[] }; assistant: { enabled: boolean }; keys: KeyView[]; presets: Preset[] }
export interface AssistantReply { text: string; steps: Array<{ tool: string; command: string; ok: boolean }>; provider: string; model: string }

export const PROVIDERS_EVENT = 'formsculpt:providers';

async function send<T>(path: string, method = 'GET', body?: unknown): Promise<T> {
  const r = await fetch(path, { method, cache: 'no-store', headers: body === undefined ? undefined : { 'Content-Type': 'application/json' }, body: body === undefined ? undefined : JSON.stringify(body) });
  if (!r.ok) {
    let detail = r.statusText;
    try {
      const got = (await r.json()) as { detail?: unknown };
      if (typeof got.detail === 'string') detail = got.detail;
    } catch {
      detail = r.statusText;
    }
    throw new Error(detail || `The engine answered ${r.status}`);
  }
  return (await r.json()) as T;
}

const told = (s: ProviderState): ProviderState => {
  document.dispatchEvent(new CustomEvent(PROVIDERS_EVENT, { detail: s }));
  return s;
};

export const loadProviders = (): Promise<ProviderState> => send<ProviderState>('/api/providers');
export const saveProviders = async (patch: { providers?: ProviderState['providers']; assistant?: { enabled: boolean } }): Promise<ProviderState> => told(await send<ProviderState>('/api/providers', 'PUT', patch));
export const setProviderKey = async (id: string, key: string): Promise<ProviderState> => told(await send<ProviderState>('/api/providers/key', 'POST', { id, key }));
export const providerModels = async (id: string): Promise<string[]> => (await send<{ models: Array<{ id: string }> }>(`/api/providers/models?id=${encodeURIComponent(id)}`)).models.map((m) => m.id);
export const askAssistant = (question: string): Promise<AssistantReply> => send<AssistantReply>('/api/assistant', 'POST', { question });

const setValue = (input: HTMLInputElement | HTMLSelectElement, value: string): void => {
  if (input.value !== value) input.value = value;
};

/** Preferences, Providers: the language model the Assistant uses (C2 presets or your own), its address, model and key. */
export class ProvidersDialog extends Dialog {
  private state: ProviderState | null = null;
  private readonly on: HTMLInputElement;
  private readonly pick: HTMLSelectElement;
  private readonly name: HTMLInputElement;
  private readonly address: HTMLInputElement;
  private readonly model: HTMLInputElement;
  private readonly listed: HTMLDataListElement;
  private readonly key: HTMLInputElement;
  private readonly keySaid: HTMLElement;
  private readonly said: HTMLElement;
  private readonly nameRow: HTMLElement;
  private readonly clearKey: HTMLButtonElement;
  private readonly remove: HTMLButtonElement;

  constructor() {
    super('Providers', 520);
    const body = fromHtml(`<div class="fs-prefs fs-providers">
<label class="fs-home-check"><input type="checkbox" data-k="on"><span>Turn on the Assistant</span></label>
<label class="fs-pref-row"><span>Provider</span><select class="fs-input" data-k="pick" aria-label="Provider"></select></label>
<label class="fs-pref-row" data-k="name-row"><span>Name</span><input class="fs-input" type="text" spellcheck="false" maxlength="80" data-k="name"></label>
<label class="fs-pref-row"><span>Address</span><input class="fs-input" type="url" spellcheck="false" data-k="address"></label>
<div class="fs-pref-row"><span>Model</span><span class="fs-provider-line"><input class="fs-input" type="text" spellcheck="false" list="fs-provider-models" data-k="model" aria-label="Model"><button class="fs-btn" type="button" data-k="load">Load Models</button></span></div>
<datalist id="fs-provider-models"></datalist>
<div class="fs-pref-row"><span>Key</span><span class="fs-provider-line"><input class="fs-input" type="password" autocomplete="off" spellcheck="false" data-k="key" aria-label="Key"><button class="fs-btn" type="button" data-k="save-key">Save Key</button><button class="fs-btn" type="button" data-k="clear-key">Clear Key</button></span></div>
<p class="fs-note" data-k="key-said" role="status"></p>
<div class="fs-provider-line"><button class="fs-btn" type="button" data-k="add">Add Your Own Provider</button><button class="fs-btn" type="button" data-k="remove">Remove This Provider</button></div>
<p class="fs-note" data-k="said" role="status"></p>
<p class="fs-note">Keys stay in the system keychain, or encrypted in the data folder where there is none, and go only to the provider they belong to.</p>
</div>`);
    this.on = q(body, '[data-k="on"]');
    this.pick = q(body, '[data-k="pick"]');
    this.name = q(body, '[data-k="name"]');
    this.address = q(body, '[data-k="address"]');
    this.model = q(body, '[data-k="model"]');
    this.listed = q(body, 'datalist');
    this.key = q(body, '[data-k="key"]');
    this.keySaid = q(body, '[data-k="key-said"]');
    this.said = q(body, '[data-k="said"]');
    this.nameRow = q(body, '[data-k="name-row"]');
    this.clearKey = q(body, '[data-k="clear-key"]');
    this.remove = q(body, '[data-k="remove"]');
    this.body.append(body);
    this.button('Close', 'primary', () => this.close());

    this.on.addEventListener('change', () => void saveProviders({ assistant: { enabled: this.on.checked } }).then((s) => this.paint(s), (e) => this.fail(e)));
    this.pick.addEventListener('change', () => {
      this.listed.replaceChildren();
      void this.store(() => undefined);
    });
    this.name.addEventListener('change', () => void this.store((p) => { p.name = this.name.value.trim(); }));
    this.address.addEventListener('change', () => { if (!this.address.readOnly) void this.store((p) => { p.base_url = this.address.value.trim(); }); });
    this.model.addEventListener('change', () => void this.store((p) => { p.model = this.model.value.trim(); }));
    q(body, '[data-k="load"]').addEventListener('click', () => this.loadModels());
    q(body, '[data-k="save-key"]').addEventListener('click', () => {
      const p = this.current();
      if (!p || !this.key.value.trim()) return;
      void setProviderKey(p.id, this.key.value).then((s) => {
        this.key.value = '';
        this.paint(s);
        setText(this.said, '');
      }, (e) => this.fail(e));
    });
    this.clearKey.addEventListener('click', () => {
      const p = this.current();
      if (p) void setProviderKey(p.id, '').then((s) => this.paint(s), (e) => this.fail(e));
    });
    q(body, '[data-k="add"]').addEventListener('click', () => this.addOwn());
    this.remove.addEventListener('click', () => this.removeOwn());
    document.addEventListener(PROVIDERS_EVENT, (e) => {
      const s = (e as CustomEvent<ProviderState>).detail;
      if (s !== this.state) this.paint(s);
    });
  }

  show(): void {
    this.open(this.pick);
    void loadProviders().then((s) => this.paint(s), (e) => this.fail(e));
  }

  private current(): Provider | undefined {
    return this.state?.providers.list.find((p) => p.id === this.pick.value);
  }

  private fail(err: unknown): void {
    setText(this.said, err instanceof Error ? err.message : String(err));
  }

  private paint(s: ProviderState): void {
    this.state = s;
    this.on.checked = s.assistant.enabled;
    patchList(this.pick, s.providers.list, {
      key: (p) => p.id,
      create: () => document.createElement('option'),
      update: (node, p) => {
        const o = node as HTMLOptionElement;
        if (o.value !== p.id) o.value = p.id;
        setText(o, p.name || p.id);
      },
    });
    setValue(this.pick, s.providers.active);
    const p = this.current();
    if (!p) return;
    const local = p.kind === 'custom' || !!s.presets.find((x) => x.id === p.id)?.local;
    setHidden(this.nameRow, p.kind !== 'custom');
    setHidden(this.remove, p.kind !== 'custom');
    setValue(this.name, p.name);
    setValue(this.address, p.base_url);
    this.address.readOnly = !local;
    setValue(this.model, p.model);
    const k = s.keys.find((x) => x.id === p.id);
    const end = k?.last4 ? ` (${k.last4})` : '';
    setText(this.keySaid, k?.error ? k.error : !k?.present ? t('No key saved') : k.kept === 'keychain' ? `${t('Key saved in the system keychain')}${end}` : `${t('Key saved encrypted in the data folder')}${end}`);
    setDisabled(this.clearKey, !k?.present);
  }

  private async store(change: (p: Provider) => void): Promise<void> {
    if (!this.state) return;
    const list = this.state.providers.list.map((p) => ({ ...p }));
    const p = list.find((x) => x.id === this.pick.value);
    if (p) change(p);
    try {
      this.paint(await saveProviders({ providers: { active: this.pick.value, list } }));
      setText(this.said, '');
    } catch (err) {
      this.fail(err);
    }
  }

  private loadModels(): void {
    const p = this.current();
    if (!p) return;
    setText(this.said, t('Asking the provider for its models'));
    void providerModels(p.id).then((got) => {
      patchList(this.listed, got, {
        key: (m) => m,
        create: () => document.createElement('option'),
        update: (node, m) => {
          const o = node as HTMLOptionElement;
          if (o.value !== m) o.value = m;
        },
      });
      setText(this.said, got.length ? t('Models loaded') : t('The provider listed no models'));
    }, (e) => this.fail(e));
  }

  private addOwn(): void {
    if (!this.state) return;
    const used = new Set(this.state.providers.list.map((p) => p.id));
    let n = 1;
    while (used.has(`custom-${n}`)) n++;
    const id = `custom-${n}`;
    const list = [...this.state.providers.list, { id, kind: 'custom' as const, name: `${t('Provider')} ${n}`, base_url: '', model: '', key_ref: `provider:${id}` }];
    void saveProviders({ providers: { active: id, list } }).then((s) => this.paint(s), (e) => this.fail(e));
  }

  private removeOwn(): void {
    const p = this.current();
    if (!this.state || p?.kind !== 'custom') return;
    const list = this.state.providers.list.filter((x) => x.id !== p.id);
    void setProviderKey(p.id, '')
      .catch(() => undefined)
      .then(() => saveProviders({ providers: { active: list[0]?.id ?? '', list } }))
      .then((s) => this.paint(s), (e) => this.fail(e));
  }
}
