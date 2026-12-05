# Changelog

## [Unreleased]

### Added

- Links to the website now show a share card on social sites and in chat apps.

### Fixed

- The website's own address, and each folder's, showed the 404 page. The builder now writes the
  rewrites that serve `index.html` there.
- The website's home page appears much sooner, because its recording is now a video a third of the size, behind a
  still.
- The top of the website's home page no longer says its name twice, the menu marks the current page with
  a rule and stays on one row on a phone, and the recording no longer flashes play controls before it starts.
- On the website, the host's name under the closing line was too faint to read, and code blocks that scroll
  sideways could not be reached from the keyboard.

### Changed

- **The website is redesigned**: titles hand-lettered in Mountains of Christmas, with Fraunces, Inter
  and JetBrains Mono in place of the old typefaces, a
  two-column opening with the recording beside the title, install instructions as tabs, and calmer
  cards, tables and lessons.
- **Every portrait is redrawn** in the style of Terminal of Terror's: bold pictures stamped out of the
  letter `x`, in place of the thin line drawings.
- Five of those portraits are drawn again to read more clearly: the Wild Hunt, the Yule Lads, Lussi, the
  Ghost of Christmas Past and the Ghost of Christmas Yet to Come.

### For contributors

- A workflow that builds the website and deploys it to Cloudflare, at terminaloftinsel.com, on every
  push to `main`.
- Every pull request gets a preview of the website on Cloudflare, with its address in a comment.
- slopstopper now checks the website too (the `ui` profile): accessibility, SEO, broken links, smoke and
  navigation tests, Core Web Vitals, a security scan and the privacy page.
- The website is dressed for Christmas: fairy lights, heavier snow, a gold-foil title, the recording
  in a television set, gift-wrapped cards, advent doors in red and green and a snowy treeline.

## [0.2.0] - 2026-11-20

The Midwinter Special goes interactive: an explorer, three games, a stocking to fill, community packs
and eight new guests.

### Added

- **The Midwinter Special.** `creature` with no name opens an interactive explorer: Channel 25 tunes in
  through static and snow, then a gallery of every creature and a page each, with numbered sections
  (`tab` or `1`-`7`), `h`/`l` and the arrows to move between creatures, `j`/`k` to scroll, `r` to reveal
  the Myth or Fact? verdicts, `/` to search names and lore, `g` or `esc` for the gallery, `?` for help and
  `q` to quit.
- `creature --all` opens on the gallery, `--no-intro` skips the opening and `creature <name> --explore`
  opens the explorer on one creature.
- An original ASCII portrait for every creature (`packs/<pack>/<id>.txt`), shown beside the text on wide
  screens and included in `--json` as `ascii`.
- The spirits of *A Christmas Carol* are drawn as engravings: sepia ink and drifting snow.
- `creature --json` with no name prints every creature.
- A `no-terminal` error code when a screen that needs a terminal is run from a script, a pipe or CI, with
  a hint to use `--json`.
- **The Christmas Cracker Quiz.** `quiz [creature]` asks multiple-choice questions built from the creature
  data (`-n` sets how many), explains every answer and ends with a rank from Stocking Filler to Star of
  the Tree.
- **Guess the Guest.** `guess` hides a portrait behind a frosted window, where `space` clears more frost and
  brings clues, at the cost of points (`-n` sets the rounds).
- **The Snowball Showdown.** `mash [creature] [creature]` stages three rounds between two creatures,
  decided by their stats and a die. `--fast` skips the pauses.
- All three games take `--json`, and `TERMINAL_OF_TINSEL_SEED` now fixes every random choice. A seed that
  isn't a whole number is ignored with a warning.
- **The Stocking.** Three correct answers about a creature, in the quiz or Guess the Guest, put it in
  your stocking. `stocking` shows what you've caught, 17 badges and your records, and `stocking reset`
  (`-y` to skip the question) starts again. The games and the explorer record what was seen and won.
- Progress is saved as `stocking.json` in your config directory, or in `TERMINAL_OF_TINSEL_HOME` if set.
  A broken save file gets a warning and the game carries on.
