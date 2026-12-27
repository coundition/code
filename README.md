# Coundition

[![Check](https://github.com/coundition/code/actions/workflows/check.yml/badge.svg)](https://github.com/coundition/code/actions/workflows/check.yml)

Coundition is a desktop launcher for Linux that puts your Epic Games and GOG libraries in one window. It downloads the games, keeps them updated, and runs the Windows ones through Proton.

The interface is Vue 3 and TypeScript. The backend is Rust, and [Tauri 2](https://v2.tauri.app) holds the two together.

## What it does

- Signs in to Epic Games and GOG, in its own window or in your browser.
- Installs, updates, and uninstalls games. Downloads wait in a queue, and you can pause one and resume it after a restart.
- Gives every game its own Proton prefix and looks up its fix in the umu database.
- Uses the latest UMU-Proton, or any build in `~/.local/share/Steam/compatibilitytools.d`.
- Starts installed games without a connection. A download that loses its connection waits and carries on by itself.
- Turns on MangoHud and GameMode from Settings if you have them installed.

GOG support is newer than Epic support and has seen fewer games. Some Epic games install through another launcher, such as the EA app. Those show up in your library, but Coundition can't download them. The same goes for GOG games that only come as an offline installer.

## Build it

There are no releases yet, so you run Coundition from source. You need:

- Node.js 22 and pnpm
- a stable Rust toolchain
- Python 3, which runs the store tools
- the [system libraries Tauri needs](https://v2.tauri.app/start/prerequisites/#linux)

On Ubuntu 24.04, our CI installs these libraries:

```sh
sudo apt install libwebkit2gtk-4.1-dev libxdo-dev libssl-dev librsvg2-dev
```

Then clone the repository and start the app:

```sh
git clone https://github.com/coundition/code.git coundition
cd coundition
pnpm install
pnpm tauri dev
```

The first start compiles every Rust dependency, so give it a few minutes. It also downloads three programs into `src-tauri/tools`. Their versions and SHA-256 sums are pinned in [`scripts/tools.json`](scripts/tools.json), and a file with the wrong sum stops the build.

| Command | What it does |
| --- | --- |
| `pnpm tauri dev` | Runs the app and rebuilds it when you save |
| `pnpm typecheck` | Checks the TypeScript and Vue code |
| `cargo test --lib` | Runs the Rust tests, from `src-tauri` |
| `pnpm tools` | Downloads the pinned programs without starting the app |
| `pnpm tauri build --bundles deb` | Builds a `.deb` in `src-tauri/target/release/bundle` |

`pnpm dev` on its own serves the interface with no backend behind it, so you won't get far with it in a normal browser.

## How it works

Coundition leaves most of the store work to three programs. It runs them as separate processes and reads what they print:

| Program | Job |
| --- | --- |
| [legendary](https://github.com/Heroic-Games-Launcher/legendary) | Epic sign-in, library, and downloads |
| [gogdl](https://github.com/Heroic-Games-Launcher/heroic-gogdl) | GOG sign-in and downloads |
| [umu-launcher](https://github.com/Open-Wine-Components/umu-launcher) | Running games with Proton outside Steam |

The window calls Rust through the commands in `commands.rs`. Rust answers with events: `store://sign-in`, `install://status`, and `game://session`. On the interface side, all of that goes through `src/lib/backend.ts`.

Epic downloads get some extra code. legendary can wait forever on a server that has gone silent, so we replace its download worker with our own. It moves to the next server after five seconds without data. Before a download over 200 MB, Coundition also times each of Epic's servers for about a second and starts with the fastest.

### Where things are

```
src/                     the interface
  components/            one folder per part of the window
  composables/           shared state: library, downloads, sessions, settings
  lib/                   backend calls, menus, shortcuts, formatting
src-tauri/
  src/commands.rs        every command the interface can call
  src/downloads.rs       the download queue
  src/runner.rs          starts and stops games through umu
  src/epic/, src/gog/    one folder per store
  engine/                Python that runs inside legendary
scripts/                 downloads the pinned programs
```

### Adding a store

A store is a folder next to `epic/` and `gog/` that covers sign-in, the library, installing, and playing. Add it to the `Store` enum in `stores.rs`, and the compiler points you to every `match` that needs a new arm. It won't remind you about `Store::ALL` and `Store::of`, so update those by hand. The interface needs its name and icon in `src/lib/stores.ts` (add it to `connectable` too) and its id in `src/types/game.ts`. Open an issue before you start so we can agree on the approach.

## Files on your disk

Games go to `~/Games` unless you pick another folder. Everything else is in `~/.local/share/coundition`:

| Path | Contents |
| --- | --- |
| `settings.json` | Your settings |
| `epic/`, `gog/` | Sign-ins and install records |
| `prefixes/<store>/<game>/` | The Proton prefix of each game, sometimes with its saves |
| `redist/` | Libraries that GOG games share |
| `logs/` | The last run and the last download of each game |
| `cache/` | Library lists and game details |

`epic/` and `gog/` hold your login tokens. Never attach them to an issue.

A development build uses the same folder as an installed one. To test with a clean one, start the app in its own session:

```sh
XDG_DATA_HOME=/tmp/coundition-test dbus-run-session pnpm tauri dev
```

It needs `dbus-run-session` because only one copy of Coundition runs per desktop session. Close any other `pnpm tauri dev` first, since both use port 1420.

## Reporting a bug

Open an issue with your distro, the game, the store it's from, and what you did before it broke. Add the game's log: right-click the game and choose **Open log**. Download logs are in the `logs` folder and end in `-download.log`. Read a log through and take out any login codes before you post it.

Security problems go through the private form in [SECURITY.md](SECURITY.md).

## Contributing

Small fixes can go straight to a pull request. [CONTRIBUTING.md](CONTRIBUTING.md) lists the checks to run first. The programs we ship and their licences are in [THIRD_PARTY.md](THIRD_PARTY.md).
