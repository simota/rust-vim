# Opt-in emacs/readline key bindings (`emacskeys`): implementation spec

Status: implemented. The resulting contract is in `docs/design.md` (the
`emacskeys` option) and `docs/known-differences.md`; when they disagree with
this spec, they win. The spec is kept for its findings, rejected alternatives
and open questions, which those documents do not repeat.

## Goal and scope

A global boolean option `emacskeys` (default off). When it is on, Insert mode and
the command line (`:`, `/`, `?`) give eight keys readline meanings:

| Key | Insert mode stands for | Command line meaning |
| --- | --- | --- |
| C-a | `<Home>` | `<Home>` (start of line) |
| C-e | `<End>` | `<End>` (end of line) |
| C-f | `<Right>` | `<Right>` |
| C-b | `<Left>` | `<Left>` |
| C-d | `<Del>` | Vim's `c_<Del>` (new, see U3) |
| C-k | `<Del>` repeated to end of line | delete from cursor to end (new, see U3) |
| M-f | `<S-Right>` | Vim's `c_<S-Right>` (new, see U3) |
| M-b | `<S-Left>` | Vim's `c_<S-Left>` (new, see U3) |

Excluded: Normal/Visual/Operator-pending modes; other emacs keys (C-n/C-p,
C-y/kill ring, C-t, M-d, C-w changes); recognising Meta from an ESC prefix or
from 8-bit input (see Decision 3); changing what the physical `<Del>`,
`<S-Left>`, `<S-Right>` keys do on the command line (they stay no-ops there,
see Finding F6); modeline support; a short name for the option; changes to
`examples/init.vim` (an example configuration, not a list of options).

## Findings from the code (what the plan rests on)

Each finding was read in the code at the line given. Findings marked *probed*
were also run in this session, through a temporary test file
`crates/rv-ex/tests/zz_emacs_probe.rs` that sent keys with `Event::Input` and
was deleted afterwards. Findings marked *Vim 9.1* were run on the local
`/usr/bin/vim` 9.1 with `feedkeys()`. That is not the pinned Vim 8.2.3995.

- F1 Options. `OPTION_DEFS` is a declarative table:
  `crates/rv-engine/src/options.rs:37` (`esckeys` at `:111-119`).
  `:set` parsing, `no`/`inv` prefixes, `?`, `!`, `&` and `all&` work for any
  table entry. They are generic: `find_set_option` (`crates/rv-ex/src/options.rs:380`),
  `assign_option` (`crates/rv-engine/src/options.rs:1184`) and
  `reset_all_options` (`:1565`). Option names are completed from a separate Vim catalogue
  `crates/rv-ex/src/completion/options.tsv` (columns: name, short, is_bool;
  read at `crates/rv-ex/src/completion.rs:123,307`). Options are allowed in
  modelines only through an allowlist at `crates/rv-ex/src/options.rs:568-627`.
  `:set` with no arguments lists only options that differ from their defaults
  (`crates/rv-ex/src/options.rs:354`), so an option that is off by default does
  not change existing listing tests. *Probed:* `:set emacskeys?` currently gives
  `E518`, and `:set em<Tab>` completes to `set emoji`.
- F2 Key flow. The input pump in `crates/rv-engine/src/input.rs` runs, for each key:
  mapping lookup `prepare_mapping` (`:455`); terminal normalisation (`:469`);
  then `merge_modifier_front` (`:475-480`, implemented at
  `crates/rv-engine/src/input_queue.rs:333`), which folds a *typed* modifier key
  into a plain character (`Key::merge_character_modifier`,
  `crates/rv-engine/src/terminal_key.rs:70`). `C-a` becomes `Char('\x01')` and
  `Alt('f')` becomes `Char('æ')` (U+00E6). The pump then loops and looks up
  mappings again. Only after that does it call `consume_key` (`:513`, defined at `:742`).
  `consume_key` sends Insert mode to `insert_key` (`:884-896`). For the command
  line, it rewrites `Control(c)` to `Char(c)` and `Alt(c)` to `Char(c|0x80)`
  (`:955-971`) before any command-line logic runs.
