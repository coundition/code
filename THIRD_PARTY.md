# Other people's work in Coundition

Three programs ship with the app, unchanged, and run on their own:

- legendary 0.20.43, GPL-3.0, [source](https://github.com/Heroic-Games-Launcher/legendary/tree/0.20.43)
- heroic-gogdl 1.4.1, GPL-3.0, [source](https://github.com/Heroic-Games-Launcher/heroic-gogdl/tree/v1.4.1)
- umu-launcher 1.4.4, GPL-3.0, [source](https://github.com/Open-Wine-Components/umu-launcher/tree/1.4.4)

Four files of ours load parts of legendary or umu-launcher, so they are GPL-3.0-only as well: `epic_install.py`, `epic_servers.py`, `epic_worker.py` and `umu_other_store.py` in `src-tauri/engine`. Copyright 2026 Coundition contributors. The licence text is in [src-tauri/engine/LICENSE](src-tauri/engine/LICENSE).

Which games don't support Linux comes from [Are We Anti-Cheat Yet](https://github.com/AreWeAntiCheatYet/AreWeAntiCheatYet) (MIT) and Valve's SteamOS reports. The app downloads both while it runs.

The app is built with Tauri (MIT or Apache-2.0) and Vue (MIT). Icons come from Lucide (ISC), the store and GitHub logos from Simple Icons (CC0-1.0). The name next to the logo is set in Urbanist, copyright 2021 The Urbanist Project Authors, [SIL Open Font License 1.1](https://github.com/coreyhu/Urbanist). Every other library is listed in `src-tauri/Cargo.lock` and `pnpm-lock.yaml`.

The Epic Games, GOG, Steam and GitHub logos are trademarks of their owners, who have nothing to do with this project. The Coundition name and logo belong to this project, so please pick your own if you publish a changed version.
