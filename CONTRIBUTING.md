# Contributing

Small fixes can go straight to a pull request. If you want to add a store or rework a page, open an issue first so we can talk it through before you spend a weekend on it.

Run these before you send it:

```
pnpm typecheck
cd src-tauri && cargo test --lib
```

Tell us how you tested the change. If it touches the interface, a screenshot helps a lot.

Be careful with what you paste into an issue. Files in `~/.local/share/coundition/epic` hold your Epic sign-in, and the arguments a game is started with contain a login code.

Your change goes out under the same licence as the files you edited, and if the project moves to another licence later, your change moves with it. The Python files in `src-tauri/engine` are GPL-3.0 because they run inside legendary. Only send code you wrote yourself or are allowed to share.
