use std::str::FromStr;

use laura_core::*;

#[test]
fn test_bitboard() {
    let bitboard: BitBoard = BitBoard(2097152);
    assert_eq!(bitboard.to_square(), Some(Square::F3));
    println!("{}", bitboard);
    let bitboard: BitBoard = bitboard.set_square(Square::G6);
    println!("{}", bitboard);
    assert_eq!(bitboard.get_square(Square::G6), true);
    let bitboard: BitBoard = bitboard.set_square(Square::B5);
    assert_eq!(bitboard.count_bits(), 3);
    println!("{}", bitboard);
    let bitboard: BitBoard = bitboard.pop_square(Square::G6);
    assert_eq!(bitboard.count_bits(), 2);
    println!("{}", bitboard);
}

#[test]
fn test_file_from_index() {
    let file: File = File::from_index(4);
    println!("File: {}, Index: {}", file, file.to_index());
    println!("Left: {}, Right: {}", file.left(), file.right())
}

#[test]
fn test_movelist_push() {
    use crate::MoveType;
    use crate::Square;

    let mut list: MoveList = MoveList::default();
    assert_eq!(list.is_empty(), true);

    list.push(Move::new(Square::E2, Square::E3, MoveType::Quiet));
    list.push(Move::new(Square::D7, Square::D5, MoveType::DoublePawn));
    println!("{}", list);
    assert_eq!(list.len(), 2);
}

#[test]
fn test_movelist_iter() {
    use crate::{Board, MoveList};

    let board: Board = Board::default();
    let moves: MoveList = gen_moves::<AllMoves>(&board);
    assert_eq!(moves.len(), 20);

    for mv in moves {
        println!("{}", mv);
    }
}

#[test]
fn test_piece_new() {
    let piece: Piece = Piece::new(PieceType::King, Color::White);
    println!(
        "Char: '{}' Color: {}, Type: {}",
        piece,
        piece.color(),
        piece.piece_type()
    );

    let piece: Option<Piece> = Piece::from_index(12);
    println!("{:?}", piece);
}

#[test]
fn test_piece_from() {
    let c: char = 'N';
    let piece: Piece = Piece::try_from(c).unwrap();
    println!(
        "Char: '{}' Color: {}, Type: {}",
        piece,
        piece.color(),
        piece.piece_type()
    );
}

#[test]
fn test_rank_from_index() {
    let rank: Rank = Rank::from_index(6);
    println!("Rank: {}, Index: {}", rank, rank.to_index());
    println!("Down: {}, Up: {}", rank.down(), rank.up());
}

#[test]
fn test_square() {
    let square: Square = Square::from_str("f5").unwrap();
    assert_eq!(square.file(), File::F);
    assert_eq!(square.rank(), Rank::Five);
    assert_eq!(square.to_index(), 37);
    assert_eq!(square.up(), Square::F6);
    assert_eq!(square.down(), Square::F4);
    assert_eq!(square.left(), Square::E5);
    assert_eq!(square.right(), Square::G5);
    assert_eq!(square.forward(Color::Black), Square::F4);
    assert_eq!(square.backward(Color::Black), Square::F6);
}

#[test]
fn test_castling() {
    let castle_rights: CastleRights = CastleRights::from_str("KQkq").unwrap();
    assert_eq!(castle_rights.has_kingside(Color::White), true);
    assert_eq!(castle_rights.has_queenside(Color::White), true);
    assert_eq!(castle_rights.has_kingside(Color::Black), true);
    assert_eq!(castle_rights.has_queenside(Color::Black), true);
    println!("{}", castle_rights);
    let castle_rights: CastleRights = castle_rights.update(Square::H1, Square::H5);
    let castle_rights: CastleRights = castle_rights.update(Square::E8, Square::E6);
    assert_eq!(castle_rights.has_kingside(Color::White), false);
    assert_eq!(castle_rights.has_queenside(Color::White), true);
    assert_eq!(castle_rights.has_kingside(Color::Black), false);
    assert_eq!(castle_rights.has_queenside(Color::Black), false);
    println!("{}", castle_rights);
}

#[test]
fn test_castling_from_string() {
    let castle_rights: CastleRights = CastleRights::from_str("Kk").unwrap();
    assert_eq!(castle_rights.has_kingside(Color::White), true);
    assert_eq!(castle_rights.has_queenside(Color::White), false);
    assert_eq!(castle_rights.has_kingside(Color::Black), true);
    assert_eq!(castle_rights.has_queenside(Color::Black), false);
    println!("{}", castle_rights);
}

