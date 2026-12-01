# From Terror to Tinsel: Go to Rust

Terminal of Terror is a Go CLI. Terminal of Tinsel is the same idea, rebuilt in Rust. This is the map
between the two, and what changed on the way.

## The stack

| Job | Terror (Go) | Tinsel (Rust) |
|-----|-------------|---------------|
| Commands and flags | Cobra + pflag | clap 4, derive API (`src/cli.rs`) |
| Shell completions | Cobra's built-in generator | clap_complete |
| Embedded data | `//go:embed packs` | `include_dir!` (`src/creatures.rs`) |
| JSON | `encoding/json` with struct tags | serde + serde_json with `#[serde(...)]` |
| Colours and boxes | Lip Gloss + termenv | owo-colors, plus a small box drawer (`src/render.rs`) |
| Wrapping | Lip Gloss widths | textwrap + unicode-width |
| Dates | `time` | jiff (`src/calendar.rs`) |
| Randomness | `math/rand` | a 20-line SplitMix64 (`src/rng.rs`), so the Fact of the Night never changes between releases |
| Errors | `codedError` + `errors.As` | a `TinselError` with a `Code` enum, returned as `Result<T, TinselError>` |
| Tests | `go test` | `cargo test`: unit tests in each module, end-to-end in `tests/cli.rs` with assert_cmd |
| Releases | GoReleaser + Homebrew cask | cargo-dist + Homebrew formula |
| Interactive UI | Bubble Tea + Lip Gloss | ratatui with its crossterm backend (`src/explorer/`) |
| Terminal check | `charmbracelet/x/term` | `std::io::IsTerminal`, in the standard library since Rust 1.70 |

## The same ideas

- Both read `packs/<pack>/pack.json` for the order and one JSON file per creature, and both bake the
  data into the binary.
- Both take `--json` on every command and put coded errors on stderr, with the same codes and shape:
  `{"error":{"code":"unknown-creature","message":"...","hint":"..."}}`.
- `NO_COLOR`, `--no-color` or a pipe gives plain output, with no colour, no emoji and ASCII borders.
- The daily seed is the date, `YYYYMMDD` as a number, so the Fact of the Night is the same for everyone
  all day.
- The data tests require 5+ facts, 3+ myths, stats from 1 to 10, valid colours and an emoji that's two
  columns wide for every creature, and every advent door must point at a real creature.

## What felt different

- clap's derive API makes one annotated struct the command tree. It gives parsing, validation,
  `--help`, possible values for `--pack` and completions, which in Cobra are separate registrations.
- The compiler tracks errors as values. `?` threads `TinselError` through every command and `main`
  decides once how to print it, where Cobra's `RunE` returns an untyped `error`.
- The JSON output structs borrow from the vault (`&'a str`) instead of copying, which is free at
  runtime but adds lifetimes to the types.
- Compile times are longer and the binary is about the same. A clean release build takes about 30
  seconds, and the stripped binary is about 1.7 MB.
- Dependencies need a closer look. textwrap's default features pull in the ICU line-breaking data, so
  Tinsel turns them off. That kept the dependency tree to about 40 crates until the explorer arrived
  (see below).

## Phase 1: the explorer (Bubble Tea to ratatui)

Terror's explorer is a Bubble Tea program. Tinsel's is the same screens and the same keys on ratatui.
The two libraries disagree about almost everything, which makes this the most interesting port so far.

- Bubble Tea owns the loop. It is the Elm architecture: you hand it a model with `Init`, `Update` and
  `View`, and it runs the loop, calls you with messages and draws the string you return. ratatui only
  draws, so the loop in `src/explorer/mod.rs` is Tinsel's own: draw, wait for a key or a tick, update,
  go round again. It's 30 lines.
- Terror asks for animation frames with `tea.Tick`, which sends a `tickMsg` later, and has to remember
  whether a tick is already in flight. Tinsel's tick is a timeout on the loop's wait for a key. If the
  screen is animated (`Model::tick_every` returns `Some`), the timeout is the time to the next frame.
  If it's still, the loop blocks on the keyboard and uses no CPU.
