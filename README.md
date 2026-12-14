# rust-vim

A terminal editor that reimplements Vim's editing model in Rust. The editing engine is synchronous and performs no I/O, so the result of any key sequence can be compared mechanically against a pinned Vim 8.2.3995 to verify compatibility.

Goals:

- Everyday Normal, Insert, Visual, and Ex operations produce the same results as Vim.
- Multibyte text, particularly Japanese, is edited and displayed correctly.
- Input lag stays imperceptible even in large files.
- Saving and crash recovery never lose data.

Scope is a personal-use terminal editor with Vim's editing model, not a Neovim replacement. Verification covers Linux only; macOS and Windows are outside the 1.0 verification scope. Intentional deviations from Vim are listed in [docs/known-differences.md](docs/known-differences.md).

## Getting started

Run `rust-vim` without a file for a quick key reference. Run
`rust-vim --guide notes.txt` for a status line that follows the active
window, mode and available editing commands. The guide sets `laststatus=2`
before loading your configuration. Use `:set laststatus=1` to hide the
single-window status line. Use `rust-vim -- --guide` to edit a file named
`--guide`.

Run `rust-vim --git-diff` inside a Git repository to review unstaged
changes in a read-only, color-coded view. Limit the snapshot to specific
paths with `rust-vim --git-diff -- src/ README.md`. At 120 columns or more,
the old and new versions appear side by side. Narrower terminals show a
unified diff with old and new line numbers when space permits. Press `s`
to switch layouts at widths of 64 columns or more. A brighter background
marks the changed portion of paired lines. On added and removed lines,
`→` marks tabs and `·` marks trailing spaces.

Press `f` for a list of changed files with line counts and a preview.
Use `j`/`k` to select a file, `Enter` to open its diff, or `Esc` to return
to your original position. Press `/` from either view to filter paths
as you type. Use the arrow keys to select a match. In the diff, `[` and
`]` jump to the previous and next file.

Use `n`/`p` to jump between hunks, `j`/`k` to scroll, `PageDown`/`PageUp` to
page, `g`/`G` to jump to the start or end, and `q` to quit. This view skips
editor configuration and history.

Press `i` to type and `Esc` to return to Normal mode. Type `/text` and
press Enter to search, then `n` for the next match. Run `:w` to save
(use `:w filename` for an unnamed buffer) and `:q` to quit. In narrow
windows `[+]` means unsaved changes and `[RO]` means read-only.

## File tree

Press **F3** in Normal mode, run `:Explorer` or search for `tree` in the
command palette. Start with the tree open using `rust-vim --explorer`.
The left pane lists the working directory, with directories first. It
hides Git metadata and does not follow directory symlinks.

Press `?` in the tree for shortcuts. Closing and reopening it restores
the expanded folders, selection and width for this session.

| Key | Action |
| --- | --- |
| `j` / `k` or ↓ / ↑ | Move to the next or previous entry |
| `h` / `l` or ← / → | Collapse or move to the parent, expand or enter |
| `g` / `G` | Jump to the first or last entry |
| Ctrl-U / Ctrl-D, PageUp / PageDown | Move half a page or a full page |
| `Enter` | Toggle a folder or open the file in the active editor window |
| `s` / `v` / `t` | Open a file in a horizontal split, vertical split or new tab |
| `/` | Filter the visible paths, ignoring case |
| `f` | Expand the path to the current file and select it |
| `.` / `C` | Toggle dotfiles or collapse all folders |
| `+` / `-` | Widen or narrow the pane |
| `r` | Refresh files and Git status |
| Ctrl-X →, `Tab`, `Esc` or Ctrl-W l | Return to editing with the tree visible |
| Ctrl-X ← or Ctrl-W h | Focus the tree from the leftmost editor window |
| `q` | Close the focused tree |

While filtering, use ↑ / ↓ or Ctrl-P / Ctrl-N to choose a match. Enter
opens a file or selects a folder in the tree. Esc restores your previous
position. The path below the list distinguishes files with the same name.

A dot marks the current file and changes to `+` for unsaved edits. Git
markers on the right include `M` for modified, `A` for added and `?` for
untracked. The tree hides below 40 columns or five rows. To use Ctrl-B for
the tree, add `nnoremap <C-B> :Explorer<CR>` to your configuration.

## Command-line completion

Press Tab after `:` to complete command names, options, file paths or
theme names. For example, try `:pa` then Tab for `:palette`, or
`:colo sol` then Tab to choose a Solarized theme. When several matches
exist, Tab cycles forward and Shift-Tab cycles backward. Enter runs the
command. Use `:set nowildmenu` to hide the candidate row. A clean start
with `-u NONE` keeps Vim's original completion defaults.