#[test]
fn test_bishop_magic_attacks() {
    let blockers: BitBoard = BitBoard(76631562411574272);
    let bitboard: BitBoard = get_bishop_attacks(Square::E4, blockers);
    println!("{}\n{}", blockers, bitboard);
    assert_eq!(bitboard, BitBoard(72695482583352320));

    let blockers: BitBoard = BitBoard(1099782160384);
    let bitboard: BitBoard = get_bishop_attacks(Square::B7, blockers);
    println!("{}\n{}", blockers, bitboard);
    assert_eq!(bitboard, BitBoard(360293502375952384));
}

#[test]
fn test_rook_magic_attacks() {
    let blockers: BitBoard = BitBoard(144115188075921408);
    let bitboard: BitBoard = get_rook_attacks(Square::A8, blockers);
    println!("{}\n{}", blockers, bitboard);
    assert_eq!(bitboard, BitBoard(144397766876004352));

    let blockers: BitBoard = BitBoard(4503600181022721);
    let bitboard: BitBoard = get_rook_attacks(Square::E4, blockers);
    println!("{}\n{}", blockers, bitboard);
    assert_eq!(bitboard, BitBoard(4521261322473472));
}

#[test]
fn test_get_king_attacks() {
    let attack: BitBoard = get_king_attacks(Square::A2);
    assert_eq!(attack, BitBoard(197123));
    println!("{}", attack);
}

#[test]
fn test_get_knight_attacks() {
    let attack: BitBoard = get_knight_attacks(Square::C1);
    assert_eq!(attack, BitBoard(659712));
    println!("{}", attack);
}

#[test]
fn test_pawn_get_attacks() {
    let square: Square = Square::E3;
    let color: Color = Color::White;
    let pawn_attack: BitBoard = get_pawn_attacks(color, square);
    assert_eq!(pawn_attack, BitBoard(671088640));
    println!("Pawn attacks ({}) from E3: {}", color, pawn_attack);
}

#[test]
fn test_bishop_ray() {
    let square: Square = Square::B6;
    let king_ray: BitBoard = get_bishop_rays(square);
    assert_eq!(king_ray, BitBoard(577868148797087808));
    println!("{}", king_ray);
}

#[test]
fn test_rook_ray() {
    let square: Square = Square::B6;
    let king_ray: BitBoard = get_rook_rays(square);
    assert_eq!(king_ray, BitBoard(144956323094725122));
    println!("{}", king_ray);
}

#[test]
fn test_make_move() {
    let board: Board = Board::default();
    assert_eq!(
        board.to_fen(),
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
    );
    println!("{}", board);
    let mv: Move = Move::new(Square::E2, Square::E4, MoveType::DoublePawn);
    let board: Board = board.make_move(mv);
    assert_eq!(
        board.to_fen(),
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1"
    );
    println!("{}", board);
    let mv: Move = Move::new(Square::C7, Square::C5, MoveType::DoublePawn);
    let board: Board = board.make_move(mv);
    assert_eq!(
        board.to_fen(),
        "rnbqkbnr/pp1ppppp/8/2p5/4P3/8/PPPP1PPP/RNBQKBNR w KQkq c6 0 2"
    );
    println!("{}", board);
    let mv: Move = Move::new(Square::G1, Square::F3, MoveType::Quiet);
    let board: Board = board.make_move(mv);
    assert_eq!(
        board.to_fen(),
        "rnbqkbnr/pp1ppppp/8/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq - 1 2"
    );
    println!("{}", board);
}

#[test]
fn test_null_move() {
    let board: Board = Board::default();
    println!("{}", board);
    let board: Board = board.null_move();
    println!("{}", board);
}

#[test]
fn test_uci_move() {
    let board: Board = Board::default();
    let board: Board = board.make_uci_move("e2e4").unwrap();
    assert_eq!(
        board.to_fen(),
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1"
    );
    println!("{}", board);
}

#[test]
fn test_find_move() {
    let board: Board = Board::default();
    let mv: &str = "d2d4";
    println!("{}", board.find_move(mv).unwrap());
}

#[test]
fn test_default_moves() {
    let board: Board = Board::default();
    let move_list: MoveList = gen_moves::<AllMoves>(&board);
    assert_eq!(move_list.len(), 20);
    for mv in move_list {
        println!("{mv} -> {:?}", mv.get_type());
    }
}

#[test]
fn test_quiet_moves() {
    use std::str::FromStr;

    let board: Board =
        Board::from_str("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1")
            .unwrap();
    let move_list: MoveList = gen_moves::<QuietMoves>(&board);
    assert_eq!(move_list.len(), 40);
    println!("{board}");
    for mv in move_list {
        println!("{mv} -> {:?}", mv.get_type());
    }
}

