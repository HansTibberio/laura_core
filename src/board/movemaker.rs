/*
    Laura-Core: a fast and efficient move generator for chess engines.

    Copyright (C) 2024-2026 HansTibberio <hanstiberio@proton.me>

    Laura-Core is free software: you can redistribute it and/or modify
    it under the terms of the GNU General Public License as published by
    the Free Software Foundation, either version 3 of the License, or
    (at your option) any later version.

    Laura-Core is distributed in the hope that it will be useful,
    but WITHOUT ANY WARRANTY; without even the implied warranty of
    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
    GNU General Public License for more details.

    You should have received a copy of the GNU General Public License
    along with Laura-Core. If not, see <https://www.gnu.org/licenses/>.
*/

use crate::zobrist::{KEY_SIDE, capturable_enpassant_key, castle_key, piece_square_key};
#[allow(unused_imports)]
use crate::{
    AllMoves, BitBoard, Board, CastleRights, Color, Move, MoveType, Piece, PieceType, SanBuffered,
    Square, Zobrist, gen_moves, get_rook_castling, to_san,
};
use crate::{get_bishop_attacks, get_bishop_rays, get_knight_attacks, get_pawn_attacks};
use crate::{get_rook_attacks, get_rook_rays};

// This implementation is based on the approach used in Carp,
// which provides a clear and efficient way to apply moves and handling null moves to the board.
// Source: https://github.com/dede1751/carp/blob/main/chess/src/movegen/make_move.rs

impl Board {
    /// Contribution of the en passant square to the [`Zobrist`] hash of this position:
    /// zero unless a pawn of the side to move attacks that square.
    #[inline(always)]
    pub(crate) fn enpassant_hash(&self) -> u64 {
        match self.enpassant_square {
            Some(square) => capturable_enpassant_key(square, self.side, self.allied_pawns()),
            None => 0,
        }
    }

    /// Executes a move on the chessboard, updating the board state, castling rights,
    /// en passant square, fifty-move rule counter, and [`Zobrist`] hash accordingly.
    ///
    /// This function clones the current board state, applies the given move,
    /// and returns the resulting board. The move can include special cases such as captures,
    /// pawn promotions, castling, and en passant captures.
    ///
    /// # Panics
    /// The function will panic if the source and destination squares of the move are the same.
    ///
    /// # Preconditions
    /// The move must be legal in this position, as produced by the move generator. For
    /// performance this is not checked: if the source square is empty, or the move is a
    /// capture and there is no piece to capture, the behavior is undefined. To apply
    /// untrusted input, use [`Board::make_uci_move`] instead.
    #[inline]
    pub fn make_move(&self, mv: Move) -> Board {
        // Dispatch once on the side to move so that every color-dependent operation
        // in the body is resolved at compile time.
        match self.side {
            Color::White => self.make_move_for::<{ Color::White as usize }>(mv),
            Color::Black => self.make_move_for::<{ Color::Black as usize }>(mv),
        }
    }