## Command palette

Press **F2** in Normal mode or run `:palette`. Type a command, an action
such as `save`, or a theme name such as `nord`. Matching ignores case and
allows gaps, so `vspl` finds `:vsplit`. Use the arrow keys or Ctrl-N and
Ctrl-P to select a result. Press Enter to run it. Entries marked `...`
open the command line for arguments or confirmation. Tab lets you edit
any selection first. Ctrl-U clears the search and Esc cancels it.

## Color schemes

The default **sumi** theme pairs an ink background with turquoise accents
and vermilion keywords. Try `rust-vim --theme nord main.rs` or
`rust-vim --git-diff --theme solarized-light`. In the diff view, press
`t` to cycle through schemes in the order shown by `rust-vim --list-themes`.

The built-in 256-color interpretations are `catppuccin` (Mocha),
`dracula`, `gruvbox`, `monokai`, `nord`, `one-dark`, `solarized-dark`,
`solarized-light` and `tokyo-night`. Use `classic` for the original terminal
colors. A clean start with `-u NONE` uses `classic` unless you specify a theme.

In the editor, run `:colorscheme` to see the current name, or type
`:colo ` and press Tab to complete a name. Use `:colorscheme default`
to restore `sumi`. Selecting a scheme resets syntax overrides. To keep
a scheme and customize it, put the commands in this order in
`~/.config/rust-vim/init.vim`:

```vim
colorscheme gruvbox
highlight Comment cterm=italic ctermfg=246
```

## Status

Milestones M0–M5 have met their exit criteria. See [docs/progress.md](docs/progress.md) for the latest verification results and [docs/human-verification.md](docs/human-verification.md) for items awaiting manual checks.

After M5 the everyday command vocabulary was added ([plan and results](docs/everyday-vocabulary-plan.md)): `f` `F` `t` `T` `;` `,`, `E` `ge` `gE`, `%`, `*` `#`, `H` `M` `L`, `{` `}`, `Ctrl-F` `Ctrl-B` `Ctrl-E` `Ctrl-Y` and the `z` scroll commands, `>` `<`, `Ctrl-A` `Ctrl-X`, `gv`, `gi`, `R`, Visual `o` `J` `~` `U` `r` `p`, the `iW` `i'` `` i` `` `i[` `i{` `i<` `ip` text objects (and their `a` forms), `autoindent`, Insert `Ctrl-W` `Ctrl-U` `Ctrl-T` `Ctrl-D` `Ctrl-R` `Ctrl-O`, `softtabstop`/`smarttab`, and keyword completion with `Ctrl-N`/`Ctrl-P` and a candidate menu.

From inside an expression or block, use `[(` or `[{` to reach an enclosing
opening parenthesis or brace, and `])` or `]}` to reach its closing boundary.
Add a count to reach an outer boundary. For example, `d])` deletes up to the
closing parenthesis, leaving it in place. In conditional compilation blocks,
`[#` and `]#` visit branch directives, skipping nested conditional groups.
Operators use whole lines with these two motions, so `y]#` also copies the
destination directive.

To review C-style comments, use `[/` or `[*` for the previous `/*` and
`]/` or `]*` for the next closing slash of `*/`. Counts work across lines.
For example, `v]/y` copies from the cursor through the closing slash.

For section navigation, `[[` and `]]` move backward and forward to section
starts or opening braces in column one. `[]` and `][` use closing braces
instead. Section boundaries include form feeds and standard nroff section
macros such as `.SH`. From inside a function with its closing brace in column
one, `d]]` can delete through the closing line when another line follows it.
If the closing brace starts the final line, the motion stops before it.

For documents with custom nroff macros, use `:set sections+=XY paragraphs+=XP`.
Then `]]` stops at `.XY`, and `}`, `dip`, and `vip` recognize both `.XY` and
`.XP`. Each option is a global string of two-byte macro names. Pad a
one-letter name with an escaped space (for example, `:set paragraphs+=X\ `).
Use `:set sections& paragraphs&` to restore the standard names.

Set local marks with `ma` through `mz`. To revisit them in document order,
use `` ]` `` and `` [` `` for the next and previous marked position, or `]'`
and `['` for the first nonblank character of the next and previous marked line.
A count skips distinct positions or lines. For example, `d2]'` deletes through
the second marked line below the cursor. If there is no marked line in that
direction, the linewise operator acts on the current line.

