# termlink-rs

A recreation of the terminal hacking minigame from the Fallout series, played in your own terminal. Written in Rust with [ratatui](https://ratatui.rs).

This is an unofficial fan project and is not affiliated with Bethesda Softworks.

## Screenshots

### Menu

![The start menu, with the FALLOUT logo above a drawing of a RobCo terminal](docs/menu.png)

### Gameplay

![A game in progress, with four columns of memory dump, a highlighted word and a log of earlier guesses](docs/gameplay.png)

## Getting started

You need a recent stable [Rust toolchain](https://www.rust-lang.org/tools/install). From the project directory:

```sh
cargo run --release
```

### Terminal size

- The game board needs a window at least **102 columns** wide, or **104** on Insane.
- All 40 rows of the board are visible at **45 rows** or taller. Shorter windows scroll with the cursor.

## How to play

One of the words hidden in the memory dump is the password. You have four attempts to find it.

Each wrong guess reports its **likeness**: the number of letters that match the password _in the same position_. For example, if the password is `SALT`:

| Guess  | Likeness | Matching letters |
| ------ | -------- | ---------------- |
| `SILK` | 2        | `S`, `L`         |
| `MALT` | 3        | `A`, `L`, `T`    |
| `TASK` | 1        | `A`              |

Guess the password to get in. Use up all four attempts and the terminal locks.

### Difficulty

| Difficulty | Password length | Words on screen |
| ---------- | --------------- | --------------- |
| Novice     | 4–5 letters     | 15              |
| Advanced   | 6–7 letters     | 15              |
| Expert     | 8–9 letters     | 15              |
| Master     | 10–11 letters   | 15              |
| Insane     | 12–14 letters   | 20              |

## Controls

| Screen   | Key                   | Action                                    |
| -------- | --------------------- | ----------------------------------------- |
| Menu     | `Enter`               | Start a game                              |
| Menu     | `S`                   | Open settings                             |
| Menu     | `Q`                   | Quit                                      |
| Settings | `↑` `↓` or `W` `S`    | Change difficulty                         |
| Settings | `Enter`, `Q` or `Esc` | Back to the menu                          |
| Game     | Arrow keys or `WASD`  | Move the cursor                           |
| Game     | `Tab` / `Shift+Tab`   | Jump to the next/previous word            |
| Game     | `Enter`               | Select, or start a new game once one ends |
| Game     | `Q` or `Esc`          | Back to the menu                          |
| Anywhere | `Ctrl+C`              | Quit                                      |

## Development

```sh
cargo test
cargo clippy --all-targets
cargo fmt
```

| Path             | Contents                              |
| ---------------- | ------------------------------------- |
| `src/main.rs`    | Terminal setup and main loop          |
| `src/app.rs`     | Screen navigation and key handling    |
| `src/game.rs`    | Game rules and board generation       |
| `src/event.rs`   | Keyboard input                        |
| `src/ui/`        | Rendering for each screen and the art |
| `data/words.txt` | Password dictionary                   |

### Word list

The dictionary is built into the binary, so rebuild after editing `data/words.txt`. Put one lowercase word on each line, without duplicates, and keep at least 15 words of every length from 4 to 11, and 20 of every length from 12 to 14.
