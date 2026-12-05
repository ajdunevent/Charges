<p align="center">
  <img src="data/icons/hicolor/scalable/apps/net.dunevent.Charges.svg" width="128" alt="Charges icon">
</p>

# Charges

A 6×6 logic puzzle for GNOME and Phosh, built with Rust and libadwaita

Fill every space with a piece. Keep each row and column balanced, never line up three alike, and honor every = and × between the spaces. Every puzzle has exactly one answer, and every step can be worked out from what is already on the board, so you never have to guess.

## Screenshots

<p align="center">
  <img src="docs/screenshots/game.png" height="600" alt="A Medium puzzle in progress">
  <img src="docs/screenshots/hint.png" height="600" alt="A hint explaining the next step in dark mode">
  <img src="docs/screenshots/check.png" height="600" alt="Rule breaks highlighted on the board">
  <img src="docs/screenshots/help.png" height="600" alt="The How to Play dialog">
  <img src="docs/screenshots/solved.png" height="600" alt="A solved puzzle">
</p>

<p align="center">
  <img src="docs/screenshots/wide.png" width="800" alt="A puzzle in a wide desktop window">
</p>

## Features

### Endless puzzles

- A fresh puzzle generated whenever you want one
- Easy, Medium, and Hard difficulty levels
- Every puzzle has a single solution and needs no guessing
- Rotated, mirrored, and inverted copies of puzzles you have solved are skipped
- Every puzzle has a seed you can share, so a friend can play the same one

### Honest help

- Hints explain the next step in plain words and point to the spaces and markers behind it
- A piece that can't be right is flagged before anything else
- Rule breaks are highlighted a moment after you stop placing pieces
- Unlimited undo and redo, and a restart that keeps your moves on the redo stack

### Phone and desktop

- Built for phone screens first: tap to cycle a space
- Right-click on a desktop, or play entirely from the keyboard
- Every space is a labeled control for screen readers
- Pieces are told apart by their + and − signs, not by color alone
- Follows the system light and dark style
- Your puzzle in progress is saved when you close the window

## Installing

### Flatpak (recommended)

| <a href="https://ajdunevent.github.io/AJHub/"><picture><source media="(prefers-color-scheme: dark)" srcset="https://ajdunevent.github.io/AJHub/badges/button-dark.svg"><img src="https://ajdunevent.github.io/AJHub/badges/button-light.svg" alt="AJHub, published with FrogPak" height="48"></picture></a> | <a href="https://furihub.github.io/repo/"><picture><source media="(prefers-color-scheme: dark)" srcset="https://furihub.github.io/repo/badges/button-dark.svg"><img src="https://furihub.github.io/repo/badges/button-light.svg" alt="FuriHub, published with FrogPak" height="48"></picture></a> |
| --- | --- |
| x86_64 & aarch64 | aarch64 only |

### Building from source

Flatpak builds use `build-aux/dev.sh`, which asks for the architecture, the output, and the build profile.

To run straight from the source tree, you need GTK 4.14 and libadwaita 1.5 or newer:

```sh
cargo run
cargo test
```

`cargo test` checks the puzzle generator: every generated puzzle has one solution, needs no clue it doesn't use, and matches its difficulty.

## AI Disclaimer

This project has relied extensively on AI-assisted development, primarily Anthropic's Claude (various models), under human direction and manual testing.

### Contribution Profile

```
Phase                    Human █                  ░ AI
───────────────────────────────────────────────────────
Requirements & Scope      100% ████████████████████  0%
Architecture & Design      65% █████████████░░░░░░░ 35%
Implementation             15% ███░░░░░░░░░░░░░░░░░ 85%
Testing                    85% █████████████████░░░ 15%
Documentation              25% █████░░░░░░░░░░░░░░░ 75%
```

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).

The hint icon is “lightbulb-modern” by Jakub Steiner from the GNOME icon-development-kit, CC0.
