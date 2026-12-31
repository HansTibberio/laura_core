# <div align="center"> laura_core</div>

<div align="center"> 

[![Build][build-badge]][build-link]
[![Crates.io Version][crates-badge]][crates-link]
[![License][license-badge]][license-link]

</div>

**laura_core** is a fast and efficient move generator for chess engines.

## Features
- **Bitboards** for efficient board representation.  
- **Zobrist Hashing** 
- **Black Magic Bitboards** for rapid move generation of rooks, bishops, and queens.  
- **PEXT Bitboards** as an alternative for efficient sliding piece move generation.  
- **Supports full legal move generation or selective move filtering (quiet or tactical moves)**  
- **FEN support**: Initialize the board from a FEN string.  
- **Move execution** to update the board state dynamically.  
- **Null move support** for search optimizations like null move pruning.  
- **UCI move execution**: Apply moves directly from a UCI-compliant string.
- **SAN support**: Convert moves to Standard Algebraic Notation with `Board::to_san`.
- **Fully `#![no_std]` compatible**

## Compilation Recommendations

If your processor supports **BMI2** (e.g., **Intel Haswell** (2013+) or **AMD Zen 3** (Nov 2020+)), it is recommended to compile with `RUSTFLAGS="-C target-cpu=native"` and enable the `bmi2` feature for better performance.
 
**Laura-Core** provides a feature called **`bmi2`**, which enables the use of the **`pext`** instruction for more efficient bit manipulation. This feature does not compile on its own: BMI2 must also be enabled for the compiler, either with `-C target-cpu=native` on a supported processor or with `-C target-feature=+bmi2`.

For older processors **without** BMI2 support, only `RUSTFLAGS="-C target-cpu=native"` should be used, as the `bmi2` feature will not work on unsupported hardware.

## **Usage**

### **Setting up the initial board**

```rust
use laura_core::Board;

let board: Board = Board::default();
assert_eq!(board.to_fen(), "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
```

### **Initialize a board from a FEN string**

You can create a `Board` from a FEN (Forsyth-Edwards Notation) string using the `FromStr` trait:

```rust
use std::str::FromStr;
use laura_core::Board;

let fen: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
let board: Board = Board::from_str(fen).unwrap();
assert_eq!(board, Board::kiwipete());
```

### **Generate all legal moves**

To generate moves from a given position, use the `gen_moves` function along with one of the filtering move types, or the equivalent macro:

- `AllMoves` (`legal_moves!`): Generates all legal moves.
- `QuietMoves` (`quiet_moves!`): Generates non-capturing moves, except queen promotions, plus all underpromotions (including those that capture).
- `TacticalMoves` (`tactical_moves!`): Generates captures, except capturing underpromotions, plus all queen promotions.

For example, `legal_moves!(&board)` is shorthand for `gen_moves::<AllMoves>(&board)`.

**Example: Generating all legal moves**

This example starts from the default position and generates all legal moves.

```rust 
use laura_core::*;

let board: Board = Board::default();
let moves: MoveList = legal_moves!(&board);
assert_eq!(moves.len(), 20);
```

**Example: Generating only quiet moves**

```rust 
use laura_core::*;

let board: Board = Board::kiwipete();
let quiets: MoveList = quiet_moves!(&board);
assert_eq!(quiets.len(), 40);
```

**Example: Generating only tactical moves**

```rust 
use laura_core::*;

let board: Board = Board::kiwipete();
let tacticals: MoveList = tactical_moves!(&board);
assert_eq!(tacticals.len(), 8);
```

### **Execute moves**

You can apply a move to the board using UCI (Universal Chess Interface) notation:

```rust
use laura_core::Board;

let board: Board = Board::default();
let new: Board = board.make_uci_move("e2e4").unwrap();
assert_eq!(new.to_fen(), "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1");
```

This executes the move e2e4 (pawn to e4) and asserts the updated board position.

## Benchmarks  

**Test system:** AMD Ryzen 9 270 (4.0 GHz), 16 GB DDR5 5600 MT/s, Windows 11

|Position (Depth)|Black Magics|Black Magics + Native*|BMI2|BMI2 + Native*|
|-|-|-|-|-|
|**Start Position (6)**|779 MN/s|1848 MN/s|819 MN/s|1874 MN/s|
| **Kiwipete (5)**|960 MN/s|2970 MN/s|988 MN/s|2955 MN/s|

**\*** Compiled with `RUSTFLAGS="-C target-cpu=native"` for hardware-specific optimization. On this processor it also enables the AVX-512 code path.  

## Changelog

All notable changes are documented in the [CHANGELOG][changelog-link].

For details on the latest updates, bug fixes, and improvements, check the full changelog.

## **License**

This project is licensed under **GPLv3**. See the [LICENSE][license-link] file for details.

[build-link]:https://github.com/HansTibberio/laura_core/actions/workflows/build.yml

[build-badge]:https://img.shields.io/github/actions/workflow/status/HansTibberio/laura_core/build.yml

[changelog-link]:https://github.com/hanstibberio/laura_core/blob/main/CHANGELOG.md

[license-link]:https://github.com/hanstibberio/laura_core/blob/main/LICENSE

[license-badge]:https://img.shields.io/github/license/hanstibberio/laura_core?color=success

[crates-link]:https://crates.io/crates/laura_core

[crates-badge]:https://img.shields.io/crates/v/laura_core
