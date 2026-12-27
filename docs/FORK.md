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
  violet for notifications), a chip naming the kind, **the letters that matched lit up** in that colour, and a drawer
  whose resting pills take a quiet tonal container of that colour. With the **Monet** accent the kinds draw on the
  wallpaper's six colour families instead of the fixed pastels (see *Appearance* below).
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
  **3 × 4 grid of tiles** (500 × 492 px, not a flat strip), one per thing search can do. All tiles share one calm
  frosted material (no washes of colour, no gradients): a translucent card, a hairline, a rounded sign that carries
  the colour, the name and the keys that lead there in quiet caps — no blurbs or slogans. The chosen tile lifts a
  little, takes a breath of its own colour and wears the accent ring. **A tile never fills in a worked example**: the
  four sign tiles put their sign alone into the box (`+`, `:`, `>`, `=`), the mode pill appears and the panel waits
  with a single short line (`输入算式`, `输入文件名`…); the other tiles open the panel or action they stand for:

  | Tile | Keys | What it does |
  | --- | --- | --- |
  | Files | `+` | puts `+` into the box: files only through the chosen indexer (Windows index by default, Everything, Arke) |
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
| `crates/platform/src/indexer.rs`, `arke.rs`, `everything.rs`, `files.rs`, `web.rs`, `uapi.rs` | Registered file indexers (Arke, Everything, Windows), HTTP, uAPI |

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
| `+report` | Files only, as the whole list, from the first letter on (no two-letter threshold). Needs the chosen indexer or the Windows index. |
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

### File search indexers (switchable, registered)

File search asks a **registered indexer** by name. `crates/platform/src/indexer.rs` holds the `FileIndexer` trait
(`id`, `name`, `available`, `search`, optional streaming `stream`), the registry (`all`, `get`, `register`,
`windows`) and three built-in providers:

