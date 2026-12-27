# Changes

What is under a version here becomes the text of its release, and what the program shows before it updates. So it is written for
those who use Smooth: what they will notice, in plain words.

## Fork build (unreleased)

### New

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
