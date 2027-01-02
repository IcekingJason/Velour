# Changes

What is under a version here becomes the text of its release, and what the program shows before it updates. So it is written for
those who use Velour: what they will notice, in plain words.

## 0.7.4

### New

- **Virtual desktops panel**: *Settings �?Islands �?Virtual desktops* offers **Icon only** as the new default, with **Dots**
  and **Numbers** still available. The icon opens a panel of desktop cards with each desktop's real wallpaper, name and
  open apps, plus *New desktop*, *Task View* and *Close current desktop*; the wheel still changes desktops directly.
- **Fused islands**: *Settings �?Bar �?Layout �?Fuse islands in each row* shares one glass capsule around the islands
  of each side of the bar instead of giving every island its own glass. Order, drag and drop, upright bars, hover lift,
  shadows and the whole-strip backing keep working as before.
- **New Home board**: the Home panel is a 4 × 3 bento board with music, calendar, to-do, notifications, stash, focus and
  weather in fixed tiles, a live status capsule for permissions in use and running agents, and the older single-column
  panel on small screens or when sections are switched off.
- **Finishing touches**: pictures from cameras respect their EXIF orientation, Bluetooth pens and dials are recognised
  as their own kinds of devices, the Start account row shows the account picture, and weather uses drawn sky icons.

### Fixed

- **Fixes from Smooth 0.7.2**: Start opens over a game and no longer double-toggles when another program replays the
  Windows key; programs started from Velour run without administrator rights when Velour has them and see environment
  variables changed since startup; the calculator keeps small differences between large numbers and no longer mistakes
  date-like subtraction for a date; timers and appointments understand more time expressions in German, Croatian,
  Spanish, Catalan, Portuguese, Arabic, Thai, Bengali, Hindi and Chinese; Search updates live while Chinese, Japanese or
  Korean text is being composed with an input method.
- **Windows, the bar and the desktop**: the chosen window or Alt+Tab choice is brought to the front reliably; clicking an
  app cycles through all of its windows; *End task* ends only the program of the clicked icon; untitled windows, late
  windows and apps that name themselves later are found along with their icons; the bar stays on the desktop over a
  full-screen window behind it and returns to its place after the PC is locked; maximised windows with their own title
  bar keep their distance from the bar with no gap at the screen edge; an idle bar rests on Windows 10 too; startup
  waits for graphics and recovers after a graphics reset; Velour no longer stalls while Explorer is busy.

## 0.7.3

### New

- **Compact live pill**: *Settings → Islands → Pill → Live activity* can show live states as a compact capsule the height
  of a round bar button instead of the full pill. Music shows the album cover and live wave; timers and the stopwatch
  use a turning hollow hand; focus, waiting agents, notifications, screenshots, copied codes, volume, brightness,
  keyboard layout and small changes each get their own short capsule with an icon and brief text or picture. The full
  pill remains the default; upright bars keep their short form already.
- **Your own websites in Search**: *Settings → Start and search → Your sites* adds websites by name, address and
  optional comma-separated aliases (`[[search.sites]]`). Typing the name, an alias or the domain offers the site with
  the same forgiving scoring as the built-in shelf; a missing scheme becomes `https://` and only http(s) links stay.
- **Optional browser bookmark sync, off by default**: *Settings → Start and search → Browser bookmarks* lists Edge,
  Chrome, Firefox, Brave, Chromium, Vivaldi, Opera, Opera GX, LibreWolf and Waterfox separately. Every browser is off
  until turned on by hand; only the selected browsers are read, results remain local in `bookmarks.json`, changing the
  selection clears old data, turning all off removes it, and synced entries appear as **Bookmark** rows.
- **Manage button for AI limits**: the JSON file or address a script writes may include an optional `url`
  (`http://` or `https://`) for an account. The AI limits card then shows a **Manage** button opening that provider's
  dashboard in the default browser; grouped service cards share one button. The example file and the DeepSeek balance
  script were updated accordingly.
- **Mobile hotspot client count**: while the hotspot is on, its quick-settings tile shows connected clients over the
  adapter's maximum (`ClientCount / MaxClientCount`, e.g. `2 / 8`), falling back to the count or `On` if Windows does
  not provide both numbers, and refreshes every 2 seconds while Quick settings is open.

### Fixed

- **`+` file search works again**: the leading `+` is stripped before querying an indexer, the “files only” flag is
  passed correctly instead of the old Everything preference, one-letter queries after `+` work, and file results are
  matched to the current query correctly.
- **File-search service fallbacks are visible**: when the selected Everything or Arke indexer is missing or not
  running, a quiet line above the results says so and Windows Search is used. If Windows Search fails too, the user's
  usual folders (Desktop, Documents, Downloads, Pictures, Music, Videos) are scanned directly for matching names.
- **Chinese All-apps sections follow the letter**: Windows pinyin headings such as `拼音W` merge into the normal `W`
  section and jump, instead of forming separate sections.
- **Touch, pen and touchpad input**: pointer contacts no longer take or release the mouse capture that Windows already
  handles, slider drags finish on touch-up, and high-resolution/sticky wheel detection keeps touchpad scrolling smooth
  even when whole-notch deltas arrive; Start follows wheel steps directly without spring drift.
- **Win key and the Windows Start menu**: `Win` replaces another open panel with Start instead of just closing that
  panel, the Windows Start menu flashing after `Win` no longer closes our panel, a panel closed by the user is not
  reopened when the native Start finishes going away, and a shortcut opened meanwhile is not covered by Start.
- **Compact pill and icon art**: Fluent two-tone path art is used for compact-pill symbols, timers draw their hand
  with a real cut-out, and the compact pill has its own layout keys for rendering and accessibility.

## 0.7.2

### New

- **Start with Windows, at high priority if wanted**: *Settings → General → Windows* offers **Off**, **Standard** and
  **High priority**. Standard keeps the per-user `Run` entry. High priority registers a per-user Task Scheduler logon
  task (`Velour Autostart`) with a high scheduling priority, no delay and no battery, idle or execution-limit
  restrictions; it starts `velour.exe --startup-high`, which raises the process priority class to High. It runs with the
  user's ordinary rights, needs no administrator rights, and programs started from Velour keep the user's normal rights.
  Switching to Standard/Off or uninstalling removes both the task and the `Run` entry. No Windows service is installed.
- **Command line for autostart and lifecycle**: `velour --autostart` prints the mode and
  `velour --autostart off|standard|high` chooses it; `--start` is the explicit plain start, `--quit` stops the running
  copy and `--restart` stops and starts it again.
- **Tray icons panel**: a Task Manager button in its header, and the four rings (CPU, GPU, RAM, C:) open their matching
  performance module panels. Those panels open in the tray icons panel's place, anchored where that panel opens, instead
  of growing from an island on the bar.
- **Start, All apps**: sections now follow Windows' own Start collation for the interface language, so Chinese apps group
  by pinyin initial (for example `拼音W`) and other scripts use their own Windows headings instead of all piling into one
  `…` section.
- **Folders of the Windows menu now work in the grid view too**: the app scan collects Start menu folders whenever the
  option is on, not only in the list view.

### Fixed

- **The Windows taskbar no longer flashes when minimizing an application**: minimized windows make Explorer's hidden
  auto-hide taskbar slide in and fade its opacity up from zero. Hidden Explorer taskbars now also get an empty window
  region, so they stay invisible and click-through through that animation; the region is removed when the taskbar is
  given back.
- **Stopping or updating a high-priority copy**: `--quit`, `--restart`, install and update wait for a running copy that
  has higher rights too, using the process list when Windows refuses to open it for waiting.
- Autostart install, migration, repair and uninstall handle both the ordinary `Run` entry and the high-priority Task
  Scheduler task.
- **Performance readings in the tray icons panel no longer freeze**: while the tray icons panel is open it keeps
  measuring CPU, GPU, memory and disk, even when no metering island is on the bar, asks for disk and GPU readings for
  its rings and repaints when the numbers arrive.

## 0.7.1-alpha.4

### New

- **Start with Windows, now optional at high priority**: *Settings → General → Windows* offers **Off**, **Standard** and
  **High priority** instead of a single switch. Standard keeps the per-user `Run` entry. High priority registers a
  per-user Task Scheduler logon task (`Velour Autostart`) with a high scheduling priority, no delay and no battery,
  idle or execution-limit restrictions; it starts `velour.exe --startup-high`, which raises the process priority class
  to High. It runs with the user's ordinary rights, so no administrator rights are needed and programs started from
  Velour keep the user's normal rights. Switching to Standard/Off or uninstalling removes both the task and the `Run`
  entry. No Windows service is installed: Velour is a desktop shell and must run in the signed-in user's session.
- **Command line for autostart and lifecycle**: `velour --autostart` prints the mode and
  `velour --autostart off|standard|high` chooses it; `--start` is the explicit plain start, `--quit` stops the running
  copy and `--restart` stops and starts it again.

### Fixed

- **The Windows taskbar no longer flashes when minimizing an application**: minimized windows make Explorer's hidden
  auto-hide taskbar slide in and fade its opacity up from zero. Hidden Explorer taskbars now also get an empty window
  region, so they stay invisible and click-through through that animation; the region is removed when the taskbar is
  given back.
- **Stopping or updating a high-priority copy**: `--quit`, `--restart`, install and update wait for a running copy that
  has higher rights too, using the process list when Windows refuses to open it for waiting.
