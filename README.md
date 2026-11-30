# CHEESSSSSSSSSSSSS

A native Windows chess game written in Rust. Made by Sidd.

## Features

- Play against the built-in chess computer or locally with two players.
- Five computer levels: Beginner, Easy, Club, Strong, and Expert.
- Legal chess moves, check/checkmate, stalemate, castling, en passant, and all four pawn promotions.
- The custom Staunton SVG piece artwork supplied with the project, rendered as crisp in-game textures.
- Three board palettes, light/dark interface, coordinates, legal-move hints, and board flipping.
- Optional 5, 10, 15, or 30 minute clocks.
- Move list, undo, keyboard shortcuts, and PGN copy.
- No network connection required to play.

## Windows download

[Open the latest release](https://github.com/siddop422/CHEESSSSSSSSSSSSS/releases/latest) and download `CHEESSSSSSSSSSSSS-Windows-x64.exe`.

[Build status and manual build trigger](https://github.com/siddop422/CHEESSSSSSSSSSSSS/actions/workflows/windows-release.yml).

## Build from source

Install the stable Rust toolchain, then run:

```powershell
cargo build --release
```

The executable is written to `target\release\cheessssssssssss.exe`.

## Controls

- Click a piece, then click a highlighted square.
- `N`: new game
- `F`: flip board
- `Esc`: clear selection
- `Ctrl+Z`: undo

## Credits

Game and Rust implementation: Sidd  
Chess piece vector artwork: supplied project artwork, adapted into the in-game SVG palette.