The everyday Ex commands followed: `:sort` (with `!`, `i`, `n`, `x`, `o`, `b`, `f`, `u`, `r` and `/pattern/`), `:join`, `:>` and `:<`, `:retab`, `:mark`/`:k` and `:delmarks`, `:nohlsearch`, the listings `:registers`/`:display`, `:marks` and `:ls`/`:buffers`/`:files`, buffer navigation `:bnext`, `:bprevious`/`:bNext`, `:bfirst`/`:brewind`, `:blast` and `:bdelete`, `:xit`/`:exit`, `:update`, `:qall`/`:quitall`, and the window commands `:new`, `:vnew`, `:close`, `:only`, `:tabclose` and `:tabonly`.

| Milestone | Contents |
| --- | --- |
| M0 Foundation | Workspace, `Editor` event loop, differential test harness |
| M1 Basic editing | Buffer, Insert mode, basic motions, safe saving, width-aware rendering |
| M2 Vim grammar | Operators, text objects, registers, `.`, macros, undo tree, Visual mode, marks |
| M3 Ex and regex | Ex parser, Vim regex, `:s`, `:g`, search, mappings, options, configuration file |
| M4 Windows | Splits, tabs, multiple buffers, jump list, crash recovery, terminal features |
| M5 Extensions | tree-sitter syntax highlighting, LSP, Lua |

## Build

```sh
# Debug build (target/debug/rust-vim)
cargo build -p rust-vim --locked

# Release build (target/release/rust-vim)
cargo build --release -p rust-vim --locked

# Leave out syntax highlighting, LSP, and Lua
cargo build --release -p rust-vim --no-default-features --locked
```

The default build includes all extensions: `syntax`, `lsp`, and `lua`. To pick a subset, add `--no-default-features --features <list>`.

## Install

```sh
# Install to ~/.cargo/bin/rust-vim
cargo install --path crates/rust-vim --locked

# Install without extensions
cargo install --path crates/rust-vim --locked --no-default-features

# Uninstall
cargo uninstall rust-vim
```

If `~/.cargo/bin` is on your `PATH`, run `rust-vim <file>`. To change the installation directory, pass `--root <dir>` (the executable goes in `<dir>/bin`).

## Usage

```sh
rust-vim [--theme <name>] [--guide] [--explorer] [-u <config>] [-i <viminfo>] [--] [file ...]
rust-vim --git-diff [--theme <name>] [--] [path ...]
rust-vim --list-themes
```

| Option | Meaning |
| --- | --- |
| `--explorer` | Open the file tree on the left |
| `--theme <name>` | Choose the initial color scheme before reading configuration |
| `--list-themes` | Print the built-in scheme names and exit |
| `-u <config>` | Read `<config>` instead of the default configuration file. `-u NONE` skips configuration |
| `-i <viminfo>` | Use `<viminfo>` as the history file. `-i NONE` disables it |
| `--` | Treat every following argument as a file name |

The default configuration file is `~/.config/rust-vim/init.vim`, and the default history file is `~/.viminfo`. Configuration uses Vim's Ex command syntax.

To format headings or columns of text, use `:center 40` on the current line,
`:2,8right 24` on a range, or `:%left 4` to set a common indent. Center and
right alignment use `textwidth` by default (80 when unset). Widths are in
display cells and support up to 65535 columns. One `u` undoes the range edit.

To paste a register as new lines and match the destination's indentation,
use `:iput` after the current line, `:iput!` before it, or `:12iput a` after
line 12 from register `a`. The first nonempty pasted line takes the destination
indent. Other lines keep their relative indent, with tabs governed by
`tabstop` and `expandtab`. One `u` undoes the paste.

Use `gp` or `gP` to paste after or before the cursor and continue at the end
of the inserted text. When pasting whole lines, the cursor goes to the start
of the line after them, or to the start of the last pasted line at EOF.
Normal mode accepts a register and a count, such as `"a2gp`. Visual mode
replaces the selected text and moves the cursor past the replacement.

### Working with multiple files

Run `rust-vim first.txt second.txt third.txt` to open the first file and add the remaining files to the buffer list. Each file is read when you first switch to its buffer.

