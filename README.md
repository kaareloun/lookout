# Lookout

A fast, good-looking system monitor for Linux and macOS. It does what htop does, in a window:
CPU, memory, swap and load at a glance, and a process list you can filter, sort, view as a tree,
and stop.

![Lookout process list](site/public/screenshots/processes.png)

- **Processes**: sort by any column, filter by name, command, user or PID, switch to a tree view,
  and show only your own processes or everybody else's.
- **Stop a process**: Terminate (SIGTERM) or Kill (SIGKILL), with a confirm step.
- **Resources**: three minutes of CPU, memory, swap and load history, and a tile per core.
- **Rosé Pine**: main, moon and dawn. *System* follows your desktop: a Rosé Pine GTK theme
  picks its own variant, else dark or light from the desktop.
- **Light on the machine**: written in Rust, samples every 1.5 s and only redraws when
  something changes.

Website: <https://lookout.kaarel.dev>

## Install

**Arch Linux** (AUR):

```
yay -S lookout-bin    # prebuilt
yay -S lookout        # builds from source
```

**macOS and Linux** (Homebrew):

```
brew tap kaareloun/lookout https://github.com/kaareloun/lookout
brew install lookout
```

**From source** (Rust 1.88 or newer):

```
cargo install --git https://github.com/kaareloun/lookout
```

Then run `lookout`, or open it from your app launcher.

## Keys

| Key                       | Action                                  |
| ------------------------- | --------------------------------------- |
| `/` or `Ctrl F`           | Filter                                  |
| `↑` `↓` `PgUp` `PgDn`     | Select a process                        |
| `Del` or `F9`             | Terminate the selected process          |
| `Shift Del`               | Kill the selected process               |
| `T` or `F5`               | List or tree                            |
| `K`                       | Show kernel threads (Linux)             |
| `Space`                   | Pause                                   |
| `Alt 1`, `Alt 2`          | Processes, Resources                    |
| `Esc`                     | Clear the filter, then the selection    |

On a Mac, `Backspace` works for `Del`, and `Opt` for `Alt`.

## Screens

![Tree view in Rosé Pine Moon](site/public/screenshots/tree.png)

![Resources in Rosé Pine Dawn](site/public/screenshots/resources.png)

## Develop

```
cargo run                 # this machine
cargo run -- --demo       # made-up processes, for screenshots
cargo test
```

`scripts/shot.sh <out.png> [args]` takes a screenshot on Hyprland. `scripts/release.sh 0.2.0`
publishes a release: GitHub, the AUR and the Homebrew formula update from CI.

The website is in `site/` (TanStack Start, pre-rendered to static HTML).

## License

MIT
