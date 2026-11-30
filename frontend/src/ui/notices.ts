import { fromHtml, q, setText } from './dom';
import { t } from './i18n';

/** A closed "Third-party notices" section that loads THIRD-PARTY-NOTICES.txt from the engine the first time it opens. */
export function thirdPartyNotices(): HTMLDetailsElement {
  const section = fromHtml<HTMLDetailsElement>(
    `<details class="fs-notices"><summary>${t('Third-party notices')}</summary>` +
      `<pre class="fs-notices-text" tabindex="0" translate="no"></pre></details>`,
  );
  const text = q<HTMLElement>(section, '.fs-notices-text');
  let asked = false;
  section.addEventListener('toggle', () => {
    if (!section.open || asked) return;
    asked = true;
    setText(text, t('Loading the notices...'));
    fetch('/api/notices', { cache: 'no-store' })
      .then((res) => (res.ok ? res.text() : Promise.reject(new Error(res.statusText))))
      .then((body) => setText(text, body))
      .catch(() => {
        asked = false;
        setText(text, t('The notices could not be loaded. THIRD-PARTY-NOTICES.txt beside the app holds the same text.'));
      });
  });
  return section;
}