#[test]
fn test_tactical_moves() {
    use std::str::FromStr;

    let board: Board =
        Board::from_str("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1")
            .unwrap();
    let move_list: MoveList = gen_moves::<TacticalMoves>(&board);
    assert_eq!(move_list.len(), 8);
    println!("{board}");
    for mv in move_list {
        println!("{mv} -> {:?}", mv.get_type());
    }
}

#[test]
fn test_board_from_string() {
    let board: Board =
        Board::from_str("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1")
            .unwrap();
    assert_eq!(board.side(), Color::White);
    assert_eq!(board.enpassant_square, None);
    assert_eq!(board.zobrist(), Zobrist(0x9076b588b1b0450a));
    println!("{}", board);
}

#[test]
fn test_board_default() {
    let board: Board =
        Board::from_str("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap();
    let board_default: Board = Board::default();
    println!("{}", board);
    assert_eq!(board, board_default);
    assert_eq!(board.side(), Color::White);
    assert_eq!(board.enpassant_square, None);
    assert_eq!(board.zobrist(), Zobrist(0xc18ae40f70a32d9b));
}

#[test]
fn test_fen_requires_one_king_per_side() {
    let cases: [(&str, Color); 6] = [
        ("8/8/8/8/8/8/8/8 w - - 0 1", Color::White),
        ("4k3/8/8/8/8/8/8/8 w - - 0 1", Color::White),
        ("4k3/8/8/8/8/8/8/8 b - - 0 1", Color::White),
        ("8/8/8/8/8/8/8/4K3 w - - 0 1", Color::Black),
        ("4k3/8/8/8/8/8/8/K3K3 w - - 0 1", Color::White),
        ("k3k3/8/8/8/8/8/8/4K3 b - - 0 1", Color::Black),
    ];
    for (fen, color) in cases {
        assert_eq!(
            Board::from_str(fen),
            Err(BoardParseError::InvalidKingCount(color)),
            "{fen}"
        );
    }

    assert!(Board::from_str("4k3/8/8/8/8/8/8/4K3 b - - 0 1").is_ok());
    assert_eq!(
        BoardParseError::InvalidKingCount(Color::White).to_string(),
        "White must have exactly one king"
    );
}

#[test]
fn test_fen_requires_consistent_en_passant() {
    let invalid: [&str; 6] = [
        // No pawn to capture
        "4k3/8/8/4P3/8/8/8/4K3 w - d6 0 1",
        "4k3/8/8/8/4p3/8/8/4K3 b - d3 0 1",
        // The piece in front is not an enemy pawn
        "4k3/8/8/3nP3/8/8/8/4K3 w - d6 0 1",
        "4k3/8/8/3PP3/8/8/8/4K3 w - d6 0 1",
        // The en passant square is occupied
        "4k3/8/3n4/3pP3/8/8/8/4K3 w - d6 0 1",
        // Wrong rank for the side to move
        "4k3/8/8/8/3Pp3/8/8/4K3 w - d3 0 1",
    ];
    for fen in invalid {
        assert_eq!(
            Board::from_str(fen),
            Err(BoardParseError::InvalidEnPassantTarget),
            "{fen}"
        );
    }

    let valid: [&str; 3] = [
        "4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1",
        "4k3/8/8/8/3Pp3/8/8/4K3 b - d3 0 1",
        // No pawn can capture en passant, but the double push is consistent
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1",
    ];
    for fen in valid {
        let board: Board = Board::from_str(fen).unwrap();
        assert!(perft(&board, 2) > 0, "{fen}");
    }
}

#[test]
fn test_fen_requires_consistent_castling_rights() {
    let invalid: [(&str, Color); 6] = [
        // Missing rook
        ("4k3/8/8/8/8/8/8/4K3 w K - 0 1", Color::White),
        ("4k3/8/8/8/8/8/8/4K2R w Q - 0 1", Color::White),
        ("4k2r/8/8/8/8/8/8/4K3 b q - 0 1", Color::Black),
        // King away from its initial square
        ("4k3/8/8/8/8/8/8/3K3R w K - 0 1", Color::White),
        // The piece in the corner is not an own rook
        ("4k3/8/8/8/8/8/8/4K2N w K - 0 1", Color::White),
        ("R3k3/8/8/8/8/8/8/4K3 b q - 0 1", Color::Black),
    ];
    for (fen, color) in invalid {
        assert_eq!(
            Board::from_str(fen),
            Err(BoardParseError::InconsistentCastlingRights(color)),
            "{fen}"
        );
    }

    for rights in ["KQkq", "Kq", "Qk", "-"] {
        let fen: String = format!("r3k2r/8/8/8/8/8/8/R3K2R w {rights} - 0 1");
        assert!(Board::from_str(&fen).is_ok(), "{fen}");
    }
}

#[test]
fn test_fen_rejects_opponent_in_check() {
    let invalid: [&str; 6] = [
        "4k3/8/8/8/8/8/8/4RK2 w - - 0 1",
        "4k3/8/8/8/8/8/8/4rK2 b - - 0 1",
        "4k3/8/8/8/B7/8/8/4K3 w - - 0 1",
        "4k3/8/3N4/8/8/8/8/4K3 w - - 0 1",
        "4k3/3P4/8/8/8/8/8/4K3 w - - 0 1",
        // Adjacent kings
        "8/8/8/8/8/8/4k3/4K3 w - - 0 1",
    ];
    for fen in invalid {
        assert_eq!(
            Board::from_str(fen),
            Err(BoardParseError::OpponentInCheck),
            "{fen}"
        );
    }

    // The side to move may be in check
    let board: Board = Board::from_str("4k3/8/8/8/8/8/8/4RK2 b - - 0 1").unwrap();
    assert_eq!(board.side(), Color::Black);
    assert!(!board.checkers.is_empty());
}

#[test]
fn test_fen_requires_eight_ranks() {
    let invalid: [&str; 4] = [
        // Nine ranks: the last one would wrap around to the eighth rank
        "4k3/8/8/8/8/8/8/R3K3/N7 w - - 0 1",
        "4k3/8/8/8/8/8/8/4K3/8 w - - 0 1",
        // Fewer than eight ranks
        "4k3/8/8/8/8/8/4K3 w - - 0 1",
        "k6K w - - 0 1",
    ];
    for fen in invalid {
        assert_eq!(
            Board::from_str(fen),
            Err(BoardParseError::InvalidBoardLayout),
            "{fen}"
        );
    }
}

#[test]
fn test_zobrist_transposition_after_double_push() {
    let play = |moves: &[&str]| -> Board {
        moves.iter().fold(Board::default(), |board, mv| {
            board.make_uci_move(mv).unwrap()
        })
    };

    let a: Board = play(&["e2e4", "e7e5", "g1f3"]);
    let b: Board = play(&["g1f3", "e7e5", "e2e4"]);
    assert_eq!(a.zobrist(), b.zobrist());

    // The en passant square itself is still reported
    assert_eq!(b.enpassant_square, Some(Square::E3));
}

#[test]
fn test_zobrist_includes_capturable_en_passant() {
    let hash = |fen: &str| -> Zobrist { Board::from_str(fen).unwrap().zobrist() };

    // A pawn can capture: the positions are different
    assert_ne!(
        hash("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1"),
        hash("4k3/8/8/3pP3/8/8/8/4K3 w - - 0 1")
    );
    assert_ne!(
        hash("4k3/8/8/8/3Pp3/8/8/4K3 b - d3 0 1"),
        hash("4k3/8/8/8/3Pp3/8/8/4K3 b - - 0 1")
    );
    // No pawn can capture, including across the edge of the board
    assert_eq!(
        hash("4k3/8/8/p6P/8/8/8/4K3 w - a6 0 1"),
        hash("4k3/8/8/p6P/8/8/8/4K3 w - - 0 1")
    );
    assert_eq!(
        hash("4k3/8/8/8/3P1p2/8/8/4K3 b - d3 0 1"),
        hash("4k3/8/8/8/3P1p2/8/8/4K3 b - - 0 1")
    );
}

#[test]
fn test_zobrist_incremental_matches_fen() {
    fn check(board: &Board, depth: usize) {
        let fen: String = board.to_fen().to_string();
        let parsed: Board = Board::from_str(&fen).unwrap();
        assert_eq!(board.zobrist(), parsed.zobrist(), "{fen}");

        if board.checkers.is_empty() {
            let null: Board = board.null_move();
            let null_fen: String = null.to_fen().to_string();
            let parsed: Board = Board::from_str(&null_fen).unwrap();
            assert_eq!(null.zobrist(), parsed.zobrist(), "null move: {null_fen}");
        }

        if depth > 0 {
            for mv in gen_moves::<AllMoves>(board) {
                check(&board.make_move(mv), depth - 1);
            }
        }
    }

    for fen in [
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
        "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
        "4k3/2p1p3/8/3P1P2/3p1p2/8/2P1P3/4K3 b - - 0 1",
    ] {
        check(&Board::from_str(fen).unwrap(), 2);
    }
}
