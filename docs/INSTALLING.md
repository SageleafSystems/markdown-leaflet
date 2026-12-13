# Installing and running

## From source

Install a current Rust toolchain with Cargo, then run:

```sh
cargo run --locked
```

Pass a Markdown file or folder to open it at launch (`markdown-leaflet --help` lists the options):

```sh
cargo run --locked -- path/to/notes
cargo run --locked -- path/to/notes/readme.md
```

**Build without installing:** `cargo build --release --locked` — binary at `target/release/markdown-leaflet`. Linux needs the native libraries `iced` and the file dialogs use; see the CI workflow for the Ubuntu package list.

## Command-line options

| Option | Does |
| --- | --- |
| `-n`, `--new-window`, `--detached` | Opens in a detached window and returns the shell at once. The default for an installed release build |
| `--foreground` | Stays attached to this terminal, streaming logs and responding to Ctrl+C. The default for `cargo run` |
| `--log-level <level>` | `error`, `warn`, `info`, `debug` or `trace`; overrides `RUST_LOG` |
| `--log-format <format>` | `text` (default) or `json` |
| `--log-verbosity <verbosity>` | `terse` (default: one line per event) or `verbose` (today's full field dump); overrides `[logging]` in the config file |
| `--log-file <path>` | Writes logs to this file instead of the default log directory, with no rotation |
| `--no-file-log` | Disables persistent file logging |
| `--quiet` | Suppresses non-error terminal output |
| `--show-log-path` | Prints the log directory and exits |
| `--theme <name>` | Uses `system`, `slate`, `harbor`, `nightfall`, `linen` or `paper` for this run only; nothing is saved |
| `--config-path` | Prints the config file's path |

Logs always go to a rotating file (daily, 7 days retained) under the platform's log directory
(`--show-log-path` prints it), unless `--no-file-log` is given. A detached launch (the default
release-build behavior) waits for the new window to confirm it started before returning the
shell; a startup failure is reported with a nonzero exit code instead of silently leaving a dead
process behind.

## Installing a launcher

To install a user-local executable in `~/.local/bin`, run:

```sh
./scripts/install.sh
```

The script builds a release binary and replaces any previous copy installed at that location.

| Task | Command |
| --- | --- |
| Remove the user-local install | `./scripts/install.sh remove` (or `uninstall`) |
| Install to a different prefix | `PREFIX=/some/path ./scripts/install.sh` — binary lands in its `bin/` subdirectory; use the same `PREFIX` to remove it |
| Install system-wide (all users) | `./scripts/install.sh global` — builds as you, then uses `sudo` to install into `/usr/local` |
| Remove the system-wide install | `./scripts/install.sh global-remove` (or `global-uninstall`) |

Put the chosen `bin/` directory on your `PATH` to launch `markdown-leaflet` by name.

**Without the installer:** run `markdown-leaflet install` (or Help → Add to PATH) from any copy of the app. It links the running binary into `~/.local/bin` (macOS and Linux; Windows is not supported yet) and, on Linux, adds an app-menu entry and icon. `markdown-leaflet uninstall` (or Help → Remove from PATH) undoes it. A binary that `install.sh` copied there is never overwritten or removed.

## macOS app bundle

- `./scripts/bundle-macos.sh` builds `target/macos/Markdown Leaflet.app`, ad-hoc signed.
- `./scripts/bundle-macos.sh dmg` also makes a `.dmg` with an Applications shortcut.
- Drag the app to `/Applications` to install it. It then appears under Open With for Markdown files and folders, and opens from Finder or the Dock icon.
- Set `CODESIGN_IDENTITY` to sign with a Developer ID (notarization steps are in the script's header).
- An ad-hoc-signed app opens on the Mac that built it. On another Mac, approve it first in System Settings → Privacy & Security.

## Linux packages

`scripts/bundle-linux.sh` builds a portable AppImage; `scripts/bundle-linux-deb.sh` and `scripts/bundle-linux-rpm.sh` build `.deb`/`.rpm` packages (the latter two need `cargo-deb`/`cargo-generate-rpm` on `PATH`). CI builds and verifies all three on every push — see `docs/CI_ROADMAP.md`.

## Windows portable download

Download `markdown-leaflet-v<VERSION>-windows-x86_64.zip` and its `.sha256` file from the [GitHub release](https://github.com/SageleafSystems/markdown-leaflet/releases) for the version you want. In PowerShell, verify the download before extracting it:

```powershell
$archive = 'markdown-leaflet-v<VERSION>-windows-x86_64.zip'
$expected = (Get-Content "$archive.sha256").Split(' ')[0]
$actual = (Get-FileHash $archive -Algorithm SHA256).Hash
if ($actual -ne $expected) { throw 'Checksum mismatch' }
Expand-Archive $archive -DestinationPath 'Markdown Leaflet'
```

Run `Markdown Leaflet\markdown-leaflet.exe` from the extracted folder, or pass a Markdown file or folder as an argument. This is a portable x86-64 executable, not an installer; it does not add a Start menu entry or file association. Windows may ask you to approve an unsigned app on first launch. The CI smoke test checks `--version` on a Windows runner; the graphical interface still needs a manual desktop check.