- Autostart install, migration, repair and uninstall now handle both the ordinary `Run` entry and the high-priority
  Task Scheduler task.

## 0.7.1-alpha.3

### Fixed

- Start's letter index and its backdrop now receive clicks instead of passing through to the app list below; the chrome
  is hit-tested above the scrolled body.

## 0.7.1-alpha.2

### Fixed

- Start tile labels now actually wrap long app names onto two lines inside the fixed label box; the alpha.1 box was too
  short for DWrite's second line and still showed a single ellipsized line.

## 0.7.1-alpha.1

### Synced with upstream 0.7.1

- Rebuilt on Smooth 0.7.1: Start folders and the upstream Start pages, the refreshed quick settings and tray panel, touch and
  pen input, new agents and calendars, lyrics, expanded translations and the fixes from that release.
- Velour keeps its separate Search panel, analog calendar panel, circular control centre, IME island, Monet accents, tray
  panel with device rings, wallpaper/desktop refreshes and plug-in modules. Start's All apps grid also supports folders, and
  app names wrap to two lines.
- The default bar follows upstream (`disk, memory, cpu, status, pill, apps, ai`); Start, Search, Background and Weather stay
  optional islands, and existing layouts are migrated once.

### Changes in this fork

- **OpenCode Go limits are off by default** (`[ai] opencode_go = false`), and existing configs are migrated to off once.
  The OpenCode credential file is never read until the user switches it on; failed refreshes keep the last good reading.
- Tray icons now include the background panel controls, and the separate Background button hides while the tray arrow is on.
  Weather and AI limits stay anchored to their own icons, weather opens from its island, the arrow panel opens at the arrow,
  and the standalone calendar always shows the month grid.
- The pill at rest gains a regular-button-height **Pill idle** Home icon. Date format moved into the bar date settings,
  folders work in the All apps grid, Start loads recent files on open, and floating-panel centring is now **Center core
  feature panels** without moving weather or AI limits.

## 0.6.1-alpha.1

### New

- **Velour first release**: the repository and program are **Velour** now; releases and updates come from
  `IcekingJason/Velour`. This first pre-release gathers the fork's changes below and the new work in this cycle.
- **Folders and calmer drag reordering in Start**: drag one pinned tile onto another to make a Windows-style folder
  tile with a 2 × 2 preview; clicking it opens a popup grid of its apps, and its right-click menu can rename it
  (the new name is written straight onto the tile) or ungroup it. A dragged tile lifts with a shadow while the others
  close up and lean away from a thin drop hint on a short spring; dropping settles everyone into place, Escape or
  dropping outside cancels, Alt+arrows reorder from the keyboard, and reduced motion keeps only the line. The
  **Recent** page opens from *Show all* and lists up to forty recent files.
- **Website favicons**: website rows in Search and pinned website tiles in Start show the site's own favicon instead
  of the globe badge. It is read from the page's declared icon or `/favicon.ico` of the site's origin and kept in the
  icon cache, so pinned sites keep their faces across restarts and offline; a stale cached face answers when the
  network is down. Search history and folder previews use the same icon, and the globe remains until one arrives.
- **Picture previews in Search**: choosing a picture file or a copied picture opens a large preview inside the result's
  drawer, with the action pills underneath.
- **Input method island and IME sub-modes**: a separate optional **Input method** button on the bar cycles through the
  keyboard layouts when more than one is installed, and toggles Chinese/English input when there is one layout with an
  IME; its right-click menu lists layouts, native/direct mode, full width and Chinese punctuation. The touch keyboard
  keeps its own button. Quick settings replaces the slim input entry with an *Input method* tile that opens the input
  page, now also with full-width and punctuation switches.
- **Three-in-one circular control centre and a separate weather island**: *Settings → Appearance → Control center
  style* switches the status island between Default and Circular. Circular merges the network, sound and battery icons
  into one round control whose single glyph chooses between network and volume, whose upper arc shows the current
  volume, and whose bottom arc shows the battery level in a contrasting colour; hovering shows all three readings.
  Weather moved out of the status island into an optional **Weather** island next to it (existing layouts get it once),
  and its panel opens anchored to that weather island; it shows a loading/empty state with a refresh button instead of
  an empty card when no reading arrived.
  When the apps island has no apps at all, it shows the two-tone Apps sign and opens Start when clicked.
- **AI limits lean on the refresh guide**: the bar rings and three-ring glyph also take the amber tint when a limit is
  ahead of its even pace, matching the AI limits panel.
- **Velour**: the fork is now called **Velour** — it keeps the soft, smooth-glass idea of its origin while standing on
  its own, neither Smooth nor a "Smooth Pro". The program is `velour.exe`, its data lives in `%LOCALAPPDATA%\Velour`
  (`VELOUR_HOME`; the old `SMOOTH_HOME` / `SMOOTH_SCREEN` / `SMOOTH_TEST` names are still honoured), and window classes,
  UIA and the web user-agent follow the new name. On first start an existing `%LOCALAPPDATA%\Smooth` folder (settings,
  history, stash, to-do list, calendars, caches) is copied safely into `%LOCALAPPDATA%\Velour` through a temporary
  folder, leaving the old folder as a backup; if copying fails, Velour keeps using the old folder so nothing is lost.
  The old autostart entry is moved to Velour, a Claude Code status line naming `smooth.exe` is repointed to this copy,
  and `--install` cleans the old Smooth shortcut and Installed apps entry. Internal Rust crate names stay `smooth-*`
  to keep upstream merges small.
- **Search history and leaner default page**: the empty Search page is now a 3 × 3 grid of the useful trigger tiles
  (Home, Start and Focus tiles removed) and lists the six most recently applied results below it, with a button to
  clear them. Each history entry records the result that was opened or run (an app, file, site/web result, control
  action and so on) with its icon and how to repeat it — not the raw query typed — so clicking one opens that result
  directly. Entries are de-duplicated case-insensitively, capped at 50 in `search.json`, and can be switched off under
  *Settings → Start and search → Search history*.
- **Your search engines**: the custom engines section gets an explicit **Add** button so several engines (each with
  its own keyword) can be added and kept side by side.
- **Default bar layout**: the default order is now `apps, pill, tray, status, background, show-desktop, ai` — the
  desktop layout without the Start and Search islands, whose entries are provided by the Home panel's bottom
  switcher (both remain available as switches in Settings → Bar).
