# What this fork costs

Smooth is small on purpose; a fork that adds features must stay inside the same budget. These are the limits, how they
are measured, and what the fork measured on the development machine on 2026-12-27.

## Budgets

| What | Budget | Fork, measured | Upstream v0.6.0, same machine |
| --- | --- | --- | --- |
| Program file, release build | **≤ 4.5 MiB** | **4.27 MiB** (4,482,560 bytes) | 3.95 MiB (4,145,664 bytes) |
| Private memory, idle, one screen, fresh settings | **≤ 36 MiB** | **29.7–32.8 MiB** (median per run) | 29.5–31.9 MiB |
| Processor, idle | **≤ 3.5 %** of one core | **1.7–2.8 %** | 2.0–2.5 % |
| Guard process | under 1 MiB | unchanged from upstream | under 1 MiB |

`scripts/measure.ps1` checks the first three and exits with code 1 when one is over. The budget lives at the top of
that script and in this table; change both together, on purpose.

## How it is measured

`powershell -ExecutionPolicy Bypass -File scripts\measure.ps1` (release build, `--try`, fresh data folder in `%TEMP%`,
one 1600×1067 screen at 100 % scaling):

1. starts the program and waits **28 s** — startup and the first background refresh (app list, icons) are over by then;
2. reads the process once a second for **12 s**: memory is the median over the window (a wallpaper change or an icon
   being loaded only moves the peak); processor time is the average CPU second of the window with the **busiest second
   left out**, so a single notification, tray icon or wallpaper change cannot decide the verdict.

`-DataDir C:\some\Smooth` runs the same with a copy of somebody's real settings and data folder. `-Mode ""` measures
the real thing with the taskbar hidden. `-Exe target\fast\smooth.exe` measures another build.

### Why the settle time matters

On this machine the desktop wallpaper is a slideshow (every 30 min, `HKCU\Control Panel\Personalization\Desktop
Slideshow`). When it changes, Smooth decodes and blurs the new picture: for two to four seconds private memory rises by
40–60 MiB and the processor is busy, then both fall back. The same rise was measured with the upstream v0.6.0 binary
(median 65.6 MiB in one window), so it belongs to Smooth, not to this fork. A window that starts 10–25 s after launch
sometimes catches it; a window after 28 s does not. Tray icons, a weather answer or a notification can also wake the
program for a moment; the median and the 12 s total keep one such second from deciding the result.

## Where the size went

No dependency was added: `Cargo.toml`, `Cargo.lock` and the crate manifests of `core`, `platform` and `shell` are
byte-for-byte the upstream ones. The release binary grew by **329 KiB (+8.1 %)** against the upstream v0.6.0 release:
249 KiB for the first batch, 5 KiB for the Search panel and its island, 71 KiB for the polished panel and the kept
things it searches, 14 KiB for the compact single-column layout and trigger page, −17 KiB after dropping the built-in
quote module and adding the `=` calculator, and 7 KiB for walking the drawer with the arrows and the sign-only tiles:

| Piece | Roughly |
| --- | --- |
| Sites shelf, unit tables, plug-in model, page/Bing parsers (`core`) | tables and small pure functions |
| Everything (DLL + `es.exe`), PowerShell runner, uAPI client, HTTP with headers (`platform`) | ~15 KiB |
| Tiles grid, Search panel (look, kept things, controls, trigger page, expanding row, pill focus) and its island, plugin panel, PowerShell panel, plumbing (`shell`) | ~140 KiB |
| 74 new interface texts in 15 language catalogues (embedded in the binary) | ~195 KiB |
| Compiler/linker layout changes | the rest |

The 15 other languages carry the English words as placeholders for the new texts; translating them costs nothing on
disk (the same lines, different bytes). `target\fast\smooth.exe` (5.97 MiB) is for development only and is not shipped.

## What is not spent at idle

Nothing in the fork runs while nobody types:

- Everything is asked only from the file-search job, which is scheduled 260 ms after a change in the search field;
- Bing suggestions, page previews, PowerShell and plug-in fetches start only from the search field or a module panel;
- the tiles grid reuses the existing Start panel and the same paint pass; the added state (tiles, one optional panel
  struct, the suggestion cache) is a few kilobytes.

That is why the fork and the upstream binary measure the same at rest. Peak numbers when panels open (Start with the
app list, a module panel, a long PowerShell output) are higher; the upstream README's "36 MB after Start has shown its
apps" applies here as well.

## When to run it

Before every release tag and after any change that touches startup, icons, the compositor, timers or `State`:

```
cargo build --release -p smooth-shell
powershell -ExecutionPolicy Bypass -File scripts\measure.ps1
```

A run takes about 45 seconds (28 s settle + 12 s window + quit). Every fork change so far holds every budget: see the
table at the top (last measured: 4.27 MiB on disk, 31.6 MiB private at rest, 1.85 % of one core with the busiest
second left out; the run before read 28.9 MiB and 1.14 %, and the upstream v0.6.0 binary in the same period read
29.6–30.6 MiB and 2.0–3.3 %).
