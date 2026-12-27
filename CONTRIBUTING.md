# Contributing

Small fixes can go straight to a pull request. If you want to add a store or rework a page, open an issue first so we can talk it through before you spend a weekend on it.

Run these before you send it:

```
pnpm rules
pnpm typecheck
cd src-tauri && cargo test --lib
```

Tell us how you tested the change. If it touches the interface, a screenshot helps a lot.

## Code rules

`pnpm rules` checks the first four, and so does GitHub on every pull request.

- **Short files.** Interface files stop at 200 lines, Rust and Python at 300. When one gets longer, split it by topic.
- **Shared buttons.** A `<button>` may only appear in `src/components/ui`. Everywhere else, use one from the table.
- **Shared colours and corners.** They are listed at the top of `src/styles.css`. Add new ones there.
- **No comments in code.** If something needs explaining, rename it or split it.
- **One copy of everything.** If a look or a piece of logic shows up twice, move it to `ui`, `composables`, or `lib`. If the shared one almost fits, give it a prop.

| You need | Use |
| --- | --- |
| A normal button | `BaseButton`, with `look` set to `main`, `play`, `danger`, or `quiet` if needed |
| Only an icon | `IconButton`; its `label` is also the tooltip |
| A name you can click | `TextButton` |
| A card, row, or picture you can click | `PressArea` |
| A choice from a menu | `SelectButton` |
| A choice between two or three | `ChoiceGroup` |
| On or off | `SwitchRow` |
| Install, pause, play, or stop a game | `GameButton`, in `components/game` |

Be careful with what you paste into an issue. Files in `~/.local/share/coundition/epic` hold your Epic sign-in, and the arguments a game is started with contain a login code.

Your change goes out under the same licence as the files you edited, and if the project moves to another licence later, your change moves with it. The Python files in `src-tauri/engine` are GPL-3.0 because they run inside legendary. Only send code you wrote yourself or are allowed to share.
