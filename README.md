# Coundition

Coundition is a Linux launcher for people whose games are spread over several stores. You sign in to each store once, your library shows up, and Windows games start through Proton.

Epic Games and GOG work today: you can install, update and play from both. GOG support is new, so expect a rough edge or two. Steam comes next. It's already listed in the app, but you can't connect it yet.

Epic downloads used to hang at 0% for us when one of its servers went silent. Coundition now drops a server after five seconds without data and asks the next one. Before a big download it also times each server for about a second and starts with the fastest.

If you have MangoHud or GameMode installed, there's a switch for each in Settings. You can pick a Proton version there too.

## Running it

There are no packages to download yet, so you have to build it. Install Node.js, pnpm, Rust and Python 3, plus the [libraries Tauri needs](https://v2.tauri.app/start/prerequisites/#linux) on your distro. Then:

```
pnpm install
pnpm tauri dev
```

The first start takes a while because Rust compiles everything and three helper programs get downloaded: [legendary](https://github.com/Heroic-Games-Launcher/legendary) for Epic, [gogdl](https://github.com/Heroic-Games-Launcher/heroic-gogdl) for GOG and [umu](https://github.com/Open-Wine-Components/umu-launcher) for Proton. Most of the hard work here is theirs.

## Something broke?

Open an issue and tell us your distro and which game it was. Logs are in `~/.local/share/coundition/logs`. If you'd like to fix it yourself, [CONTRIBUTING.md](CONTRIBUTING.md) is short.