- **Icon tab switchers**: Start, Search and Home share a bottom icon-only Start / Search / Home switcher (`Ui::nav_tabs`,
  centred in Start's footer and reserved below Search and Home), with the active tab raised and tooltips for each name.
  The tabs draw the Fluent-original two-tone icons (`draw_art` in `crates/shell/src/ui.rs`, paths rendered by
  `Painter::path_fill`): Home, Clipboard/Stash, Task list/To do, Alert/Bell, Pin and Apps. Home's three-mode
  Stash / To do / Notifications switcher is icon-only and keeps unread/pending counts in small badges; Start's
  Pinned / All apps switcher shares the page-title text row and the body slides horizontally when changing pages.
  Start app labels wrap long unbroken names by emergency break (`DWRITE_WORD_WRAPPING_EMERGENCY_BREAK`).
- Quick settings (`What::Quick`) are no longer forced to the middle by *Keep floating panels centred* (`[bar] floating_center`); they stay anchored to the status island, while Start, Home, search and the other floating panels still centre.
- **Standalone date and time panel**: the Home panel's calendar moved into its own popover, opened by the date
  and time on the status island (or `Calendar` in search). Its left-hand today block (weekday, big day and lunar
  date) is replaced by a ticking analog clock face drawn directly on the glass (no surrounding card, frame or
  outer ring): minute and hour ticks, numbers 1–12, hour/minute/accent second hands and a centre hub. The month grid
  stays on the right with month navigation, Today and the month/week toggle, and the chosen day's events and
  add-event line stay below. The Home panel again has its week view and agenda as a redundant design, including
  the *Settings → Home panel → Calendar* switch. Chinese lunar dates come from `crates/core/src/lunar.rs`
  (1900–2100, leap months included).
- **AI limits lean on the refresh guide**: the daily-average warning is gone. Instead, when a window is already used past
  the even pace the vertical guide marks before its reset, its bar leans slightly towards amber as a quiet hint.
- **Wallpaper changes and virtual desktops**: Velour now watches the settings that name the desktop picture, the themes
  folder where Windows writes the rendered copy, and the shell's own virtual desktop switch event. Changing the
  wallpaper or moving to a virtual desktop with a background of its own refreshes the accent, the Monet families, the
  wallpaper glass and the wallpaper thumbnail; an older reading that arrives late is dropped.
- **Taskbar/panel tint and component shadow controls**: *Settings → Appearance* gains **Wallpaper tint**
  (`[look] wall_tint`, 0–1) and **Shadow** (`[look] shadow`, 0–1). Wallpaper tint blends the live/wallpaper glass
  towards the Monet colour sampled from the desktop wallpaper, with higher values letting that colour intervene more
  strongly in the bar islands and panels; Shadow scales the shadow behind every bar component and panel.
- **OpenCode Go readings survive failed refreshes**: when the OpenCode quota request fails (timeout, non-200, expired
  Console token or a busy database), the last successful accounts stay in the panel instead of disappearing, marked
  with their last successful update time, and the AI limits header always has a **Refresh** button for an immediate
  retry. The last good reading is persisted in `%LOCALAPPDATA%\Velour\opencode-limits.json`, and the SQLite reader
  waits briefly on a busy OpenCode database.
- **Start is two pages, loaded off the interface thread**: Pinned and recent files are page one; All apps is page two,
  with the app tree sorted by a worker thread while Start opens and icons asked for only when that page is shown. Icons
  that only a panel needed are released again when it closes, so Start does not leave its whole catalog resident.
- **Start letter quick navigation**: clicking a letter heading in All apps fades and shrinks the Start content while
  the recent, `&`, `#`, A–Z and other-script marks float in from the foreground; choosing one scrolls straight to that
  section. Folders in the grid lose their redundant count badge and chevron and use Fluent's filled folder glyph. App
  labels wrap to at most two lines in a fixed-height box, and typing in Start opens Search with the key (or input-method
  composition) already in the box.
- **Background apps panel device rings**: CPU, GPU, RAM and C: drive usage as four small rings at the bottom of the panel,
  updated while the panel is open.
- **Background apps panel pins page**: the *Show on the bar* pin list lives on a second page of the background apps
  panel, opened by its *Pin icons* button and returned from with the back arrow; the main panel keeps only the compact
  icon grid and device rings. The old quick-settings page is gone; *Settings → Bar → Islands → Tray icons → Choose*
  opens the panel too.
- **Optional touch keyboard button**: *Settings → Bar → Islands* gains a **Touch keyboard** switch (off by default). Its
  bar button is a two-tone Fluent keyboard in the same 40 px circle as Start and Search, and toggles Windows' touch
  keyboard just like the tile in Quick settings.
- **Taskbar app fallback icon**: an app button whose icon is missing or not loaded yet – common on secondary monitors –
  shows the two-tone Fluent All apps mark instead of the first letter; the overflow panel does the same.
- **More Monet colour in Start and Home**: Start gives folders the warm family, files and recent items lime, sites
  cool and web tiles pink, with alias badges and the account circle in their family tones; Home colours the timer
  lime (mint while focusing), the Focus button and to-do ticks mint, the Stash / To do / Notifications tabs
  pink / mint / violet, cycles calendar events through all six families, and tints each tab of the shared
  Start / Search / Home switcher. Without Monet the same places use the fixed pastels.
- Search is a panel of its own. A small Search box sits on the bar between the pill and the apps; a click grows the
  panel out of it. Win+S opens it, and so does the box at the top of Start or simply typing while Start is open. The
  empty panel shows a few things to try, one click each. Start itself stays the grid of tiles, recent files and apps.
- The quick-launch grid in Start holds apps, sites, files and web pages side by side. Drag a tile to move it, choose one
  with the arrow keys and move it with Alt+← / Alt+→, give it a trigger alias (`@rs`) in its right-click menu, and pin
  files, sites and addresses straight from a search row. Typing an alias brings its tile first.
- File search indexers are now pluggable and switchable. Windows' own index is the default; Everything
  (`Everything64.dll`, then `es.exe`) and Arke (through `arke.exe --api` search) are registered beside it and chosen
  under *Settings → Start and search → Find files with*. A chosen indexer that is not running falls back to the
  Windows index. `+report` searches files only, from the first letter on.
- The clipboard history (Win+V) was rebuilt to match the Search panel: one compact 500 px column with a rounded search
  field, sort chips, tinted row tiles with matched letters lit and kind chips, an inline drawer with action pills and
  a picture thumbnail for the chosen row, and a key-cap footer. The separate side preview and picture grid are gone,
  and every sort scrolls as one list.
- *Settings → Appearance* gains a **Monet** accent (莫奈取色, the sixth-colour gradient swatch): the wallpaper's six
  colour families are blended into a soft accent, with the six colours shown in the swatch, and `[look] accent =
  "monet"`. With it, control colours are varied by kind and hierarchy: search tiles, chips, matched letters, drawer
  pills and the Clipboard rows take the wallpaper's six families, and Quick settings tiles carry their kind's tone
  when on, while the primary accent stays for selection, focus rings, sliders and switches. It sits next to Automatic,
  Windows and the fixed colours.
- *Settings → Appearance → Date format* (`[look] date_format`) writes dates in a pattern the user chooses
  (`yyyy-MM-dd`, `ddd d MMM`, `dddd, MMMM d`…) in the bar, Home, calendar labels and search rows, with a live preview
  under the field; empty keeps the language's own form.
- *Settings → Bar* has **Keep floating panels centred** (`[bar] floating_center`) when *Floating panels* is on:
  Start, Home, search, quick settings and the other floating panels open over the middle of the bar instead of over
  the island that opened them, while the bar's icons stay where they are.
- **Start is its own island now** (`Island::Start`): drag it anywhere along the bar, apart from the apps; existing
  configs get it placed right before the apps. The **Search button** is a pure icon in the same round, two-tone style
  as Start (lens in the accent, handle in its companion tone), with no "Search" label, and both grow under the pointer
  wherever they stand on the bar.
- **Icons became reliable and cached on disk**: failed icon loads are retried (up to three tries with short pauses)
  instead of staying a letter forever; Start menu icons whose shell lookup fails fall back to the program behind the
  shortcut; background tray icons whose handle gives no usable picture fall back to the owning program's icon. Found
  icons are kept under `%LOCALAPPDATA%\Velour\icon-cache` (14 days fresh, swept after 21) so the next start does not ask
  the shell for hundreds of app icons again. The cache costs disk, not memory: only icons on screen are held in RAM.
- **All apps in Start by letter, with folders**: the tile grid stays, but below Pinned and Recent the catalogue is
  sorted under `#` and `A`–`Z` headings. The folders of the Start menu's Programs folder (Accessories, Administrative
  Tools, Git, Windows PowerShell, vendor folders…) become folder cards with a count and a chevron; clicking one opens
  its apps in a nested sub-grid right under its row, sub-folders included, and closes it again without losing the
  place. Single-program folders, empty folders and wrapper folder chains are flattened like Windows does; uninstallers
  and web links from the Programs folder are not added as apps.
- **Quick settings gained four controls and two second-level pages**: **Mobile hotspot** (a real on/off switch
  through Windows' tethering API when the PC can share its connection, otherwise it opens Windows' hotspot page),
  **HDR** (a real switch for the active displays that support it, through DisplayConfig; otherwise it opens
  Windows' display page), **Colour profile** and **Input method**. The panel keeps its compact height: below the
  shortcut tiles sits the **Input method** tile; clicking it opens a page of its own with the installed keyboard
  layouts and input methods as choice cards, the active one marked, the **IME mode** switch between native-language
  input and plain letters for the window you came from, **Full width** and **Chinese punctuation** switches, and a
  button to Windows' language settings. Switching a layout or an IME mode changes that window and the active card
  follows. **Colour profile** opens its own page too: the display's
  name, whether HDR is on, and every installed display colour profile as a choice card with the one in effect
  ticked. Picking one makes it the display's default straight away (the HDR profile while HDR is on, the SDR profile
  while it is off), per user and without administrator rights, using the same Windows colour-profile functions as
  Settings' own Colour profile page; a **Color Management** button at the foot still opens `colorcpl.exe` for adding
  profiles or calibrating.
- **AI limits: Three rings**. *Settings → AI limits → Which limit* gains **Three rings** (`[ai] number = "trio"`):
  every account on the bar shows its rolling (outer), week (middle) and month (inner) windows as concentric rings —
  also with Numbers or Names too, where the values follow as `42% / 30% / 12%` (`Plan::trio` in `crates/core/src/usage.rs`).
- Web search engines are no longer built in. Under *Settings → Start and search → Own search engines* the user adds
  a keyword and an address format (`https://github.com/search?q={query}`), then types `gh rust` or `哔哩哔哩 原神`.
  The old compiled-in shortcuts (`yt`, `gh`, `wiki`, `maps`, `so`, `crates`) were removed.
- Sites people type by name (`b站`, `gh`, `yt`, `视频`, a typo away from one) open straight from search.
- `10 km to mi`, `100 c to f`, `2 gb in mb`: units are converted in search, and Enter copies the answer.
- `:rust` asks Bing what people type next and puts the suggestions above the web search row. A typed address shows the
  page's own title and description once it answers.
- `>command` runs it in PowerShell and shows what it printed; Enter copies the output.
- `=2+2*3` is a calculator mode after SuperDuperUltraLauncher's: one result row, Enter copies the number. `=sqrt(16)`,
  `=pi*2` and `=15% of 80` work too; a slip falls back to ordinary search.
- A plug-in scaffold (registry, shared panel, uAPI client) for modules you add yourself, drawn in one native panel
  with the same glass and springs. **Nothing is built in**: the earlier 一言/uAPI module was removed — content from a
  service belongs in a module the user adds, not inside the program. No WebView anywhere.

