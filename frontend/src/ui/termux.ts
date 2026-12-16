import { ask, bridge } from './android';
import { fromHtml, patchList, q, setHidden, setText } from './dom';
import { t } from './i18n';

export const TERMUX_LABEL = 'Termux agents';

interface Agent { id: string; program: string; label: string }
interface State { installed: boolean; permitted: boolean; answered: boolean; agents: Agent[]; steps: string[]; note: string }

/** The Android dock's Termux tab: only the agents Termux reports on its PATH, or the two setup steps. */
export function mountTermux(host: HTMLElement): void {
  const root = fromHtml(`<div class="fs-assist">
<p class="cv-note fs-termux-lead"></p>
<p class="cv-note fs-assist-now" role="status"></p>
<div class="fs-termux-body"><ol class="fs-termux-steps" hidden></ol><div class="fs-termux-agents"></div></div>
<div class="fs-assist-ask"><button class="cv-btn" type="button" data-a="allow" hidden></button><button class="cv-btn" type="button" data-a="again"></button></div>
</div>`);
  const said = q<HTMLElement>(root, '.fs-assist-now');
  const steps = q<HTMLOListElement>(root, '.fs-termux-steps');
  const list = q<HTMLElement>(root, '.fs-termux-agents');
  const allow = q<HTMLButtonElement>(root, '[data-a="allow"]');
  const again = q<HTMLButtonElement>(root, '[data-a="again"]');
  setText(q(root, '.fs-termux-lead'), t('Claude Code, Codex, OpenCode and Grok Build run on this device inside Termux. Each one Termux has gets a Start button here.'));
  setText(allow, t('Allow Running Commands in Termux'));
  setText(again, t('Check Again'));
  host.append(root);
  const b = bridge();

  const paint = (st: State | null): void => {
    if (!st) {
      setText(said, b ? t('Asking Termux which agents it has') : t('This window is not inside FormSculpt for Android.'));
      return;
    }
    const none = st.answered && !st.agents.length ? t('Termux answered, and none of Claude Code, Codex, OpenCode or Grok Build is installed in it.') : '';
    setText(said, !st.installed ? t('Termux is not installed. Install it from F-Droid or GitHub, then check again.') : st.note || none);
    setHidden(steps, !st.installed || !st.steps.length);
    patchList(steps, st.steps, { key: (s) => s, create: () => document.createElement('li'), update: (node, s) => setText(node, s) });
    setHidden(allow, !st.installed || st.permitted);
    patchList(list, st.agents, {
      key: (a) => a.id,
      create: (a) => {
        const go = fromHtml<HTMLButtonElement>('<button class="cv-btn" type="button"></button>');
        go.addEventListener('click', () => {
          if (b) void ask((token) => b.termuxStart(token, a.id), 20000).then((ok) => setText(said, `${a.label}: ${ok ? t('opened in Termux') : t('Termux did not start it')}`));
        });
        return go;
      },
      update: (node, a) => setText(node, `${t('Start')} ${a.label}`),
    });
  };

  const probe = (): void => {
    paint(null);
    if (!b) return;
    void ask((token) => b.termuxProbe(token), 20000).then((text) => {
      try {
        paint(JSON.parse(text) as State);
      } catch {
        paint({ installed: true, permitted: true, answered: false, agents: [], steps: [], note: t('Termux did not answer the check.') });
      }
    });
  };
  allow.addEventListener('click', () => {
    if (b) void ask((token) => b.termuxAllow(token)).then(probe);
  });
  again.addEventListener('click', probe);
  probe();
}