| id | Provider | What it is |
| --- | --- | --- |
| `windows` | `crates/platform/src/files.rs` | **The default.** Windows' own index (Windows Search): the user's profile first, then the other fixed disks for those who let Windows index more. Nothing to install, and what `+report` uses out of the box. |
| `everything` | `crates/platform/src/everything.rs` | Everything (voidtools), when installed: `Everything64.dll` from beside the program or from the Everything folder, otherwise `es.exe` (UTF-8 export file, 800 ms limit, fuzzy `*` fallback and neighbour swaps). |
| `arke` | `crates/platform/src/arke.rs` | [Arke](https://github.com/Koimsurai/Arke)'s integration API: `arke.exe --api -` with `{"v":1,"cmd":"search","query":"…","limit":N}` (4 s limit, one JSON line on standard output). Needs a running Arke with *Settings → Search → This PC* on and its first index built; otherwise it answers `unavailable`. `arke.exe` is looked for in `ARKE_EXE`, beside Smooth, `vendor\arke`, `C:\Program Files\Arke`, `%LOCALAPPDATA%\Programs\Arke` and `PATH`. |

All return `Hit { name, path, folder }`; system places (`Windows`, `AppData`, `$Recycle.Bin`, WindowsApps, System
Volume Information) and hidden/system files are left out. Whatever the settings picked is asked first, and when it is
not installed, not running, too slow or refuses the query, the **Windows index is used instead**. Nothing is lost when
Everything or Arke is closed.

The switch is *Settings → Start and search → File search* (文件搜索), and in `config.toml`:

```toml
[search]
indexer = "windows"   # or "everything" or "arke"
```

Old configs with `everything = true` keep using Everything (migrated on load); fresh configs default to `windows`.
Unknown ids fall back to `windows` at startup. To add a provider of one's own, implement `FileIndexer` in
`crates/platform` (or anywhere that can reach the platform crate) and call `smooth_platform::indexer::register` with a
`'static` value; it then appears in Settings and can be selected by its `id` without touching the shell. No list of
providers is hard-coded in the interface.

### Web engines of the user's own

The web shortcuts that used to be compiled in (`yt`, `gh`, `wiki`, `maps`, `so`, `crates`) are **gone**. Additional
search engines are data the user adds in *Settings → Start and search → Your search engines* (你的搜索引擎): a
keyword, an optional name, and an address format in which `{query}` (or `{q}` / `%s`) stands where the encoded words go. Typing
`<keyword> <words>` then offers a row that opens that address; keywords work in any script and ignore ASCII case.
Nothing is built in; a fresh config has no engines.

```toml
[search]
engine = "google"     # the default search row (Google, DuckDuckGo, Bing, Brave) stays a choice

[[search.engines]]
keyword = "gh"
name = "GitHub"
url = "https://github.com/search?q={query}"

[[search.engines]]
keyword = "哔哩哔哩"
url = "https://search.bilibili.com/all?keyword=%s"
```

Keywords cannot contain spaces or start with `+ : > = @` (search keeps those signs for its own modes), and the address
must start with `http://` or `https://`. `crates/core/src/search.rs` (`WebEngine`, `engine`), fields in the same
Settings page; the shell tests check that no engine is built in.

### Search experience

- **Bing suggestions** after `:` (config `search.suggest`, on by default; 600 ms limit, stale answers dropped).
- **Page previews**: when what you typed is a web address, its title and description replace the plain address row
  once the page answers (3 s limit, UTF-8/UTF-16/GBK tolerant). `crates/core/src/page.rs` holds the parsers.
- Clearer rows: sites, conversions, pinned tiles, suggestions and files each carry their own kind label; everything
  still sorts by one score, so the best answer stays first.

### Clipboard history in the Search panel's clothes

The Win+V page (`crates/shell/src/views/clips.rs`) is now a compact single column like the Search panel, not an 800 px
list with a side preview: 500 px wide, a rounded search field with accent ring and clear button, quiet sort chips
(All / Pictures / Texts / Files) with the clear button on the right, rows 46 px high in one column (Pictures included —
no separate grid), and at most six rows plus the chosen one's drawer before the list scrolls. A row has the same soft
tinted sign tile as Search, the title with the typed letters lit in the kind's colour, a line with when and what it is,
and a kind chip (`Text`, `Web`, `Picture`, `Screenshot`, `File`, `Code`) with a pin when kept. The chosen row opens an
inline drawer inside its card: a 34 px thumbnail for a picture and action pills (`Only copy`, `Open link` / `Draw on it` /
`Show in folder`, `Keep`/`Unpin`, `Delete`) in the tonal colour of their kind; what does not fit goes behind `⋯` and into the same right-click
`Menu::Stash`. The footer carries the keys (`Enter` Paste, `Ctrl+Enter` Only copy, `Ctrl+P` Keep/Unpin, `Del` Delete,
`Esc` Close). Kept items still stand under *Kept*, the rest under *Recent*; the drawer pills, chips and title highlight
share the Search panel's helpers (`views/search.rs`: `tint_color`, `soft`, `chip`, `title_matched`, `fit_pills`,
`draw_pills`). The grid keyboard navigation is gone with the grid: ↑/↓ move by one, Page Up/Down by six, Ctrl+Tab
cycles the sorts, and hovering a row selects it as before.

### Appearance: custom date format, Monet accent