| Command | Effect |
| --- | --- |
| `:ls` (`:buffers`, `:files`) | Show buffer numbers, names, and state. Use `:ls!` to include unlisted buffers. Combine filters, such as `:ls h+` for hidden buffers with unsaved changes. Available filters are `%` (current), `#` (alternate), `a` (active), `h` (hidden), `+` (modified), `-` (not modifiable), `=` (readonly), and `u` (unlisted) |
| `:badd [+line] file` | Add a file to the buffer list without reading it or leaving the current buffer. For example, `:badd +12 notes.txt` starts at line 12 when you first open that buffer |
| `:balt [+line] file` | Add the file and make it the alternate buffer in this window. Use `:buffer #` to open it |
| `:buffer 2` | Switch to buffer 2 from the list |
| `:bnext`, `:bprevious` | Move through the buffer list in number order, wrapping around at either end. For example, `:bnext 2` moves two places |
| `:bfirst`, `:blast` | Switch to the first or last buffer |
| `:sbnext`, `:sbprevious`, `:sbfirst`, `:sblast` | Open the next, previous, first, or last listed buffer in a horizontal split. Use `:sbmodified` to compare the next unsaved buffer with the current one |
| `:bmodified` | Switch to the next buffer with unsaved changes, then use `:write` to save it |
| `:wall` (`:wa`) | Write all changed named buffers, including hidden buffers. The current window, buffer, and cursor stay in place |
| `:wqall` (`:wqa`, `:xall`, `:xa`) | Write all changed buffers and exit when every change has been saved |

Buffer navigation follows the same rules as `:buffer` for unsaved changes and the `hidden` and `autowrite` options. Append `!` to a navigation command to leave a modified buffer while retaining its edits.

To switch freely between files while editing, use `:set hidden`. Both batch write commands keep failed buffers modified and save the other eligible buffers. Give an unnamed buffer a name with `:write filename` before retrying. Append `!` to allow writes to readonly files, using the same override rules as `:write!`. Press `Ctrl-C` to stop the remaining writes. A write already in progress can still finish.

In Normal mode, press `Ctrl-X`, release it, then press an arrow key to focus
the adjacent pane. From the leftmost split, `Ctrl-X ←` enters the visible
file tree and `Ctrl-X →` returns to the same split. The existing `Ctrl-W`
shortcuts still work.

With multiple panes visible, a lone `Ctrl-X` waits for `timeoutlen` (default
one second) before decrementing a number. Press `Esc` to cancel or use
`1 Ctrl-X` to decrement immediately.

To compare open windows in a different order, press `Ctrl-W r` to rotate the
current row right or column down, or `Ctrl-W R` to rotate it back. A count
repeats the rotation and the cursor stays with the edited file. Use `Ctrl-W x`
to exchange with the next window (the previous one at the end), or prefix
it with `3` to exchange with window 3 in the same row or column. Exchange puts focus in the other window. These commands
also work as `:wincmd r`, `:wincmd R`, and `:3wincmd x`. If a sibling is itself
split, rotate inside that smaller row or column.

### Organizing tabs

Use `:tabnew file` to open another tab. In Normal mode, `gt` visits the next
tab, `3gt` selects tab 3, and `2gT` goes back two tabs with wraparound.
`:tabfirst` (or `:tabrewind`) and `:tablast` select either end.
`:tabnext +2` visits the tab two places to the right.

To give the current split its own tab, press `Ctrl-W T` or run `:wincmd T`.
The new tab opens to the right with the same cursor and unsaved edits.
Use `:1wincmd T` to place it first, or `:tabnext #` to return to the other splits.

Move the current tab and all its splits with `:tabmove -` or `:tabmove +2`.
`:tabmove 0` puts it first, `:tabmove` puts it last, and `:tabmove 2`
inserts it after the original second tab. Numeric prefix addresses such as
`:0tabmove` also work. Use `:tabnext #` or `g<Tab>` to return to the last visited
tab, or `:tabmove #` to put the current tab directly after it.

Run `:tabs` to see the files in each tab and split. The current window is
marked `>` and unsaved buffers are marked `+`. Close a background tab with
`:tabclose 2`, or keep just the last visited tab with `:tabonly #`.
Both commands also accept tab addresses (such as `:$tabclose`) and relative
positions (such as `:tabclose -1`). Tabs with unsaved changes stay open when
closing would hide their last window and `hidden` is off. Use `:wall` to save
named buffers before retrying.

### Reviewing an ordered set of files

The argument list starts in the order given on the command line. Each window remembers its position in that list. Use it to review a set of files while keeping other buffers open.

