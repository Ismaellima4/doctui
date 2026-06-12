# doctui

A terminal user interface for Docker, inspired by Docker Desktop.
Built with [ratatui](https://github.com/ratatui/ratatui) and [bollard](https://github.com/nabokihms/bollard).

## Features

- **Running** tab – containers currently running
- **All** tab – every container (running + stopped)
- **Images** tab – locally stored images
- **Logs** view – scrollable output per container
- **Mounts** view – inspect volumes/binds attached to a container
- Keyboard-driven navigation, no mouse required
- Start, stop and remove containers; remove images

## Install

```bash
cargo install doctui
```

## Usage

```bash
doctui
```

Or from source:

```bash
cargo run
```

Requires the Docker daemon to be running and accessible via its default socket (`/var/run/docker.sock`).

## Keyboard Shortcuts

| Key | Action |
|-----|--------|
| `Tab` / `←` `→` | Switch between tabs |
| `1` `2` `3` | Jump to Running / All / Images tab |
| `↑` `↓` | Navigate lists |
| `r` | Refresh current list |
| `s` | Start selected container |
| `t` | Stop selected container |
| `d` | Remove selected container / image |
| `l` | View logs of selected container |
| `v` | View mounts of selected container |
| `PgUp` / `PgDn` | Scroll faster in logs/info views |
| `Esc` / `q` | Go back / quit |
| `?` | Open this help screen |

## Project Structure

```
src/
├── main.rs          # Entry point, async event loop, action dispatch
├── app.rs           # App state, enums, keyboard handler
├── tui.rs           # Terminal init/restore (crossterm)
├── event.rs         # Background thread reading keyboard input
├── util.rs          # Shared helpers (e.g. fmt_duration)
├── docker/
│   ├── mod.rs
│   ├── client.rs    # Docker daemon connection
│   └── actions.rs   # Docker API operations
└── ui/
    ├── mod.rs       # Layout, tab bar, footer
    ├── containers.rs # Shared container table renderer
    ├── images.rs    # Image table renderer
    ├── logs.rs      # Log viewer
    ├── volumes.rs   # Mounts/volumes viewer
    └── help.rs      # Keyboard shortcuts reference
```
