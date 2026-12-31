# Changelog

All notable changes to this project will be documented in this file.  
This project follows [Keep a Changelog][changelog-link] and adheres to [Semantic Versioning][semver-link].

---

## [Unreleased]

---

## [0.6.0] - 2026-12-30

### Added

- Added `perft()` to the public API, with bulk counting at the leaves and lightweight child updates at depth 2.
- Added `count_legal_moves()` to count the legal moves of a position without building a `MoveList`.
- Added **AVX-512** kernels (Kogge-Stone fills) for move counting and attack maps. They are enabled automatically
  when compiling for a target with `avx512f`, e.g. with `-C target-cpu=native` on a supported processor.
- Added `BitBoard::lsb_square()`, a branch-free alternative to `to_square()` for bitboards known to be non-empty.
- Made `pinners()` public.
- Added `BoardParseError::InvalidKingCount`, which reports the side that does not have exactly one king.
- Added `BoardParseError::InvalidEnPassantTarget`, returned when the en passant square does not match the position.
- Added `BoardParseError::InconsistentCastlingRights`, which reports the side that has a castling right without its king
  and rook on their initial squares.
- Added `BoardParseError::OpponentInCheck`, returned when the side not to move is in check.

### Changed

- Reworked the legal move generator for better performance: it is now specialized by side to move and has a dedicated
  path for positions without pinned pieces.
- Optimized `Board::make_move()` with side specialization and a cheaper computation of checkers.
- `Board::piece_on()` is now a `const fn`.
- `Board::make_move()` and `Board::checkers()` now use unchecked unwraps. Calling them with an invalid move or a board
  without a king, respectively, is now **undefined behavior** instead of a panic. Their preconditions are documented.
- `Board::from_str()` now rejects positions where either side does not have exactly one king, the en passant square is
  not empty with the enemy pawn that just skipped it in front, the castling rights do not match the kings and rooks, or
  the side not to move is in check. Exhaustive matches on `BoardParseError` must handle the new variants.
- Raised the **MSRV to 1.95.0**.
- The `perft` example now uses the library `perft()`.
- Clarified in the documentation that `QuietMoves` / `quiet_moves!` include all underpromotions, even capturing ones,
  and that `TacticalMoves` / `tactical_moves!` exclude them.
- Updated the README with revised examples, SAN support and new benchmark results.

### Fixed

- The Zobrist hash now includes the en passant square only when a pawn of the side to move attacks it. Transpositions such
  as `e2e4 e7e5 g1f3` and `g1f3 e7e5 e2e4` now have the same key. Hashes stored by previous versions may not match.
- `Board::from_str()` now returns `BoardParseError::InvalidBoardLayout` if the board does not have exactly 8 ranks.
  Extra ranks used to wrap around and corrupt the board.
- Removed the trailing semicolon from the expansion of `legal_moves!`, `quiet_moves!` and `tactical_moves!`, so they
  can be used cleanly as expressions.

---

## [0.5.0] - 2026-02-08

### Added

- Add setter functions to `CastleRights` for enabling individual castling rights:
    - `set_white_kingside`
    - `set_white_queenside`
    - `set_black_kingside`
    - `set_black_queenside`

### Changed

- Introduce `BoardParseError` for detailed FEN parsing failures
- Add `PieceParseError`, `SquareParseError` and `CastleRightsParseError`
- Replace &'static str errors with typed, descriptive enums
- Improve error propagation and diagnostics in Board::from_str
- Implement Display for all parsing error types

---

## [0.4.0] - 2026-02-08

### Added

- Added support for parsing moves in **Standard Algebraic Notation (SAN)**.

### Changed

- Migrated the crate to the **Rust 2024 Edition** and raised the **MSRV to 1.85.0**.
- Updated the README and fixed links to point to the standalone **laura_core** repository.
- Split `laura_core` into its **own dedicated GitHub repository**, fully decoupled from the chess engine.

---

## [0.3.0] - 2025-04-26

### Added

- New utility functions in the **BitBoard** module:
    - `right()`, `right_for()`, `left()`, `left_for()`, `up_left_for()`, and `up_right_for()`.
- New methods in the **MoveList** module:
    - `as_slice()`, `as_mut_slice()`, and `clear()`
- Expanded and improved documentation for **BitBoard** and **MoveList**, now including usage examples.
- New macros for generating legal moves:
    - `legal_moves!`: Generates all legal moves for a given board position.
    - `quiet_moves!`: Generates only quiet (non-capturing) moves.
    - `tactical_moves!`: Generates only tactical (capturing and promoting) moves.
- Introduced the `MoveFilter` trait along with the `QuietMoves`, `TacticalMoves`, and `AllMoves` structs,
  offering more flexibility and control over move generation.
- Implemented `Deref` and `DerefMut` for **MoveList** for more ergonomic access.

### Changed

- Rewrote the `Iterator` implementation for `BitBoard` to improve clarity and flexibility.
- Replaced the previous move generation constants with the new `MoveFilter` trait and associated
  structs(`QuietMoves`, `TacticalMoves`, `AllMoves`).
- Renamed the old `moves()` method in **MoveList** to `as_slice()`.

### Removed

- `BitBoard::to_square()` now returns an `Option<Square>` instead of `Square`, improving safety when dealing with empty
  bitboards.
- The previous move generation approach based on constants has been fully replaced by the `MoveFilter`
  system. This change may require users to update how they generate moves.

---

## [0.2.2] - 2025-03-27

### Fixed

- Optimized move generation performance by fixing a bottleneck in the code.

---

## [0.2.1] - 2025-03-21

### Changed

- Improved and expanded documentation across all modules and functions.
- Refactored code to enhance readability and maintainability.

### Fixed

- Fixed all **Clippy** and **cargo fmt** warnings, ensuring cleaner code aligned with Rust best practices.

---

## [0.2.0] - 2025-02-20

### Added

- Added full **`no_std`** support in `laura_core`, allowing compatibility with other `no_std` crates or projects.
- Added new functions to the **Bitboard** module:
    - `up_left()` and `up_right()` for more efficient diagonal move calculations for pawns.
- Added new functions to the **Square** module:
    - `right_color()` and `left_color()` to determine the direction of adjacent squares based on the color of the side
      to move.
- Introduced **internal macros** to optimize the new move generator.

### Changed

- Replaced the legal move generator with a more efficient version, improving move generation performance.
- Updated the **README** with new usage examples and improved documentation.
- Modified board printing characters:
    - **Previous:** Unicode
    - **Now:** ASCII (for better compatibility across different terminals).

### Fixed

- Fixed a bug in `movelist.rs` that affected the printing of the move list in certain positions.

---

## [0.1.0] - 2025-02-01

### Initial Release

- First functional release of `laura_core`, with basic features implemented, including **pext bitboards**.

[changelog-link]:https://keepachangelog.com/en/1.1.0/

[semver-link]:https://semver.org/