- Search finds what is kept in the app, too: **to-dos** (Enter ticks one off; the row's actions open the to-do list),
  the **stash** of copied things (Enter pastes; the drawer copies, keeps, opens or deletes), **notifications** (Enter
  opens what they came from; the drawer dismisses them) and the **switches of quick settings** by name — `wifi`,
  `bluetooth`, `quiet`, `focus`, `sound`, `mute`, `dark`, `night light`… Enter flips a switch and the row says how it
  is now.

### Better

- **Start, Search and the background apps (tray) button are true circles**: each is one 40 × 40 px island with no
  side padding, the same shape and size as Show desktop and the AI limits button, and each has its own switch under
  *Settings → Bar → Islands*. They stay protected from being dropped on a crowded bar while switched on; older
  configs get any missing one placed once (`[bar] islands_version = 2`), and a later switch-off survives reloads.
- **Tray and Show desktop buttons are filled two-tone icons**: the background apps (notification-area) button and Show
  desktop now draw `Drawn::Tray` and `Drawn::Desk` (`ui.rs`) after their Fluent glyphs ?a list of three filled rounded
  marks with lines, and a filled monitor on two legs with a foot ?in the same accent and companion tones as Start and
  Search, instead of a single coloured glyph. Both grow under the pointer, give way when pressed, and keep their
  tooltips and screen-reader labels.
- **Panels make way for the Windows touch keyboard**: while a panel or menu is open, Smooth reads the Windows input
  pane (`IFrameworkInputPane::Location`, every 100 ms) and passes the keyboard's rectangle to each screen. Popovers,
  centred panels, menus and tooltips move above the keyboard and cap their height to fit; Start, Search, Settings,
  Clipboard and the other scrolling lists keep their content reachable, the field being typed into or the chosen row
  scrolls into view, and a panel grown out of the bar lifts above the keyboard. When the keyboard hides, everything
  glides back. The *Touch keyboard* quick-setting tile now uses Windows 11's own toggle (the same as its taskbar
  button), with TabTip and `osk.exe` as fallbacks, and `touch_keyboard_open` asks the input pane instead of only the
  classic `IPTip_Main_Window`.
- **Touch screens and pens**: touch contacts and pen tips are handled as native Windows pointer input
  (`WM_POINTERDOWN/UPDATE/UP/ENTER/LEAVE/WHEEL`, with the mouse left on its classic messages). Taps, double-taps,
  drags of tiles/apps/islands/sliders/window previews and pen hover work, a finger on a scrollable list pans it and a
  quick flick coasts with friction using the input message timestamps, pressing and holding for 480 ms opens the right
  click menu, and a pen's barrel button or eraser acts as a right click. Tapping a text box with touch or pen brings
  up the Windows touch keyboard if it is not already visible. A second touch cancels a plain click and a pen takes
  over from a resting palm. No mouse cursor jump.
- **Three rings follow what the numbers show**: with *What is left* the three concentric AI limit rings now fill with what
  is left, just like the percentages beside them (and with *What is used* they fill with what is used), while their
  warning colours still follow how much has been spent.
- **OpenCode is part of Agents**: recent OpenCode sessions are read from OpenCode's own database beside T3 Code threads.
  The pill tells when an OpenCode session is at work, waiting for your answer, waiting for permission, finished or
  failed, and a click opens `opencode://session/<id>` in the OpenCode desktop app. *Settings* now enables both under
  *Notifications -> Agents*.
- **Apps in the background have their own small panel**: the notification-area icons moved out of Quick settings into a
  small panel opened from its own icon-only button on the bar (right after the clock and status by default, draggable
  anywhere, also on <kbd>Win</kbd>+<kbd>B</kbd>). It stays anchored to that button and is never pulled to the middle by
  *Keep floating panels centred*. *Pin icons* opens the page for choosing which ones also sit on the bar; quick settings
  keeps only its controls.
