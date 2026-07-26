# DBD Community Banlist

Desktop app (Tauri 2 + Svelte 5) to keep a **personal banlist** of Dead by Daylight players: while the game is open, the app reads the lobby **via screen OCR** and **alerts** you if anyone on your banlist is present. Every lobby read is kept in a **history**, so you can ban in the post-game whoever deserved it during the match.

![DBD Community Banlist](docs/marketing.gif)

## Stack

- **Backend:** Tauri 2 (Rust) — window capture, native Windows OCR, Steam Web API, lobby watcher, JSON persistence
- **Frontend:** Svelte 5 (runes) + Vite + TypeScript — no Virtual DOM
- **UI:** Tailwind CSS 4, bits-ui (Dialog/Switch), lucide-svelte (icons), native Svelte transitions

## Getting started

Prerequisites: Windows 10/11, Node 22.13+, pnpm, Rust stable, WebView2.

```bash
pnpm install
pnpm tauri dev
```

Production build:

```bash
pnpm tauri build
```

## How lobby detection works (OCR)

With DBD open, at each check interval the app:

1. Locates the DBD window (by process PID) and captures the client area.
2. Runs the **native Windows OCR** (`Windows.Media.Ocr` — the same engine as PowerToys Text Extractor, nothing to install).
3. Builds player blocks: the **character** line + the **nickname** line right below it.
4. **Anonymous mode:** if the nickname is exactly the character name, the player is **completely ignored** (fixed rule).
5. **Your own user:** automatically detected via the local Steam `loginusers.vdf` (`MostRecent` account) and excluded from the lobby — no configuration needed.
6. **Globe icon:** detects the globe icon next to the character name via *template matching* (binary NCC with per-region Otsu threshold + 10–40px size sweep, `assets/globe-template.png`). With globe = another platform (Epic/Xbox/console); without globe = Steam.
7. Compares against the banlist and emits `lobby-update` to the frontend.

### Match levels

| Match | When | Alert |
|---|---|---|
| **Exact** | same SteamID, **or** identical (normalized) name on the same platform | red banner, toast, sound, flashing window |
| **Possible** | similar name (≥ 85%, normalized Levenshtein) on the same platform | yellow banner + informational toast |

Name normalization folds upper/lowercase, accents, and **typical OCR visual confusions** (`B/3/8`, `I/1/L`, `O/0`, `S/5`, `Z/2`, `G/6`) on both sides of the comparison.

### Limitations (important)

