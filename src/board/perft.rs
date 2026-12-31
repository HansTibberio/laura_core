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

#[cfg(all(target_arch = "x86_64", target_feature = "avx512f"))]
use crate::board::movegen::count_child_moves_for;
#[cfg(not(all(target_arch = "x86_64", target_feature = "avx512f")))]
use crate::board::movegen::count_legal_moves_for;
use crate::board::movegen::enumerate_legal_moves_for;
#[cfg(not(all(target_arch = "x86_64", target_feature = "avx512f")))]
use crate::board::movemaker::checkers_after_move;
use crate::{
    AllMoves, BitBoard, Board, Color, Move, MoveType, Piece, PieceType, Square,
    enumerate_legal_moves, get_rook_castling,
};

/// Counts the leaf nodes of the legal move tree of `board` at the given `depth`
/// (perft), with bulk counting at the leaves.
///
/// The result is the same as making every move with [`Board::make_move`] down to
/// `depth`, but the search is organised for speed:
///
/// - at depth 1 the legal moves are counted with [`count_legal_moves`](crate::count_legal_moves)
///   instead of being enumerated;
/// - at depth 2 the children are not built with a full [`Board::make_move`]: a single
///   scratch board is updated with only what move counting reads (piece and side
///   bitboards, en passant square, castling rights, side to move and checkers). The
///   Zobrist hash, piece map and move counters of that scratch board are left stale.
///
/// # Example
/// ```
/// # use laura_core::*;
/// assert_eq!(perft(&Board::default(), 4), 197_281);
/// assert_eq!(perft(&Board::kiwipete(), 3), 97_862);
/// ```
pub fn perft(board: &Board, depth: usize) -> u64 {
    match depth {
        0 => 1,
        1 => crate::count_legal_moves(board) as u64,
        2 => match board.side {
            Color::White => perft2::<{ Color::White as usize }, { Color::Black as usize }>(board),
            Color::Black => perft2::<{ Color::Black as usize }, { Color::White as usize }>(board),
        },
        _ => {
            let mut nodes: u64 = 0;
            enumerate_legal_moves::<AllMoves, _>(board, |mv: Move| -> bool {
                nodes += perft(&board.make_move(mv), depth - 1);
                true
            });
            nodes
        }
    }
}

/// Perft at depth 2 for a board whose side to move is `SIDE` (`OTHER` is the opponent).
///
/// Every child is built in place in one scratch board from the parent's bitboards, and
/// its legal moves are counted.
#[inline(always)]
fn perft2<const SIDE: usize, const OTHER: usize>(board: &Board) -> u64 {
    // SAFETY: only called from `perft` after matching on `board.side`.
    unsafe { core::hint::assert_unchecked(board.side as usize == SIDE) };

    let us: Color = board.side;
    let them: Color = !us;

    // The scratch child: only the fields read by move counting are set (for each move);
    // copying the whole parent is avoided as it was usually written just before.
    let mut child: Board = Board {
        pieces_bitboard: [BitBoard::EMPTY; Piece::COUNT],
        sides_bitboard: [BitBoard::EMPTY; 2],
        piece_map: [None; Square::NUM_SQUARES],
        enpassant_square: None,
        castling: board.castling,
        fifty_move: 0,
        full_move: 0,
        zobrist: board.zobrist,
        side: them,
        checkers: BitBoard::EMPTY,
    };

    // Collect the moves first, then process every child in one loop: this keeps a single
    // (inlined) copy of the child code instead of a call from every generator site.
    let mut moves: [core::mem::MaybeUninit<Move>; 256] = [core::mem::MaybeUninit::uninit(); 256];
    let mut len: usize = 0;
    enumerate_legal_moves_for::<SIDE, AllMoves, _>(board, |mv: Move| -> bool {
        // SAFETY: a position has at most 218 legal moves.
        unsafe { moves.get_unchecked_mut(len).write(mv) };
        len += 1;
        true
    });

    let mut nodes: u64 = 0;
    for mv in &moves[..len] {
        // SAFETY: the first `len` entries were written above.
        let mv: Move = unsafe { mv.assume_init() };
        nodes += child_nodes::<SIDE, OTHER>(board, &mut child, mv);
    }
    nodes
}