- F3 User mappings resolve before `consume_key`. *Probed:* `:inoremap <C-a> x`
  applies to a typed `Char('\x01')`, `Control('a')` and `Modified{'a',4}`, and
  `:cnoremap <C-a> x` applies on `:`. `:imap <M-f> x` is stored with the LHS
  `[Alt('f')]`. It fires for both a typed `Alt('f')` and a typed `Char('æ')`, and
  `:inoremap æ x` fires for a typed `Alt('f')`. This matches Vim, where `<M-f>`
  and `æ` are the same key.
- F4 Terminal Meta. The terminal decoder does not turn `ESC f` into Meta. The
  comment at `crates/rv-tui/src/input.rs:90-91` says so. *Probed* through
  `cargo run -p rust-vim --example input-driver`: bytes `1b 66` in one packet,
  and `1b` / timeout / `66`, both decode to `Esc`, `f`. In the binary,
  `Key::Alt('f')` comes only from modifier-reporting sequences. Those are
  CSI-u/kitty (`crates/rv-tui/src/input/kitty.rs:56`, mapped by
  `normalize_kitty_key`, `crates/rust-vim/src/app.rs:599-617`) and xterm
  modifyOtherKeys (`crates/rv-tui/src/input/pattern.rs:60`, mapped by
  `normalize_key`, `crates/rust-vim/src/app.rs:575-580`). The binary enables the
  kitty decoder (`crates/rust-vim/src/input.rs:145`) and sends modifyOtherKeys
  level 2 on startup (`crates/rust-vim/src/input/output_profile.rs:72`).
  Whether a given terminal really sends Alt-f that way was **not checked in a
  PTY in this session**. A Meta key defined with `:set <M-f>=...` arrives as
  `Char('æ')` (`crates/rv-ex/src/options/terminal_codes.rs:146`,
  `crates/rust-vim/src/app.rs:1658-1661`). The engine-only `Event::TerminalKey`
  path folds Esc + character into `Alt(c)` within the timeout
  (`crates/rv-engine/src/terminal_input.rs:126-134`). The binary does not use
  that path. The default terminal timeout is 1000 ms: `timeout` is on,
  `timeoutlen` is 1000 and `ttimeoutlen` is -1 (`crates/rv-engine/src/options.rs:616-650`,
  `crates/rv-engine/src/terminal_input.rs:83-88`).
- F5 Insert mode. `insert_key` (`crates/rv-engine/src/insert.rs:226`) first
  finishes a pending `C-v`/`C-q` literal (`:230-277`), then starts one
  (`:279-286`), then calls `insert_resolved_key` (`:287`). `insert_resolved_key`
  sends `<Left>/<Right>/<Up>/<Down>`, the line-edge keys and the horizontal-word keys to
  `insert_arrow` (`:313-318`). `insert_arrow` (`:138-224`) closes the current
  insert segment (undo step and `.` record) when the cursor moves, or always
  for line-edge keys (`:208-221`). Text-changing keys are appended to the `.`
  record *after* translation (`:409-419`, `record_insert_keys` `:611`).
  `<Del>` is `Special{kD,0}` (`is_insert_delete` `:604`). Unhandled control
  characters do nothing (`:498-509`). *Probed:* today `i_CTRL-A`, `i_CTRL-D`,
  `i_CTRL-E`, `i_CTRL-F`, `i_CTRL-B` and `i_CTRL-K` all do nothing in rust-vim.
  `<S-Right>` on `日本 語テ ab` stops at `語`, then at `テ`, as `w` does
  (`crates/rv-engine/src/word.rs`). A typed `Alt('f')` inserts `æ` (`:321-326`).
  Bracketed paste does not go through `insert_key`/`consume_key`
  (`paste_terminal_text`, `:627-693`).
