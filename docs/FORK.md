# This fork: Velour, shaped for speed

This repository is [IcekingJason/Velour](https://github.com/IcekingJason/Velour), a fork of
[fursonek/smooth](https://github.com/fursonek/smooth) based on upstream 0.7.1, released here as `0.7.2` and now `0.7.4`.
It stays under **GPL-3.0-only** like the original
(`motion`, `shapes` and `compose` remain MIT or Apache-2.0, as upstream licenses them). The upstream project keeps its
own copyright and authorship; everything added here is a modification, not a replacement, and `git log` shows exactly
what changed.

The fork is called **Velour** now: it keeps the quiet, smooth glass of its origin while taking its own road, separate
from Smooth and from upstream. The product name lives in `crates/core/src/lib.rs` (`APP`), the program is `velour.exe`,
its data folder is `%LOCALAPPDATA%\Velour` and its variables are `VELOUR_HOME` / `VELOUR_SCREEN` / `VELOUR_TEST` (the
old `SMOOTH_HOME` / `SMOOTH_SCREEN` / `SMOOTH_TEST` still work). The internal Rust crate names stay `smooth-*` so that
upstream merges remain easy to read. On the first start after the rename, `%LOCALAPPDATA%\Smooth` is copied safely into
`%LOCALAPPDATA%\Velour` through a temporary folder (the old folder is left as a backup, and is used as a fallback if
copying fails); the old autostart entry moves to Velour and a Claude Code status line naming `smooth.exe` is repointed.
`--install` removes the old Smooth shortcut and Installed apps entry.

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
  | Quick settings | `Win+A` | opens Quick settings (Wi-Fi, Bluetooth, Quiet, Focus, Sound/Mute, Dark mode, Night light, Mobile hotspot, HDR, Colour profile, Touch keyboard, IME and input layout) |
  | Start | `Win` | opens Start (pinned tiles, recent files, all apps) |
  | Home | — | opens Home (music, timer, to-do, notifications, stash) |
  | Calendar | — | opens the date, time and analog clock panel |
  | Focus | — | starts a focus session |
  | Settings | — | opens Velour's settings |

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

### Start folders and the upstream pin model

Upstream 0.7.1 brings its own Start pin model (`smooth_core::start::{StartPins, Pin, Tile, Folder}`): Start's
pinned grid holds apps and folders. Dragging one app onto another makes a folder, the right-click menu can rename or
ungroup it, and `bar.start_pins` stores app ids and `{ id, name, apps }` folders. Velour 0.7.1 uses that model rather
than the fork's old quick-launch grid: `TileKind::Site`/`File`/`Web`, aliases and the separate `Act::TilePin` actions
were dropped, and site or file rows in Search no longer offer *Pin to Start* (apps still do). Old configs that still
have the old object entries under `start_pins` keep the rest of their settings; only that key is dropped. Search's
own trigger tiles, history and mode signs below stay.

### Signs in Search

| Typed | What happens |
| --- | --- |
| `> Get-Date` | Runs the command in Windows PowerShell (hidden, profile skipped, 10 s limit) and shows what it printed in a panel. Enter or the Copy button copies the output; *Run again* repeats it. The command itself can be copied from its line. |
| `+report` | Files only, as the whole list, from the first letter on (no two-letter threshold). The `+` is stripped before the request reaches the indexer. If the chosen indexer is not running, a quiet line above the results says so and Windows Search is used; if Windows Search is stopped too, the usual user folders are scanned directly. |
| `:rust` | Web mode: Bing's suggestions above the direct search row. Enter searches the chosen suggestion. |
| `=2+2*3` | Calculator mode (SuperDuperUltraLauncher's `=`): one result row, Enter copies the number. `=sqrt(16)`, `=pi*2`, `=15% of 80` work too; a slip like `=nope` or `=1/0` falls back to ordinary search. Without `=` a sum typed into the box still shows its result among the rows, as before. |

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
| `arke` | `crates/platform/src/arke.rs` | [Arke](https://github.com/Koimsurai/Arke)'s integration API: `arke.exe --api -` with `{"v":1,"cmd":"search","query":"…","limit":N}` (4 s limit, one JSON line on standard output). Needs a running Arke with *Settings → Search → This PC* on and its first index built; otherwise it answers `unavailable`. `arke.exe` is looked for in `ARKE_EXE`, beside Velour, `vendor\arke`, `C:\Program Files\Arke`, `%LOCALAPPDATA%\Programs\Arke` and `PATH`. |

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

### Manage button for user-scripted AI limits

A plan parsed from a user JSON file/address (`usage::own`) or from a saved provider answer (`usage/saved.rs`) accepts an
optional `url` field: only `http://` and `https://` links without whitespace are kept, clipped to 500 characters. When a
`Plan` has one, the AI limits panel draws a compact **Manage** button at the right of its service card header (shared once
for a grouped service card) with `Act::Url(url)`, opening the provider's dashboard in the default browser. Existing
providers without the field are unchanged.

### Custom websites and browser bookmarks

*Settings → Start and search → Your sites* stores `[[search.sites]]` entries (`name`, `url`, optional `aliases`): typing the
name, an alias or the domain offers a site row with the same scoring as the built-in shelf. A missing scheme becomes
`https://`; only http(s) addresses are kept. Browser bookmark sources are listed one by one (`[search] bookmark_browsers`,
**all off by default**; `BOOKMARK_SOURCES` in `crates/core/src/sites.rs`): Edge, Chrome, Firefox, Brave, Chromium, Vivaldi,
Opera, Opera GX, LibreWolf and Waterfox. Only a source whose id the user explicitly adds is opened. Up to 800 http(s)
bookmarks from those sources are kept in `%LOCALAPPDATA%\Velour\bookmarks.json` and refreshed at startup, every five
minutes, on resume and when Search opens; changing the selection clears previous results and reads only the new selection.
Bookmarks appear as `Bookmark` rows and never leave the computer; turning every browser off clears them.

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

- **Search history of applied results**: history records the result that was actually opened or run (app launch,
  file, web/site URL, calculator copy, control switch and so on), not the query text. `App::remember_search` (`acts.rs`
  and the Enter path in `input.rs`) converts a `Hit` into a `search::HistoryItem` with its title, sub, kind, icon,
  tint and repeatable `HistoryAction` (`Launch`, `Url`, `Copy`, `Shell`, `Wifi`, `Open(What)`…); non-repeatable rows
  are skipped. Items are stored in `%LOCALAPPDATA%\Velour\search.json` (at most 50, case-insensitive duplicates of
  the same title and kind move to the front via `search::remember`). The empty Search page shows up to six under the
  trigger grid, with **Clear history**; clicking one repeats that result's action and moves it to the front.
  `[search] history` (default on, *Settings → Start and search → Search history*) switches recording and the
  section off.
- **Leaner trigger page**: `views::search::features()` drops the Start, Home and Focus tiles, leaving nine tiles in
  a 3 × 3 grid; `grid_height()` and `history_height()` size the scroll body.
- **Multiple custom engines**: *Your search engines* has an explicit **Add** button (`Act::Submit(Field::EngineUrl)`)
  below the keyword/name/address fields; the list stays a `Vec<WebEngine>` and several entries are added, listed
  and removed independently.
- **Default bar**: `Bar::default().order` is `[Apps, Pill, Tray, Status, Background, ShowDesktop, Ai]`, matching the
  desktop layout with Start and Search left to the Home bottom switcher; the legacy `islands_version` migration
  still puts those islands back once for old configs that never had the optional switches.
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
- **Wallpaper tint and component shadow**: *Settings → Appearance* adds two sliders. **Wallpaper tint**
  (`[look] wall_tint`, 0–1, default 0.5) blends the glass tint (and solid fallback) towards colours from the
  wallpaper's Monet accent via `Palette::with_wall_tint` in `crates/shapes/src/color.rs`; 0 leaves the
  accent-only tint as it was, 1 lets the wallpaper colour dominate, and the glass opacity stays whatever **Tint**
  sets. **Shadow** (`[look] shadow`, 0–1, default 1) multiplies the theme shadow strength used by `Overlay::shadow`
  for every bar island and panel (`0` turns the shadow off, `1` keeps the dark theme's full shadow / light theme's
  softer one). Both apply live while dragging, since `App::set` re-runs `App::look` and schedules `restyle`.
- **Centred floating panels**: *Settings → Bar* has **Keep floating panels centred** (`[bar] floating_center`,
  default off) which appears once *Floating panels* is on. It keeps Start, Home, Search, the date/time panel and
  the other floating panels over the middle of the bar (`layout::centered_popover`) instead of over the island that
  opened them, while the bar's icons still stay in place; the pop-in grows from where the panel sits. Quick settings
  are the exception: `overlay::centred_floating` excludes `What::Quick(_)`, so they stay anchored above the status
  island (or the quick-settings chunk that opened them) even when the setting is on.

### Start on its own, Search as a round two-tone icon

- **Start and Search can be islands of their own** (`Island::Start` / `Island::Search`, available as switches under
  *Settings → Bar → Islands*; default order `… pill, search, start, apps …`). It is no longer drawn inside the apps
  island: `start_button` in `views/bar.rs` gives it the same round, four-lobe mark (`Drawn::Mark`) as before, now in a
  **40 × 40 px circle** like Show desktop and the AI button (no slot padding). Dragging it moves it
  anywhere along the bar (`Grab::Island`, `[bar] order`), a click toggles Start, a right click opens the power menu, and
  the mark lies on its side while Start is open (`Overlay::refresh` turns `Island::Start`). Configs written before it
  existed get it inserted right before the apps, where it used to stand; a Start the user has moved stays put.
  `panel_owner(What::Start)` still makes a growing Start panel open from the pill; with floating panels it now anchors to
  the Start button (`App::open` looks at `Island::Start`), and with *Keep floating panels centred* it stays centred.
- **Search is a pure icon in the same manner**: `Island::Search` is now a 40 px circular icon-only button like Start,
  with no "Search" words beside it, and has its own switch under *Settings → Bar → Islands*. Its sprite is
  `Drawn::Search` (`ui.rs`): a rounded two-tone magnifier — the lens ring in
  the accent, the handle in `accent.mix(text, 0.5)`, drawn as overlapping round drops so both ends are round. It grows
  under the pointer, gives way when pressed (`spot.pic = "search:"`), keeps "Search" as tooltip and "Search apps, files
  and the web" for screen readers, and the whole island still toggles the Search panel.
- **The magnify lens works across islands**: it used to measure positions from the apps island's left edge, so a
  sprite in another island could not grow correctly. `Lens::attach` now takes the surface's origin on the page, overlays
  follow the pointer in page coordinates (`Overlay::magnify` / `lens_to`), and the pointer enables the lens over the
  apps, Start and Search islands (`input.rs`), so every icon grows smoothly wherever it is placed along the bar.

### Start: All apps by letter, with folders that open in place

The top of Start is the upstream pinned-app grid (with folders and drag reordering) and recent files. **All apps** below them is now the
catalogue, the way Windows' own Start menu arranges it:

- **Letter sections.** Apps and folders are sorted by name (case- and accent-blind through `search::fold`) and grouped
  under `#` (digits and symbols), `A`–`Z` headings and, where a script has its own labels, those labels, each with a
  hairline. Accented Latin letters fold into their plain letter (`élan` under E). Non-Latin names go where **Windows'
  own Start collation** puts them, read from WinRT `Windows.Globalization.Collation.CharacterGroupings` for the
  interface language (`platform/src/util.rs::character_group`): under a Chinese interface `微信` is filed under `W`
  by its pinyin initial (`拼音W`), not under `#`; under other collations Windows' label is used as the heading (for
  example `あ` for kana, `Ж` for Cyrillic, or `漢字/汉字` → `漢字` for Han in an English collation), shown once
  under its first part. Only things that really begin with a digit or symbol (`3D 查看器`, `7-Zip`) stay under `#`.
  The six-column icon grid stays; only the headings are new.
- **Folders from the Start menu's Programs folder.** `platform/src/apps.rs` reads both Programs folders (all users,
  then this user's, which wins on a name clash), ignores hidden files, web links, help files and the `Startup` folder,
  matches each shortcut to the app Windows lists in `shell:AppsFolder` (by target and name), and gives that app its
  folder path (`App.folder`). Shortcuts Windows does not list as apps — uninstallers, read-mes, websites — are not added
  to Start. Folders that end up with one program, chains of folders with one child, and folders with nothing left are
  flattened away the way Start menus have always done; a program stays in the first folder it is found in, never twice.
- **Folder cards open in place.** A folder is a tile in the same grid: soft accent square with a folder sign, a small
  count pill (how many programs are inside, sub-folders included) and a chevron. A click (`Act::StartFolder`) opens it
  under its row in a lighter card: a nested six-column sub-grid of its apps and sub-folders, each sub-folder
  opening recursively the same way. The cards stay where they are in the alphabetical sections, so closing one puts
  everything below back; the scroll position is kept. Open folders live in `State::start_open` for the session.
- `crates/shell/src/views/start.rs` holds the tree (`Group`, `Node`), sorting (`key`), grouping (`group_of`,
  `section_rank`, `sections_for`, `sections`), the shared height arithmetic (`measure_nodes`, `apps_height`,
  `body_height`) and the painter (`draw_nodes`, `app_tile`, `folder_tile`), so the scroller's total and what is painted
  always agree. `probe folders` prints the groups Windows' menus produce on this PC as a diagnostic; `probe appgroups`
  prints the same 424 real app names bucketed for several languages, and `probe groups` shows what Windows' collation
  says for sample characters; `--render start-folders out.png` draws a made-up tree with one folder and a nested
  folder open.

### Quick settings: four new controls, and two second-level pages

The Quick settings panel (`views/quick.rs`) grows from two rows of shortcut tiles to three (`size(Quick::Main)`), then
ends in the **Input method** tile, so the panel stays compact; the lists that would have made it tall live on pages of
their own, opened from that panel with the usual back arrow:

- **Mobile hotspot** (`platform/src/hotspot.rs`, WinRT `NetworkOperatorTetheringManager`). Asks Windows for the
  internet connection profile's tethering capability and operational state. When Windows can host a hotspot, the tile
  is a real switch (`Act::Hotspot`): it shows Busy while Windows is turning it on or off, the worker calls
  `StartTetheringAsync` / `StopTetheringAsync` and reports the state it ends up in (`Msg::Hotspot`); when the PC has
  no capable adapter or policy/operator blocks it, the tile opens `ms-settings:network-mobilehotspot` instead. While
  on, the tile label shows connected clients over the adapter's maximum (`ClientCount / MaxClientCount`, e.g. `2 / 8`),
  falling back to the count or `On` when Windows refuses one of the numbers; Quick settings polls the state every 2 s
  while its main page is open so the count stays live.
- **HDR** (`platform/src/display.rs`, documented DisplayConfig API). `DisplayConfigGetDeviceInfo` type 9
  (`GET_ADVANCED_COLOR_INFO`) reads supported/enabled bits for every active target; `DisplayConfigSetDeviceInfo`
  type 10 (`SET_ADVANCED_COLOR_STATE`) toggles HDR on all supporting active displays. When no active display supports
  it (`Hdr::Unavailable`) the tile opens `ms-settings:display-advanced`.
- **Colour profile** opens the **`Quick::Color`** page instead of a Control Panel applet. It shows the display's
  friendly name, whether HDR is on, and the list of installed display profiles (ICC files of class `mntr` and RGB in
  the Windows colour directory, GUID-named virtual ones left out), the one in effect now ticked. Choosing any row
  (`Act::ColorProfile`) makes it the display's default at once, per user, through the documented `ColorProfile*`
  functions of mscms (`platform/src/profile.rs`) — the same family Windows 11's *Settings → Display → Colour profile*
  page uses: active paths come from DisplayConfig (the panel's own monitor is matched by its GDI device name),
  the profile subtype is `CPST_EXTENDED_DISPLAY_COLOR_MODE` while that display is in advanced colour (HDR) and
  `CPST_STANDARD_DISPLAY_COLOR_MODE` otherwise, the default is read with `ColorProfileGetDisplayDefault` (current
  user first, then system-wide), and choosing calls `ColorProfileSetDisplayDefaultAssociation`; a profile not yet
  associated is first added with `ColorProfileAddDisplayAssociation(setAsDefault = true)`. No administrator rights
  are needed. A **Color Management** button at the foot opens `colorcpl.exe` for adding profiles or calibration.
  `probe colors` prints the display, its current default and all listed profiles on this PC.
- **The background apps and Show desktop buttons are filled two-tone icons** (`Drawn::Tray` / `Drawn::Desk` in
  `ui.rs`, drawn by `background_button` / `desk_button` in `views/bar.rs`): the Fluent list glyph becomes three filled
  rounded marks in the accent with companion-tone lines, and the Fluent screen glyph becomes a filled accent monitor
  with a companion-tone display, two legs and a foot. Both are sprites like Start and Search, so they grow under the
  pointer and give way when pressed (`spot.pic`), with their tooltips and whole-island click spots unchanged.
- **Touch keyboard**: the *Touch keyboard* quick-setting button (`Act::TouchKeyboard`) toggles Windows 11's own touch
  keyboard through `ITipInvocation` on the `UIHostNoLaunch` class (the same path as its taskbar button), falling back
  to `TabTip.exe` and `osk.exe` on a worker thread. `ime::touch_keyboard_open()` asks `IFrameworkInputPane::Location`
  first and keeps the classic `IPTip_Main_Window` check as a fallback.
- **Popup panels make way for the touch keyboard**: `ime::keyboard_bounds()` returns the input pane rectangle in
  physical desktop pixels, cached `IFrameworkInputPane` per thread. `App` holds `Tick::Keyboard` only while a panel or
  menu is open (100 ms poll, cancelled when the bar is alone); when the bounds change it calls `Overlay::set_keyboard`
  (`layout::keyboard_in`) to translate the rectangle into each screen's interface units and stores it as
  `Ctx::keyboard`. Views cap their wanted height through `Ctx::room()` / `Ctx::fit()`; `layout::{popover,
  centered_popover, above, at, middle}` and grown panels in `layout::islands` clamp position and height above
  `keyboard.y - KEY_GAP` (12). Search's tiles and results moved into `search::body` so a capped panel scrolls, and
  `Page::reveal` now also brings the focused field (`Out.edits`) into view, as do search/start arrow selection and
  field taps (`input.rs`). `--render <view> out.png kb=<top>` previews a panel with a simulated keyboard top, and
  `cargo run -p smooth-platform --example probe -- keyboard [toggle]` prints or toggles the real touch keyboard.
- **IME and input layout** live on the **`Quick::Input`** page, opened from the **Input method** tile in the main panel
  (whose icon and short label show the layout in use); the page lists the installed keyboard layouts and input methods
  as choice cards (accent and tick on the active one) and, when the active layout is an IME, an **IME mode** switch
  between native-language input and plain letters, **Full width** and **Chinese punctuation** switches, with a
  **Language settings** button (`ms-settings:keyboard`) at the foot. The optional **Input method island** on the bar
  runs the same actions: a click cycles layouts when there is more than one, or toggles native/letters when a single
  layout has an IME; its right-click menu lists layouts, native/direct mode, full width and Chinese punctuation.
  `platform/src/ime.rs` reads the
  installed layouts from `HKCU\Keyboard Layout\Preload` with their proper Windows names (`Layout Display Name` via
  `SHLoadIndirectString`, falling back to `Layout Text`), and looks at **the window the user came from** rather
  than Velour itself (`App::before()`, else the foreground window when it is not Velour): the layout active on that
  window's thread (`GetKeyboardLayout`), and its IME conversion mode (`ImmGetDefaultIMEWnd` + `WM_IME_CONTROL`).
  Choosing a layout posts `WM_INPUTLANGCHANGEREQUEST` to that window's thread; flipping IME mode sets the conversion
  mode (`IMC_SETCONVERSIONMODE` bit `IME_CMODE_NATIVE`); a short `Tick::Input` re-reads the real state after 180 ms.
  `refresh_quick` re-reads input layouts, HDR and the colour profiles, and asks for hotspot state whenever a Quick
  page opens.
- Diagnostics and previews: `probe input` prints the current layouts, active HKL, IME mode, HDR and hotspot state on
  this PC; `--render quick out.png`, `--render quick-input out.png` and `--render quick-color out.png` draw the main
  panel, the layouts page and the colour profile page with made-up state (hotspot and HDR available and off, English
  and Chinese layouts with the IME on, a handful of colour profiles on an HDR display).

### Icons: retries, fallbacks and a disk cache

- **Failed icons are no longer final.** `State::icon` keeps an `icon_retry` map: a key that comes back empty is asked
  for again after 2 s and then 4 s (three tries in all, `Tick::Icons` schedules the repaint); a successful load clears
  it. Before, a single failure cached `None` and the letter placeholder stayed forever.
- **Start menu icons**: `icons::load` first reads the disk cache, then the old sources, and if the shell gives nothing
  for a Start menu id it resolves the shortcut's target (`apps::target`, new in `platform/src/apps.rs`) and asks for
  the program's icon directly before falling back to the notification icon. Real apps and paths include their file
  size and modification time in the cache key, so an updated program gets a fresh icon.
- **Disk cache, not a bigger heap**: found icons are saved as `SMI1` + width + height + BGRA under
  `%LOCALAPPDATA%\Velour\icon-cache\<px>-<hash>.bin` (`crates/shell/src/icons.rs`). Entries count as fresh for 14 days;
  files untouched for 21 days are swept when the process first writes. Previews, large pictures, wallpapers, faces,
  chosen image icons and notification-area icons are never cached. Reading a cached icon returns the same `Pixels`
  that becomes the same `Bitmap` already held in `State::icons` for what is on screen, so the cache costs disk (roughly
  16 KB per 64 px icon, ~6.5 MB for 400 apps; ~30 MB at 96 px) and no lasting RAM. Without the cache each start asks
  the shell for hundreds of icons on four loader threads.
- **Background tray icons** (`platform/src/tray.rs`): a picture from `from_hicon` must contain at least one visible
  pixel; when an icon handle gives nothing usable (some programs send a mask-only or empty icon, others a stale one),
  the tray falls back to `owner_icon(hwnd)` — the owning program's own icon (`apps::icon(exe, 32)`) or the window's icon
  (`wins::icon`). Icons that still have no picture are retried on the 2 s tray timer up to three times. Programs that
  never re-register on `TaskbarCreated` after Velour takes the tray over still depend on that broadcast; the fallback
  covers the entries that arrive without a readable handle.

### AI limits: rolling, week and month as three concentric rings

- The *Settings → AI limits → Which limit* choice gains **Three rings** (`[ai] number = "trio"`, `Number::Trio`). The
  other options still pick one limit per account; this one shows three together.
- `Plan::trio(now)` in `crates/core/src/usage.rs` sorts a plan's whole-plan windows into three slots: **rolling**
  (shorter than two days, e.g. the 5 h window, outermost ring), **week** (2–10 days, middle ring) and **month** (more
  than 10 days, innermost ring). A slot the account has no window for leaves its ring out; if several windows fall in
  one slot the fullest stands for it. Labelled per-model windows are left out while whole-plan windows exist.
- On the bar (`views/bar.rs`) every on-bar account with such windows gets `trio_glyph`: three concentric rings, each
  coloured by `load_color` / `load_track` from its own share. With *Only rings* each account is one compact three-ring
  glyph; with *Numbers* the three percentages follow in ring order (`42% / 30% / 12%`), and *Names too* puts the account
  name before them. The tooltip and screen-reader detail list `Rolling 42%, Week 30%, Month 12%` (wording through
  `tr("Rolling")`, `tr("Week")`, `tr("Month")`). `Plan::main(Number::Trio, now)` returns the fullest of the three for
  places that still want one number (the settings account summary). The AI limits panel is unchanged: it already lists
  every window of every account.

### Icon tab switchers

- `Ui::icon_tabs` (`shell/ui.rs`) draws a quiet well with equal icon-only tab cells, a raised active cell and optional
  count badges. `Ui::nav_tabs` uses it for the shared Start / Search / Home switcher: 150 × 36 capsule centred in
  Start's footer and in a `NAV_H` row at the bottom of Search and Home (with `NAV_GAP` above it). The Start tab uses
  `Drawn::Mark`, Search `Drawn::Search`, Home the self-drawn two-tone `Art::Home`; active tabs are disabled
  (`Act::None`) and every tab has a tooltip and screen-reader label.
- The custom tab icons in `ui::Art` are two-tone recolours of the official Fluent UI System Icons 24 px paths:
  Home Color, Options Color, Clipboard Color, Task List Square LTR Filled, Alert Color, Pin Color and Apps Color.
  `Painter::path_fill` in `crates/compose/src/painter.rs` parses the M/L/H/V/C/Z subset into a Direct2D path geometry
  and fills it scaled into the icon box.
- Home's Stash / To do / Notifications segmented control becomes `ui.icon_tabs` with `Art::Clipboard`, `Art::Todo`,
  `Art::Bell` and count badges; Start's Pinned / All apps control uses `Art::Pin` and `Art::Apps` on the page-title
  text row (`Pinned` / `All apps` at left, the 104 px capsule at right). Start's body slides 28 px and cross-fades
  when the page changes (`surface::slide_x`), keeping the header and switcher still.
- `views/home.rs` and `views/search.rs` sizes include the new bottom bar; Start keeps the switcher in its existing
  footer (account block narrowed to 210 px so the centred capsule never overlaps).
- App names in Start tiles use `DWRITE_WORD_WRAPPING_EMERGENCY_BREAK`, so long names without spaces break onto the
  second line instead of being ellipsized on line one; `LABEL_H` is 34 px. `--render start-long` shows the case.

### Standalone date and time panel

- `What::Calendar` (`views/clock.rs`) is a standalone popover opened from the date and time chunk of the status
  island (`Act::Toggle(What::Calendar)`) or the `Calendar` search command. It is not owned by an island, so it floats
  above the clicked date time like the weather and memory widgets, and `open_with` still falls back to the status
  island when opened from search.
- The left today block (weekday/month, large day, lunar date) is replaced by an analog clock drawn directly on
  the glass without a surrounding card, frame or outer ring: minute and hour ticks, numbers 1–12, hour, minute and
  accent second hands with a centre hub. The month grid stays on the right with the header's live digital clock,
  month navigation, Today and the week/month toggle; the chosen day's events and the `Field::Agenda` add line
  stay below. The clock uses `Painter::line` in `crates/compose/src/painter.rs`; while the panel is open
  `Tick::Second` refreshes `st.now` and repaints it once per second, aligned to the second boundary.
- The Home panel again shows its week view (whole-month toggle by clicking the month label), event dots, agenda and
  the `Field::Agenda` add line, with its `Home::calendar` switch restored (`views/home.rs`), keeping the calendar
  reachable from both places.
- `--render clock out.png zh-cn` draws the reference day (28 December 2026, 10:53:20) with the analog clock;
  `--render month` and `--render home` draw the restored Home views.

### OpenCode Go limits

OpenCode Go's limits live on OpenCode's servers. They are **opt-in and off by default**: Velour asks for them when
the user switches on *Settings → AI limits → OpenCode Go* (`[ai] opencode_go = true`), on the AI limits refresh every
minute while the island is on the bar and every ten without it. Existing configs are turned off once by
`Config::migrate_legacy` (`islands_version` below 4), and a fresh config starts off. While the switch is off,
`jobs::limits` never calls `platform::opencode::login`, so `opencode.db` and `auth.json` are never opened.

- The login is the one OpenCode keeps on this PC. OpenCode 2's `opencode.db` (`credential` table, opened read-only)
  gives the active `opencode-go` API key, the legacy `opencode` API key when there is no `opencode-go` one, or the
  Console OAuth sign-in under `opencode`; an expired token is still reported (with `Console::expired`) so a failed
  refresh keeps the last account visible instead of looking signed out. The older `auth.json` is read when the
  database has none, and `Db::open` sets a 3 s SQLite busy timeout so OpenCode writing its database does not cause an
  instant failure.
- An API key calls `https://opencode.ai/zen/go/v1/usage`; a Console sign-in calls `<console>/api/go/status` with its
  `x-org-id` header. A key without Go (403) or a refused key (401) simply produces no account.
- Each account has three windows: rolling five hours (Session), weekly (Week) and monthly (Month). They are read by
  `usage::opencode_go` and `usage::opencode_go_console` in `crates/core/src/usage.rs`; credentials come from
  `crates/platform/src/opencode.rs`; the refresh is `jobs::opencode_go_plans` in `crates/shell/src/jobs.rs`.
- **Failed refresh keeps the last good reading**: a timeout, non-200 answer, expired token or unreadable response does
  not clear the OpenCode accounts. `jobs::limits` remembers the last successful plans in memory and in
  `%LOCALAPPDATA%\Velour\opencode-limits.json`, restores each failed account on its own (listed by id in
  `Found::opencode_stale`) and the AI limits panel then shows that account's last successful update time in amber
  (`Updated <time>`, with the date if it was another day). The panel header always has a **Refresh** button
  (`Act::RefreshLimits`) that asks all sources again at once and shows `Refreshing…` until the answer arrives.
- The switch is *Settings → AI limits → OpenCode Go* (`[ai] opencode_go`, **off by default**); when off its
  subtitle says that turning it on will read the OpenCode key kept on this PC. With no login found the row says where
  to sign in.
- `cargo run -p smooth-platform --example probe -- opencode-go` shows what Velour found and asks, without printing the key.

### Background apps panel, tray recovery and Start icons

- `Island::Background` is a 40 px circular icon-only button on the bar right after the status/clock by default (`bar.rs`
  `background_button`), with its own switch under *Settings → Bar → Islands*. `Island::fixed()` is now only the pill,
  status and apps; `Island::kept()` keeps Start, Search and Background from being dropped on a crowded bar while they
  are switched on. `Bar::islands_version` (missing in old configs, set to 2 by `Config::repair`) puts the three back
  once in the layout old versions always had, then respects a later switch-off. It toggles `What::Background`, a small 288 px panel (`views/background.rs`) showing the available
  notification-area icons, a *Pin icons* button that opens the *Show on the bar* pin list as a second page of the same
  panel (`State::tray_pins_open`; the old `Quick::Tray` page is gone, and *Settings → Bar → Islands → Tray icons →
  Choose* opens this panel too), a Task Manager button in its header, and the four device rings at the foot (CPU, GPU,
  RAM and C:). While this panel is open `needs_stats` in `app.rs` keeps the sampler running even without a metering island
  on the bar and requests disk and GPU readings for the rings; clicking a ring opens its performance module as
  `What::Module(island)`, which has no owner island and reuses the tray panel's anchor (`Panel::from`) so it opens in the
  same place as the tray icons panel. The module panels themselves already carry a Task Manager button in their headers.
  `panel_owner(What::Background)` is `None`, so the panel is anchored above its button (`layout::above`) and never goes
  through `centered_popover`, even with `floating_center` on. The old background icon grid was removed from `Quick::Main`; overflow `+N` on the bar and
  `Win+B` (`Key::Tray`) open the new panel (`input.rs` `focus_tray`). Its button icon is `Drawn::Tray`, a filled
  two-tone list like Start and Search.
- `platform/src/tray.rs` recovers icons for programs that were already running before Velour took the tray over and do
  not answer `TaskbarCreated` (ZeroTier One's `zerotier_desktop_ui.exe`). On the first and fourth timer ticks it reads
  `HKCU\Control Panel\NotifyIconSettings` (`ExecutablePath`, `InitialTooltip`, `IconSnapshot`, `UID`), keeps only
  entries whose full path belongs to a running process and is not already in the real tray list, decodes the PNG at up
  to 48 px and appends an `Icon` with `synthetic: Some(path)` and the same `app:<stem>:<uid>` pin key a real icon would
  have. Synthetic entries are dropped when their program exits, when a real icon for the same executable arrives, or on
  the next recovery pass. Left-click focuses a window of that program or runs it; right-click opens the pin menu.
- Start scrolling (`input.rs` wheel) now marks `topic::VIEW` dirty after `page.scroll`, so the `wanted` icons queued
  while new 480 px strips were painted are handed to `jobs::Loader` immediately. `Loader` is a shared priority deque
  (`load_first` pushes current requests to the front); `views/start.rs` caches `Sections` in
  `State::start_sections` keyed by i18n tag and `Node::App` now stores indices into `State::apps` instead of cloning
  every app. The cache is cleared in `Msg::Apps` and `Msg::Uninstalled`.
- OpenCode sessions join Agents: `opencode::agents()` reads `session_v2` (top-level, last two days), `idle_outcome` and
  the latest assistant message's tool parts (`question` running => `Question`, pending tool => `Approval`, running or
  recently updated busy => `Working`, succeeded/failed/interrupted => `Done`/`Failed`/`Idle`), with
  `opencode://session/<id>` links. `Agent.source` (`Source::T3` / `Source::OpenCode`) picks the app, icon, toast and
  link; `Tick::Agents` watches both stamps. `Number::Trio` rings use `ai.shown(used)` for their arc while colours still
  use `used`.

### Touch screens and pens

- **Native pointer input.** `platform` still has no input code; `win.rs` handles `WM_POINTERDOWN`, `WM_POINTERUPDATE`,
  `WM_POINTERUP`, `WM_POINTERENTER`, `WM_POINTERLEAVE`, `WM_POINTERWHEEL/HWHEEL` and `WM_POINTERCAPTURECHANGED` for
  `PT_TOUCH` and `PT_PEN`, returning 0 instead of `DefWindowProc` so Windows does not promote them to mouse clicks or
  move the mouse cursor. Mouse pointer types and touchpads fall through to `DefWindowProc` and keep the classic mouse
  path untouched (`EnableMouseInPointer` is not called). Pen flags (`PEN_FLAG_BARREL`, `PEN_FLAG_INVERTED`,
  `PEN_FLAG_ERASER`) and `POINTER_FLAG_SECONDBUTTON` become `right`; `POINTER_INFO.dwTime` carries the message time.
- **Input side** (`input.rs`): `Touch` tracks the active contact, all finger contacts, start/last position, velocity,
  a `pan: Option<Slot>` and `scroll: Option<Slot>`. `Touch { pan }` starts when a finger drags vertically >8 DIP on a
  scrollable body (from a pressed spot or a gap between rows, found by `Overlay::scroll_target` +
  `Surface::scrollable_at`), cancels the pressed control and scrolls through `Surface::pan` → `Body::pan_by` (immediate,
  no spring), setting `topic::VIEW` to pull icons. Lifting with recent velocity ≥0.14 DIP/ms schedules `Tick::Fling`,
  which coasts the body with friction 0.0055/ms in 16 ms steps until slower than 0.03 DIP/ms or at an end. A single
  contact becomes a right click after 480 ms (`Tick::LongPress`) if it has not moved more than the slop; the following
  lift is consumed. A second finger sets `multi` (cancel long press, no click); a pen contact cancels a resting palm.
  Pen hover moves the highlight/tooltips through the normal `moved` path; pens and touch taps on `Act::Field` cells call
  `ime::touch_keyboard()` unless `ime::touch_keyboard_open()` sees the input pane (or `IPTip_Main_Window`). Pointer
  drags skip mouse capture. While a panel is open, `Tick::Keyboard` tracks the input pane and the popup shifts, caps
  and scrolls to stay clear of the Windows touch keyboard (see the touch keyboard notes above).
- Tests: `input.rs` covers the pan predicate (`wants_pan`) and fling decay (`fling_speed`). Probe on the Surface laptop
  confirmed real injected touch taps open Search/Start, a vertical drag in a Start gap scrolls the body, a fast flick
  coasts further than the finger moved, and the pointer messages arrive at the input window without moving the mouse.

### Wallpaper and virtual desktops, touch keyboard button, coloured Start and Home

- **Desktop picture watching**: Windows 11's Settings app does not broadcast `WM_SETTINGCHANGE` for a wallpaper, and
  switching virtual desktops swaps a per-desktop picture the same way. `platform/src/wallpaper.rs::watch` wakes on
  changes to `HKCU\Control Panel\Desktop`, the Themes `Personalize` and `DWM` keys, the themes folder Windows writes
  `TranscodedWallpaper` into, and the shell's `EVENT_SYSTEM_DESKTOPSWITCH` WinEvent hook. The shell debounces the news
  into `Tick::Wallpaper` (re-reading `system_look` when needed) and recomputes the accent, the Monet palette, the
  wallpaper thumbnail and the per-screen wallpaper glass. `wallpaper::current` also falls back to the current desktop's
  `Control Panel\Desktop\Wallpaper` path when the per-monitor query comes back empty. Wallpaper jobs carry a turn
  (`Msg::Wallpaper`), so a slow answer for an older desktop cannot replace the newer one.
- **AI limits guide tint**: the temporary daily-average `usage_base` / `daily_allowance` / `overspending` bookkeeping was
  removed. In the AI limits panel a bar whose used share is already past `Window::gone` (the vertical guide's even pace
  for the time left) leans its fill and track a little towards amber (`views/widgets.rs::plan`); the hard warning
  colours still start at 80% and 92%.
- **Optional touch keyboard button**: `Island::TouchKeyboard` (`touch-keyboard` in config) is a new optional island,
  off by default and listed under *Settings → Bar → Islands*. `keyboard_button` in `views/bar.rs` draws
  `Drawn::Art(Art::Keyboard)` — the Fluent keyboard 24 glyph split into an accent board and companion-tone keys — in
  the same 40 px circle as Start and Search, and the whole button runs `Act::TouchKeyboard`.
- **Taskbar app fallback**: when an app button of the bar has no icon (still loading, missing, or only known on another
  monitor), `views/bar.rs::apps` draws `Drawn::Art(Art::Apps)`, the same two-tone four-square mark as Start's All apps
  tab, instead of the letter placeholder. The overflow widget panel uses the same fallback.
- **More Monet colour in Start and Home**: `Tint::Lime` exposes the previously unused second family tone and
  `tint_color` maps it to `Palette::families[1]`. Start colours quick-launch tiles by kind (folders warm, files lime,
  sites cool, web pink, aliases and the account circle in their family tone), recent file tiles take lime containers;
  Home tints the timer lime (mint while focus), Focus and completed to-dos mint, the Stash / To do / Notifications tabs
  pink / mint / violet, cycles calendar event dots and agenda bars through all six families, uses pink for music
  without cover colour, and gives each tab of the shared Start / Search / Home switcher its own tone. `IconTab` carries
  a `Tint` for that; outside Monet the same families are the familiar fixed pastels.

### Folders in Start, input method island, circular control centre

- **Folders and drag reordering in Start**: dropping one pinned tile onto another groups them into a folder tile with a
  2 × 2 preview; clicking opens a popup grid of its apps, and the right-click menu can rename the folder (written
  straight onto the tile through `Field::TileName` / `Act::TileRename`) or ungroup it. Pointer reordering runs through
  the compositor: the dragged tile lifts with a shadow, the others close their old slot and lean away from a thin drop
  line on a quick spring, and a drop settles the grid. Escape or dropping outside cancels, Alt+arrows reorder from the
  keyboard, and reduced motion keeps only the line.
- **Website favicons and cache**: website rows in Search and pinned site tiles in Start use `IconRef::Site` and
  `icons::favicon_key` (`favicon:https://origin`). `icons::load` fetches `/favicon.ico`, then the page's declared
  `<link rel=icon>` or `/apple-touch-icon.png`, decoding the largest frame through WIC and caching it in
  `icon-cache`; a stale cached copy is served when offline, and pinned sites' favicons are prefetched at startup and
  kept in memory. Search history and folder previews use the same picture, with the globe badge as fallback.
- **Weather panel anchor**: the Weather panel now opens from and above the separate `Island::Weather` (falling back to
  the status island only when that island is not on the bar), matching where its island sits.
- **Recent page and Start folders**: *Show all* opens a Recent page of up to forty recent files with paths; Start's
  All apps folder rows keep the Fluent filled folder glyph, and app labels wrap to two lines.
- **Large picture preview in Search**: choosing a picture file or a copied picture opens a large preview above the
  action pills in its drawer.
- **Input method island and touch keyboard island**: `Island::Input` (optional, off by default) and
  `Island::TouchKeyboard` sit side by side when enabled; the touch keyboard is restored as its own island after the
  quick-settings rework. IME sub-modes full width (`IME_CMODE_FULLSHAPE`) and Chinese punctuation
  (`IME_CMODE_SYMBOL`) are read and written through `ImmGetDefaultIMEWnd` / `WM_IME_CONTROL`.
- **Circular control centre and separate Weather island**: *Settings → Appearance → Control center style* chooses
  between Default and Circular. Circular draws one round dial on the status island: a top volume arc, a bottom battery
  arc coloured green/amber/red, and a single centre glyph that shows the network normally or the speaker while muted
  or changing the volume, with a tooltip for all three readings. Weather is now its own `Island::Weather`
  (config `islands_version = 3`; existing layouts receive it before the status island) and its panel has an explicit
  loading/empty state with Refresh and Settings buttons.
- **Empty apps island**: when no app is pinned or open, the apps island shows the two-tone `Art::Apps` sign (with the
  Start tooltip) and opens Start on click.
- **AI limits amber tint on the bar**: the bar rings and the three-ring glyph now lean towards amber when a limit is
  ahead of its even pace, matching the AI limits panel.

### Fused islands: one capsule for each row

- **Three capsules instead of many** (`[bar] fuse_islands = true`, off by default; *Settings → Bar → Layout → Fuse
  islands in each row*): the islands at rest in the same row (left, middle or right) give up their own glass and share
  one continuous capsule around all of them. Rows keep their members, order and drag-and-drop; an empty row draws no
  capsule, so with the Windows-like layout the bar is three islands in all. The capsule is the hull of its row's
  islands (`layout::capsules`, `core::layout::hull`), drawn as a real compositor `Glass` in `overlay.rs` with the same
  springs, hover lift, shadow and glass style as the islands, and the same way in `--render` pictures. When the pill
  comes out alone or the bar steps aside, every island shows its own glass again; with the whole-strip backing the
  shared capsules stay bare so the strip is still the only glass. The input region covers the capsule between its
  islands, so clicks on the padding behave like the rest of the bar.
- **Fused spacing**: inside a shared capsule the old 8 px gap between separate islands is gone. Members of one row sit
  next to each other, the capsule reaches `layout::FUSE_PAD` (4 px) past its first and last island, and a row with
  only one island keeps that island's own shape without the extra pad. The apps island drops the 5 px at either end
  of its own capsule while fused, so Start, Search, the desktops button and the app slots share one icon rhythm, and
  a row of two islands takes exactly the room it did before. Rows still keep `layout::GAP` from one another and from
  the screen edge, on upright bars the same rules run down the column, and drag targets (`layout::drop_at_fused`) are
  judged against the fused places. While a panel grows out of an island (non-floating panels), the row keeps the old
  spacing with its own glass and fuses again once the panel has gone.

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
target\fast\velour.exe --try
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

Views with settings tried out: `target\fast\velour.exe --render settings-look out.png wall=wallpaper.jpg
accent=monet date=yyyy-MM-dd`, `--render settings-bar out.png floating`, `--render clips out.png`, `--render bar out.png
ai=trio aidetail=names`, `--render settings-ai out.png ai=trio`, `--render start-folders out.png`.

## Size, memory and processor

Release build: **4.98 MiB** (upstream v0.6.0: 3.95 MiB; +1.03 MiB for everything in this fork; no new crate in
`Cargo.lock`, `smooth-platform` now uses the workspace's `serde` and `serde_json` for Arke and OpenCode).
At rest with fresh settings: **≈ 30–33 MiB** private memory and **≈ 2 % of one core**, the same as the upstream binary
on the same machine. Budgets, method and the comparison: [PERFORMANCE.md](PERFORMANCE.md); check them with
`powershell -ExecutionPolicy Bypass -File scripts\measure.ps1` (exit code 1 when a budget is over).

## Notes

- **Starting with Windows**: `crates/platform/src/startup.rs` and `crates/shell/src/install.rs` offer three choices in
  *Settings → General → Windows*: **Off**, **Standard** (the per-user `HKCU\...\Run` entry) and **High priority** (a
  per-user Task Scheduler logon task `Velour Autostart` with `Priority` 4, no delay, no battery/idle/execution limits,
  `MultipleInstancesPolicy=IgnoreNew`, running `velour.exe --startup-high`). The high-priority start calls
  `SetPriorityClass(HIGH_PRIORITY_CLASS)`; it keeps the user's ordinary non-elevated token, so no administrator rights
  are needed and started programs keep normal rights. No Windows service is installed, because the bar must run in the
  signed-in user's interactive session. Switching mode, installing and uninstalling keep both mechanisms in step and
  remove the other one; a Run or task target that disappeared is repaired at the next manual start. Command line:
  `velour --autostart [off|standard|high]`, `velour --start`, `velour --quit`, `velour --restart` (`--quit` and
  `--restart` also wait for a copy with higher rights through the process list when `OpenProcess` is refused).
- Updates look at `IcekingJason/Velour` (`crates/core/src/release.rs`), not upstream, so upstream releases are never
  installed over this fork. Pre-release tags such as `v0.7.1-alpha.4` are published as GitHub pre-releases and are
  ignored by the in-app updater, which only follows the latest full release.
- The fork's first batch has new interface texts translated into Simplified and Traditional Chinese; the other
  language files carry the English text as a placeholder so that every catalogue stays complete (the tests check it).
  Better words can replace them a line at a time.
- `velour.exe`, the `Velour` name, `%LOCALAPPDATA%\Velour` and `VELOUR_HOME` are the product's identity now; the
  `smooth-*` crate package names are kept as internal names, and `Smooth` is remembered as the legacy name used by the
  data migration (`LEGACY_APP`) and for reading the old environment variables.