    /// Color-specialized body of [`Board::make_move`]. `SIDE` must equal `self.side`.
    ///
    /// The new position is only ever modified through direct field assignments (never
    /// through `&mut` borrows of the whole board), which lets the compiler build it
    /// straight into the caller's destination instead of copying it a second time.
    #[inline(always)]
    fn make_move_for<const SIDE: usize>(&self, mv: Move) -> Board {
        // SAFETY: only called from `make_move` after matching on `self.side`.
        unsafe { core::hint::assert_unchecked(self.side as usize == SIDE) };

        // Ensure the source and destination squares are different.
        assert_ne!(mv.get_src(), mv.get_dest());

        let us: Color = self.side;
        let them: Color = !us;
        let src: Square = mv.get_src();
        let dest: Square = mv.get_dest();
        let move_type: MoveType = mv.get_type();
        let is_capture: bool = mv.is_capture();

        let piece: Piece = unsafe { self.piece_on(src).unwrap_unchecked() };

        let mut board: Board = *self;
        let mut hash: u64 = self.zobrist.0;

        // The side bitboards are kept in registers and written once at the end.
        let mut sides: [u64; 2] = [self.sides_bitboard[0].0, self.sides_bitboard[1].0];

        // Toggles `piece` of color `$color` on `square`: bitboards, piece map and hash.
        //
        // The piece type index is derived from the statically known color, which is
        // cheaper than the generic `% 6`. Should `piece` not belong to `$color` (an
        // illegal move), the index falls outside the bitboard array and the bounds
        // check panics instead of silently corrupting the board.
        macro_rules! toggle {
            ($piece:expr, $color:expr, $square:expr, $map:expr) => {{
                let piece: Piece = $piece;
                let color: usize = $color as usize;
                let square: Square = $square;
                let mask: u64 = square.to_bitboard().0;
                let index: usize = piece.to_index().wrapping_sub(color * Piece::COUNT);
                board.pieces_bitboard[index].0 ^= mask;
                sides[color] ^= mask;
                board.piece_map[square.to_index()] = $map;
                hash ^= piece_square_key(piece, square);
            }};
        }

        // Update fifty-move rule counter
        board.fifty_move = if is_capture || piece == Piece::new(PieceType::Pawn, us) {
            0
        } else {
            self.fifty_move + 1
        };

        if us == Color::Black {
            board.full_move = self.full_move.saturating_add(1);
        }

        // Remove the captured piece (the victim sits behind `dest` for en passant).
        if is_capture {
            let victim: Square = if move_type == MoveType::EnPassant {
                dest.forward(them)
            } else {
                dest
            };
            let captured: Piece = unsafe { self.piece_on(victim).unwrap_unchecked() };
            toggle!(captured, them, victim, None);
        }

        // Move (or promote) the piece.
        toggle!(piece, us, src, None);
        if mv.is_promotion() {
            let promoted: Piece = mv.get_prom(us);
            toggle!(promoted, us, dest, Some(promoted));
        } else {
            toggle!(piece, us, dest, Some(piece));
        }

        // Move the rook when castling.
        if matches!(move_type, MoveType::KingCastle | MoveType::QueenCastle) {
            let rook: Piece = Piece::new(PieceType::Rook, us);
            let (rook_src, rook_dest) = get_rook_castling(dest);
            toggle!(rook, us, rook_src, None);
            toggle!(rook, us, rook_dest, Some(rook));
        }

        // Update en passant square and Zobrist hash
        board.enpassant_square = None;
        hash ^= self.enpassant_hash();

        if move_type == MoveType::DoublePawn {
            let enpassant_target: Square = src.forward(us);
            board.enpassant_square = Some(enpassant_target);
            let their_pawns: u64 =
                board.pieces_bitboard[PieceType::Pawn as usize].0 & sides[them as usize];
            hash ^= capturable_enpassant_key(enpassant_target, them, BitBoard(their_pawns));
        }

        // Update castling rights and Zobrist hash
        let new_castling_rights: CastleRights = self.castling.update(src, dest);
        board.castling = new_castling_rights;
        hash ^= castle_key(self.castling) ^ castle_key(new_castling_rights);

        // Toggle side to move and update Zobrist hash
        board.side = them;
        board.zobrist = Zobrist(hash ^ KEY_SIDE);

        // Recalculate checkers for the new board state.
        //
        // The side that just moved could not have been giving check before the move, so
        // any slider check must be either direct (the piece landed on a king ray) or
        // discovered (the source square, an en passant victim or a castling rook). When
        // none of the touched squares lie on the enemy king's rays, only leapers need to
        // be tested.
        board.sides_bitboard = [BitBoard(sides[0]), BitBoard(sides[1])];
        let ours: u64 = sides[us as usize];
        let occupied: u64 = sides[0] | sides[1];
        macro_rules! pieces {
            ($piece_type:ident) => {
                board.pieces_bitboard[PieceType::$piece_type as usize].0 & ours
            };
        }
        let king: Square =
            BitBoard(board.pieces_bitboard[PieceType::King as usize].0 & sides[them as usize])
                .lsb_square();

        let touched: u64 = if matches!(
            move_type,
            MoveType::EnPassant | MoveType::KingCastle | MoveType::QueenCastle
        ) {
            u64::MAX
        } else {
            src.to_bitboard().0 | dest.to_bitboard().0
        };

        let mut checkers: u64 = (pieces!(Knight) & get_knight_attacks(king).0)
            | (pieces!(Pawn) & get_pawn_attacks(them, king).0);

        let bishop_rays: u64 = get_bishop_rays(king).0;
        let rook_rays: u64 = get_rook_rays(king).0;
        if (bishop_rays | rook_rays) & touched != 0 {
            let queens: u64 = pieces!(Queen);
            let diagonal: u64 = (pieces!(Bishop) | queens) & bishop_rays;
            if diagonal != 0 {
                checkers |= diagonal & get_bishop_attacks(king, BitBoard(occupied)).0;
            }
            let linear: u64 = (pieces!(Rook) | queens) & rook_rays;
            if linear != 0 {
                checkers |= linear & get_rook_attacks(king, BitBoard(occupied)).0;
            }
        }
        board.checkers = BitBoard(checkers);

        board
    }