| Command | Effect |
| --- | --- |
| `:args` | Show the argument list, with the selected entry in brackets |
| `:next`, `:previous` (`:Next`) | Move forward or backward without wrapping. Use `:2next` to move two places |
| `:argument 3`, `:first` (`:rewind`), `:last` | Go directly to an entry. `:next +42` opens the next file at line 42 |
| `:snext`, `:sprevious`, `:sargument 3`, `:sfirst`, `:slast` | Open an argument in a horizontal split while keeping this window and its position in the list. For example, `:snext +42` opens the next file at line 42. Tab completes command names after `+`. An out-of-range argument leaves the layout intact |
| `:argadd notes.txt review\ draft.txt` | Insert files in the given order after the selected entry. Use `:$argadd` to append, `:0argadd` to prepend, and a standalone `##` to copy the current list. With no name, add the current file |
| `:args +42 notes.txt appendix.txt` or `:next +42 notes.txt appendix.txt` | Replace the session argument list and open the first entry at line 42. Use `:next` to visit the second file or start with `:snext {files}` to keep the current edit visible in a split |
| `:argedit +42 notes.txt appendix.txt` | Insert the files and open the first at line 42. If unsaved changes prevent switching, the new entries stay in the list. Use `:sargument N` to open an entry alongside the edited buffer |
| `:2argdelete`, `:2,4argdelete`, `:%argdelete` | Remove entries by number or range. The files and their buffers remain available |
| `:argdelete *.log build/*` | Remove argument entries matching any of the filename patterns. Escape spaces with a backslash. Use `%` for the current filename. If a pattern is invalid or matches nothing, the list stays intact |
| `:argdedupe` | Keep the first occurrence of each filename in review order. Windows on a duplicate move to its original list position, keeping their buffers and edits |
| `:sbuffer 2` (`:sb 2`) | Open buffer 2 in a horizontal split. A buffer name with Tab completion, `#` for the alternate buffer, or no argument for the current buffer also works. `:sb +42 2` starts at line 42 |

For example, open three files from the command line, run `:next`, and then use `:sb #` to view the previous file alongside the current one. Argument navigation uses the same unsaved-change rules as `:buffer`, including keeping edits when using `!`.

### Applying an edit across files

Use `:argdo` for files in argument-list order and `:bufdo` for listed
buffers in buffer-number order. For example, `:2,4argdo %s/old/new/ge | update`
runs both commands in each of arguments 2 through 4 and waits for each write
before opening the next file. The same range on `:bufdo` selects buffer numbers
2 through 4. Omit the range to visit the whole list. Tab completes command
names and arguments inside the batch body.

Use `:set hidden` or add `!` to the batch command to keep edits in memory
when switching buffers, then review and save them with `:wall`. With `hidden`
off, a switch that would leave unsaved changes follows the usual buffer
navigation rules. Errors and Ctrl-C stop the remaining work. Earlier edits
and successful writes stay in place, and each buffer has its own undo history.
An argument batch expects its pending argument positions to stay intact.

### Applying a command across windows and tabs

Use `:windo setlocal number` to show line numbers in every split of the
current tab, including splits that share a buffer. Use `:2,$windo` followed
by a command to skip the first window. Window numbers follow the order of
`Ctrl-W w`.

Use `:tabdo update` to save the current window's buffer in each tab, or
`:tabdo windo setlocal number | setlocal cursorline` to apply both settings
in every window of every tab. A range on `:tabdo` selects tab numbers.
The last visited window stays active. An error or Ctrl-C stops the batch
and preserves completed work. Keep the window and tab layout stable during
iteration.

### Searching a project and fixing build errors

The quickfix list holds file locations from searches and tool output. `:vimgrep` uses the editor's Vim regular expressions and includes unsaved text from loaded buffers. `:grep` and `:make` run `grepprg` and `makeprg` through the shell, show the output, and after you press Enter jump to the first location. Each output line is read with `grepformat` or `errorformat`, which use Vim's syntax and defaults.

