# Coundition

[![check-app](https://github.com/coundition/code/actions/workflows/check-app.yml/badge.svg)](https://github.com/coundition/code/actions/workflows/check-app.yml)

Coundition is a desktop launcher for Linux that puts your Epic Games and GOG libraries in one window. It downloads the games, keeps them updated, and runs the Windows ones through Proton.

The interface is Vue 3 and TypeScript. The backend is Rust, and [Tauri 2](https://v2.tauri.app) holds the two together.

## Install it

Get the newest version from the [releases page](https://github.com/coundition/code/releases/latest). It runs on 64-bit Intel and AMD computers and needs Python 3.

| Your system | File |
| --- | --- |
| Fedora, openSUSE | `Coundition.rpm` |
| Ubuntu, Debian, Linux Mint | `Coundition.deb` |
| Any other distribution | `Coundition.AppImage`. Make it executable before you open it |

Coundition tells you when there is a new version and installs it for you. What changed is in the [changelog](CHANGELOG.md).

## Build it

To run Coundition from source you need:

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
| `pnpm rules` | Checks file length, shared buttons and colours, and stray comments |
| `pnpm typecheck` | Checks the TypeScript and Vue code |
| `cargo test --lib` | Runs the Rust tests, from `src-tauri` |
| `pnpm tools` | Downloads the pinned programs without starting the app |
| `pnpm tauri build --bundles deb` | Builds a `.deb` in `src-tauri/target/release/bundle`. On Ubuntu it also needs `libayatana-appindicator3-dev` |

`pnpm dev` on its own serves the interface with no backend behind it, so you won't get far with it in a normal browser.

## How it works

Coundition leaves most of the store work to other programs: [legendary](https://github.com/Heroic-Games-Launcher/legendary) for Epic, [gogdl](https://github.com/Heroic-Games-Launcher/heroic-gogdl) for GOG, and [umu-launcher](https://github.com/Open-Wine-Components/umu-launcher) for Proton. It runs them as separate processes and reads what they print.

The window calls Rust through the commands in `src-tauri/src/commands/`. Rust answers with events: `store://sign-in`, `install://status`, and `game://session`. On the interface side, all of that goes through `src/lib/backend.ts`.

Epic downloads get some extra code. legendary can wait forever on a server that has gone silent, so we replace its download worker with our own. It moves to the next server after five seconds without data. Before a download over 200 MB, Coundition also times each of Epic's servers for about a second and starts with the fastest.

### Where things are

```
src/                     the interface
  components/            one folder per part of the window, shared pieces in ui/
  composables/           shared state: library, downloads, sessions, settings
  lib/                   backend calls, menus, shortcuts, formatting
src-tauri/
  src/commands/          every command the interface can call, one file per topic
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
| `icons/` | Game icons for the shortcuts |
| `logs/` | The last run and the last download of each game |
| `cache/` | Library lists, game details, and which games don't support Linux |

A game with a shortcut also has `coundition-<store>-<game>.desktop`, in `~/.local/share/applications` and in your desktop folder. It runs `coundition --play <game>`, which starts the game without opening the window. Uninstalling the game deletes both.

`epic/` and `gog/` hold your login tokens. Never attach them to an issue.

A development build uses the same folder as an installed one. To test with a clean one, start the app in its own session:

```sh
XDG_DATA_HOME=/tmp/coundition-test dbus-run-session pnpm tauri dev
```

It needs `dbus-run-session` because only one copy of Coundition runs per desktop session. Close any other `pnpm tauri dev` first, since both use port 1420.

## Reporting a bug

Open **Settings > About** in the app and press **Report a problem**. The form asks for your system details, which you can copy from the same page. Add the game's log too: right-click the game and choose **Open log**. Download logs are in the `logs` folder and end in `-download.log`. Read a log through and take out any login codes before you post it.

Security problems go through the private form in [SECURITY.md](SECURITY.md).

## Contributing

Small fixes can go straight to a pull request. [CONTRIBUTING.md](CONTRIBUTING.md) lists the checks to run first. The programs we ship and their licences are in [THIRD_PARTY.md](THIRD_PARTY.md).
