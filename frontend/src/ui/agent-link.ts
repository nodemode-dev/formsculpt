import { el, setText } from './dom';

interface Question {
  id: string;
  tool: string;
  agent: string;
  text: string;
  answers: string[];
  asked: number;
}

interface WindowState {
  epoch: number;
  changed: boolean;
  consent: Question | null;
}

const SETTLE_MS = 1000;

export class AgentLink {
  private epoch = -1;
  private dialog: HTMLDivElement;
  private who: HTMLParagraphElement;
  private detail: HTMLParagraphElement;
  private always: HTMLButtonElement;
  private buttons: HTMLButtonElement[];
  private busy = false;
  private current = '';
  private answered = '';
  private shownAt = 0;
  onChange: (() => void) | null = null;
  shouldWait: () => boolean = () => false;

  constructor(overlay: HTMLElement) {
    this.dialog = el('div', 'consent');
    this.dialog.hidden = true;
    this.dialog.setAttribute('role', 'alertdialog');
    this.dialog.setAttribute('aria-modal', 'true');
    this.dialog.setAttribute('aria-labelledby', 'consent-title');
    const card = el('div', 'consent-card');
    const title = el('h2', '', 'Allow an outside agent to sculpt?');
    title.id = 'consent-title';
    this.who = el('p', '', '');
    this.who.setAttribute('data-no-i18n', '');
    this.detail = el('p', '', '');
    this.detail.setAttribute('data-no-i18n', '');
    const row = el('div', 'consent-actions');
    const deny = el('button', 'btn', 'Decline');
    deny.type = 'button';
    const once = el('button', 'btn primary', 'Allow');
    once.type = 'button';
    this.always = el('button', 'btn', 'Always for this tool');
    this.always.type = 'button';
    deny.addEventListener('click', () => void this.answer('deny'));
    once.addEventListener('click', () => void this.answer('once'));
    this.always.addEventListener('click', () => void this.answer('always'));
    this.buttons = [deny, once, this.always];
    row.append(deny, this.always, once);
    card.append(title, this.who, this.detail, row);
    this.dialog.append(card);
    overlay.append(this.dialog);
  }

  start(): void {
    void this.tick();
    window.setInterval(() => void this.tick(), 900);
  }

  private async tick(): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      const response = await fetch(`/api/mcp/window?since=${this.epoch}`, { cache: 'no-store' });
      if (!response.ok) return;
      const state = (await response.json()) as WindowState;
      if (state.changed && !this.shouldWait()) {
        const first = this.epoch === -1;
        this.epoch = state.epoch;
        if (!first) this.onChange?.();
      }
      this.show(state.consent);
    } catch {
      return;
    } finally {
      this.busy = false;
    }
  }

  private show(q: Question | null): void {
    if (q && (q.id === this.current || q.id === this.answered)) return;
    if (!q) {
      if (this.current) {
        this.current = '';
        this.dialog.hidden = true;
      }
      return;
    }
    this.current = q.id;
    this.shownAt = performance.now();
    setText(this.who, q.agent);
    setText(this.detail, `It wants to ${q.text}. Changes to the scene can be undone; files written cannot.`);
    this.always.hidden = !q.answers.includes('always');
    for (const b of this.buttons) b.disabled = true;
    window.setTimeout(() => {
      if (this.current === q.id) for (const b of this.buttons) b.disabled = false;
    }, SETTLE_MS);
    this.dialog.hidden = false;
  }

  private async answer(choice: string): Promise<void> {
    const id = this.current;
    if (!id || performance.now() - this.shownAt < SETTLE_MS) return;
    this.answered = id;
    this.current = '';
    this.dialog.hidden = true;
    await fetch('/api/mcp/consent', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ id, answer: choice }) }).catch(() => undefined);
  }
}