| Command | Effect |
| --- | --- |
| `:vimgrep /pattern/[gj] files` (`:vim`) | Search files and create a quickfix list. Use `g` for every match on a line, `j` to keep the editing cursor in place, and a count such as `:20vimgrep` to cap the results |
| `:vimgrepadd /pattern/[gj] files` | Append results to the current list and keep its history. Use `j` when combining results before reviewing them |
| `:grep pattern files` | Run `grepprg` (default `grep -n $* /dev/null`) and jump to the first match. `:grep!` does not jump |
| `:make [args]` | Run `makeprg` (default `make`) and jump to the first error. `:make!` does not jump. With `autowrite` the buffer is saved first |
| `:cnext`, `:cprevious` | Go to the next or previous entry (`:cn 3` moves three). `:cnfile` and `:cpfile` go to the next or previous file |
| `:cabove`, `:cbelow` | From the editing cursor, jump to the previous or next line with a diagnostic in this file. For example, `:2cbelow` skips to the second such line |
| `:cbefore`, `:cafter` | Jump by diagnostic position, including other columns on the same line. A count selects the Nth entry in that direction. These commands also work on combined lists from `:grepadd` and `:caddfile` |
| `:cc 4`, `:cfirst`, `:clast` | Go to entry 4, the first entry, or the last entry |
| `:colder`, `:cnewer` | Switch to the previous or next result list. A count moves several lists. Use `:cc` to jump to the entry you last selected in that list |
| `:chistory`, `:3chistory` | Show the retained lists with their source commands and entry counts, or select list 3 directly |
| `:Cfilter /pattern/`, `:Cfilter! /pattern/` | Create a list containing matches (or nonmatches) from the current list. The Vim regex checks each filename and diagnostic message. Use `//` to reuse your last search. The editing cursor stays in place |
| `:clist` | List the entries that have a location; `:clist!` lists every line |
| `:copen`, `:cclose`, `:cwindow` | Open or close a window below the others with one line per entry. Press Enter on a line to go there |
| `:cfile file`, `:cgetfile file` | Read an error file, jumping to the first error with `:cfile` |
| `:cbuffer`, `:cgetbuffer` | Read the lines of the current buffer (or a range of them) as errors |
| `:caddfile [file]`, `:[range]caddbuffer [bufnr]` | Append errors from a file or loaded buffer. Both keep the current entry and editing position |
| `:cbottom` | Scroll the open quickfix window to the last entry while keeping editing focus and the current error selection |
| `:grepadd[!] pattern files` | Append matches using `grepprg` and `grepformat`. Use `!` to stay at the editing position |

Run `:vimgrep /\<old\>/j **/*.rs | copen` to review a name across a
project. Press Enter on a match, or run `:cdo s/\<old\>/new/ge | update`
to apply the edit. File arguments support glob patterns, escaped spaces,
`%` (current file), `#` (alternate file), and `##` (argument list). Tab
completes filenames after the pattern. Use `//` to reuse the last search
pattern. `ignorecase` applies, and glob results honor `wildignore` and
`suffixes`. Press Ctrl-C to cancel a search and keep the previous list.
A completed search with no matches creates an empty list, and `:colder`
recovers the previous results. With `hidden` off, `:vimgrep!` can discard
changes when jumping to another file. Use `j` to collect results while editing.

After a project search, use `:cdo s/old/new/ge | update` to edit and save
each matched line. Use `:cfdo %s/old/new/ge | update` to substitute throughout
the files in the list. Both use the selected quickfix list, including a list
narrowed with `:Cfilter`. A range such as `:2,4cdo` counts valid entries;
on `:cfdo` it counts consecutive groups of entries for the same file.
A file appearing again after another file is visited again. File groups omit
entries without a filename. When a line is inserted or deleted above a
diagnostic, subsequent jumps use the adjusted line number.

If a jump or save fails, the batch stops at that point. Earlier writes stay
on disk. Use `:set hidden` to keep edits in memory across file switches and
review them before `:wall`. As with `:cc!`, forcing a jump can discard
unsaved changes when leaving a buffer. Replacing, appending to, or switching
the quickfix list stops the remaining batch.

To review diagnostics in a separate tab, run `:copen | wincmd T`. Press Enter
on an entry to open its file above the list. If the list is the tab's only
window, `:cclose` closes that tab. Use `:copen` to resume at the selected entry.

For example, after `:make!`, run `:Cfilter /warning/` and `:cfirst` to review warnings. Use `:colder` to restore the complete build results and the previously selected entry. Filtering preserves entry order and duplicates, including unrecognized log lines that match. For an entry without a file, the filename test uses the alternate buffer name, as in Vim’s `cfilter` plugin.

The session keeps the last ten quickfix lists, including empty results. Run `:make` while reviewing grep matches, then use `:colder` and `:cc` to resume the search. Creating a list from an older position drops its newer history. Appending updates the selected list and preserves its neighbors.

For example, run `:grep! TODO src/*.rs`, then `:grepadd! FIXME tests/*.rs` and `:copen` to review both sets of matches in order. If a build log is open in another buffer, `:caddbuffer 3` adds its diagnostics from buffer 3 to the same list. Entries are kept in input order, including duplicates.

