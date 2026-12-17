# Manual: Preferences, providers and layouts

## Preferences

Edit, **Preferences** (Ctrl+,) is one short page (`frontend/src/ui/preferences.ts`):

| Setting | What it does |
|---|---|
| Theme | One of 26 themes, FORM-DARK first; shared with the other Form apps |
| Layout | Panel layout, Tablet Layout or ZUI Layout (see [[Manual-Workspace]]) |
| Interface size | Preset percentages or Custom |
| Language | The interface language |
| Use the desktop's titlebar | Linux desktop only: the desktop's own title bar with the menus in a row under it |
| Show Home Screen at Launch | Home at every start |
| Show Home Screen When the Last Document Closes | Home after Close Sculpt |
| Add to the applications menu (AppImage) | Linux AppImage only |

The dialog's foot has **Keyboard Shortcuts** and **Providers...** buttons.

## Providers

Edit, **Providers...** (also from Preferences) chooses the language model for the Assistant: OpenCode, OpenCode Go, Anthropic, OpenAI, xAI, Google, OpenRouter, Ollama, LM Studio, or any OpenAI-compatible provider of your own with its address, model list and key. Keys stay in the system keychain, or encrypted in a file only you can read where there is none (on Android, wrapped by the Android Keystore). The Assistant is off until you turn it on here.

## Keyboard Shortcuts

Edit, **Keyboard Shortcuts** (Ctrl+/) lists every command with its keys. Change one by pressing the new keys; a modifier on its own (Shift, Ctrl, Alt or Cmd) can be bound too, and a conflict is reported before it is kept. Hold to Smooth is Shift by default and can be changed or removed here.

## Layouts and toolbars

- Window, **Tablet Layout** and **Panel on the Left** change the arrangement; Window, **Translucent panels** lets the viewport show through.
- Window, **New Toolbar…**, **Clear Tool Rail** and **Second Press Swaps Tool** shape the tools.
- Window, **Input Bindings** maps pen buttons and gamepads.
- Window, **Export Layout…** writes your layout, toolbars and bindings to a file; **Import Layout…** loads one.

Related: [[User-Manual]] · [[Manual-Menus-and-Shortcuts]] · [[Manual-Assistant-and-Agents]]