- **SteamID via OCR is optional and comes in two ways:** (1) **anonymous vanity guess** — tries `/id/<nick>/?xml=1` and confirms via the profile name (resolves players whose vanity == nick, with no cookie or key); (2) **cookie fallback** `steamLoginSecure` — steamcommunity user search, only accepts a name **identical** to the lobby one. 1h cache, budget of 2 calls per tick.
- The steamcommunity user search **requires login** — that's why the cookie is needed (searching by name without a session hasn't worked since Steam restricted it). **Profile resolution** (SteamID/URL/vanity → name/avatar), on the other hand, works without login via `?xml=1`, so manually adding to the banlist **doesn't require an API key** (the key only adds automatic nick updates).
- Name matching can produce **false positives** (identical/similar nicks on different people) — that's why the "possible" level exists.
- The scan only works with the DBD window **visible** (not minimized) and only recognizes the **lobby screen** (in match/menu the result is empty).
- New characters: the list used for anonymous mode lives in `src-tauri/src/roster.rs` (synced with [deadbydaylight.wiki.gg](https://deadbydaylight.wiki.gg/wiki/Survivors) — `scripts/extract-wiki-names.mjs` extracts the names from the MediaWiki API) and can be extended without a rebuild by creating `characters.json` (`["Character Name", ...]`) in `%APPDATA%/com.dbdbanlist.app/`.
- **Legendary skins** (which change the displayed name, e.g. `HINAKO SHIMIZU` = Cheryl Mason skin): the ~56 names ship embedded in the roster and are **automatically updated at runtime** via the dbd.tricky.lol API (`customizations?type=outfit`, `legendary.json` cache with a 24h TTL — new skins are picked up without a rebuild).

### dbd.tricky.lol stats

Players with a known SteamID get a stats line on their card — bloodpoints, survivor/killer rank and hours played — via the public [dbd.tricky.lol](https://dbd.tricky.lol) API (no auth; 1h cache; max 2 lookups per tick; players outside their index simply show no stats).

### Lobby history (post-game banning)

The decision to ban usually comes from behavior **during the match** — but by then the lobby screen no longer exists. That's why every lobby session read by OCR becomes a record in the history (`history.json`):

- **Session** = continuous period with players in the lobby; an empty lobby for more than 2 min (match happened, DBD closed) closes the session and the next lobby opens a new one.
- Each record stores the **superset** of players seen (including those who dodged), with SteamID/avatar when resolved by the same mechanisms as the lobby.
- The **History** screen lists recent sessions and lets you **ban right from there** (same dialog as the lobby); players already on the banlist show up marked, including bans made after the match.
- Retention: 200 sessions or 30 days, whichever comes first. Only the OCR provider feeds the history (mock is a demo).

## Configuration

On the app's **Settings** screen:

- **Steam API key** — for updated nicks/avatars of the Steam entries on the banlist and manual addition. Generate one at <https://steamcommunity.com/dev/apikey>.
- **steamLoginSecure cookie** (optional) — enables searching Steam players by name (resolves the SteamID of lobby players). How to get it: logged-in steamcommunity.com → F12 → Application → Cookies → copy the value of `steamLoginSecure`. **Stored only locally** (`settings.json`) and sent only to steamcommunity.com. If the cookie expires/you log out, the search silently stops working — just update the value.
- **OCR (screen reading)** — main lobby provider (default: on).
- **Mock mode** — simulates a rotating lobby when OCR is off (demo/testing).
- **Check interval** — default 5s (OCR takes ~0.3s per scan).
- **Alert sound**.

Data in `%APPDATA%/com.dbdbanlist.app/` (`settings.json`, `banlist.json`, `history.json`, optional `characters.json`).

## Usage

1. Join a DBD lobby — the **Lobby** screen shows the detected players (nick + platform).
2. **Add to banlist** directly from the player card (works for globe and Steam players), or manually via the **Banlist** (Steam, via SteamID/URL/vanity with an API key).
3. Banned player joined the lobby → red alert; similar name → yellow "possible" alert.
4. Match over and someone deserved the ban? Open the **History**, find the session and ban from there — no need to memorize the nick.

## Structure

```
src/                    # Svelte frontend
  lib/api.ts            # Tauri invoke/listen wrappers
  lib/state.svelte.ts   # global state (runes)
  lib/components/       # Sidebar, Toasts, PlayerCard, AddBanDialog
  lib/pages/            # LobbyPage, HistoryPage, BanlistPage, SettingsPage
src-tauri/src/
  lib.rs                # Tauri commands + lobby watcher
  process.rs            # DBD process PID (sysinfo)
  capture.rs            # DBD window + screen capture (Win32 + screenshots)
  ocr.rs                # Windows.Media.Ocr wrapper
  lobby/ocr_provider.rs # pipeline: OCR -> blocks -> anonymous -> globe
  lobby/mock.rs         # simulated provider
  matching.rs           # normalization + name similarity
  roster.rs             # characters (anonymous mode)
  steam.rs              # Steam Web API (GetPlayerSummaries, ResolveVanityURL)
  banlist.rs            # banlist CRUD + persistence
  history.rs            # lobby session history (post-game banning)
  tricky.rs             # dbd.tricky.lol stats by SteamID
src-tauri/assets/globe-template.png   # globe template (NCC)
scripts/extract-globe.ps1             # re-extracts the template from a screenshot
scripts/gen-icon.mjs                  # generates app-icon.png
video/                                # marketing video (Remotion 4)
  src/Marketing.tsx                   # composition (10s, 1080p30)
  public/app-icon.png                 # copy of the app icon
docs/marketing.gif                    # rendered GIF used in this README
```

## Tests

```bash
cd src-tauri
cargo test   # 57 tests: Steam parsing, matching, roster, banlist,
             # history, mock and lobby chat parsing
pnpm build   # frontend build
```

## Marketing video

The GIF at the top is generated with [Remotion](https://remotion.dev) from `video/`. To regenerate:

```bash
cd video
pnpm install
npx remotion render src/index.ts Marketing out/marketing.mp4
ffmpeg -i out/marketing.mp4 -vf "fps=30,scale=1920:1080:flags=lanczos,split[s0][s1];[s0]palettegen=max_colors=128[p];[s1][p]paletteuse=dither=bayer:bayer_scale=4" ../docs/marketing.gif
```