- **Missing background icons are recovered**: programs that were already running before Smooth took the tray over and
  ignore the `TaskbarCreated` message (ZeroTier One's tray UI, for example) now appear in the background apps panel from
  the icon snapshot and tooltip Windows 11 keeps in `NotifyIconSettings`, as long as their program is still running.
  A click focuses or starts the program, a right click offers to pin it, and the stand-in gives way as soon as the
  program registers its own icon again.
- **Start app icons load for the screen you are looking at**: scrolling All apps now hands the icons of the newly visible
  strips straight to the loader instead of waiting for an unrelated repaint, icons on screen jump ahead of older queued
  requests, and the alphabetical/folder tree is cached until the app list or language changes rather than rebuilt for
  every strip and every arriving icon.
- **No more pile of Chinese apps under `#` in Start.** All apps now asks Windows itself where a name belongs
  (`CharacterGroupings` for the interface language), so under a Chinese interface Chinese names are filed under
  their pinyin initial letter — `微信` under W, `钉钉` under D — the way Windows' Start menu does it. Other scripts
  use Windows' own labels as headings (kana, Cyrillic, or `漢字` for Han in an English collation), and only names
  that truly begin with a digit or symbol stay under `#` (on this PC, just `3D 查看器`).
- The Search panel was reshaped after the Windows 11 Search rebuilt in late 2026: **one compact column with no side
  pane**. It is narrower (500 px) and shorter (six 46 px rows at most, shrinking to what is found), with a rounded
  field (accent ring, clear button, a coloured pill inside for the mode a sign picked), soft tinted tiles and kind
  chips on every row, the letters that matched lit up, a slim key-cap footer that says what Enter will do, and more
  actions behind a `⋯` button or right click. Switches for Wi-Fi, Bluetooth, Quiet, Focus, Mute and Dark mode sit
  inline at the end of their row.
- Before anything is typed, Search is a **trigger page** (in the manner of SuperDuperUltraLauncher's): a 3 × 4 grid
  of quiet frosted cards — Files, Web, PowerShell, Calculator, To do, Clipboard, Notifications, Quick settings, Start,
  Home, Focus, Settings — each with its name, its sign and the keys that lead there, and no blurbs or slogans. One
  calm material for every card, no colour washes or gradients: colour lives in each card's rounded sign, and the
  chosen card takes a breath of its own colour. Arrows move the ring through the grid, Enter takes the chosen tile, a
  click takes any, and typing anywhere goes straight to the results.
- **The chosen row opens a drawer in place**, like Windows' inline previews and actions: it grows under its words to
  show what can be done with it as pill buttons (Pin to Start, Only copy, Draw on it, Show in folder, Keep,
  Dismiss…) and, for a copied picture, its thumbnail. **The keyboard walks them**: → steps into the drawer, ← → move
  between the pills (the focused one lights up in the accent colour, the footer names it), Enter takes it, Esc goes
  back to the row. Whatever does not fit stays behind `⋯` or a right click, whose first line is always what Enter
  does; the panel height breathes with the chosen row.
- Trigger tiles no longer fill in worked examples: the four sign tiles put their sign alone into the box (`+`, `:`,
  `>`, `=`) and the panel waits with one short line (`输入算式`, `输入文件名`…), while the other tiles are real entries —
  To do, Clipboard, Notifications, Quick settings, Start, Home, Focus and Settings.
- **Plainer words in Search and its settings**: the trigger tiles lost their blurbs, empty results are a single short
  line, and *Settings → Start and search* says what to do instead of how it works — *File search* (with one-line
  notes such as `需要开着 Arke 并开启全盘搜索`), *Search suggestions*, *Your search engines* with a keyword, an optional name
  and an address; the three *Good to know* paragraphs and other explanatory sublines are gone.
- Two letters hidden inside another word (`gh` in `night`) no longer bring switches or settings pages into the list.
- New interface texts are in Simplified and Traditional Chinese; other languages show the English words until they are
  translated.

## 0.7.1

### Fixed

- Notifications show in the pill at once again. In 0.7.0 they could come many seconds late, or only with the next one.
- A click on a notification of Discord, and of many other programs made with Electron, leads to the chat it is about. Until
  now it only brought their window to the front.

## 0.7.0

Nearly all of this was proposed, sent in or reported by you: 773 pull requests and 563 issues were gone through for it. Most of what is new
is off until you switch it on, so Smooth looks as before, and the settings have a search field to find it.

### In short

- The bar can stand upright at the left or the right edge, has a left and a right end next to its middle, and can be one strip of glass.
- Smooth speaks 40 languages. Arabic and Persian are laid out from right to left.
- The battery in percent, the batteries of Bluetooth devices, an island for the graphics card, and a compact form of everything that is
  measured.
- The pill can show the words of the song, a finished download, Caps Lock and a reminder before an event.
- Start has folders, a list with letters, three sizes and three places to open. Win+X opens the tools of Windows.
- Apps on the bar show badges and the progress of a copy, take files dropped on them, and can have an icon for every window.
- Virtual desktops on the bar, touch everywhere, and more ways to use Alt+Tab.
- Text from a picture, QR codes for links, and a clipboard list that is encrypted on the disk.
- A calendar panel, a second calendar such as the lunar one, a stopwatch, and the weather hour by hour.
- Settings can go into a file for another PC, there is a version for ARM, and Smooth calms down while Windows saves energy.
- The taskbar of Windows should no longer flash on a second screen, and maximized windows follow when the bar moves.
- It is still one file of 4 MB, and does next to nothing while nothing happens.

### New

- The settings have a search field, and what stood on long pages has pages of its own.
- Settings can be kept in a file and loaded from one, under Settings → Privacy. A change you make to `config.toml` yourself is taken over at
  once.
- Smooth can be installed from Settings → General, so that it is in Start and under Installed apps.
- There is a version for PCs with an ARM processor, `smooth-arm64.exe`. It updates itself like the other one.
- Pointing at the preview of a window can show the window whole. Switch it on under Settings → Apps and windows → "Peek at windows".
- Drag a file onto an app and rest there: its window comes forward, or its windows to choose from, so that you can drop the file.
- The pill can show every new song for a moment, also while the bar is hidden. Switch it on under Settings → Home panel → Music.
- Windows that ask to be left out of the taskbar can be shown on the bar and in Alt+Tab, one by one, under Settings → Apps and windows.
- Start finds programs that are only on your desktop, the tools of Windows such as Device Manager and Services, and programs by the name of
  their file, such as `regedit`. What you chose for the same letters before comes first the next time.
- In Start, the right arrow reaches what can be done with a result, such as running it as administrator.
- Dates work when you add an event or a to-do, in every language: "Dentist 5 January", "Trip May 5, 2028", "Zahnarzt am 5. Januar um 15 Uhr".
- The wheel turns the calendar of the home panel, by weeks or by months.
- AI limits: accounts of T3 Code are found when it works in WSL, too, and a click on a notification of the Claude app opens the session it came
  from.
- The bar has a left and a right end now. Drag any island there, also the pill and the clock, or choose its place under Settings → Islands.
  What stays in the middle is still centred.
- A layout "As in Windows" under Settings → Bar puts Start and the apps on the left, and the clock and the rest on the right. "Reset the
  layout" brings the old one back, and "Lock the layout" keeps everything from being dragged by accident.
- With several screens, each one can have a bar or not, hide it by itself or not, and leave out islands. Choose the screen at the top of the
  pages Bar and Islands.
- Choose how far the bar is from the edge of the screen, down to touching it.
- A strip of glass behind the bar, from side to side: always, or only while a window is maximised. Off by default, under Settings → Bar.
- A thin line can show where a hidden bar comes out. It turns amber when a program wants you. Off by default.
- Hibernate is in the power menu and in search, on computers where Windows can do it.
- Hold Shift while you click Restart, and Windows starts into its recovery options.
- Paired headphones and speakers can be connected and disconnected in quick settings. The list says when that is under way and when it did
  not work.
- A new page in the settings, "Quick settings", chooses the tiles and puts them in order.
- New tiles, off until you want them: dark mode of Windows, airplane mode, hotspot, VPN, battery saver, and one that mutes all microphones.
- The night light tile switches night light itself.
- A Wi-Fi network can be forgotten.
- Percentages on the sliders for volume and brightness (off until you switch them on).
- One brightness slider for all screens, for those who want it (off).
- A sound after changing the volume, as in Windows (off).
- The language of the keyboard stands next to the clock as soon as there is more than one, for the window you are typing in. A click lists
  all of them, the wheel goes through them, and Japanese, Chinese and Korean show their input mode. It is under Settings → Islands.
- The pill names the new language for a moment when it changes; this can be switched off.
- Seconds on the clock, the date in three forms or none at all, and the date below the time, all under Settings → Islands.
- Choose which symbols the island with the clock shows: clock, weather, network, sound, battery, microphone and camera.
- Batteries of Bluetooth devices: levels for headphones, mice, keyboards and controllers in the quick settings, and, if you like, up to
  three small rings next to the clock that turn orange and red when a battery runs low.
- Airplane mode has its own symbol in the bar.
- The glow at the edge of the screen that shows when you call a hidden bar with the mouse can be switched off.
- Choose what the pill shows while nothing is going on: a greeting, the date, the weather, words of your own, only a dot, or nothing at all.
  With nothing it leaves the bar and comes back when there is something to say.
- The brightness keys of a laptop show in the pill, like the volume, and the Windows bubble stays away.
- The pill can show Caps Lock, Num Lock and another sound output for a moment (Settings → Islands, off by default).
- Point at the music in the pill and it offers previous, pause and next. Can be switched off (Settings → Islands).
- Choose whether the pill shows music at all, and leave out single players, such as the browser. Such a player also makes way for another
  one that plays.
- The pill can show how far the song is, with a thin line (Settings → Islands, off by default).
- The music card in Home has the volume of the player, and a dot for each player, so that you can go straight to the right one.
- A click on the song in Home brings the browser window forward in which it plays.
- The words of the song in the pill, line by line, and all of them in Home, where a click jumps to a line. They come from lrclib.net, which
  gets title and artist, so this is off until you switch it on (Settings → Islands).
- A click on the music can open just the player, a small panel with its volume, instead of all of Home (Settings → Islands, off by default).
- A finished download waits in the pill: click to open it, show it in its folder or drag it away. Programs are only shown in their folder
  (Settings → Notifications, off by default).
- Drag the pinned apps of Start into the order you like. Drop one on another and they become a folder, which you can name, open and take
  apart again. Ctrl with an arrow moves one from the keyboard, and the menu of an app makes folders too.
- All apps can be shown as a list with letters, if you like with the folders of the Windows menu. "A–Z" takes you to a letter, in the list
  and among the tiles.
- Choose where Start opens: out of the pill, at its button, or in the middle of the screen. It comes in three sizes, and pinned apps, recent
  files and all apps can each be left out.
- Win+X, or a right click on the Start button, opens a menu with the tools of Windows, a terminal, and shutting down.
- "Take over" in the settings brings the pins of the Windows Start menu into Start, once.
- More search engines for the web, and any other one by its address.
- If the program Everything is running, it can find the files, on all disks (off until you switch it on).
- The Start button can show four squares or a picture of your own, or not be there at all.
- A right click on an app on the bar lists what the app offers itself, such as recent folders.
- Count with days in the search: "today + 90" or "24.12. - today".
- Buttons for your documents, downloads and pictures beside the power button of Start (off).
- An app you never use can be hidden from Start. The search still finds it.
- If you prefer them, the Start menu of Windows and its search can stay in use while Smooth does the rest (off).
- Copy the text in a picture: from the card of a screenshot, or from the menu of a picture in the clipboard list. Windows reads it on your
  computer.
- A copied link can be shown as a QR code for your phone, and a copied colour can be copied as rgb or hsl from its menu.
- Forget copied things after a day, a week or a month, and choose how many are remembered: 50, 150 or 500 (Settings → Privacy).
- New notifications can show on a card in a corner of the screen instead of in the pill, and with several screens you choose which one tells
  (Settings → Notifications).
- Smooth can hide the banners of Windows, so that nothing shows twice. Calls, alarms and reminders keep theirs. Off by default.
- Notifications and login codes can also show over a video or a game in full screen. Off by default.
- The pill can say so when a window flashes, for messengers that do nothing else when somebody writes. Off by default.
- A stopwatch, next to the timer in Home.
- A timer can ring when the time is up, and offers five more minutes. Choose which quick timers Home has, and whether a break follows focus.
- Smooth can remind you 5 to 60 minutes before an event. When the event has a video call, the pill has a button to join it.
- A click on the clock can open a calendar of its own, with the whole month and the events of the day (Settings → Islands).
- The weather shows seven days with the chance of rain, the hours of the day you click, the UV index and the next sunrise or sunset. Air
  quality can be switched on.
- Windows in Alt+Tab have a button to close them: point at one and click the ×. Ctrl+W closes the chosen one, like Delete.
- The bar and its panels work with a finger: tap, hold for the menu, push lists with momentum, and drag islands and apps along the bar. The
  keyboard on the screen comes when you tap a field, and the panel makes room for it.
- An island for your virtual desktops, as dots or numbers. Click one to go there, turn the wheel for the next, click the one you are on for
  Task View, or right-click to add or close one. Off by default, under Settings → Islands.
- The mouse wheel over the bar can switch virtual desktops instead of changing the volume, under Settings → Bar.
- Alt+Tab can show only the windows of the screen you are on, choose windows only by click, and open at the bar instead of in the middle.
  All off by default, under Settings → Apps and windows.
- Alt and the key above Tab can go through the windows of the app in front. Off by default, under Settings → Shortcuts.
- Apps on the bar show their badges, such as the number of unread messages, and how far they are with a copy or a download. Can be switched
  off under Settings → Apps and windows.
- Drop files on an app to open them with it. Drop a program or a shortcut between the apps to pin it there. Files held over the button for
  the desktop bring the desktop out.
- Choose what a click on an app with several windows does: go to the next one, as before, or show all of them. Or give every window an icon
  of its own, if you like with its title.
- Every open profile of a browser has an icon of its own, with its picture, and can be pinned.
- Shift and a click on an app opens a new window.
- The wheel over an app can go through its windows, or change how loud that app is (off).
- With "Peek at windows" switched on, pointing at the button for the desktop shows the desktop.
- Choose which apps show their windows while you point at them: all, only those with several windows, or none.
- The apps you used last can stay at the end of the bar, up to five of them (off).
- Under open apps there can be lines instead of dots, or nothing at all.
- Choose how much the icons grow under the pointer, and whether they hop. Square icons, as many games have them, can be rounded off (off).
- Drag the icons of programs in the background from quick settings onto the bar, put them in the order you like, and drag them off again.
- Icons in the background that you never need can be hidden, under Settings → Islands → "Tray icons".
- A small arrow on the bar can open the other icons in the background, instead of quick settings (Settings → Islands, off).
- A slider for the shadows under Settings → Appearance, from as they were down to none at all.
- A slider for the corners, from round to square, and a choice for the border of the glass: off, normal or clearer.
- Animations can be on or off in Smooth, whatever Windows is set to.
- While Windows saves energy, Smooth does too: the glass is made from the wallpaper, movements are calmer, and nothing keeps moving. Can be
  switched to always or never.
- Contrast themes of Windows are followed: their colours, plain backgrounds, and outlines around cards, buttons and fields.
- A window that is minimised goes to its icon on the bar, and comes back out of it.
- The typeface is picked from a list of those installed.
- White is among the accent colours.
- Live glass on Windows 10, from version 2004 on.
- An island for the graphics card, whoever made it: its load with a small curve, its video memory or its temperature. The panel shows the
  model, all three, and which apps use it most. With two cards it shows the one that is busier. (Settings → Islands, off)
- Choose how much memory, processor, graphics card, disks and network show on the bar: everything, a compact form, or only the number.
- Choose which drive the disk island is about, or all of them together.
- Choose which network adapter the network island measures, and see speeds in Mbps instead of MB/s.
- End a program from the lists in the panels of memory, processor and graphics card: click it, choose "End task" and confirm. The same menu
  shows it in its folder.
- A button in the panels of memory, processor, graphics card, disks and network opens the Task Manager.
- A recycle bin at the end of the apps: click to open it, drop files on it, empty it from its menu. (Settings → Apps and windows, off)
- A page of the settings, or all of them, can be put back to how they were at first. What you pinned, hid or named stays.
- AI limits can show the session and the week of each account together: one ring around the other, two numbers beside them (Settings → AI
  limits, off by default).
- On the bar, choose between one ring, a ring for each account, numbers, numbers with the symbol of the service, or its name. A right click
  on the island changes it too.
- Smooth can ask Claude Code and Codex themselves how much is left, so the numbers stay right without a terminal. It starts them hidden, for
  a moment, now and then, and never touches your sign-in (off by default).
- Several accounts of Claude Code each show their own limits, named after the folder they are kept in.
- The spending limit of Claude Enterprise shows with the sum that is left.
- Services you pay by use can show what is left in money, such as "$12.40 left". The answers of DeepSeek and OpenRouter to a question for
  the balance work as they are; the key stays with your own script.
- Limits that Orca keeps on this PC can be shown (off by default).
- What `agy usage --json` of Antigravity prints can be saved to a file and shown. Smooth does not start it, because Google does not want
  other programs to.
- With many accounts, the panel can put those of one service together in short lines (off by default).
- The pill can tell when a session of GitHub Copilot or OpenCode is done or has a question, and a click opens it. OpenChamber is included
  (Settings → Notifications, off by default).
- The bar can stand upright at the left or the right edge of the screen: Settings → Bar → Place on the screen. The islands stand below each
  other there, at the top, in the middle or at the bottom, and no text is turned.
- On an upright bar the pill is short. When it has something to tell, it lies down over the windows for a moment and moves nothing. Point at
  music, a timer, the next event or an agent to read all of it.
- Panels, menus and the previews of windows open beside an upright bar and come out of the island they belong to.
- With more than one graphics card you can choose which one its island shows (Settings → Islands → Card to show). Automatic, the busiest
  one, stays the default.
- USB sticks, cards and external disks have a line in the quick settings while they are plugged in, to open or eject them. If Windows
  refuses because something on them is still open, the pill says so.
- An app whose icon blinks in the notification area turns amber on the bar, and the pill names it if it is to do so for windows that flash.
  If the app has no window, a click opens it by that icon instead of starting it a second time.
- For an app that only runs in the notification area, its menu on the bar offers *Open by its tray icon*, for when a click starts a second
  one.
- The hidden bar can come out when a program wants attention, and stay until you have looked (*Settings → Bar*, off at first).
- A right click on a message, in the pill or in the home panel, keeps its app quiet from then on. If a window or an icon only flashed, that
  alone can be ignored.
- The files an app opened last are in its menu on the bar, also when the app leaves that to Windows, as Notepad does.
- The weather can be that of where you are: Windows is asked once, and only to about a kilometre.
- A tile in the quick settings for what a second screen shows, as with Win+P (off at first).
- 22 more languages: Bahasa Indonesia, Català, Dansk, Eesti, Hrvatski, Latviešu, Lietuvių, Nederlands, Norsk bokmål, Română, Slovenčina,
  Slovenščina, Srpski, Suomi, Svenska, Ελληνικά, Български, Қазақша, Українська, हिन्दी, বাংলা and ไทย. Appointments and timers are
  understood in each of them.
- Smooth speaks Arabic and Persian, which makes 40 languages. In both, everything is laid out from right to left: the bar, all panels, menus
  and fields. Clocks, codes, pictures and the keys of the player stay as they are.
- Numbers are written with the digits that Windows uses in your region.
- Quick entries, timers and sums understand Arabic and Persian words, digits and signs.
- A second calendar can stand below the days of the month: Persian, Islamic, Hebrew, or the lunar one of China, Vietnam or Korea (Settings →
  General, off by default). Today is then also named beside the date and in the tip of the clock.
- Months, days and dates can go by the Persian, Islamic or Hebrew calendar (Settings → General → Calendar). Your appointments keep their
  dates.

### Better

- The previews of windows and the pictures in Alt+Tab are sharp enough to read. Those on the bar come sooner, and minimized windows have one,
  too.
- Alt+Tab lists windows by when you used them. A video that stays on top is no longer always first.
- On a touchpad lists follow your fingers exactly, a wheel moves as many lines as you set in Windows, and long lists can be dragged by the mark
  at their edge.
- The icons of packaged apps have no square plate behind them any more, and those of Steam games keep their transparency.
- With several screens, each bar shows the wallpaper of its own screen and follows a slideshow, an app moves to the other bar with its window,
  and during a game the numbers go on on your other screens, where the bars take clicks.
- Icons in the background: all of them are there, with a name and with the preview some programs show while you point at them. Their messages
  carry the picture of their program, and a click goes to it.
- The search forgives one slip of the fingers, finds names with accents when you type them without, and knows what was typed on the English
  layout instead of the Russian one. Pages of the settings are found by many more words.
- `localhost:3000`, `192.168.1.1` and addresses of more countries open right from the search, and `wiki …` opens the Wikipedia of your
  language.
- Adding an event understands more ways to say it: "3 p.m.", "tomorrow at 5", "this Friday", "the day after tomorrow". Turkish knows many
  more days and times.
- The home panel grows with your notifications and to-dos where the screen has the room, and the list of a day scrolls.
- The song stays in the pill until the next one begins, without a jump in between.
- Small grey text is easier to read, and black icons in the background are light on dark glass.
- "Close" is the last line in the menu of an app, where Windows has it.
- Times, sums and dates are written the way your language does it.
- The town search takes a state or a country after the name.
- A calendar can be up to 32 MB. One that is larger says so instead of staying empty.
- A calendar can also be a file on this PC, such as one exported from Outlook.
- Smooth does less while nothing changes, during a game and while the screen is off.
- Smooth starts on a fresh Windows, without anything else to install. In the Xbox mode of Windows the bar stays off the screen.
- The size is a slider now, from 70 to 150 %, instead of four steps.
- The settings say so when an island finds no room on your screen.
- Islands can be dragged while the settings are open.
- A click on the Wi-Fi network in use asks before it disconnects.
- The Wi-Fi list says which network is being joined, stays complete meanwhile, and the password can be shown while you type it.
- The wheel turns the volume and the brightness up and down over their sliders in quick settings.
- A right click on a tile opens the page Windows has for it, and on the volume slider the choice of the output.
- The sound page has buttons to the pages of Windows for spatial sound and for an output of its own for each app.
- Mice, keyboards and other devices in the Bluetooth list lead to their page in Windows.
- The battery of a laptop is green while it charges, orange with the energy saver and red when it runs out. Its percentage can always be
  there, only at 20 % or less, or never.
- The symbols next to the clock say what they mean when the pointer rests on them: the name of the network, the volume, the time the battery
  lasts.
- The search in the settings says in which section a result is.
- With floating panels switched off, the panels of the islands grow out of them, too.
- Win+E and the folders in Smooth open with the file manager you use, if it has registered itself for folders.
- A right click on another app goes straight to its menu, without a click to close the first one.
- The highlight glides over the gaps between two rows instead of going out and coming back.
- The pill keeps its width while it shows the volume, so the islands beside it stay where they are.
- Dragging the brightness of an external monitor is quicker.
- Start shows the picture of your account.
- The search also finds the services of Windows, the Run window and "Show desktop".
- What you pin to the Windows taskbar shows up on the bar at once.
- In a menu, typing a letter goes to the next entry that begins with it.
- The program file is as large as that of 0.6, although there is a lot more in it.
- Text that looks like an access key or a private key is no longer remembered when you copy it. Can be switched off under Settings →
  Privacy.
- The space key, or a click on the picture, shows a copied thing with all the room there is.
- Smooth stays quiet while your screen is shared, recorded or shown by a projector. Can be switched off under Settings → Notifications.
- The notifications of one app are together in Home: the newest shows, and a click on the number lists the rest.
- An app that wants your attention is much easier to spot on the bar.
- When focus ends, Smooth says who wrote in the meantime.
- A file can be taken off the recent ones with a right click. The file itself stays.
- The settings say how to add holidays to the calendar.
- A click beside Alt+Tab closes it without switching.
- Alt+Tab opens a little faster.
- Windows on all desktops are on the bar and in Alt+Tab when Windows is set that way.
- The settings for the icons of the apps have a group of their own.
- Scrolling over an icon in the background goes to its program, some of which change the volume that way, and no longer to the volume of
  Windows.
- The settings say why the glass is solid when transparency is switched off in Windows.
- Buttons with nothing but an icon say what they do when you point at them.
- The lists of the hungriest programs count the helpers of an app to that app, so a browser is one line with all it really uses. Programs
  Windows keeps closed to others, such as the virus scanner, are counted now too.
- The panel of the processor tells how long Windows has been running.
- The GitHub panel shows what you did in the last 7 and the last 30 days.
- A file with limits of your own is read again as soon as it changes, not only every few minutes.
- A click on a notification goes where the program wants it to, such as to the conversation, and not only to its window. Programs that name
  nobody to tell are brought forward as before.
- In the springy style the bar lifts a little before it hides.
- Start finds the pages of Windows with "windows" in front, too: "windows recovery", "windows update".
- Settings are found with "ss" for "ß", and with accents typed separately.
- Calendar files on this PC can be saved as Unicode text by an editor, and links to them may contain `%20`.
- Keyboard layouts of two languages from the same region can be told apart by their label.
- Keys set the way of PowerShell and cmd are recognised as secrets and not kept in the clipboard history.
- The words of songs are found for titles like "Video Games" and for VEVO channels.
- Updates are fetched only from the address of the release; no other program is asked for them any more.
- A click on a notification can no longer open a search on another computer or a troubleshooter of Windows.
- The clipboard list and every picture that is copied from now on are encrypted on the disk for your Windows account. What is there already is
  kept, but an older version of Smooth would start with an empty list.
- A picture dragged from a web page onto the pill is kept as a picture, not only as its address.
- The README says what Smooth can see of keys, sound, the screen and the files of other programs.
- Better words in Spanish, Italian, French, Russian, Czech, Japanese, Korean, Chinese and Vietnamese, closer to the ones Windows uses.
- French sets a colon apart, writes "1er" for the first of a month and sizes in Ko, Mo and Go. Percent signs stand apart where a language
  wants it.
- More ways to say a timer are understood in Russian.
- The menu of the languages shows all of them side by side.
- Choices in the settings share their room by what their words need, so that fewer of them are cut.
- The week begins with the day Windows begins it with in your region, and can also begin on Saturday. What you have chosen before stays.

### Fixed

- Smooth no longer keeps Windows writing to the disk while there are notifications. That could be gigabytes within minutes.
- The taskbar of Windows should no longer flash on a second screen, and it comes back in full, whatever happened to Smooth. If it still flashes
  for you, tell us how your screens are set up.
- Pressing Win over a game or a program that runs as administrator opens our Start instead of the one of Windows, or both.
- Games that take the whole screen for themselves no longer minimize right after they start.
- The bar comes back when Win+D shows the desktop over a game. Overlays of other tools no longer make it go away.
- The bar goes back into place after the screen was off. We could not see this one for ourselves, so tell us if it still happens.
- Two apps with the same launcher no longer share a button, and a pinned app no longer gets a second one when it is opened.
- With a hidden bar at the top, the close button of a maximized window can be clicked again.
- Maximized windows no longer end up below the bar after Explorer was restarted.
- Windows that are maximized already always follow when Smooth starts or ends and when the bar moves to another edge. At times Windows left them
  as they were: with a gap at the edge, or under the bar.
- Panels and menus open where their island is going to be, not where it was a moment ago.
- After a menu of the bar closes you can go on typing in the window you were in, and a click on an app brings its window back also when it was
  minimized a moment ago.
- The first letter after Win+Space is no longer lost in Telegram, and programs that listen for Ctrl+Win hear it again. Alt+Shift+Tab goes
  backwards every time.
- The power mode in quick settings is the one Windows uses, and changing it works.
- "Sleep" works on computers with Modern Standby. We could not try this one ourselves, so tell us if it still does nothing.
- Smooth looks at the microphones far less often, so security programs should stop asking about it. The camera icon works again on newer
  versions of Windows.
- Covers that were missing, such as those of Amazon Music, are shown, and a click on a song opens its player also when that only sits in the
  tray.
- Settings, to-dos and the clipboard list are no longer lost when another program holds their file, and one damaged entry no longer costs the
  whole list.
- What is copied while another program keeps the clipboard busy is no longer missed, and Ctrl+V right after choosing something from the list no
  longer pastes it twice.
- Login codes you copy are kept out of the clipboard history of Windows. What you copy from Google Password Manager is not kept in the list.
  Codes that look like a year are found, and a phone number is not taken for one.
- Notifications you cleared stay away after the next start. Those that showed "{title}" show their words, and a click no longer opens a
  different one.
- Events that repeat are on the right days, also around the change to summer or winter time, and a very full calendar no longer makes Smooth
  slow.
- A timer of ".5h" takes half an hour and not five.
- "1h 30" and "1:30:00" work as timers too, and a button starts what you typed.
- Networks whose key has 64 hexadecimal digits can be joined, and a second attempt to join is no longer undone by the first.
- The memory of programs is counted as in Task Manager, and the network shows no false peak after it was away.
- AI limits: the limits of Claude are right when the Claude app comes as a package of Windows, the newest reading of Codex counts, and readings
  that make no sense are left out.
- The calculator takes capital letters and `ln(e)`, and gives no answer to sums that divide by zero on the way.
- The colours and the wallpaper in the pill follow at once when the wallpaper changes.
- The last two icons missing on Windows 10 are there.
- Smooth goes on looking for updates after you switched that on. It looked only once.
- The date and the clock stand on one line. At 100 % the clock could be a pixel lower.
- Wi-Fi networks with other than plain English letters in their name can be joined.
- The switches for Wi-Fi and Bluetooth no longer jump back for a moment after a click.
- Headphones count as connected only when sound can reach them.
- The glass of the bar no longer flashes when something opens above it.
- Windows' question whether a program may make changes comes to the front, instead of waiting behind other windows.
- Smooth starts with Windows again after its file was moved.
- White tray icons turn dark on light glass, so that they can be seen.
- When the picture you chose as the icon of an app is gone, the app has its own icon again, and shortcuts to programs without an icon show
  that of their window.
- The sound after changing the volume plays at the new volume, and not at all while the sound is off.
- Events in calendars that write the time with a small "z" are at the right hour.
- The bars beside the music also dance on headphones and sound cards with many channels.
- A date typed into the search is no longer taken for a sum.
- Store games in full screen are on the bar, and Alt+Tab gets out of them.
- File dialogs no longer leave an empty icon on the bar behind.
- After minimising a window, Alt+Tab goes back to it first.
- Win+← and Win+→ also move windows while a game keeps other shortcuts from working.
- A second click on the button that opened Start or a panel closes it, also when the panel has grown over that button.
- An app that is hidden from the bar shows again when you pin it from Start or the search.
- File Explorer can be pinned and started also where Windows leaves it out of its list of apps.
- On versions of Windows before 24H2 the load of the processor was a few percent below what the Task Manager shows.
- A timer goes on after you sign out, restart Windows or Smooth ends in another way.
- The words next to the pointer follow what they tell about, such as the speed in the tray icon of a VPN.
- Pinned, hidden and sorted tray icons are known again after a restart, also those of programs that number their icon anew at every start.
- Programs whose tray icon is missing are asked for it again when you open quick settings or the tray panel.
- The bar no longer leaves and pops up again when a screenshot tool covers the screen.
- The bar hides where Lossless Scaling fills the screen with a game.
- Alt+Tab and clicks on the bar lead away from a small Store window that is kept on top, such as Calculator.
- A maximised Windows Terminal leaves no gap at the edge any more.
- A window stays with its app when its title fits two apps, as with the apps of Overwolf.
- Uninstalling from Start removes programs that opened their installer instead.
- The login code is taken, not the number of the order next to it.
- "Tonight at 8:30" is in the evening, "Dentist wed at 3pm" is on Wednesday, and "à mon frère" is not on Monday.
- The calculator no longer shows digits it cannot know, and very small results can be used in the next sum.
- Extra dates of a calendar event keep their own length.
- Hours without a forecast are left out instead of showing 0°.
- Two Bluetooth devices of the same model no longer swap their batteries.
- A typed timer has one button to start it, not two.
- Comments inside a notification are no longer shown as its text.
- The numbers of the AI limits have no gap behind them.
- Maximised windows and the icons on the desktop no longer jump several times after the start, until the bar has the space it keeps free.
- Volume keys together with Ctrl, Shift or Alt reach the programs that have them as a shortcut again.
- The menu of a single window no longer offers what belongs to the app whose menu was open before.
- Buttons and icons in a panel say their names again when the pointer rests on them.
- Screen readers are told where things are after a list was scrolled.
- Labels of the tiles in the quick settings lost their end in some languages, although there was room.
- In several languages long descriptions in the settings were cut.
- "This evening" is understood in every language: "Film heute Abend um 8:30" is no longer in the morning.

## 0.6.0

### New

- Smooth speaks 16 languages: English, Czech, German, Spanish, French, Italian, Hungarian, Polish, Portuguese, Vietnamese, Turkish,
  Russian, Japanese, Korean, and Chinese in both ways of writing. It follows the language of Windows, or the one you choose under
  Settings → General.
- "Dentist tomorrow 3pm" works in all of them, and so does a timer. Smooth also understands the languages of the keyboards you have
  installed.
- A button in the corner shows the desktop, and a second click brings your windows back. Turn on "Show desktop" under Settings → Bar →
  Islands. It can be dragged along the bar like the others.
- Win and Alt+Tab can open Smooth in full-screen games too. They follow what you chose under Settings → Shortcuts.
- Win+N opens the notifications, Win+Ctrl+V the volume of each app, and Ctrl+Esc opens Start.
- The clipboard list has a button that clears everything you did not keep, and buttons to copy, keep and delete on the chosen row.
- The limits of Claude can come from the Claude app, without Claude Code. Choose it under Settings → AI limits.
- A click on the cover or the title of a song opens its player.
- Alt+Tab shows a picture of minimized windows.
- Your own events count down in the pill, not only those from calendar links.
- The list of Wi-Fi networks has a button to look again.
- Every download comes with a checksum and a proof that it was built from the public code.

### Better

- The settings stay open next to other windows, so you can look something up while you change them.
- Login codes from notifications are not written to the disk, unless you keep one. Those that older versions kept there are removed.
- Notifications are read only while something shows them, and only when there are new ones.
- The bars of the player follow the music, also when it is quiet or plays on another output.
- Live wallpapers keep moving while a panel is open.
- Panels leave the disks and the power settings alone until something shows them, so they open faster.
- Search finds names with more accents without typing them, and knows more kinds of web addresses.
- Chinese, Japanese and Korean text is drawn inside the field while you compose it.
- Removing Smooth leaves nothing behind that it added elsewhere.
- The language no longer depends on your region. With Windows in English, Smooth is in English.

### Fixed

- The Start menu of Windows should no longer open together with ours. That happened with games like Counter-Strike 2, on a busy PC, and
  next to PowerToys. If it still does for you, tell us in which game.
- Start opens only when Win was pressed alone, not after a longer shortcut.
- The taskbar of Windows hides also when Smooth starts before it. A restart of Explorer is no longer held up, and icons in the background
  come back after it.
- With space reserved for the bar, windows end where it begins again.
- The bar stays while the menu of an icon in the background is open. Their menus open next to them, and a double click reaches them.
- Notifications of Windows make their sound again.
- Smooth joins WPA3 and older WPA networks, and keeps a saved network when joining fails.
- The brightness of a laptop screen is right on battery, and quick settings notice the charger and waking up.
- Previews of windows come back after the graphics driver was reset.
- A window closed in Alt+Tab no longer leaves a gap, and a last row that is not full stands in the middle.
- "Draw on it" opens the picture in newer versions of the Snipping Tool.
- Space on a button no longer types a space into the search field as well.
- Cleared notifications stay cleared.
- The pill names only programs that really use the microphone.
- The limits of Codex come from the newest session of the account you use.
- Events that repeat once a quarter, every two weeks or on extra dates show on the right days.
- Login codes that look like a year are found, and telephone numbers are not taken for one.
- The calculator reads 5,000 as five thousand, and a price is no longer taken for a time.
- A copy of more than 500 files is kept whole.
- "Run as administrator" keeps what a shortcut hands to its program.
- Steam games are in Start once, not twice.

More than fifty people made this version. For the languages, thank you @AlexBrin, @ltwpzhg3794-cmyk, @NikolaJyun, @giorno3247, @nazunamoe,
@networkchannel, @pavelsiller, @ardakrt, @aquirozdev, @DeadforKen, @miguepaintball, @VitorAf0nso, @luh3o, @recn1, @23xjzjdfqif123175,
@Carpethuret and @Taekominami! For everything else, thank you @4i8, @9050nasser, @AakashMutum, @adityasinha-4real, @akashsaladi,
@benoitzelsmann, @BlackSoul1337, @CJKaufman, @cremedebacuri, @Danielxpj, @daviddimi, @demacrook, @DizaDesire, @dxrk666, @fransobral,
@GOLDSTEALTH, @Hasher95, @Incognito391, @Istiak-ahamed, @lemon079, @lunar-me, @mirpri, @MMETehrani, @Normolo, @p4c1f1cu5, @pyrosensei,
@RevKM, @rudycelekli, @saltlake002, @ssh-gaurav, @uqruu8, @vijaydotin, @vladimirdeynichenko, @VoolFI71, @webtools-dotcom, @X1nDi, @Xiasts,
@yrCodem, @yuvrajsarvaiya505-lgtm, @damian5602, @melkor2193 and @brnmadalena, and everyone who wrote down what went wrong!

## 0.5.0

### New

- Icons of programs in the background can be pinned to the bar. Choose "Pin icons" in quick settings, or go to Settings → Bar → Tray
  icons.
- With a bar on every screen, each can show only the apps that have a window there. It is "Open apps" under Settings → Bar.
- Panels can float beside the bar, so nothing on it moves when they open. Turn on "Floating panels" under Settings → Bar.
- The preview of a player has buttons for previous, pause and next, and they reach that player and no other.
- The volume of each app is one click away: the arrow next to the volume in quick settings.
- The size of the app icons on the bar can be chosen, from 16 to 32 pixels.
- A middle click can close an app instead of opening a new window. There is a switch for it under Settings → Bar.
- The disk island can show how busy the disk is instead of the free space.
- The accent can be the one of Windows. That also follows programs with moving wallpapers when they set it.
- The brightness of a screen that shows HDR can be changed.

### Better

- Search finds files on all disks when Windows is set to index them.
- New programs show up in Start within seconds, and uninstalled ones leave it.
- A click on a notification opens what it is about when the program says where that is.
- The bar steps aside for more games, not only those from Steam.
- Another tab or another page of the settings changes only what is new, and the rest no longer blinks. Changing a colour or a size no
  longer takes you back to the top of the page.
- Icons in the notification area are sharp.
- A picture of the wallpaper stands in for the glass on Windows 10, and the icons there are no longer empty boxes. Smooth is still made
  for Windows 11.

### Fixed

- SourceTree and other programs that show their progress on the taskbar no longer crash at their start.
- Menus of icons in the background stay open, and the bar no longer covers their last entries.
- Pinned profiles of Chrome and Brave have their own icon, open, and keep their windows to themselves.
- The bar comes back over maximized windows that draw their own title bar.
- Programs that dim the screen or draw on it no longer make the bar go away.
- Alt+Tab goes to the previous window even when the pointer lies over another one.
- Turning off the bar on other screens no longer crashes Smooth when the settings are open on one of them.
- A laptop beside a bigger screen has its brightness back, and a screen that cannot be dimmed no longer dims another one.
- Events made in other time zones show at the right time. Events on weekdays stay away from the weekend, and those that give their length
  have one.
- "timer 1.5h" runs for an hour and a half, not for fifteen hours.
- A screenshot flies into the pill once, not twice.
- The preview of a colour stays in sight while you pick it.

Most of this was made by people who joined in since the last version. Thank you @yanexx01, @W4L0KI, @marotherwise, @ardakrt, @till-tus,
@AetherLapse, @usopp-sama, @VitorAf0nso, @desmonub, @juminai, @MihCWats, @samu-el, @Kukzze, @yrCodem, @uqruu8, @arex6240,
@Jnyananjan, @dlndaii, @n3vzery, @electr0x0 and everyone who wrote down what went wrong!

## 0.4.1

### Fixed

- Maximized windows end where the bar begins. The space for the bar was not kept before, so it covered their edge.
- Pinned programs like Steam and Proton VPN have their icon back, and open with a click.
- Icons of programs in the background stay in the list. Some of them, Proton VPN for one, were gone after a moment.
- Windows of programs that run as administrator come back when you click them on the bar.
- Pins keep the order they have on the Windows taskbar, also when some of the programs are open already.
- Smooth no longer closes right after its start on some versions of Windows when there are a few notifications.
- The bar no longer waits for the Windows taskbar to answer. That could make it hang, most of all on older versions of Windows 11.
- Events that repeat every month show all their dates, and "the second Tuesday" or "the last working day" are understood.

### Better

- Win+B goes to the icons of programs in the background. The arrow keys move between them, and Shift+F10 or the menu key opens their
  menu.

Most of this comes from people who found the cause or sent the fix. Thank you @sakazux, @sh-ayu, @pyrosensei, @pabloescobar-reborn,
@sivasaiboggu and @MortezaFp!

## 0.4.0

### New

- Win+V opens what you copied: texts, links, colours, files, and pictures large enough to see. Type to search, and Enter puts it
  right where you were typing. What you need often can be kept for good.
- A screenshot flies into the pill and waits there for a few seconds. Drag it into a chat or a folder, or point at it for a closer
  look and draw on it. It goes away by itself and stays in the list. If you would rather not see it, there is a switch under
  *Settings → Notifications*.
- Everything in the list can be dragged out into any program.

### Better

- The bar no longer comes out over a game or a video in full screen when the pointer gets to the edge of the screen.

## 0.3.1

### Better

- A program started from Start, from search or from the bar has the keyboard at once. Before, you often had to click into it first,
  most of all with browsers.

## 0.3.0

### New

- The menu of an app in Start and in search opens the location of its file, and uninstalls it after a question. Apps from the Store
  also have a way to their settings there.
- The menu of an app on the bar opens the location of its file too.

### Better

- Menus over a panel are frosted, so that the text under them no longer shines through.

## 0.2.0

The first version to download, and the first that can replace itself with the next one.

### New

- Smooth looks for new versions. The pill says when there is one, a click shows what is new, and one more click brings it. If the
  new version does not start, the old one takes its place again.
- Windows can be moved by dragging their preview out of the bar, also to another screen.
- The agents of T3 Code can speak up in the pill when they need an answer. It is off until you switch it on under Notifications.
- Apps found by searching can be pinned to Start.

### Better

- Alt+Tab lays windows out wider than tall, so two or three of them are next to each other.
- A bar that hides comes back faster, and spreads out from where the pointer is.
- AI limits take less room: small rings on the bar, everything else after a click.