/// Builds the child of `board` after `mv` in the scratch board `child` and counts its
/// legal moves.
///
#[inline(always)]
fn child_nodes<const SIDE: usize, const OTHER: usize>(
    board: &Board,
    child: &mut Board,
    mv: Move,
) -> u64 {
    // SAFETY: only called from `perft2`, whose board has `SIDE` to move.
    unsafe { core::hint::assert_unchecked(board.side as usize == SIDE) };

    let us: Color = board.side;
    let them: Color = !us;

    let src: Square = mv.get_src();
    let dest: Square = mv.get_dest();
    let move_type: MoveType = mv.get_type();
    let src_bb: u64 = src.to_bitboard().0;
    let dest_bb: u64 = dest.to_bitboard().0;

    child.pieces_bitboard = board.pieces_bitboard;
    let mut sides: [u64; 2] = [board.sides_bitboard[0].0, board.sides_bitboard[1].0];

    // Toggles `mask` for `piece` of color `$color`. The piece type index is derived
    // from the known color; a piece of the other color (impossible for a generated
    // move) would fail the bounds check.
    macro_rules! toggle {
        ($piece:expr, $color:expr, $mask:expr) => {{
            let color: usize = $color as usize;
            let index: usize = ($piece).to_index().wrapping_sub(color * Piece::COUNT);
            child.pieces_bitboard[index].0 ^= $mask;
            sides[color] ^= $mask;
        }};
    }

    let piece: Piece = unsafe { board.piece_on(src).unwrap_unchecked() };

    if mv.is_capture() {
        let victim: Square = if move_type == MoveType::EnPassant {
            dest.forward(them)
        } else {
            dest
        };
        let captured: Piece = unsafe { board.piece_on(victim).unwrap_unchecked() };
        toggle!(captured, them, victim.to_bitboard().0);
    }

    if mv.is_promotion() {
        toggle!(piece, us, src_bb);
        toggle!(mv.get_prom(us), us, dest_bb);
    } else {
        toggle!(piece, us, src_bb | dest_bb);
    }

    if matches!(move_type, MoveType::KingCastle | MoveType::QueenCastle) {
        let (rook_src, rook_dest) = get_rook_castling(dest);
        toggle!(
            Piece::new(PieceType::Rook, us),
            us,
            rook_src.to_bitboard().0 | rook_dest.to_bitboard().0
        );
    }

    #[cfg(not(all(target_arch = "x86_64", target_feature = "avx512f")))]
    {
        let pieces: &[BitBoard; Piece::COUNT] = &child.pieces_bitboard;
        let ours: u64 = sides[SIDE];
        let checkers = BitBoard(checkers_after_move(
            [
                pieces[PieceType::Pawn as usize].0 & ours,
                pieces[PieceType::Knight as usize].0 & ours,
                pieces[PieceType::Bishop as usize].0 & ours,
                pieces[PieceType::Rook as usize].0 & ours,
                pieces[PieceType::Queen as usize].0 & ours,
            ],
            sides[0] | sides[1],
            pieces[PieceType::King as usize].0 & sides[OTHER],
            them,
            src,
            dest,
            move_type,
        ));
        child.checkers = checkers;
    }
    child.sides_bitboard = [BitBoard(sides[0]), BitBoard(sides[1])];
    child.enpassant_square = if move_type == MoveType::DoublePawn {
        Some(src.forward(us))
    } else {
        None
    };
    child.castling = board.castling.update(src, dest);

    #[cfg(all(target_arch = "x86_64", target_feature = "avx512f"))]
    {
        // The checkers are found while counting (see `count_child_moves_for`).
        count_child_moves_for::<OTHER>(child) as u64
    }
    #[cfg(not(all(target_arch = "x86_64", target_feature = "avx512f")))]
    {
        count_legal_moves_for::<OTHER>(child) as u64
    }
}