- Bubble Tea's `Update` takes the model by value and returns a new one, so Terror's methods are a mix
  of value receivers and pointer receivers that have to be kept straight. In Rust
  `on_key(&mut self, ...)` changes the model in place, and the borrow checker guarantees nothing is
  drawing from it at the same time.
- Lip Gloss builds a screen as one big string: style a piece, measure it, join pieces side by side.
  ratatui draws styled cells into a buffer through widgets and layout rectangles. Tinsel builds each
  page as a `Vec<Line>` of styled spans with plain functions (`view.rs`), with small helpers for a box
  and for two columns side by side, and only the last step lays those lines on the frame. That keeps a
  page a pure function of the model, as it is in Go.
- Lip Gloss has a process-wide colour profile that Terror flips for plain mode. ratatui has no
  globals, so the model carries `colour: bool` and every style goes through one function. `NO_COLOR`
  therefore works inside Tinsel's explorer too, which it doesn't in Terror's.
- Bubble Tea hands over keys as strings (`"shift+tab"`, `"pgdown"`), so a typo in a `case` compiles
  and never matches. crossterm's `KeyCode` is an enum, so `KeyCode::BackTab` either exists or the build
  fails, and `KeyCode::Char('1'..='9')` is a pattern.
- To test a screen, Terror calls `View()` and searches the string. Tinsel draws into ratatui's
  `TestBackend`, an in-memory terminal, and reads the cells back, so the tests see what a real
  terminal would, including what got clipped at the edge. `tests.rs` draws every page of every creature
  at six sizes, down to one cell by one.
- Both libraries switch to the alternate screen and raw mode. `ratatui::try_init` also installs a
  panic hook that restores the terminal first, so a bug in the explorer prints its message on a working
  terminal instead of a garbled one.
- Terror keeps the intro's static in the model and regenerates it on each tick. Tinsel's snow is a
  pure function of `(seed, column, row, frame)`, so there is no flake state to keep, it survives a
  resize, and a seeded run draws the same snow every time.
- `//go:embed packs` picks up `<id>.txt` portraits for free, and so does `include_dir!`. Both
  normalise `\r\n`, because a checkout on Windows can add carriage returns.
- ratatui 0.30 needs Rust 1.88, which is Tinsel's minimum. With default features off and only the
  crossterm backend, it took the tree from about 40 crates to about 85 and the stripped release binary
  from about 1.7 MB to 2.1 MB.

## Phase 2: the games

The quiz, Guess the Guest and the Snowball Showdown are ports of Terror's Midnight Quiz, Guess the
Monster and Monster Mash, with the same rules and numbers and Christmas words.

- Tinsel has a trait where Terror has an interface. Terror's three Bubble Tea programs each implement
  `tea.Model`. Tinsel's explorer, quiz and guess each implement `App` (`src/tui.rs`), and one
  `tui::run(&mut impl App)` drives them all. Because of `impl App`, the loop is compiled once per
  screen with the calls resolved, where Go dispatches through the interface at run time.
- Terror's `Question.Kind` is a string, `"fact"`, `"myth"` and so on, and the "no kind over a third"
  rule counts them in a `map[string]int`. In Tinsel `Kind` is an enum that serde writes as the same
  lowercase strings, and the count is an array indexed by the variant, so a misspelt kind can't exist.
- Terror marks an unanswered round with `Chosen: -1`. Tinsel's `chosen: Option<usize>` makes the
  compiler ask, everywhere, what happens before the guess.
- Go has `rand.Shuffle` and `rand.Perm`. Tinsel keeps its own SplitMix64 so that seeded games never
  change between releases, which meant writing an eight-line Fisher-Yates shuffle. The rand crate
  would have done it, at the cost of a sequence that can change with its version.
- Terror hides a monster's name in a quiz clue with `regexp`, which is in Go's standard library.
  Rust's regex is a crate, and a big one, so Tinsel's `mask` walks the characters instead. It is 50
  lines and folds accents too, so "Grýla" is hidden however the fact spells it.
- A guess round holds `&Creature`, borrowed from the vault for the length of the game, where Go
  copies the whole `Monster` struct into each round. The price is the lifetime (`Round<'a>`), which
  spreads to everything that holds a round.
- The showdown's dramatic pauses are `time.Sleep` in Go and `std::thread::sleep` in Rust, skipped in
  both when stdout isn't a terminal.
