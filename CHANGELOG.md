# Changes

What is under a version here becomes the text of its release, and what the program shows before it updates. So it is written for
those who use Velour: what they will notice, in plain words.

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