- F6 Command line. `consume_key` handles editing in the match at
  `crates/rv-engine/src/input.rs:1175-1412`. `C-b` and `<Home>` go to the start
  and `C-e` and `<End>` go to the end (`:1176-1188`). `<Left>`/`<Right>` move by
  grapheme (`:1189-1200`, `command_boundaries` `:71`). `<BS>` deletes, and on an
  empty line cancels (`:1303-1330`). `C-a` does completion-all (`:1004`) and `C-d` does the
  completion list (`:1081`). The common tail stores the cursor, redraws the echo
  and syncs the cursor (`:1450-1463`). *Probed:* the physical `<Del>`,
  `<S-Left>` and `<S-Right>` keys **do nothing** on the rust-vim command line,
  and `c_CTRL-K` (digraph) and `c_CTRL-F` (cmdwin) are not implemented.
  Incremental search reads the command-line text each time
  (`crates/rv-engine/src/search_highlights.rs:144-149`), so editing the text is
  enough to update the preview.
- F7 Vim's command-line meanings (*Vim 9.1*). `<S-Right>` on `ab cd` from the
  start stops *on* the next space (`abX cd`), and a second press stops on the
  space after that (`ab cdX ef`). It stays put at the end. `<S-Left>` from the end
  goes to the start of the word (`ab Ycd`) and stays put at 0. `<Del>` deletes
  the character under the cursor (`bc`). At the end of the line it deletes the
  character before the cursor (`ab`). On an empty command line it does nothing
  and does not cancel. Multibyte: `日本 語` with `<Home><S-Right>X` gives `日本X 語`.

## Decisions

1. **Translate after mapping, at the consumer.** For Insert mode, the
   translation sits in `insert_key`, after the literal checks (insert.rs:279-286)
   and before `insert_resolved_key` (insert.rs:287). For the command line, it
   sits in `consume_key` just after the Insert dispatch (input.rs:896) and before
   the command-line rewrite (input.rs:955). Mappings, `pastetoggle`, `C-v`/`C-q`
   literals, `C-r` register names, hit-enter prompts, pagers and completion
   pages all handle the key before these points, so their behaviour does not
   change. With the option off, the only new code that runs is a test of one
   boolean. *Rejected:* translating in the decoder or before mapping. User
   mappings would then see `<Home>` instead of `<C-a>`, which breaks AC4.
2. **The `.` record holds the translated keys.** Insert sends the target key
   through `insert_resolved_key`, so the undo segments and the `.`/count replay
   record the same thing as the real key (F5). A replay therefore does not depend
   on the option. Macros (`q`) record typed keys before translation, so a replay
   uses the option value at replay time. This matches how Vim replays macros
   through current mappings.
3. **Meta is `Key::Alt('f'|'b')` (or `Modified{'f'|'b', 8}`) only.** `ESC f` is
   never folded into Meta. With the default 1000 ms timeout (F4), folding it
   would turn a quick `<Esc>b` or `<Esc>f` into a word motion and keep the user
   in Insert mode. With this decision, the handling of `<Esc>` and all decoder
   behaviour stay unchanged. `Char('æ')` (typed, 8-bit Meta, or `:set <M-f>=`) is
   never translated, so typing Danish or Norwegian text keeps working. To get
   `Alt('f')` to `consume_key` unchanged, the pump skips `merge_modifier_front`
   for that key when the translation will apply (U1). Mapping lookup on the
   `Alt('f')` form has already run at input.rs:455, so `:inoremap <M-f> …` still
   wins (F3). The one behaviour lost while the option is on: a mapping written
   with a literal `æ` no longer catches Alt-f.
4. **C-k in Insert mode** sends `<Del>` once for each editing boundary from the
   cursor to the end of the line. It stops when a `<Del>` leaves the buffer version
   unchanged (`nomodifiable`, readonly refusal), so it cannot loop forever. At
   the end of the line it does nothing: it never joins lines, even though the
   default `backspace` includes `eol`. Undo removes it together with the rest of
   the insert. `.` replays the same *number* of `<Del>` keys (Decision 2), not
   "to end of line".
