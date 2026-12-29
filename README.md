<p align="center"><img src="docs/images/banner.webp" width="100%" alt="The bar over three wallpapers: its glass takes their colours while the pill shows music, a message and the volume"></p>
<h1 align="center">Velour</h1>
<p align="center">A shell for Windows 11: a floating bar of glass islands, and one pill that grows into whatever you need.</p>
<p align="center"><a href="https://github.com/IcekingJason/Velour/releases/latest">Download</a> · <a href="https://discord.gg/ypYdthMUR6">Discord</a> · <a href="CHANGELOG.md">What is new</a></p>

> **Velour.** This is [IcekingJason/Velour](https://github.com/IcekingJason/Velour), a fork of
> [fursonek/smooth](https://github.com/fursonek/smooth) under the same GPL-3.0 licence and the same rule: **no WebView,
> no browser engine**. Velour keeps the quiet glass and
> smooth motion of its origin while taking its own road. Old Smooth data and settings are migrated automatically on first
> start. It adds folders and mixed tiles to Start, a Search panel of its own, file search through switchable indexers
> (Windows' own by default, Everything and Arke on request), web suggestions and picture previews, unit conversion, a
> `=` calculator, PowerShell commands, an input-method island with IME sub-modes, a three-in-one circular control centre
> and a plug-in scaffold for modules you add yourself (no service content is built in). What changed and how to add a
> module: [docs/FORK.md](docs/FORK.md).

![Dark theme: quick settings, home panel and Start above the bar](docs/images/dark.jpg)

Velour takes the place of the taskbar, the Start menu, Alt+Tab and the quick settings. It is one native program
written in Rust, drawn by the compositor that Windows itself uses. No browser engine, no background service, no account.

> **State: 0.6.1-alpha.1, early.** It runs, and it is careful with your taskbar, but it is young, so expect
> rough edges. `velour --try` starts it next to the normal taskbar and changes nothing.

<p align="center"><a href="https://discord.gg/ypYdthMUR6"><img src="docs/images/discord.webp" width="100%" alt="Join us on Discord: get help, show your desktop, talk to the people who build it"></a></p>

## What it does

**The bar** has one island per thing: apps, weather, date and time, memory, processor, disks, network, AI plan limits, GitHub
activity, screen time, wallpaper. Drag islands and apps to reorder them. Icons grow under the pointer, windows show live
previews that can be dragged to where the window should go, a program that wants you turns amber. It appears on every
screen, at the bottom or at the top, and always in the middle, whatever is on it. It can hide by itself, always or only
while a window reaches it: touch the edge of the screen and it comes out from under the pointer, spreading to both
sides.

The weather is an island of its own now, next to the clock and status; switches in *Settings → Bar → Islands* place it
wherever you like. The **status island** has two shapes under *Settings → Appearance → Control center style*: the classic
one with the status icons and the clock written out, or a **round control** where the network, sound and battery readings
share one small dial. Its single glyph shows the network, or the speaker while muted or changing the volume; the upper arc
follows the volume and the lower arc shows the battery level in its own colour. Hover it for the three readings and click
for quick settings. The optional **input method** island cycles through the keyboard layouts when there are several, or
toggles Chinese/English input when one layout has an IME; right click lists the layouts, the IME mode and sub-modes: full
width and Chinese punctuation. The **touch keyboard** keeps its own optional island beside it, and quick settings opens the
input page from its *Input method* tile. When no app is pinned or open, the apps island becomes the two-tone All apps
sign; a click opens Start.

Hover over a player on the bar to play, pause or skip tracks from its window preview. Velour shows the controls the
player offers to Windows when it can match the app to a single media session. Turn off *Settings → Home panel → Music*
to hide these controls.

**It answers to the touch.** Icons give way when pressed and hop when they open something, until its window is there. Buttons
light up from the point of the click, islands rise to meet the pointer. There is a calm style without the bounces, and
three speeds.

**The pill** in the middle shows what matters now: the music with a live sound wave, a running timer, the next event, a
notification, a volume change, a microphone or camera in use, a login code to copy. Click it and it becomes the home panel:

- player with seeking, timer and focus mode;
- stash: the last things you copied, and files you dropped on the pill, ready to be dragged out again into any program;
- to-do list and notifications. “Dentist at 3 pm tomorrow” is enough to add an event.

**The date and time** on the bar open a date and time panel of their own: a ticking analog clock with no frame in place of the old big today block, the month grid beside it, and the day's events and add-event line below. The Home panel keeps its week view and agenda too.

**What you copied** opens with <kbd>Win</kbd>+<kbd>V</kbd>: texts, links, colours, files, and pictures you can actually see.
Type to search, arrows to choose, and <kbd>Enter</kbd> puts it right where you were typing. What you use often can be kept for good.

**A screenshot** flies into the pill and waits there for a few seconds. Drag it straight into a chat or a folder, or point at it for a
closer look and draw on it. If you do nothing, it goes away by itself, and is in the list if you need it later.

![The clipboard list and a screenshot in the pill](docs/images/clipboard.jpg)

**Start and search** open with the Windows key: apps, Steam games, settings, files, sums, a few words with a meaning
of their own (`timer 10`, `yt lo-fi`, `gh rust`), and the web. Start's **Recent** page opens from *Show all* and lists up
to forty recent files with their paths. Pinned tiles make **folders**: drag one tile onto another and they become a
folder of their own, shown as a 2 × 2 preview; clicking it opens a popup grid of its apps, and the right-click menu can
rename the folder or ungroup it. Dragging tiles to reorder them uses the compositor: the picked tile lifts with a shadow,
the others close their old slot and lean away from a thin drop line on a quick spring, and a drop settles everyone into
place; <kbd>Esc</kbd> or dropping outside cancels, <kbd>Alt</kbd>+arrows reorder from the keyboard, and with reduced
motion only the line stays. A right click on an app pins it, runs it as administrator, shows where its file is, or
uninstalls it. Website rows and pinned site tiles show the site's **favicon**; it is cached on disk, so pinned sites
keep theirs across restarts and offline. Search's chosen row opens a drawer in place; for a picture file or a copied
picture it shows a large preview above the action pills.

**Alt+Tab** shows live windows. Type to filter, press a number to jump, Delete to close.

**AI plan limits** of all your accounts are one small mark on the bar, a ring for each that empties as the plan is used,
quiet until little is left; *Three rings* shows rolling, week and month together, and a limit past the even pace of its
window leans towards amber on the bar rings as well as in the panel. A click shows how much of every limit is left,
when it starts over, and whether it will last at this pace. The numbers come from what other programs keep on your
computer: [T3 Code](https://github.com/pingdotgg/t3code) (every account you use in it), the Claude app, Claude Code,
Codex, OpenCode Go (asked with the key OpenCode keeps on this PC), or [any file or address of your own](#limits-from-anywhere).

**Agents.** If you let several of them work in T3 Code or OpenCode, the pill can tell you when one is done, has a question or needs your
permission, and a click opens that thread or session. Off until you switch it on under *Notifications*.

**Touch screens and pens** use native input rather than promoted mouse clicks: tap, double-tap, drag tiles, apps, islands,
sliders and window previews, pull a list with one finger and let it coast after a flick, press and hold for a right click,
and the pen adds hover, barrel-button and eraser right clicks. Tapping a text box opens the Windows touch keyboard when it
is not already showing, and open panels and menus move above the keyboard and scroll to fit while it is on screen.

**Quick settings** hold Wi-Fi, Bluetooth, sound output, a volume for every app, brightness (external monitors too), power
mode, colour picker, night light, input method, colour profiles and more. They stay anchored to the status island even when
the *Keep floating panels centred* setting is on. The input page lists the installed layouts and the IME mode plus its
sub-modes (full width and Chinese punctuation); the colour profile page lists the display's profiles. **Apps in the
background** (the notification-area icons) sit in a small panel of their own, opened from its own icon on the bar; it
also stays anchored there.

![Light theme: weather, home panel and Start](docs/images/light.jpg)

Colours follow the wallpaper. There is a dark and a light theme, keyboard control everywhere, names and values for screen readers,
and no movement when Windows is told to show no animations.

**Languages:** English, Čeština, Deutsch, Español, Français, Italiano, Magyar, Polski, Português, Tiếng Việt, Türkçe, Русский, 日本語,
简体中文, 繁體中文 and 한국어. Velour follows the display language of Windows, or the one you choose under *Settings → General*. A better word
or another language is [a small change](CONTRIBUTING.md#languages).

| Keys | |
|---|---|
| <kbd>Win</kbd> or <kbd>Ctrl</kbd>+<kbd>Esc</kbd> | Start and search |
| <kbd>Win</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | that app on the bar; with <kbd>Shift</kbd> a new window |
| <kbd>Win</kbd>+<kbd>A</kbd> | quick settings |
| <kbd>Win</kbd>+<kbd>N</kbd> | notifications in the home panel |
| <kbd>Win</kbd>+<kbd>Ctrl</kbd>+<kbd>V</kbd> | volume of each app, and where the sound goes |
| <kbd>Win</kbd>+<kbd>B</kbd> | focus the first notification-area icon in the background apps panel. Use the arrows to choose one and <kbd>Shift</kbd>+<kbd>F10</kbd> or the Menu key to open its menu |
| <kbd>Win</kbd>+<kbd>V</kbd> | what you copied; <kbd>Ctrl</kbd>+<kbd>Enter</kbd> copies it without pasting, <kbd>Ctrl</kbd>+<kbd>P</kbd> keeps it, <kbd>Ctrl</kbd>+<kbd>Tab</kbd> shows only pictures, texts or files |
| <kbd>Alt</kbd>+<kbd>Tab</kbd> | windows |
| middle click on an app | new window by default. Turn on *Settings → Bar → Apps → Middle-click to close an app* to close all its windows instead |
| drag a window's preview | move the window there, also to another screen; <kbd>Esc</kbd> puts it back |
| right click | menu; <kbd>Shift</kbd>+right click on a notification-area icon to pin it, unpin it or end its program |

Each of these can be handed back to Windows in the settings.

Turn on *Settings → Bar → Floating panels* to open Start, search, quick settings and other panels above the bar without moving its icons.
If the bar is at the top, panels open below it. Turn the switch off to let the islands expand again.

To show the bar on the main monitor alone, turn off *Settings → Bar → On every screen*. With a bar on every screen, *Open apps* below it chooses
whether each shows all open apps or only those with a window on that screen.

Turn on *Settings → Bar → Islands → Show desktop* for a button in the corner that works like <kbd>Win</kbd>+<kbd>D</kbd>.
Click it to show the desktop and click again to bring your windows back. Drag it along the bar to move it.

To keep a notification-area icon on the bar, open the background apps panel and choose *Pin icons*.
You can also use *Settings → Bar → Tray icons*. Pinned icons appear together while their apps are running.
Drag the group to move it. When space runs out, select the count to see the rest in the background apps panel.

## Your taskbar always comes back

Replacing a part of the system is only acceptable if it can never leave you without one.

- What the taskbar was like is written down **before** it is hidden.
- A second, tiny process waits for the first. When Velour quits, crashes or is killed, even together with its process tree, that one
  puts the taskbar back. After a crash it also starts Velour again, unless it had been running for less than a minute.
- No system file is touched, nothing is injected into other programs, no administrator rights are needed.
- If all else fails: `velour --restore`.

## Getting it

Download `velour.exe` from the [latest release](https://github.com/IcekingJason/Velour/releases/latest). It is one file:

```
velour.exe --try        beside the Windows taskbar, no keys taken
velour.exe              the real thing
velour.exe --install    copies it to your programs, with a shortcut
```

The file is not signed, so Windows may warn about it the first time. To build it yourself, get [Rust](https://rustup.rs) and the
Visual Studio C++ build tools, and run `cargo build --release`; the program is then in `target\release`.

`--quit` ends it, and `--uninstall` (or *Installed apps* in Windows) removes it, with everything it added elsewhere. Settings, to-dos and the rest live in
`%LOCALAPPDATA%\Velour`; `config.toml` can be edited by hand. They are only deleted if you say so.

Needs Windows 11 on x64. So far it has run on one build of Windows, 26300.

**Updates** come from inside. When there is a new version, the pill says so; a click shows what is new, and *Update now* brings
it. Velour is back within a second or two, with the timer still running. If the new version does not start, the old one takes its place
again. Nothing is installed without that click, and *Settings → About* has a switch to stop looking.

## What it costs

Release build, Ryzen 7 9800X3D, Radeon RX 7900 XTX, Windows 11 build 26300, December 2026:

| | |
|---|---|
| Program file | 5.0 MB, nothing beside it |
| From starting it to seeing the bar | 120–150 ms |
| Private memory, one 1080p screen | 25 MB; 36 MB after Start has shown its apps |
| Private memory, three screens | 37 MB |
| Processor while nothing is touched | 0.4–0.9 % of one core (of sixteen), with the memory, processor and disk islands on |
| The guard process | under 1 MB |

The interface sleeps between events, and the compositor moves things at the refresh rate of each screen without it. Processor
time at rest comes from reading the load for the islands every two seconds, and from the sound wave while music plays.

## Privacy

There is no telemetry and no account. One thing is on from the start, and can be switched off under *Settings → About*: a few times a
day Velour asks GitHub whether there is a new version. GitHub sees what it sees of every visitor, an address and the name of the program. Everything
else talks to the network only once you switch it on:

| | |
|---|---|
| New versions | nothing about you or your computer, to [GitHub](https://github.com/IcekingJason/Velour/releases) |
| Weather | what you type to find your town, then its coordinates, to [Open-Meteo](https://open-meteo.com) |
| GitHub activity | your public contributions page, once you enter a user name |
| Calendars | the `.ics` addresses you add |
| AI plan limits | the `https://` addresses you add, if any |

Login codes are found by looking at notifications on your computer, stay there, and are never written to the disk unless you
pin one. The clipboard list, pictures included, is a folder on your computer and nothing else. It can be switched off, and
leaves out what password managers mark as private. AI plan limits come from files T3 Code, the Claude app and Codex keep on
your computer and from the status line of Claude Code, which you can connect and disconnect in the settings; Velour never
signs in anywhere for them. The pictures of people in notifications come from the list of notifications Windows keeps, which
is only read while the home panel, the pill or login codes need it.

## Limits from anywhere

*Settings → AI limits → Something else* takes the path of a JSON file or an `https://` address. Whatever can write this
can put a limit on the bar:

```json
{
  "name": "Budget",
  "windows": [{ "label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200 }]
}
```

`used` is a percentage unless there is an `of`. `resets_at` is a date or Unix seconds, `minutes` is how long the limit runs; both
may be left out. For several accounts, give a list of these, or `{"accounts": [...]}`. The file is read again every few minutes.

## Known limits

- Virtual desktops and Win+Tab stay with Windows.
- Night light and casting have no public interface, so those tiles open the page Windows has for them.
- While a program that runs as administrator is in front, Windows keeps its keys from normal programs, so the Windows key and
  Alt+Tab behave as usual there.
- Some parts have only been tested with made-up data, because the computer they were written on does not have the hardware:
  battery, laptop brightness, joining a Wi-Fi network.
- Not tried at all: games in exclusive full screen, ARM64.

## The code

| | |
|---|---|
| [`crates/motion`](crates/motion) | springs that can be interrupted at any moment |
| [`crates/shapes`](crates/shapes) | colours, palettes from a wallpaper, rectangles |
| [`crates/compose`](crates/compose) | glass, shadows, text and springs on the Windows compositor |
| [`crates/core`](crates/core) | everything decided without asking Windows; fully unit-tested |
| [`crates/platform`](crates/platform) | windows, sound, media, notifications, network, taskbar |
| [`crates/shell`](crates/shell) | the program |

[docs/DESIGN.md](docs/DESIGN.md) explains how it works and why. [CONTRIBUTING.md](CONTRIBUTING.md) says how to change it.
The film and the banner above are code too: see [`film`](film).

## Licence

The program is free software under the [GNU GPL, version 3](LICENSE). `motion`, `shapes` and `compose` can be used in anything, under
MIT or Apache 2.0. Weather data by [Open-Meteo](https://open-meteo.com), CC BY 4.0.

Velour is an independent project, not affiliated with or endorsed by Microsoft. Windows is a trademark of Microsoft.
