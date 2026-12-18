# tern-yazi

[中文](README.zh-CN.md)

A native Tern file browser powered by Yazi.

![tern-yazi preview](assets/preview.png)

## Overview

`tern-yazi` connects [Yazi](https://github.com/sxyazi/yazi) to the [Tern](https://stencil.so/) terminal emulator without patching either. Run `yazi` in a Tern pane: the launcher keeps the real Yazi on an invisible PTY and draws the browser on that same pane's program surface with Tern's native UI. Nothing is moved, parked or split; `q` returns the shell prompt.

- **Native UI**: three Miller columns with independent scrolling, a path bar, tabs and a status footer, all declarative Tern UI with no web view or ANSI scraping.
- **Rich previews**: syntax-highlighted code, Markdown, Mermaid diagrams, raster/SVG images, PDF first-page covers, archive listings, and interactive text 3D models (VRML, X3DV, OBJ, ASCII STL/PLY, glTF with embedded buffers, USDA).
- **Yazi keys**: upstream bindings (`j/k`, `h/l`, `gg/G`, `/`, `?`, `f`, `Space`, `v`, `y`, `x`, `p`, `d`, `a`, `r`, tabs) drive the real Yazi, including recursive search (`s`/`S`), the fzf and zoxide jumps (`z`/`Z`) and the task manager (`w`). The remaining defaults are native too: the `,` sort and `m` linemode prefixes, `gh`/`gc`/`gd`/`g Space`/`gf`, `t r` tab rename, `D` permanent delete, `O` opener picker, `Tab` spot, bulk rename with a selection, and `~`/F1 for a help layer. Pending prefixes show their continuations in the dock.
- **Like Yazi**: input lines follow Yazi's vi keymap (Esc for normal mode, Esc again cancels), Ctrl+Z suspends the browser until `fg`, `q`/`Q` quit through Yazi and ask first while tasks run, `--chooser-file` picks files with Enter/`o`, and Yazi notifications appear as notices.
- **Tern actions**: `o`/Enter open files in Tern file blocks (the whole selection when there is one), `W` opens a terminal below in the current directory, and `cc`/`cd`/`cf`/`cn` copy the path, directory, name or stem to the clipboard.
- **Shell**: `:` and `;` hand a command to Yazi's `shell` with its macros such as `%h` and `%s`. As in Yazi, `:` runs in the pane in the foreground and its output stays in the scrollback; `;` runs as a background task whose log the task manager shows.
- **Layout themes**: 8 themes (`Current`, `Aurora Glass`, `Editorial Paper`, `Amber Ledger`, `Blueprint Draft`, `Brutalist Block`, `Zen Minimal`, `Swiss Grid`) chosen with `T` inside the browser. Each theme is a standalone stylesheet in `themes/<id>.css`; see [DEVELOPMENT.md](DEVELOPMENT.md#layout-themes) to customize or add one.

## Themes

Press `T` in the browser to preview the layout themes live; Enter keeps the choice. Every theme follows Tern's light and dark appearance.

| Theme | Light | Dark |
| --- | --- | --- |
| Current | <img src="assets/theme-current-light.png" width="380" alt="Current light"> | <img src="assets/theme-current-dark.png" width="380" alt="Current dark"> |
| Aurora Glass | <img src="assets/theme-aurora-light.png" width="380" alt="Aurora Glass light"> | <img src="assets/theme-aurora-dark.png" width="380" alt="Aurora Glass dark"> |
| Editorial Paper | <img src="assets/theme-editorial-light.png" width="380" alt="Editorial Paper light"> | <img src="assets/theme-editorial-dark.png" width="380" alt="Editorial Paper dark"> |
| Amber Ledger | <img src="assets/theme-amber-light.png" width="380" alt="Amber Ledger light"> | <img src="assets/theme-amber-dark.png" width="380" alt="Amber Ledger dark"> |
| Blueprint Draft | <img src="assets/theme-blueprint-light.png" width="380" alt="Blueprint Draft light"> | <img src="assets/theme-blueprint-dark.png" width="380" alt="Blueprint Draft dark"> |
| Brutalist Block | <img src="assets/theme-brutalist-light.png" width="380" alt="Brutalist Block light"> | <img src="assets/theme-brutalist-dark.png" width="380" alt="Brutalist Block dark"> |
| Zen Minimal | <img src="assets/theme-zen-light.png" width="380" alt="Zen Minimal light"> | <img src="assets/theme-zen-dark.png" width="380" alt="Zen Minimal dark"> |
| Swiss Grid | <img src="assets/theme-swiss-light.png" width="380" alt="Swiss Grid light"> | <img src="assets/theme-swiss-dark.png" width="380" alt="Swiss Grid dark"> |

## Requirements

- Linux (x86_64) or macOS (Apple Silicon)
- [Tern](https://stencil.so/) >= 0.7.0
- [Yazi](https://github.com/sxyazi/yazi) & `ya` >= 26.9.1
- Rust & Cargo (to compile the launcher)
- A Nerd Font installed for file glyphs

## Installation

```sh
git clone https://github.com/mechanicpanic/tern-yazi.git
cd tern-yazi
sh install.sh --real /usr/bin/yazi   # Homebrew on macOS: --real /opt/homebrew/bin/yazi
export PATH="$HOME/.local/bin:$PATH"

mkdir -p "$HOME/.config/yazi/plugins"
ln -s "$PWD/yazi-plugin/tern.yazi" "$HOME/.config/yazi/plugins/tern.yazi"

# Optional: the "Yazi: Open File Browser" palette entry and Ctrl+Alt+Y
tern plugin link "$PWD"
```

Enable the Yazi plugin in your `~/.config/yazi/init.lua`:

```lua
require("tern"):setup()
```

On macOS the wrapper must come before `/opt/homebrew/bin` on the `PATH` your Tern shells see. The installer records the path you pass to `--real` as is, so a Homebrew upgrade of Yazi keeps working.

### Usage

- **Inside Tern**: run `yazi` in any shell pane; the browser takes over that pane until `q`. The palette entry or Ctrl+Alt+Y opens a new pane to the right running the browser in the focused pane's directory.
- **Outside Tern**: the wrapper runs your original Yazi with all arguments passed through.

### macOS port

This fork adds macOS to [Liushenwuzhu-Alpaca/tern-yazi](https://github.com/Liushenwuzhu-Alpaca/tern-yazi). The differences from Linux:

- The no-replace rename uses `renamex_np(RENAME_EXCL)` instead of `renameat2(RENAME_NOREPLACE)`.
- macOS has no child subreaper: descendants orphaned when Yazi's process group stops are reaped by launchd.
- Inbox cleanup lists the pinned directory through its descriptor (`fdopendir`) on both systems, not `/proc/self/fd`.
- Without `XDG_RUNTIME_DIR` the inbox is `/private/tmp/tern-yazi` (macOS `/tmp` is a symlink, and the inbox path is opened without following symlinks).
- The installer falls back to `shasum -a 256` and no longer needs GNU `readlink -m`.
- The real-GUI interaction suite (`launcher/tests/interaction.rs`) reads `/proc` and the Wayland/X11 clipboard, so it builds on Linux only. Unit tests and clippy run on both.

## License

[MIT](LICENSE)