5. **The command-line C-d/C-k/M-f/M-b are new edits reached only through
   `emacskeys`.** They follow Vim's `c_<Del>`, `c_<S-Right>` and `c_<S-Left>`
   (F7), which use ASCII-space word boundaries and grapheme steps
   (`command_boundaries`). C-k truncates at the cursor. Physical
   `<Del>`/`<S-Left>`/`<S-Right>` stay as they are (F6), because wiring them in
   would change behaviour with the option off (AC1).
6. **Recognising the Ctrl keys** goes through `merge_character_modifier`, so
   `Char('\x01')`, `Control('a')`, `Control('A')` and `Modified{'a',4}` are all C-a.
   Extra modifiers (C-S-a, M-C-a) are not translated. The option has no effect
   on `paste`, `wildchar` or `wildcharm`. If a user sets `wildchar` to one of the
   eight keys, emacskeys shadows it on the command line. That is an accepted
   edge case.

## Shadowed Vim meanings while the option is on

These are checked against rust-vim, not Vim. In Insert mode, `C-a`, `C-d`,
`C-e`, `C-f`, `C-b` and `C-k` do nothing today (F5), so turning them into the
emacs meanings loses nothing that rust-vim implements. On the command line,
`C-a` (complete all, input.rs:1004) and `C-d` (list completions, input.rs:1081)
are shadowed. `C-b` changes from "start of line" to "one character left". `C-e`
keeps its meaning, and `C-f` and `C-k` do nothing today. When the option is
off, all of these are unchanged.

## Units

Order: **U1 first** (U2 and U3 need its option and recogniser, and U3 edits
`input.rs` after it). Then **U2 ∥ U3**. **U4** can run at any time. Shared
files: only `crates/rv-engine/src/input.rs`, which U1 edits at the pump
(input.rs:475-480) and U3 edits in `consume_key` (input.rs:896-955). That
sharing is why U1 must merge before U3 starts. No other file is touched by two
units.

Every unit's done condition includes AC6, run on the branch with the unit
applied: `cargo fmt --check`;
`cargo clippy --workspace --all-targets --all-features -- -D warnings`;
`cargo test --workspace --all-features`. Tests use the rv-ex harness from
`crates/rv-ex/tests/mapping.rs:1-24` (`Editor::with_ex_handler(Rc::new(rv_ex::Executor))`,
`Event::Input` of `QueuedKey::typed`, then drain `Effect::ContinueInput`). The
helper `Key::from_terminal_code` builds `<Home>` (`*b"kh",0`), `<End>`
(`*b"@7",0`), `<Del>` (`*b"kD",0`), `<S-Right>` (`*b"kr",2`) and `<S-Left>`
(`*b"kl",2`).

### U1: option, recogniser, Meta pass-through (AC1, the base for AC2-AC4)

Files:
- `crates/rv-engine/src/options.rs`: add an `OptionDef` with
  `name: "emacskeys"`, `short: None`, `scope: Global`, `default: Bool(false)`,
  placed after `esckeys`. Do not add it to the modeline allowlist, so a
  modeline gets `E520` (a file must not change key bindings).
- `crates/rv-ex/src/completion/options.tsv`: add `emacskeys<TAB><TAB>1` between
  `edcompatible` and `emoji`.
