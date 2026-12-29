## 26.1229.4 - 2026-12-29

### Added

- Store, wishlist, and account pages of each connected store inside Coundition, already signed in, as tabs in a bar in the store's colour.
- "On disk" label in the Library, for games that are in your install folder but not installed in Coundition yet.

### Changed

- The first start fits on one screen, with the stores, the install folder, and Covers or List together.
- Settings has four sections: General, Downloads, Shortcuts, and About. Library and Playing are part of General, and Storage is part of Downloads.
- The game panel shows play time, size, and the ProtonDB rating. Version, genres, and developer are in the window behind the game's name.
- The Connectors page shows each store in its own colour, and the store's name opens its games.
- The storage bar on the Downloads page and in Settings > Downloads shows each installed game with its cover.
- The Install window shows the game's cover.
- Game settings shows the game's cover next to its sections.
- Collections in the game menu opens beside the menu when you point at it, and the menu stays open.

### Fixed

- Fixed issue with the Connectors page where the "Use my browser" form moved the store's name and covered the next row in small windows.

## 26.1229.3 - 2026-12-29

### Added

- Install finds a game that is already in the chosen folder, checks its files, and downloads only what is missing or changed.

## 26.1229.2 - 2026-12-29

### Changed

- Coundition installs a new version by itself when you open it, then restarts.

## 26.1229.1 - 2026-12-29

### Added

- Favourites in the game menu, which stay at the top of every list and come first in the tray menu.
- Collections in the game menu and the sidebar, for your own lists of games.
- Hide in the game menu, which takes a game out of the library and keeps it under Hidden in the sidebar.
- Game settings at the end of the game menu, also for games you haven't installed yet, with their own Proton version, performance overlay, and GameMode.
- Launch options in Game settings, including variables and programs in front of `%command%`.
- Update automatically in Game settings, which updates that game as soon as a new version is out and it isn't running.
- Use OpenGL in Game settings, for games that stay black or graphics cards without Vulkan.
- Delete files when you stop a download, or later in the Install window, so the game starts from the beginning.
- Rockstar Games Launcher in the game menu, which opens the launcher of an installed Rockstar game for its settings.
- ProtonDB in the game details, which shows how well a game runs for other Linux players and opens its reports.

### Changed

- The Coundition name next to the logo is set in the Urbanist typeface.
- The tray menu's Downloads entry shows the current download and its progress.
- Updates to the rpm and deb packages install without asking for your password.
- A game you own in several stores has one cover in the Library, and Play or Install asks which copy to use.
- Settings open in a window over the page you are on, with the sections General, Library, Shortcuts, About, Downloads, Storage, and Playing.
- The sidebar has Library and Downloads in place of All games, Installed, Updates, and Downloads.
- All and Installed are a switch above the games, on the Library page and on every store's page.
- Game updates are listed on the Downloads page, each with an Update button, and Update all when there are several.
- Games that are updating say Updating in place of Downloading.
- Settings > Library has the cover size next to the layout and the sort order.
- The Downloads page shows a larger picture of the game, with the speed figures beside a lower chart.
- Settings > Shortcuts lists the keys in compact blocks, and the Settings window is less tall.
- Storage on the Downloads page and the Uninstall window name the store of a game you own in several stores.
- The first start asks for the install folder and Covers or List, then for your stores, with a preview that fills in as you go.
- The Connectors page lists itch.io in place of Steam as the store still in development.

### Fixed

- Fixed issue where the Rockstar Games Launcher showed BUY NOW for games owned on Epic.
- Fixed issue where pausing or stopping a large Epic download got stuck on Pausing.
- Fixed "Steam failed to initialize" issue that stopped Rockstar games from Epic, such as Grand Theft Auto V Enhanced.
- Fixed issue where a running game showed up as `steam_app` with a gear icon in the dock instead of its own name and icon.
- Fixed "does not verify: no signature" issue that stopped updates on Fedora 45.

## 26.1228.1 - 2026-12-28

### Fixed

- Fixed issue where the tray icon was missing after starting a game from a shortcut with Run in the background turned off.

## 26.1227.1 - 2026-12-27

### Added

- Library with the games from every store you connect, in covers or as a list.
- Game downloads with a queue, pause, and resume. Unfinished ones are still there after a restart.
- Automatic Proton setup, with a separate Proton folder for every Windows game.
- Unsupported list for games that can't be played on Linux, for example because of their anti-cheat.
- Game shortcuts for the desktop and the app menu, which start a game without opening the Coundition window.
- Tray icon with a menu to start your installed games.
- Updates tab in Settings, which finds and installs new versions of Coundition.
- Packages for Fedora and openSUSE (rpm), Ubuntu and Debian (deb), and other distributions (AppImage).
