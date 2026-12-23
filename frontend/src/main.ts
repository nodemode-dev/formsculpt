import './styles/fonts.css';
import './styles/tokens.css';
import './styles/shell.css';
import './styles/tablet.css';
import './styles/zbrush.css';
import './styles/menu.css';
import './styles/dock-tokens.css';
import './dock/dock.css';
import './styles/chat.css';
import './styles/android.css';
import { start } from './app';
import { hideBrowserMenu } from './ui/browser-menu';
import { startLanguage, startPageTranslator } from './ui/i18n';
import { startWindowKey } from './io/window-key';
import { carryPanelSize } from './ui/layout';
import { bootScale, setScale, syncScale } from './ui/ui-scale';

hideBrowserMenu();
const carried = carryPanelSize();
if (carried === null) bootScale();
const scaled = carried === null ? syncScale() : setScale(carried);
const root = document.getElementById('app');
if (root) {
  void Promise.all([startWindowKey().then(startLanguage), scaled.catch(() => 1)]).finally(() => {
    start(root);
    startPageTranslator();
  });
}