- `crates/rv-engine/src/emacs_keys.rs` (new) and `mod emacs_keys;` in
  `crates/rv-engine/src/lib.rs`. The interface (a sketch, not code to copy):
  ```rust
  pub(crate) enum EmacsKey { LineStart, LineEnd, CharForward, CharBackward,
                             DeleteChar, KillLine, WordForward, WordBackward }
  impl EmacsKey {
      /// Pure. Alt('f'|'b') / Modified{'f'|'b',8} are checked before merging;
      /// otherwise key.merge_character_modifier().unwrap_or(key) is matched
      /// against '\x01' '\x05' '\x06' '\x02' '\x04' '\x0b'. Char('æ') → None.
      pub(crate) fn from_key(key: Key) -> Option<Self>;
      /// Insert-mode stand-in (Home, End, Right, Left, Del, S-Right, S-Left);
      /// None for KillLine.
      pub(crate) fn insert_key(self) -> Option<Key>;
  }
  impl Editor {
      pub(crate) fn emacs_keys_enabled(&self) -> bool;
      /// Pump guard: option on, the key is WordForward/WordBackward, and the key
      /// would reach the Insert or command-line hook (Insert: no insert_literal;
      /// command line: no command_line_literal, no command_line_register;
      /// neither: no message_acknowledgement / history_output).
      pub(crate) fn emacs_keeps_meta(&self, key: Key) -> bool;
  }
  ```
- `crates/rv-engine/src/input.rs`: at the `merge_modifier_front` call
  (input.rs:475-480), skip the merge when
  `self.input.front_key().is_some_and(|k| self.emacs_keeps_meta(k.key))`.
  Change nothing else in this file.

Tests:
- In-file unit tests for `from_key`: every source form in Decision 6 maps;
  `Char('æ')`, `Alt('F')`, `Modified{'a',6}` and `Native(_)` give `None`.
- `crates/rv-ex/tests/emacskeys_option.rs` (new):
  - default off;
  - `set emacskeys` / `set noemacskeys` / `set invemacskeys` /
    `set emacskeys!` / `set emacskeys&` give the expected `option("emacskeys")`;
  - `set emacskeys?` prints the same shape as `set paste?` in the same state
    (compare the two messages with the option name swapped, instead of
    hard-coding a format);
  - `set emac<Tab>` completes to `set emacskeys`, and `set noemac<Tab>` to
    `set noemacskeys`;
  - `set all&` turns it off;
  - a modeline `vim: set emacskeys:` is refused with `E520`.
  - Off-behaviour pins: with the option off, `:ab` `C-b` `X` gives `Xab` (start of
    line) and Insert `C-a` leaves `abc` unchanged.
  - **Meta mapping (load-bearing):** with the option on, `:inoremap <M-f> y`
    plus a typed `Alt('f')` in Insert mode inserts `y`.
  - With the option on, a typed `Char('æ')` in Insert mode inserts `æ`.

Done when: the tests above pass, the full test suite passes unchanged, and AC6 holds.

### U2: Insert mode (AC2, AC4 Insert half)

File: `crates/rv-engine/src/insert.rs` only. In `insert_key`, between the
`C-v`/`C-q` start check and `self.insert_resolved_key(key, false, None)`
(insert.rs:279-287): when `emacs_keys_enabled()` and `EmacsKey::from_key(key)`
is `Some(k)`, then:
- if `k.insert_key()` is `Some(target)`, call `insert_resolved_key(target, false, None)`;
- if `k` is `KillLine`, apply Decision 4 by calling `insert_resolved_key` with
  `<Del>` in a loop.

Tests in `crates/rv-ex/tests/emacskeys_insert.rs` (new). For each of the eight
keys, use an **equivalence** test plus one absolute expectation, so the test
does not pass when both paths are broken. Run the same script twice: with the
emacs key and `set emacskeys`, and with the real key and the option off. Compare
the buffer text and cursor after `<Esc>`, after `u`, and after `j0.` on a
second identical line. The absolute expectations, on `abc def` unless stated:
- `A C-a X` gives `Xabc def`;
- `I C-e X` gives `abc defX`;
- `i C-f X` gives `aXbc def`;
- `A C-b X` gives `abc deXf`;
- `0i C-d X` gives `Xbc def`;
- `0lli C-k X` gives `abX` (equivalent to `<Del>` ×5);
- `i M-f X` on `日本 語テ ab` gives `日本 X語テ ab`;
- `A M-b X` on `日本 語テ ab` gives `日本 語テ Xab`.

