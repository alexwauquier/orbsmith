<p align="center">
  <img src="assets/logo.svg" alt="" width="128" height="128">
</p>

<h1 align="center">Orbsmith</h1>

Desktop app that launches stand-in processes named after game executables, so that software detecting running games sees them as launched.

> [!IMPORTANT]
> Orbsmith is not affiliated with any software or game publisher.

> [!WARNING]
> Using Orbsmith may go against the terms of service of the software that detects running games. Use it at your own risk.

![Orbsmith with two games running](docs/screenshots/main.png)

<sub>Orbsmith is not affiliated with any of the games shown.</sub>

## Installation

Orbsmith runs on Windows 10 and 11 and on Linux (x64). Download it from the [Releases](https://github.com/alexwauquier/orbsmith/releases) page.

### Windows

Run `Orbsmith_<version>_x64-setup.exe`. Releases are not code-signed, so SmartScreen shows a warning: click **More info**, then **Run anyway**. An `.msi` is also available for deployment with Windows Installer.

### Linux

- Debian, Ubuntu: `sudo apt install ./Orbsmith_<version>_amd64.deb`
- Fedora: `sudo dnf install ./Orbsmith-<version>-1.x86_64.rpm`
- Others: make `Orbsmith_<version>_amd64.AppImage` executable (`chmod +x`), then run it. It may need FUSE 2 (`libfuse2` on Ubuntu).

On GNOME, the tray icon needs the AppIndicator extension, which Ubuntu ships by default. Without it, launch Orbsmith again to reopen a hidden window.

### Verifying a download

Every release file has a build provenance attestation, which proves it was built from this repository. Check it with the [GitHub CLI](https://cli.github.com) 2.49 or later:

```sh
gh attestation verify Orbsmith_<version>_x64-setup.exe -R alexwauquier/orbsmith
```

## Usage

1. Search for a game and click **Start**.
2. Enter how long it should run, then click **Start now**. It stops on its own when the time is up.

|                      Start a game                      |                              Queue                               |                          History                          |
| :----------------------------------------------------: | :--------------------------------------------------------------: | :-------------------------------------------------------: |
| ![The start dialog](docs/screenshots/start-dialog.png) | ![The queue, running its first game](docs/screenshots/queue.png) | ![The history of past runs](docs/screenshots/history.png) |

- **Running**: see the time left, change a timer or stop a game.
- **Queue**: click **Add to queue** to line up several games, then **Start queue** to run them one after another. Pausing keeps the time left. The settings can run them all at once, add a wait between games or vary the times.
- **History**: the last 200 runs, with how long each game ran and how it ended.
- **Favorites**: star a game to keep it at the top and start it from the tray menu.
- **Tray**: closing the window while games or the queue run keeps them running in the system tray.
- **Updates**: Orbsmith tells you when a new version is out, and installs it only if you choose to.

Shortcuts: <kbd>Ctrl</kbd>+<kbd>F</kbd> or <kbd>/</kbd> to search, <kbd>↑</kbd> <kbd>↓</kbd> and <kbd>Enter</kbd> to pick a game, <kbd>Esc</kbd> to clear, <kbd>Ctrl</kbd>+<kbd>,</kbd> for the settings.

No account or login is needed. Orbsmith only downloads the public list of games, their icons and its own updates.

## Troubleshooting

- **A game is missing from the list.** Refresh the list with the button in the header. Games detected through their store (such as Steam) instead of an executable can't be simulated.
- **A game runs but is not detected.** Start it again with another **Executable**, if it has several. Detection only works in the official desktop app, not in browsers or third-party clients. On Linux, both apps must run as the same user.
- **My antivirus warns about Orbsmith.** Some flag apps that are not code-signed. You can [verify your download](#verifying-a-download).
- **Something else.** [Open an issue](https://github.com/alexwauquier/orbsmith/issues) and attach `logs/orbsmith.log` from the data folder.

## Data and uninstalling

Everything is stored in `%APPDATA%\Orbsmith` on Windows and `~/.local/share/orbsmith` on Linux. Uninstalling keeps this folder, unless you tick **Delete the application data** in the `setup.exe` uninstaller. Delete it by hand otherwise.

## Development

Built with [Tauri 2](https://tauri.app), [Svelte 5](https://svelte.dev), [Tailwind CSS 4](https://tailwindcss.com) and [shadcn-svelte](https://shadcn-svelte.com). You need Node.js 24+, pnpm, Rust 1.92+ and the [Tauri system prerequisites](https://tauri.app/start/prerequisites/).

- `src/`: the Svelte frontend
- `src-tauri/`: the Tauri app
- `crates/core/`: the game list, process management, queue and saved data
- `crates/dummy/`: the stand-in process launched under each game's executable name

```sh
pnpm install       # install dependencies
pnpm tauri dev     # run the app in development mode
pnpm check         # type-check
pnpm lint          # lint the code
pnpm format        # format the code
pnpm test          # run the frontend tests
cargo fmt --all    # format the Rust code
cargo clippy --workspace --all-targets
cargo test --workspace

# build the installers, without the signed updater files
pnpm tauri build -c '{"bundle":{"createUpdaterArtifacts":false}}'
```

### Releases

Pushing a `v*` tag builds and signs the packages and attaches them to a draft GitHub release. The tag must match the version in `package.json`, `Cargo.toml`, `src-tauri/tauri.conf.json` and the newest release in `src-tauri/linux/io.github.alexwauquier.orbsmith.metainfo.xml`. Publish it as a full release: the updater ignores pre-releases.

## License

Released under the [MIT License](LICENSE).
