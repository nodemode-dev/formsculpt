import { fromHtml, q, setDisabled, setHidden, setText } from './dom';
import { t } from './i18n';
import { askAssistant, loadProviders, PROVIDERS_EVENT, type ProviderState } from './providers';

export const ASSISTANT_LABEL = 'Assistant';

/** The dock's Assistant tab: asks the chosen provider's model, which changes the scene through formsculpt's own commands. */
export function mountAssistant(host: HTMLElement, openProviders: () => void): void {
  const root = fromHtml(`<div class="fs-assist">
<div class="fs-assist-off" hidden><p class="cv-note"></p><button class="cv-btn" type="button" data-a="providers"></button></div>
<p class="cv-note fs-assist-now" role="status"></p>
<div class="fs-assist-log" role="log" aria-live="polite"></div>
<form class="fs-assist-ask"><input class="cv-input" type="text" spellcheck="true" maxlength="8000"><button class="cv-btn" type="submit"></button></form>
</div>`);
  const off = q<HTMLElement>(root, '.fs-assist-off');
  const now = q<HTMLElement>(root, '.fs-assist-now');
  const log = q<HTMLElement>(root, '.fs-assist-log');
  const form = q<HTMLFormElement>(root, '.fs-assist-ask');
  const input = q<HTMLInputElement>(form, 'input');
  const send = q<HTMLButtonElement>(form, 'button');
  setText(q(off, 'p'), t('The Assistant is off. Turn it on in Preferences, Providers.'));
  setText(q(off, 'button'), t('Open Providers'));
  setText(send, t('Ask'));
  input.placeholder = t('Ask the Assistant to change the model');
  input.setAttribute('aria-label', input.placeholder);
  host.append(root);
  let busy = false;

  const paint = (s: ProviderState): void => {
    const p = s.providers.list.find((x) => x.id === s.providers.active);
    setHidden(off, s.assistant.enabled);
    setHidden(form, !s.assistant.enabled);
    setText(now, s.assistant.enabled && p ? `${p.name}${p.model ? `, ${p.model}` : ''}` : '');
  };
  const line = (who: 'you' | 'model' | 'error', text: string): void => {
    const row = fromHtml(`<p class="fs-assist-line is-${who}"></p>`);
    setText(row, text);
    log.append(row);
    log.scrollTop = log.scrollHeight;
  };

  q(off, 'button').addEventListener('click', openProviders);
  document.addEventListener(PROVIDERS_EVENT, (e) => paint((e as CustomEvent<ProviderState>).detail));
  form.addEventListener('submit', (e) => {
    e.preventDefault();
    const question = input.value.trim();
    if (!question || busy) return;
    busy = true;
    setDisabled(send, true);
    input.value = '';
    line('you', question);
    void askAssistant(question)
      .then(
        (r) => {
          const ran = r.steps.filter((s) => s.tool === 'run_command').map((s) => `${s.command}${s.ok ? '' : ' (!)'}`);
          line('model', `${r.text || t('Done')}${ran.length ? `\n${ran.join(', ')}` : ''}`);
        },
        (err) => line('error', err instanceof Error ? err.message : String(err)),
      )
      .finally(() => {
        busy = false;
        setDisabled(send, false);
        input.focus();
      });
  });
  void loadProviders().then(paint, (err) => setText(now, err instanceof Error ? err.message : String(err)));
}
