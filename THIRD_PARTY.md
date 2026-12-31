# Other people's work in Coundition

Four programs ship with the app, unchanged, and run on their own:

- legendary 0.20.43, GPL-3.0, [source](https://github.com/Heroic-Games-Launcher/legendary/tree/0.20.43)
- heroic-gogdl 1.4.1, GPL-3.0, [source](https://github.com/Heroic-Games-Launcher/heroic-gogdl/tree/v1.4.1)
- umu-launcher 1.4.4, GPL-3.0, [source](https://github.com/Open-Wine-Components/umu-launcher/tree/1.4.4)
- heroic-epic-integration 0.4, MIT, [source](https://github.com/BananaWorks07/heroic-epic-integration/tree/v0.4)

Nine files of ours load parts of legendary, heroic-gogdl or umu-launcher, or are loaded together with them, so they are GPL-3.0-only as well: `epic_install.py`, `epic_saves.py`, `epic_servers.py`, `epic_worker.py`, `found_files.py`, `gog_install.py`, `gog_saves.py`, `save_files.py` and `umu_other_store.py` in `src-tauri/engine`. Copyright 2026 Coundition contributors. The licence text is in [src-tauri/engine/LICENSE](src-tauri/engine/LICENSE).

Which games don't support Linux comes from [Are We Anti-Cheat Yet](https://github.com/AreWeAntiCheatYet/AreWeAntiCheatYet) (MIT) and Valve's SteamOS reports. The app downloads both while it runs.

How well a game runs for other players comes from [ProtonDB](https://www.protondb.com), whose reports are under the [Open Database License](https://opendatacommons.org/licenses/odbl/). The app asks for one game at a time, when you select it.

The app is built with Tauri (MIT or Apache-2.0) and Vue (MIT). Icons come from Lucide (ISC), the store, Rockstar Games and GitHub logos from Simple Icons (CC0-1.0). The name next to the logo is set in Urbanist, copyright 2021 The Urbanist Project Authors, [SIL Open Font License 1.1](https://github.com/coreyhu/Urbanist). Every other library is listed in `src-tauri/Cargo.lock` and `pnpm-lock.yaml`.

The Epic Games, GOG, itch.io, Rockstar Games and GitHub logos are trademarks of their owners, who have nothing to do with this project. The Coundition name and logo belong to this project, so please pick your own if you publish a changed version.

## heroic-epic-integration

MIT License

Copyright (c) 2025 Etaash Mathamsetty

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