Also:
- C-k on `日本語テスト` from the second character leaves `日`. On `e\u{301}xy`
  from the start, it leaves an empty line.
- `A C-k` on `ab\ncd` leaves the text unchanged, with no join.
- C-k with `nomodifiable` returns and leaves the text unchanged.
- `C-v C-a` with the option on still inserts `\x01`.
- AC4: `:inoremap <C-a> x` with the option on, `A C-a`, gives `abcx`.

Done when: the tests above pass, U1's tests still pass, and AC6 holds.

### U3: command line (AC3, AC4 command-line half)

Files:
- `crates/rv-engine/src/input.rs`: one hook just after the Insert dispatch
  (after input.rs:896, before input.rs:906). When the option is on,
  `self.command_line.is_some()`, `!self.command_line_literal`,
  `self.command_line_register.is_none()`, and `EmacsKey::from_key(key)` is
  `Some(k)`:
  - `LineStart`/`LineEnd`/`CharForward`/`CharBackward` replace `key` with
    `<Home>`/`<End>`/`<Right>`/`<Left>` and continue down the existing path;
  - the other four `return self.edit_command_line_emacs(k)`.
  Also add `mod command_line_emacs;`.
- `crates/rv-engine/src/input/command_line_emacs.rs` (new child module, so it can
  use the private `command_boundaries`). It holds `edit_command_line_emacs`,
  which does what the generic path does for an edit:
  - `discard_command_completion()`;
  - `prepare_command_line_echo()`;
  - `command_history.edit(..)`, only for the two edits that change text;
  - `command_line_typed = true` for typed input;
  - change the text and cursor;
  - the tail at input.rs:1450-1463 (store the cursor, then
    `redraw_command_line_echo_from(start)`, then `sync_command_line_cursor()`).

  The meanings follow Decision 5 and F7. A cursor of `None` means "at end":
  - **DeleteChar**: on an empty line, nothing happens. At the end, delete the
    previous boundary. Otherwise, delete the boundary after the cursor.
  - **KillLine**: truncate at the cursor.
  - **WordForward**: move at least one boundary, then keep moving while not at
    the end and the character at the cursor is not `' '`.
  - **WordBackward**: move back at least one boundary, then keep moving while
    the position is above 0 and the character before it is not `' '`.

Tests in `crates/rv-ex/tests/emacskeys_command_line.rs` (new). Run them as a
table over the prompts `:`, `/` and `?`. Type `ab cd`, the keys, then `X`, and
assert `command_line()`:
- `C-a` gives `Xab cd`;
- `<Home> C-e` gives `ab cdX`;
- `C-b` gives `ab cXd`;
- `<Home> C-f` gives `aXb cd`;
- `<Home> C-d` gives `Xb cd`;
- `C-d` at the end gives `ab cX`;
- `<Home> C-f C-k` gives `aX`;
- `C-k` at the end gives `ab cdX`;
- `<Home> M-f` gives `abX cd`;
- `M-b` gives `ab Xcd`.

Also:
- `C-d` on an empty `:` keeps the command line open (`Some("")`).
- `<Home> M-f M-f` on `ab cd ef` gives `ab cdX ef`.
- `:日本 語` with `<Home> M-f X` gives `日本X 語`.
- `:e\u{301}x` with `<Home> C-d` gives `x`.
- Search uses the edited text: on the buffer `foo bar`, `/xbar` then `<Home> C-d <CR>`
  leaves the cursor on `bar`.
- Shadowing: with the option on, `:se C-a X` gives `Xse`.
- AC4: `:cnoremap <C-a> x` then `: C-a` gives `x`. `:cnoremap <M-b> z` with a
  typed `Alt('b')` gives `z`.

Done when: the tests above pass, U1's tests still pass, and AC6 holds.

### U4: documentation (AC5)

