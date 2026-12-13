import { comboOf, soloModifier, type Command, type Commands } from './commands';

/** How long a lone modifier is held before its held command starts without a press of the pointer. */
const SETTLE_MS = 250;

/**
 * Keys that act while held, and modifier keys bound alone.
 *
 * A command with `hold` runs `hold(true)` while its key is down and `hold(false)` when it comes up. A modifier bound
 * alone (Shift, Alt, Ctrl or Cmd) waits before it starts its held command, so a chord such as Shift+W never switches
 * the tool in between: it starts at once when the pointer goes down with the modifier held, or after SETTLE_MS, and
 * any other key before then cancels it. A modifier bound alone to an ordinary command runs it when it is pressed and
 * let go with nothing else in between.
 */
export class HeldKeys {
  private solo: string | null = null;
  private waiting: { name: string; cmd: Command; timer: number } | null = null;
  private readonly held = new Map<string, Command>();

  constructor(private readonly commands: Commands) {
    window.addEventListener('pointerdown', () => {
      this.solo = null;
      if (this.waiting) this.start(this.waiting.name, this.waiting.cmd);
    }, true);
    window.addEventListener('blur', () => this.releaseAll());
  }

  /** Whether a held command is bound to this lone modifier, so it is not read as a view modifier while dragging. */
  takes(name: string): boolean {
    return !!this.commands.forCombo(name);
  }

  /** Called for a key going down; true when it was taken by a held command. */
  down(e: KeyboardEvent, typing: boolean): boolean {
    const name = soloModifier(e);
    if (!name) {
      this.solo = null;
      this.cancelWaiting();
      if (typing) return false;
      const cmd = this.commands.forCombo(comboOf(e));
      if (!cmd?.hold || this.held.has(e.code)) return !!cmd?.hold;
      if (!this.commands.enabled(cmd)) return false;
      this.held.set(e.code, cmd);
      cmd.hold(true);
      return true;
    }
    if (typing || this.held.has(name)) return false;
    const cmd = this.commands.forCombo(name);
    if (!cmd) return false;
    if (cmd.hold) {
      this.cancelWaiting();
      this.waiting = { name, cmd, timer: window.setTimeout(() => this.start(name, cmd), SETTLE_MS) };
    } else {
      this.solo = name;
    }
    return false;
  }

  /** Called for a key coming up: ends its held command, or runs a lone modifier's command after a clean tap. */
  up(e: KeyboardEvent, typing: boolean): void {
    const name = soloModifier(e);
    const key = name || e.code;
    if (this.waiting?.name === name) this.cancelWaiting();
    const cmd = this.held.get(key);
    if (cmd) {
      this.held.delete(key);
      cmd.hold?.(false);
      return;
    }
    if (name && this.solo === name) {
      this.solo = null;
      if (!typing) {
        const tap = this.commands.forCombo(name);
        if (tap && !tap.hold) this.commands.run(tap.id);
      }
    }
  }

  private start(name: string, cmd: Command): void {
    this.cancelWaiting();
    if (this.held.has(name) || !this.commands.enabled(cmd)) return;
    this.held.set(name, cmd);
    cmd.hold?.(true);
  }

  private cancelWaiting(): void {
    if (!this.waiting) return;
    window.clearTimeout(this.waiting.timer);
    this.waiting = null;
  }

  private releaseAll(): void {
    this.cancelWaiting();
    this.solo = null;
    for (const [key, cmd] of [...this.held]) {
      this.held.delete(key);
      cmd.hold?.(false);
    }
  }
}
