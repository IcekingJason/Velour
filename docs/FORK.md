# This fork: Smooth, shaped for speed

This repository is [IcekingJason/smooth](https://github.com/IcekingJason/smooth), a fork of
[fursonek/smooth](https://github.com/fursonek/smooth) at version 0.6.0. It stays under **GPL-3.0-only** like the original
(`motion`, `shapes` and `compose` remain MIT or Apache-2.0, as upstream licenses them). The upstream project keeps its
own copyright and authorship; everything added here is a modification, not a replacement, and `git log` shows exactly
what changed.

The rule of the fork is the rule of the original, made stricter: **no WebView, no browser engine, no Chromium, no
Tauri, no background service.** Every feature is plain Rust in the same six crates, drawn by the Windows compositor.

Ideas come from an earlier Tauri project of the same author (SuperDuperUltraLauncher: a spring-driven search box, a site
shelf, pinned triggers, Everything search, Bing suggestions, uAPI modules). Only the parts that stay light were brought
over, rebuilt natively.

## What is new

### Search on its own, and a search box on the bar

Search is a panel of its own now; Start is the grid (tiles, recent files, all apps) and no longer turns into a list of
results when something is typed.

- **On the bar** there is a small **Search** island (`Island::Search`, always there, right after the pill; settings from
  before it existed get it there on the next start): a magnifier and the word *Search*. A click opens the Search panel.
  With *Floating panels* off, the box itself grows into the panel; with it on, the panel opens above the box.
- **It opens from** the box, **Win+S**, the box at the top of Start, or by typing anything while Start is open (the
  first letter moves over to Search). Win still opens Start.
- **The panel itself** follows the Windows 11 Search rebuilt in late 2026: **one compact column, no side pane.**
  500 px wide, 46 px rows, at most six of them; it shrinks to the number of results. The rounded field has an accent
  ring, a clear button, and — when a sign picks a mode (`=`, `+`, `:`, `>`) — a small coloured pill inside the field
  saying which one (`Calculator`, `Files only`, `Web`, `PowerShell`). Each row has a soft tile in the colour of its
  kind (sky for sites, amber for conversions and sums, mint for files and to-dos, pink for the stash and suggestions,
  violet for notifications), a chip naming the kind, and **the letters that matched lit up** in that colour.
  **Switches sit inline in their rows**, as in the new Windows Search: Wi-Fi, Bluetooth, Quiet, Focus, Mute and Dark
  mode show a real switch at the right end of the row instead of a chip.
- **The chosen row opens a drawer, in place** (Windows' inline previews and actions, without a side pane): under its
  words the focused row grows by 46 px and shows what can be done with it as pill buttons — *Pin to Start*, *Only
  copy*, *Draw on it*, *Show in folder*, *Keep*, *Dismiss*… — and, for a copied picture, its **thumbnail** right next
  to them. Whatever does not fit in the row stays behind the `⋯` button on the right of the header and in the
  right-click menu, whose first line is always what Enter does. The panel height follows the chosen row, so arrowing
  through the list lets it breathe in and out. The slim footer says what Enter will do to the chosen row (Open, Copy,
  Paste, Turn off, Mark as done…).
- **Before anything is typed** the panel is a trigger page in the manner of SuperDuperUltraLauncher's `?` page: a
  **3 × 4 grid of tiles** (500 × 572 px, not a flat strip), one per thing search can do. All tiles share one calm
  frosted material (no washes of colour, no gradients): a translucent card, a hairline, a rounded sign that carries
  the colour, the name, a line about it and the keys that lead there in quiet caps. The chosen tile lifts a little,
  brightens and wears the accent ring. **A tile never fills in a worked example**: the four sign tiles put their sign
  alone into the box (`+`, `:`, `>`, `=`), the mode pill appears and the panel waits with a hint line for what goes
  after it; the other tiles open the panel or action they stand for:

  | Tile | Keys | What it does |
  | --- | --- | --- |
  | Files | `+` | puts `+` into the box: files only through Everything or the Windows index |
  | Web | `:` | puts `:` into the box: web search with Bing suggestions |
  | PowerShell | `>` | puts `>` into the box: run a command and copy its output |
  | Calculator | `=` | puts `=` into the box: SuperDuperUltraLauncher's `=` calculator mode (`=2+2*3`, `=sqrt(16)`) |
  | To do | — | opens Home on the to-do list |
  | Clipboard | `Win+V` | opens the stash of copied things |
  | Notifications | `Win+N` | opens Home on notifications |
  | Quick settings | `Win+A` | opens Quick settings (Wi-Fi, Bluetooth, Quiet, Focus, Sound/Mute, Dark mode, Night light) |
  | Start | `Win` | opens Start (pinned tiles, recent files, all apps) |
  | Home | — | opens Home (music, timer, calendar) |
  | Focus | — | starts a focus session |
  | Settings | — | opens Smooth's settings |

  The arrows move the ring through the grid, Enter takes the chosen tile and a click takes any; typing anywhere
  switches at once to the list of results.
- **What search finds in the app**:
  - **To-dos**: a few words of a task find it; Enter ticks it off (or puts the tick back) and the row follows at once;
    the row's actions also open Home on its to-do tab.
  - **The stash** (what was copied and kept): texts, links, colours, codes, files and pictures, found by the same
    search the clipboard panel uses; Enter pastes it where you were, and the drawer offers only copy, keep/unpin, open
    link, draw on a picture, show in folder and delete.
  - **Notifications**: title, body and app are searched; Enter opens what the notification came from, the drawer's
    Dismiss removes it and the list follows.
  - **Controls**: the switches of quick settings by name — Wi-Fi, Bluetooth, Quiet (do not disturb), Focus, Sound/Mute,
    Dark/Light theme, Night light — in English and Chinese words. Enter flips a switch without closing the panel and
    the row says how it is now; Night light opens the page Windows keeps for it.
- Keyboard: ↑ ↓ choose rows; **→ steps into the chosen row's drawer pills** and ← → walk them (← on the first goes
  back to the row), Enter does what the focused pill says, Esc leaves the pills first; on the row itself Enter does
  what the footer says (or flips the switch of a control), Ctrl+Enter runs an app as administrator, Esc clears the box
  (a second Esc closes). The focused pill is lit in the accent colour and the footer names it (`Enter · Pin to
  Start · ← → Choose · Esc Back`).

Where search lives, if you want to change it:

| File | What it does |
| --- | --- |
| `crates/core/src/search.rs` | Scoring of names (`score`), web shortcuts, `as_url`, the signs `+`, `:`, `>` |
| `crates/core/src/calc.rs`, `units.rs`, `sites.rs`, `page.rs` | Sums, unit conversion, the site shelf, page/Bing parsing |
| `crates/shell/src/search.rs` | Turns all of that into the rows of results (`results`, `stash_hits`, `todo_hits`, `note_hits`, `control_hits`, `suggestion_hits`, `file_hit`, pins) |
| `crates/shell/src/views/search.rs` | The Search panel: box, examples, results, preview card |
| `crates/shell/src/views/start.rs` | Start: grid, recent files, all apps, the box that opens Search |
| `crates/shell/src/views/bar.rs` | The Search island on the bar |
| `crates/shell/src/input.rs`, `jobs.rs`, `app.rs` | Typing and keys, delayed jobs (files, suggestions, preview), state handling |
| `crates/platform/src/everything.rs`, `files.rs`, `web.rs`, `uapi.rs` | Everything and the Windows index, HTTP, uAPI |

### Quick-launch grid in Start

- Tiles are no longer only apps. A tile is an **app**, a **site** from the shelf, a **file or folder**, or any **web
  address**. Pin any of them from a search row (*Pin to Start*) or remove them from the tile's right-click menu.
- **Trigger aliases**: give a tile a short alias (`gh`, `rs`, `np`). Typing `@rs` or just `rs` (two letters or more, or
  any prefix after `@`) puts that tile first, ahead of calculations and apps. Tiles show their alias as a small badge.
- **Order by hand**: drag a tile over another one (they trade places while the pointer is over them), or select a tile
  with the arrow keys and press **Alt+← / Alt+→**. The right-click menu has *Move left*, *Move right*, *Set alias…* and
  *Remove from Start*.
- The grid is still the taskbar's pins until the first change; after that it lives in `config.toml`:

```toml
[bar]
start_pins = [
  { kind = "site", target = "https://github.com", alias = "gh", name = "GitHub" },
  { kind = "app", target = "notepad", alias = "np" },
  { kind = "file", target = 'C:\Users\me\Documents\report.docx', alias = "rep" },
  { kind = "web", target = "https://www.rust-lang.org", alias = "rs" },
]
```

Old configs with `start_pins = ["notepad", "steam:10"]` still load: a bare string is an app tile.

### Signs in Start

| Typed | What happens |
| --- | --- |
| `> Get-Date` | Runs the command in Windows PowerShell (hidden, profile skipped, 10 s limit) and shows what it printed in a panel. Enter or the Copy button copies the output; *Run again* repeats it. The command itself can be copied from its line. |
| `+report` | Files only, as the whole list, from the first letter on (no two-letter threshold). Needs Everything or the Windows index. |
| `:rust` | Web mode: Bing's suggestions above the direct search row. Enter searches the chosen suggestion. |
| `=2+2*3` | Calculator mode (SuperDuperUltraLauncher's `=`): one result row, Enter copies the number. `=sqrt(16)`, `=pi*2`, `=15% of 80` work too; a slip like `=nope` or `=1/0` falls back to ordinary search. Without `=` a sum typed into the box still shows its result among the rows, as before. |
| `@alias` | The pinned tile with that alias first. |

### Sites shelf

Twelve sites people type by name (YouTube, Bilibili, GitHub, Wikipedia, 知乎, Reddit, X, 网易云音乐, 百度, Google,
Figma, Stack Overflow) with aliases in several languages, tags and domains. Matching is accent- and case-blind and
forgiving of typos of four letters or more (`youutbe`, `githbu`). A typed address that belongs to a site shows the site
row instead of a bare address row. Sites are in `crates/core/src/sites.rs`, tested.

### Unit conversion

`10 km to mi`, `100 c to f`, `2 gb in mb`, `100 km/h to mph`, `1 ha to m2`, `1 kcal to kj`… give one answer, ready to
copy (Enter). `10 km` alone lists the common units of that measure. Bytes count 1024 (as Explorer does), bits 1000.
`crates/core/src/units.rs`, tested.

### Files through Everything

When Everything (voidtools) is installed and running, file search asks it first: `Everything64.dll` from beside the
program or from the Everything folder, otherwise `es.exe` (UTF-8 export file, 800 ms limit, fuzzy `*` fallback and
neighbour swaps). System places (`Windows`, `AppData`, `$Recycle.Bin`, WindowsApps, System Volume Information) and
hidden/system files are left out. When Everything is not there, the Windows index is asked as before. The switch is
*Settings → Search → Use Everything*. `crates/platform/src/everything.rs`.

### Search experience

- **Bing suggestions** after `:` (config `search.suggest`, on by default; 600 ms limit, stale answers dropped).
- **Page previews**: when what you typed is a web address, its title and description replace the plain address row
  once the page answers (3 s limit, UTF-8/UTF-16/GBK tolerant). `crates/core/src/page.rs` holds the parsers.
- Clearer rows: sites, conversions, pinned tiles, suggestions and files each carry their own kind label; everything
  still sorts by one score, so the best answer stays first.

### Plug-in modules and uAPI (scaffold only)

A small native module system — **with no module built in**. Content that comes from a service such as uAPI (a quote,
a hot list, a picture of the day) is not shipped inside the program: it belongs in a module somebody adds on purpose,
so what runs and what talks to the network stays the user's choice.

- `crates/core/src/plug.rs` — the shared panel shape: title, tone (warm/cool/pink/mint), input line, chips, rows
  (open a link or copy text), status (idle/loading/ready/failed), note.
- `crates/core/src/uapi.rs` + `crates/platform/src/uapi.rs` — a small uAPI client: base address, `Authorization:
  Bearer` for a key, `Ratelimit` header parsing (resource pack, balance, guest points), error messages, GET and JSON
  POST.
- `crates/shell/src/plugins.rs` — the registry (`PLUGINS`, empty) and `crates/shell/src/views/module.rs` — the one
  view every module draws in. Typing a module's trigger word as the first word of Start or Search opens its panel;
  the rest of the line goes to the module, and its input line stays editable (pauses in typing trigger a fresh fetch).
- Optional key for modules that want one: `[uapi] key = "…"` in `config.toml` (guests get the monthly guest allowance
  without one).

To add a module: create `crates/shell/src/plugins/<id>.rs` with a `Plugin` (id, glyph, triggers, English text keys,
tone, `load`), add its `tr("…")` texts to `scripts/add-translations.mjs` and run it, then add one line to `PLUGINS` in
`plugins.rs`. The module gets its panel, keyboard (↑/↓ choose, Enter opens or copies, chips by click), async fetch and
error state for free. `--render plugin-single`, `plugin-loading`, `plugin-failed` and `plugin-chips` show the panel
with made-up data.

## Building on this machine

The first build failed with `LNK1104: cannot open msvcrt.lib`: `rustc` picked the Visual Studio under
`D:\DEV\Visual Studio`, whose MSVC folder only has `lib\onecore` (no desktop x64 libs). The full installation is the
Build Tools one (`C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\VC\Tools\MSVC\14.50.35717`). Cargo now
uses it through `%USERPROFILE%\.cargo\config.toml`:

```toml
[target.x86_64-pc-windows-msvc]
linker = "C:\\Program Files (x86)\\Microsoft Visual Studio\\18\\BuildTools\\VC\\Tools\\MSVC\\14.50.35717\\bin\\HostX64\\x64\\link.exe"
rustflags = [
  "-C", "link-arg=/LIBPATH:C:\\Program Files (x86)\\Microsoft Visual Studio\\18\\BuildTools\\VC\\Tools\\MSVC\\14.50.35717\\lib\\x64",
  "-C", "link-arg=/LIBPATH:C:\\Program Files (x86)\\Windows Kits\\10\\Lib\\10.0.26100.0\\ucrt\\x64",
  "-C", "link-arg=/LIBPATH:C:\\Program Files (x86)\\Windows Kits\\10\\Lib\\10.0.26100.0\\um\\x64",
]
```

(or run `cargo` from a `vcvars64.bat` prompt of that Build Tools installation).

## Trying it

```
cargo test --workspace
cargo build -p smooth-shell --profile fast
target\fast\smooth.exe --try
```

Views made up for the new pieces (`--render <view> out.png [light] [de]`):

`tiles`, `tiles-edit`, `menu-tile`, `search-empty`, `search-tiles`, `search-sites`, `search-convert`, `search-files`,
`search-suggest`, `search-shell`, `search-calc`, `search-eq`, `search-gt`, `search-plus`, `search-pills`,
`search-picture`, `search-todos`, `search-notes`, `search-stash`, `search-controls`, `plugin-single`,
`plugin-loading`, `plugin-failed`, `plugin-chips`, `shell`, `shell-running`, `shell-failed`, and `bar` with the
Search box on it.

Probe the platform pieces without the interface:

```
cargo run -p smooth-platform --example probe -- everything report
cargo run -p smooth-platform --example probe -- uapi
cargo run -p smooth-platform --example probe -- suggest rust
cargo run -p smooth-platform --example probe -- preview https://www.rust-lang.org
cargo run -p smooth-platform --example probe -- ps Write-Output hello
```

## Size, memory and processor

Release build: **4.27 MiB** (upstream v0.6.0: 3.95 MiB; +329 KiB for everything in this fork, no new dependencies).
At rest with fresh settings: **≈ 30–33 MiB** private memory and **≈ 2 % of one core**, the same as the upstream binary
on the same machine. Budgets, method and the comparison: [PERFORMANCE.md](PERFORMANCE.md); check them with
`powershell -ExecutionPolicy Bypass -File scripts\measure.ps1` (exit code 1 when a budget is over).

## Notes

- Updates look at `IcekingJason/smooth` (`crates/core/src/release.rs`), not upstream, so upstream releases are never
  installed over this fork. No release has been published from the fork yet; until then the check finds nothing.
- The fork's first batch has new interface texts translated into Simplified and Traditional Chinese; the other
  language files carry the English text as a placeholder so that every catalogue stays complete (the tests check it).
  Better words can replace them a line at a time.
- `smooth.exe`, the `Smooth` name, `%LOCALAPPDATA%\Smooth` and `SMOOTH_HOME` are unchanged for now.