- **Date format**: *Settings → Appearance → Date and time → Date format* (`[look] date_format`, empty by default) takes a
  short pattern; a preview of today under the field follows it as it is typed. Tokens follow the usual custom date
  formats: `yyyy`/`yy`, `MMMM`/`MMM`/`MM`/`M`, `dddd`/`ddd`/`dd`/`d`; `'…'` keeps text literally, `''` is a quote and `\`
  escapes the next character. Names come from the interface language. It is used for the bar's date (and its tooltip),
  the Home header, calendar day labels, dates in search rows, the screen-time day and the `State::date_pattern` helper;
  empty keeps the old localized forms. `i18n::format_date` in `crates/core/src/i18n.rs`, clamped to 64 characters and
  stripped of control characters by `Config::repair`.
- **Monet accent** (莫奈取色): the accent swatches gain a sixth-colour gradient circle (`[look] accent = "monet"`).
  `color::monet` in `crates/shapes/src/color.rs` sorts the wallpaper's pixels into the six 60° families of the hue
  wheel, averages each family's colour (the six-colour palette), and blends the present families by a weighted circular
  mean of hue, saturation and lightness into one readable, vivid accent; families the image lacks get quiet shades a
  sixth of the wheel away from it, leaned towards the accent. A grey wallpaper has no palette and falls back to the
  plain automatic colour. The wallpaper worker computes it beside the classic accent (`jobs::wallpaper`,
  `Msg::Wallpaper`) and `App::look` uses it when `accent = "monet"`; the selected swatch shows the six palette colours
  as a horizontal gradient.
  - **Controls by type and hierarchy**: `Palette::families` carries six tones (warm, lime, mint, cool, violet, pink).
    Normally they are the familiar semantic pastels; with `accent = "monet"`, `Palette::with_families` replaces them
    with the wallpaper's six families, each made readable on the theme (`readable_on`: lifted on dark glass, darkened
    to 4.5:1 on light glass). `tint_color` maps every kind to its family, so the Search trigger tiles, row sign tiles,
    chips, matched letters, mode pill and drawer pills — and the Clipboard rows that share those helpers — take
    different families by kind. Quick settings (`views/quick.rs`) gives its wide tiles and shortcuts their kind's tone
    when on (Wi-Fi cool, Bluetooth violet, Sound pink, Power warm, Focus mint…) with `ink_on` choosing the ink, while
    the primary accent (`Palette.accent`) stays for selection, focus rings, sliders and switches. Hierarchy stays
    legible: full tone for signs and matched letters, a soft tonal container for tiles and pills, the primary accent
    for the focused pill and chosen card.
- **Centred floating panels**: *Settings → Bar* now has **Keep floating panels centred** (`[bar] floating_center`,
  default off) which appears once *Floating panels* is on. It keeps Start, Home, Search, quick settings and the other
  floating panels over the middle of the bar (`layout::centered_popover`) instead of over the island that opened them,
  while the bar's icons still stay in place; the pop-in grows from where the panel sits.

### OpenCode Go limits

OpenCode Go's limits live on OpenCode's servers, so Smooth asks for them when the AI limits refresh (every minute while
the island is on the bar, every ten without it):

- The login is the one OpenCode keeps on this PC. OpenCode 2's `opencode.db` (`credential` table, opened read-only)
  gives the active `opencode-go` API key, the legacy `opencode` API key when there is no `opencode-go` one, or an
  unexpired Console OAuth sign-in under `opencode`; the older `auth.json` is read when the database has none.
- An API key calls `https://opencode.ai/zen/go/v1/usage`; a Console sign-in calls `<console>/api/go/status` with its
  `x-org-id` header. A key without Go (403) or a refused key (401) simply produces no account.
- Each account has three windows: rolling five hours (Session), weekly (Week) and monthly (Month). They are read by
  `usage::opencode_go` and `usage::opencode_go_console` in `crates/core/src/usage.rs`; credentials come from
  `crates/platform/src/opencode.rs`; the refresh is `jobs::opencode_go_plans` in `crates/shell/src/jobs.rs`.
- The switch is *Settings → AI limits → OpenCode Go* (`[ai] opencode_go`, on by default). With no login found the row
  says where to sign in.
- `cargo run -p smooth-platform --example probe -- opencode-go` shows what Smooth found and asks, without printing the key.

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
cargo run -p smooth-platform --example probe -- indexer arke report
cargo run -p smooth-platform --example probe -- indexer windows report
cargo run -p smooth-platform --example probe -- uapi
cargo run -p smooth-platform --example probe -- suggest rust
cargo run -p smooth-platform --example probe -- preview https://www.rust-lang.org
cargo run -p smooth-platform --example probe -- ps Write-Output hello
```

Views with settings tried out: `target\fast\smooth.exe --render settings-look out.png wall=docs/images/dark.jpg
accent=monet date=yyyy-MM-dd`, `--render settings-bar out.png floating`, `--render clips out.png`.

## Size, memory and processor

Release build: **4.43 MiB** (upstream v0.6.0: 3.95 MiB; +492.5 KiB for everything in this fork; no new crate in
`Cargo.lock`, `smooth-platform` now uses the workspace's `serde` and `serde_json` for Arke and OpenCode).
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