    /// Executes a null move, switching the turn to the opponent without making any actual moves.
    ///
    /// This function is useful for certain algorithms where you want to evaluate a position
    /// as if the current player passed their turn. It asserts that the current player is not in check
    /// before performing the null move. The function will reset the en passant square and clear any checkers
    /// on the board.
    ///
    /// # Panics
    /// This function will panic if the current player's checkers are not empty, indicating that the
    /// game state is invalid for performing a null move.
    pub fn null_move(&self) -> Board {
        // Ensure there are no checkers on the board.
        assert!(self.checkers.is_empty());

        // Create a copy of the current board, switch the side to move and update the Zobrist hash.
        let mut board: Board = *self;
        board.side = !self.side;
        board.zobrist.hash_side();

        // Reset the en passant square.
        board.enpassant_square = None;

        // If the en passant square was part of the Zobrist hash, remove it.
        board.zobrist.0 ^= self.enpassant_hash();

        // Clear the checkers state.
        board.checkers = BitBoard::EMPTY;

        // Return the new board state after the null move.
        board
    }

    /// Finds legal move in board from the uci-formatted move string
    #[inline]
    pub fn find_move(&self, move_str: &str) -> Option<Move> {
        gen_moves::<AllMoves>(self)
            .iter()
            .find(|&mv| *mv == move_str)
            .copied()
    }

    /// Attempts to make a move on the board using the UCI (Universal Chess Interface) notation.
    pub fn make_uci_move(&self, uci_move: &str) -> Result<Board, &str> {
        self.find_move(uci_move)
            .map(|mv| self.make_move(mv))
            .ok_or("Ilegal UCI move from the current board")
    }

    /// Converts the move to a San
    pub fn to_san(&self, mv: Move) -> SanBuffered {
        to_san(mv, self)
    }
}

/// Computes the checkers of the side to move (`them`) right after the opponent played a
/// move from `src` to `dest`, given the mover's new `[pawns, knights, bishops, rooks,
/// queens]`, the occupancy and the bitboard of the king that may be in check (`king`).
///
/// The side that just moved could not have been giving check before the move, so any
/// slider check must be either direct (the piece landed on a king ray) or discovered
/// (the source square, an en passant victim or a castling rook). When none of the
/// touched squares lie on the king's rays, only leapers need to be tested.
#[allow(clippy::too_many_arguments)]
#[inline(always)]
#[cfg_attr(
    all(target_arch = "x86_64", target_feature = "avx512f"),
    allow(dead_code)
)]
pub(crate) fn checkers_after_move(
    [pawns, knights, bishops, rooks, queens]: [u64; 5],
    occupied: u64,
    king: u64,
    them: Color,
    src: Square,
    dest: Square,
    move_type: MoveType,
) -> u64 {
    let king: Square = BitBoard(king).lsb_square();

    let touched: u64 = if matches!(
        move_type,
        MoveType::EnPassant | MoveType::KingCastle | MoveType::QueenCastle
    ) {
        u64::MAX
    } else {
        src.to_bitboard().0 | dest.to_bitboard().0
    };

    let mut checkers: u64 =
        (knights & get_knight_attacks(king).0) | (pawns & get_pawn_attacks(them, king).0);

    let bishop_rays: u64 = get_bishop_rays(king).0;
    let rook_rays: u64 = get_rook_rays(king).0;
    if (bishop_rays | rook_rays) & touched != 0 {
        let diagonal: u64 = (bishops | queens) & bishop_rays;
        if diagonal != 0 {
            checkers |= diagonal & get_bishop_attacks(king, BitBoard(occupied)).0;
        }
        let linear: u64 = (rooks | queens) & rook_rays;
        if linear != 0 {
            checkers |= linear & get_rook_attacks(king, BitBoard(occupied)).0;
        }
    }
    checkers
}