- A `store` error code when saved progress can't be read or written.
- **Tonight's double bill.** `tonight` prints a cinema ticket for the night's two features, the same all
  day and different tomorrow. `--shuffle` deals another and `--date` looks ahead. In advent, the guest
  behind the night's door tops the bill.
- `countdown` shows tonight's moon and the next special night: the nearer of the next feast of the
  season and the next film anniversary. `countdown --json` gains `moon` and `nextSpecialNight`.
- New notes: the winter solstice, Christmas Day, a full moon (the Cold Moon in December), film
  anniversaries, and the sleeps until Christmas when there are 60 or fewer.
- Films can carry `releaseDate`, `studio`, `makeup` and `silent`. *Scrooge* (1951) has its release date.
- **Packs.** `packs` lists every pack, built-in and community. `packs new <id>` makes a community pack in
  your config directory with an example creature and portrait to edit.
- **Community packs** load automatically from the `packs` folder of your config directory and join every
  command. Only `name`, `description` and `facts` are required. Broken files, incomplete creatures and
  ids already taken are skipped with a warning.
- **Tab completion of creature names and pack ids**, community packs included. `completions <shell>` now
  prints a short script that asks the program what to offer (`completion` works too).
- **Man pages**, one per command, and the completion scripts ship in the release archives under `man/`
  and `completions/`.
- **Eight new creatures**, each with a portrait, taking the roster to 22: the Ghosts of Christmas Past
  and Present, Knecht Ruprecht, Čert, La Befana, the Wild Hunt, the Yule Goat and Lussi. The Dickens
  quotes were checked against the text of the 1843 book.
- The advent calendar has ten new doors, so that only the Yule Cat and the Yule Lads appear twice.
  Lussi has the 13th, her own night, and the Wild Hunt the 21st, the longest.
- Auntie Aerial has sign-off lines, and a special greeting on Christmas Eve and Christmas Day.
- **Auntie Aerial's Night School**, in `course/`: 24 lessons that teach Rust by building Terminal of
  Tinsel from an empty folder, one for each night of advent. The website renders them.

### For contributors

- CONTRIBUTING.md, with every creature field, community packs, the demo tapes and the release steps.
- slopstopper's hygiene and security checks, with its pre-push hook and `task ss:*` tasks.
- git-cliff for the changelog, dependabot for Cargo, npm and GitHub Actions, `.editorconfig` and
  `.gitattributes`.
- Tapes and a render script for the README demos, in `docs/demos/`.
- A website generator in `site/`: a home page, the roster, a page per creature and the advent calendar,
  built from the same pack data as the program. It isn't deployed yet.
- The program's modules are now a library (`src/lib.rs`) as well as a binary, so the website can use them.
- The README's demo GIFs and screenshots are recorded, in `docs/assets/`, and the website's home page
  shows the first of them.
- The demos are recorded with a small recorder of our own (`docs/demos/record.cjs` and
  `pty_record.py`) in place of VHS, so that emoji are drawn two cells wide.

### Changed

- `--pack` accepts any pack that's loaded, and an unknown one gets a "did you mean" and the list to
  choose from.
- "Did you mean" now offers up to three names, nearest first, and matches ids as well as names.
- `--no-color` and `NO_COLOR` apply inside the explorer too: the terminal's own colours, no emoji and
  ASCII borders.

## [0.1.0] - not published

The first broadcast of Channel 25's Midwinter Special.

### Added

- 14 creatures of Christmas folklore in four packs: St Nicholas's Companions, Nordic Yule, Midwinter Europe
  and A Christmas Carol.
- `list`, `creature` (with `--reveal`), `random` (with `--daily` and `--date`), `countdown`, `advent` and
  `completions`.
- A 24-door advent calendar, the Twelve Days of Christmas, the Yule Lads' comings and goings, and notes for
  the season's special nights.
- `--json` on every command with stable error codes, `--pack` filtering, and plain output for pipes and
  `NO_COLOR`.
- Release builds for macOS, Linux and Windows with cargo-dist, plus shell, PowerShell and Homebrew
  installers.