- Terror's fight lines are in the present tense ("hurls"), which reads wrongly for a plural name.
  Tinsel has the Yule Lads, so its lines are in the past tense, and the loser's parting mutter is
  quoted instead of woven into the sentence.

## Phase 3: the Stocking

Terror's crypt (`internal/crypt`, `internal/store`) becomes Tinsel's stocking (`src/stocking.rs`,
`src/store.rs`), with the same save file fields, the same capture rule and 17 badges.

- Go's standard library finds the config directory with `os.UserConfigDir`. Rust's has nothing like
  it, so Tinsel uses the `directories` crate (three small crates in the tree on Linux). The two agree
  on Linux (`~/.config`) and macOS (`~/Library/Application Support`), but on Windows `directories`
  adds a `config` folder under `%APPDATA%\terminal-of-tinsel`.
- Go's `encoding/json` leaves a missing field at its zero value, and Terror then fills in nil maps by
  hand in `init()`. serde refuses a missing field unless told otherwise, so `Progress` carries
  `#[serde(default)]`, and a `BTreeMap` has no nil to guard against.
- Go randomises map iteration, so Terror sorts before printing anywhere the order shows. A `BTreeMap`
  is always in key order, so the save file comes out the same every time.
- Terror stores `time.Time`, which marshals itself as RFC 3339. jiff can do the same behind its
  `serde` feature, but Tinsel stores the local date and time as a plain string and keeps the feature
  off.
- Both save atomically, by writing a temporary file beside the real one and renaming it over the top.
  Go has `os.CreateTemp` for the name. Rust's standard library has no equivalent, so the name is made
  from the process id.
- Terror collects unlocks in an `awarder` struct with methods. In Rust the same shape runs into the
  borrow checker (the awarder holds the progress mutably while the rules want to read it), so one
  function, `apply`, works out what is true first and awards afterwards, with a closure that takes the
  progress as an argument instead of capturing it.
- `BADGES` is a `[Badge; 17]`, so adding a badge without changing the 17 doesn't compile. Go's slice
  literal would grow.
- Terror's store reads `TERMINAL_OF_TERROR_HOME` deep inside `store.Dir()`, and its tests set the
  variable. Rust runs unit tests in parallel threads of one process, where setting an environment
  variable is a data race (and `unsafe` since the 2024 edition), so `load`, `save` and `reset` take
  the directory as an argument and only `store::dir()` reads the environment. The end-to-end tests set
  the variable per child process, which is safe.

## Phase 4: the rituals

`tonight`, the moon and the anniversaries are ports of Terror's `internal/calendar` and its ticket.

- Go has one type for a date and a moment, `time.Time`. Terror turns `--date 2026-10-31` into 9pm
  local time on that day so the moon sum has a moment to work with, then strips the time again with a
  `dateOnly` helper wherever it compares days. jiff separates the two. Tinsel's calendar works in
  `civil::Date`, which has no time zone and no time of day, so "is it Christmas?" can't be thrown by
  an hour's difference, and the moon sum adds the evening in by hand.
- Date arithmetic returns a `Result` in jiff. `today.until(christmas)` and `Date::new(year, 2, 30)`
  can fail, and the code has to say what happens then. Go's `time.Date` quietly normalises 30 February
  into March.
- Go formats a date by example (`"Monday 2 January 2006"`) and jiff uses strftime
  (`"%A %-d %B %Y"`). The Go way is easier to read and easier to get subtly wrong.
- Terror's `NextAnniversary` returns three values, the last a `bool`. Tinsel's `next_special_night`
  returns `Option<SpecialNight>`, and the caller can't forget to look.
- A missing `releaseDate` is the empty string in Go, tested with `== ""`. In Rust it's
  `Option<String>`, and `#[serde(skip_serializing_if = "Option::is_none")]` keeps it out of the JSON,
  which Go does with `omitempty`.
- The moon's illumination is an `f64`, and floats don't hash or compare exactly, so `Moon` can't
  derive `Eq`, only `PartialEq`. Go has no such distinction to trip over, or to be protected by.

## Phases 5 to 8

Packs and completion, the roster, repo polish and the website are in
[go-to-rust-later-phases.md](go-to-rust-later-phases.md).