For example, `:set makeprg=cargo\ build\ --quiet\ --message-format=short` reports Rust compiler errors as `file:line:col: message`, which the default `errorformat` reads. `%` and `#` in the arguments expand to the current and alternate file names, so `:grep TODO %` searches the current file. Jumping to another file follows the rules for unsaved changes of `:buffer`, except that `!` discards the changes when `hidden` is off, as in Vim.

### Language servers

In a build with the `lsp` feature, set `RUST_VIM_LSP_SERVER` to a language server executable and start rust-vim from the project directory, for example `RUST_VIM_LSP_SERVER=rust-analyzer rust-vim src/main.rs`. Diagnostics published by the server are underlined (colored by severity) and move with the text as you edit.

| Command | Effect |
| --- | --- |
| `:lspdiagnostics` | List the current buffer's diagnostics |
| `:lspdiagnext`, `:lspdiagprev` | Move to the next or previous diagnostic and show its message |
| `:lspquickfix[!] [severity]` | Snapshot diagnostics from all loaded files into quickfix. Use `!` for the current buffer |
| `:lspquickfixadd[!] [severity]` | Append a diagnostic snapshot to the selected quickfix list |
| `:lspdefinition` | Jump to the definition; `Ctrl-O` returns |
| `:lspdefinition!` | Review all file definitions returned by the server in quickfix |
| `:lspreferences[!]` | Find references to the symbol under the cursor. Use `!` to ask the server to include its declaration |
| `:lspsymbols` | Browse the current file's functions, types, and other symbols |
| `:lspworkspace {query}` | Find symbols by name across the language server's workspace |
| `:lsprename {new-name}` | Rename the symbol under the cursor and update its references |
| `:lspactions` | List code actions for the current line or the given Ex line range |
| `:lspaction {number}` | Apply a numbered code action from the latest list |
| `:lspformat` | Format the current buffer or the given Ex line range |
| `:lspformatcheck` | Check whether the buffer or given range needs formatting |
| `:lsphover` | Show information about the symbol under the cursor |

Run `:lspformatcheck` to check the current buffer, then `:lspformat` to apply
the formatter's edits. For part of a file, use `:2,8lspformat` or select the
lines in Visual mode and type `:lspformat`. Partial formatting requires
range-formatting support from the server. The request uses `shiftwidth`
(`tabstop` when zero) and `expandtab` as formatting options.

The formatter edits the buffer, and one `u` undoes the result. Run `:update`
to save after reviewing it. The editor preserves the file's line-ending
settings and discards replies after the buffer has changed. Press Ctrl-C to
discard a pending reply. A reply with overlapping edits or edits outside a
requested range leaves the buffer intact.

Run `:lspreferences` before editing a symbol to see its usages across files.
The quickfix window opens when there are results. Press Enter on a result
to visit it, or use `:cnext` to continue. Use `:Cfilter /pattern/` to narrow
results by filename and `:colder` to recover a previous list. The editor opens
an unloaded file when you jump to it. Columns labeled UTF-16 use the
server's units and are converted to the corresponding cursor positions.
Use `:lspdefinition!` to choose among multiple definitions. An error or empty
reply leaves the current list available. Press Ctrl-C to discard a pending
reply.

Run `:lspsymbols` to jump to a declaration in the current file. When the server
provides a hierarchy, nested symbols include their containing names. Run
`:lspworkspace parse` to find similarly named declarations across files, even
from an unnamed buffer. The language server determines which names match the
query and how they are ranked. Use `:Cfilter /pattern/` to narrow either list,
Enter to open a result, and `:colder` to return to the previous list. Press
Ctrl-C to discard a pending reply. Empty results leave the previous list available.

Use `:lsprename new_name` on a declaration or reference when the server
supports rename. To fix a diagnostic, jump to it from quickfix and run
`:lspactions`. You can also run `:lspactions` on a Visual selection. The
list marks preferred actions with `*` and shows why unavailable actions are
disabled. Press Enter to dismiss the list, then run `:lspaction 1` to choose
the action numbered 1.

Both commands apply text edits to existing files in buffers, including files
you have not opened yet. The editor reads those files using the same
encoding and line-ending settings as `:edit`. Review changed buffers with
`:ls` and run `:wall` to save. Each workspace edit forms one undo step per
changed buffer. The editor rejects the entire workspace edit if any target
changed during the request or has an invalid edit range. Workspace edits
that create, delete, or rename files are unsupported.

Run `:lspquickfix warning | cwindow` to review errors and warnings across
loaded files. Press Enter on a row to jump to it, or use `:cnext` and
`:cprevious`. The optional severity sets the lowest level to include
(`error`, `warning`, `info`, or `hint`). Omit it to include all levels.
Tab completes the command and severity. Entries use the latest diagnostics
the server has published for loaded documents, including any positions the
editor has carried forward through unsaved edits.
Use `:set hidden` to keep files loaded when switching buffers.