Files: `docs/known-differences.md` and `docs/design.md`. Docs only, so it can
run in parallel with every other unit.
- `docs/known-differences.md`: add a row, "`emacskeys` (rust-vim extension)".
  - Reproduction: `:set emacskeys<CR>`, then `A<C-a>X<Esc>` on `abc` gives `Xabc`.
    Vim 8.2 answers `E518`.
  - Rationale: an intentional, opt-in extension.
  - Shadowed meanings: `c_CTRL-A`, `c_CTRL-D`, and `c_CTRL-B` (now one
    character left).
  - Meta: recognised only when the terminal reports Alt as a modifier, not from
    `ESC` prefixes or 8-bit `æ`.
  - Insert `C-k` at the end of a line does not join lines.
  - Command-line `C-d` follows `c_<Del>`.
- `docs/design.md`:
  - In §Options (around line 740), add one paragraph: the global boolean,
    default off, the key table, Decisions 1-5 in one sentence each, and that it is
    not allowed in modelines.
  - In §Intentional differences (around line 895), add a row pointing to the
    known-differences entry.
- `README.md` has no option list (its "Option" table is command-line flags,
  README.md:63), so it needs no change.

Done when: both files render as valid Markdown, with the table columns matching
the existing rows. The new text must describe behaviour that U1-U3's tests pin.
If a unit's behaviour changes before merge, U4 follows that behaviour. AC6 still
applies to the tree.

## Acceptance criteria → units

| AC | Approach | Unit(s) |
| --- | --- | --- |
| AC1 option, off is unchanged | Table entry and catalogue line. The only new code on the off path checks one boolean | U1 |
| AC2 Insert keys | Decisions 1, 2, 4 and 6. Equivalence tests | U2 (needs U1) |
| AC3 command-line keys | Decisions 1, 5 and 6. Tests over `:`, `/`, `?` | U3 (needs U1) |
| AC4 mappings win | Translation after mapping (Decision 1), and the Meta merge skip after the Alt-form lookup (Decision 3) | U1 (Meta test), U2, U3 |
| AC5 docs | known-differences row, design §Options and §Intentional differences | U4 |
| AC6 checks | Run per unit and once after all merges | all |

## Risks

- **Load-bearing assumption:** a `<M-f>` user mapping matches the unmerged
  `Alt('f')` at input.rs:455. F3 shows it fires today, but the probe did not
  show whether it matches before or after the merge. If it matches only after
  the merge, AC4 breaks for Meta mappings. Cheap check: U1's "Meta mapping"
  test. Fallback if it fails: skip the merge only when no mapping in the current
  mode has a LHS that starts with the merged character.
- Meta may not reach the engine on common terminal setups. Examples: xterm with
  `metaSendsEscape`, or macOS Terminal with "Use Option as Meta Key", where
  Alt-f arrives as `ESC f` (F4). There, M-f/M-b do nothing new, and Esc then f
  keeps its Vim meaning. This is an intentional consequence of Decision 3, and
  it is open question 1.
- `.` after Insert `C-k` deletes the same number of characters, not "to end of
  line", on a line of a different length (Decision 4).
- Plugin or `:normal` input that contains `C-a`…`C-k` gets the emacs meanings
  while the option is on (Decision 1 translates keys from every source except
  literals).
- PTY differential scripts that compare `:set all` or option-name completion
  with Vim will now show an extra `emacskeys` entry. Examples:
  `scripts/differential-bulk-option-reset.py`,
  `scripts/option-completion-native.json`. They are outside AC6 (CI is
  build-only since commit `a73ee4ac`). Whether they fail was not checked.
- Vim's command-line meanings (F7) were observed on Vim 9.1, not on the pinned
  8.2.3995.

## Open questions (default taken if nobody answers)

1. Should `ESC f` / `ESC b` count as M-f/M-b while `emacskeys` is on, perhaps
   only within `ttimeoutlen` once `ttimeout` is set? Default: **no**
   (Decision 3). Such terminals then need modifyOtherKeys or CSI-u for Meta.
2. Should Insert `C-k` at the end of a line join the next line, as Emacs
   `kill-line` does? Default: **no** (readline behaviour, Decision 4).
