const HEADER = 'X-Formsculpt-Window-Key';
const STORE = 'formsculpt-window-key';
const CLAIM_STORE = 'formsculpt-window-claim';

let key = '';
let ready: Promise<void> | null = null;
const plain = window.fetch.bind(window);

function remembered(): string {
  try { return sessionStorage.getItem(STORE) ?? ''; } catch { return ''; }
}

function remember(value: string): void {
  try { sessionStorage.setItem(STORE, value); } catch { return; }
}

function forgetClaim(): void {
  try { sessionStorage.removeItem(CLAIM_STORE); } catch { return; }
}

function claimCode(): string {
  const found = /(?:^#|&)claim=([^&]+)/.exec(location.hash);
  if (found) {
    const code = decodeURIComponent(found[1]);
    try { sessionStorage.setItem(CLAIM_STORE, code); } catch { /* the code still works for this load */ }
    history.replaceState(null, '', location.pathname + location.search);
    return code;
  }
  try { return sessionStorage.getItem(CLAIM_STORE) ?? ''; } catch { return ''; }
}

function sameOrigin(input: RequestInfo | URL): boolean {
  const raw = typeof input === 'string' ? input : input instanceof URL ? input.href : input.url;
  try { return new URL(raw, location.href).origin === location.origin; } catch { return false; }
}

async function accepted(): Promise<boolean> {
  try { return (await plain('/api/mcp/window', { headers: { [HEADER]: key }, cache: 'no-store' })).ok; } catch { return false; }
}

async function claim(): Promise<void> {
  const holder = window as unknown as { __FORMSCULPT_WINDOW_KEY?: unknown };
  const given = holder.__FORMSCULPT_WINDOW_KEY;
  delete holder.__FORMSCULPT_WINDOW_KEY;
  const code = claimCode();
  if (typeof given === 'string' && given) { key = given; forgetClaim(); return; }
  key = remembered();
  if (key && await accepted()) { forgetClaim(); return; }
  key = '';
  if (!code) return;
  try {
    const res = await plain('/api/window/key', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ code }) });
    const body = res.ok ? await res.json() as { key?: unknown } : {};
    if (typeof body.key === 'string' && body.key) { key = body.key; remember(key); }
  } catch { key = ''; }
  forgetClaim();
}

async function keyedFetch(input: RequestInfo | URL, init?: RequestInit): Promise<Response> {
  if (!sameOrigin(input)) return plain(input, init);
  await ready;
  if (!key) return plain(input, init);
  const headers = new Headers(init?.headers ?? (input instanceof Request ? input.headers : undefined));
  headers.set(HEADER, key);
  return plain(input, { ...init, headers });
}

export function startWindowKey(): Promise<void> {
  if (!ready) {
    ready = claim();
    window.fetch = keyedFetch;
  }
  return ready;
}

export const windowKey = (): string => key;

const addressOf = (path: string): string => {
  const url = new URL(path, location.href);
  return url.pathname + url.search;
};

/** A short-lived ticket for one address and its query (a picture or the event stream), which an element can load without the key. */
export async function streamTicket(path: string): Promise<string> {
  const res = await keyedFetch('/api/window/ticket', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ path: addressOf(path) }) });
  if (!res.ok) return '';
  const body = await res.json() as { ticket?: unknown };
  return typeof body.ticket === 'string' ? body.ticket : '';
}

export async function ticketed(path: string): Promise<string> {
  const value = await streamTicket(path).catch(() => '');
  return `${path}${path.includes('?') ? '&' : '?'}ticket=${encodeURIComponent(value)}`;
}

/** The address an img element loads: the service's pictures carry a ticket, the window's own files do not. */
export async function pictureSrc(url: string): Promise<string> {
  return url.startsWith('/api/') ? ticketed(url) : url;
}

export const keyMessage =(): string => JSON.stringify({ type: 'key', key });