Use `:lspquickfixadd error` to combine live errors with an existing build
list. Replace a snapshot by running `:lspquickfix` again after the server
publishes its updates, and use `:colder` to restore an earlier list.

In Insert mode, press `Ctrl-X Ctrl-O` to request language-server completion. Type more of the identifier or use Backspace to update the candidates. Move through the candidates with `Ctrl-N`/`Ctrl-P` or the arrow keys, accept with `Ctrl-Y` or Enter, and dismiss with `Ctrl-E`. Plain-text completions can include additional edits such as imports.

[examples/init.vim](examples/init.vim) includes `<Space>` mappings for hover,
definition jumps, and diagnostics. `scripts/pty-lsp.py` exercises reference and
definition lists, formatting, and symbol navigation in a terminal with a scripted
server. `scripts/pty-lsp-rust-analyzer.py` checks diagnostics and direct definition
jumps against an installed rust-analyzer.

## Repository layout

| Path | Contents |
| --- | --- |
| `crates/rust-vim` | Executable: terminal, file, clipboard, and shell I/O boundary |
| `crates/rv-core` | Text ownership, change notification, undo history |
| `crates/rv-engine` | Synchronous, I/O-free editing engine |
| `crates/rv-ex` | Pure Ex parser and synchronous command execution |
| `crates/rv-regex` | Vim pattern AST and regex execution over ropes and lines |
| `crates/rv-view` | Terminal-independent screen model |
| `crates/rv-tui` | crossterm terminal boundary and frame diff output |
| `crates/rv-syntax` | Incremental syntax state (`syntax` feature) |
| `crates/rv-lsp` | Language Server Protocol state and conversion (`lsp` feature) |
| `crates/rv-script` | Lua plugin callbacks (`lua` feature) |
| `scripts/` | Local verification entry point, differential and PTY tests against pinned Vim, benchmarks |
| `fuzz/` | Parser fuzzing targets ([fuzz/README.md](fuzz/README.md)) |
| `vendor/fancy-regex` | Patched fancy-regex ([RUST_VIM_PATCH.md](vendor/fancy-regex/RUST_VIM_PATCH.md)) |
| `docs/` | Design, decisions, progress, and verification records |

## Testing

GitHub Actions builds the workspace with all features on Rust 1.92.0. Run the full verification suite locally for formatting, Clippy, Rust tests, and differential and PTY comparisons. The Dockerfile provides the Linux environment and builds reference Vim 8.2.3995 from a SHA-256-pinned archive.

```sh
docker build -t rust-vim-ci .
docker run --rm rust-vim-ci
```

On a Linux host with the Dockerfile's toolchain, packages and reference Vim installed, run the same checks from the repository root. For focused checks and result logs, see [docs/ci.md](docs/ci.md).

```sh
sh scripts/ci.sh
```

The everyday vocabulary also has dedicated comparisons. Run them in the reference environment with the editor and both test drivers built.

```sh
cargo build -p rust-vim --bin rust-vim --example everyday-driver --example command-screen --locked
python3 scripts/differential-everyday.py      # 7,600+ key sequences: text, cursor, registers, marks
python3 scripts/pty-everyday.py               # a real-terminal editing session: saved bytes, scrolling, completion menu
python3 scripts/differential-everyday-ex.py   # 670+ :sort, :join, :>, :<, :retab, :mark, :delmarks sequences, undo included
```

For a quick local check without the reference Vim:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
```

## Documentation

- [docs/design.md](docs/design.md): architecture, data model, compatibility policy, test strategy, roadmap
- [docs/decisions.md](docs/decisions.md): design decisions and their rationale
- [docs/known-differences.md](docs/known-differences.md): intentional differences from Vim
- [docs/progress.md](docs/progress.md): progress and verification log
- [docs/implementation-checklist.md](docs/implementation-checklist.md): feature checklist
- [docs/ex-coverage.md](docs/ex-coverage.md), [docs/regex-coverage.md](docs/regex-coverage.md): Ex and regex coverage
- [docs/recovery.md](docs/recovery.md): save safety and crash recovery
- [docs/performance.md](docs/performance.md): performance targets and measurements

## License

No license has been chosen for this project yet. Portions derived from Vim are covered by the Vim license in [licenses/Vim.txt](licenses/Vim.txt); see [docs/third-party.md](docs/third-party.md) for details.
