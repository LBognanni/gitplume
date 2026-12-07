# 🪶GitPlume

A fast terminal app for reviewing and staging your Git changes. See what you
changed, read it as a syntax-highlighted diff with the whole file around it,
and stage or discard it, without leaving the terminal.

- **Full-context diffs**: every change is shown inside the complete file,
  highlighted for a wide range of languages, and `n` / `p` jump between changes.
- **Stage, unstage, or discard** whole files, one at a time or checked in bulk.
  Discarding always asks first.
- **History**: browse the last 100 commits on your branch and open the diff of
  any file they changed.
- **Files**: browse every file in the repository, preview it with highlighting,
  or jump to one by name.
- **Images**: PNG, JPEG, GIF, and WebP files show as pictures in the Files
  preview, and changed images show as they are now in the Changes tab.
- **Live**: the status and history update on their own as you edit, commit, or
  switch branches.
- **Keyboard and mouse**: click, hover for row actions, drag dividers to
  resize panes, and select text to copy it.
- **One small binary** that starts instantly.

## Install

On Linux or macOS:

```bash
curl -fsSL https://github.com/LBognanni/gitplume/releases/latest/download/install.sh | sh
```

This installs `gitplume` to `~/.local/bin`. Set `GITPLUME_INSTALL_DIR` on `sh`
to install somewhere else.

You need Git and a [Nerd Font](https://www.nerdfonts.com/) in your terminal.
With a Rust toolchain, you can also install it from crates.io:
`cargo install --locked gitplume`.

gitplume used to be called gitpane. Upgrading? Delete the old `gitpane` binary
from `~/.local/bin`, or run `uv tool uninstall gitpane` if you had the Python
version.

### Recommended terminal

gitplume works in any modern terminal, but looks best in
[Ghostty](https://ghostty.org/), where images show at full resolution and stay
correctly layered under popups. Other terminals with the Kitty graphics
protocol should work much the same. Elsewhere, images are drawn with colored
half-block characters: recognizable, but blurry.

## Usage

Run `gitplume` inside a Git repository.

The **Changes** tab lists staged files, unstaged files, and recent commits.
Select a file to see its diff, or a commit to see the files it changed. The
**Files** tab shows the repository below the directory you started in; select
a file to preview it. The **Find** tab searches file contents: type in the
Find box (at least 3 characters) and optionally a comma-separated Filter of
glob patterns (e.g. `*.rs, src/**`), then click a result to open that file at
the matching line. Press `h`, `?`, or `F1` for the keyboard shortcuts.

## Controls

| Control | Action |
| --- | --- |
| Up/Down or `j` / `k` | Move the selection, or scroll the focused viewer |
| Left/Right | Collapse / expand a commit or folder, or scroll sideways |
| PageUp/PageDown, Home/End | Scroll the focused viewer by a page, or to the top / bottom |
| Tab / Shift+Tab | Move focus to the next / previous pane |
| Enter or click | Open a file's diff or preview, or expand / collapse a commit or folder |
| `1` / `2` / `3` or click a tab | Switch to the Changes / Files / Find tab |
| `n` / `p` or click `↓` / `↑` above the diff | Next / previous change |
| `t` | Jump to a file by name (Files tab) |
| `e` | Edit the open file in an external editor |
| Ctrl+F | Find in files |
| Space or click `[ ]` | Check or uncheck a file for a bulk action |
| `s` | Stage or unstage the focused file |
| `d` | Discard the focused unstaged file, after confirmation |
| Hover a file, click `↑` / `↓` / `↶` | Stage, unstage, or discard that file |
| Section-header `↑` / `↓` / `↶` | Stage, unstage, or discard all checked files |
| Drag a divider | Resize the panes |
| Drag across a viewer | Select text and copy it to the clipboard |
| Mouse wheel (Shift for sideways) | Scroll the list or viewer under the pointer |
| `r` | Refresh everything, including the Files tab |
| `w` | Toggle line wrapping |
| `h` / `?` / F1 | Show or close the keyboard shortcuts |
| Esc | Close a popup |
| `q` or Ctrl+C | Quit |

## External editor

Open a file in any tab and press `e` to edit it externally.
Gitplume hands over the whole terminal and returns when the editor exits,
then reloads the diff or preview. It uses the same editor as Git
(`git var GIT_EDITOR`: `GIT_EDITOR`, `core.editor`, `VISUAL`, `EDITOR`),
falling back to `nano`. Set `GITPLUME_EDITOR` to override it for gitplume only:

```bash
GITPLUME_EDITOR='nvim' gitplume
GITPLUME_EDITOR='code --wait' gitplume
```

Binary files, including images, are not opened in the editor.
Quoted command arguments are supported; shell expansions and operators are not.
The file path is appended as a separate argument. GUI editors need their wait
option so gitplume resumes only after editing is finished.

## Limitations

gitplume stages whole files only: no hunk or line staging yet. It doesn't
make commits, resolve conflicts, handle renames, or preview binary files other
than images. Changed images show only their current version, not a
before-and-after comparison, and images in History are not shown. An open file
preview does not reload if its own file changes underneath it; reselect it to
see the current content.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

GNU GPL v3; see [LICENSE](LICENSE).
