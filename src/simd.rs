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

//! AVX-512 kernels.
//!
//! A 512-bit register holds eight bitboards. With one lane per ray direction (or per
//! knight jump), the attacks of a whole set of pieces are computed in every direction at
//! once with a Kogge-Stone occluded fill: no magic lookups, no per-piece loops and no
//! branches. The variable 64-bit rotate (`vprolvq`) is what lets the eight directions
//! share one instruction stream.
//!
//! The fill is the rotate-based generalisation described on the Chess Programming Wiki
//! (<https://www.chessprogramming.org/Kogge-Stone_Algorithm#Generalized_Rays>).
//!
//! Lane layout: lanes 0..4 are the orthogonal directions (N, S, E, W) and lanes 4..8
//! the diagonal directions (NE, NW, SE, SW).
//!
//! This module is only compiled when the `avx512f` target feature is enabled (e.g. with
//! `RUSTFLAGS="-C target-cpu=native"` on an AVX-512 CPU), which makes the intrinsic
//! calls below safe. It requires Rust 1.89 or newer.

#![allow(clippy::incompatible_msrv)]

use core::arch::x86_64::*;

/// Lane mask selecting the diagonal directions.
const DIAGONAL_LANES: __mmask8 = 0xF0;

/// Rotate-left amount of one step in each direction (mod 64).
const STEP: [i64; 8] = [8, 56, 1, 63, 9, 7, 57, 55];

/// Rotate-left amount of two steps in each direction (mod 64).
const STEP2: [i64; 8] = [16, 48, 2, 62, 18, 14, 50, 46];

/// Rotate-left amount of four steps in each direction (mod 64).
const STEP4: [i64; 8] = [32, 32, 4, 60, 36, 28, 36, 28];

/// Squares a one-step rotation may land on without wrapping around the board.
const AVOID_WRAP: [u64; 8] = [
    0xFFFF_FFFF_FFFF_FF00, // N
    0x00FF_FFFF_FFFF_FFFF, // S
    0xFEFE_FEFE_FEFE_FEFE, // E
    0x7F7F_7F7F_7F7F_7F7F, // W
    0xFEFE_FEFE_FEFE_FE00, // NE
    0x7F7F_7F7F_7F7F_7F00, // NW
    0x00FE_FEFE_FEFE_FEFE, // SE
    0x007F_7F7F_7F7F_7F7F, // SW
];

/// Rotate-left amount of each knight jump (mod 64).
const KNIGHT_STEP: [i64; 8] = [17, 15, 10, 6, 58, 54, 49, 47];

/// Squares each knight jump may land on without wrapping around the board.
const KNIGHT_AVOID_WRAP: [u64; 8] = [
    0xFEFE_FEFE_FEFE_0000, // +17: one file right, two ranks up
    0x7F7F_7F7F_7F7F_0000, // +15: one file left, two ranks up
    0xFCFC_FCFC_FCFC_FC00, // +10: two files right, one rank up
    0x3F3F_3F3F_3F3F_3F00, //  +6: two files left, one rank up
    0x00FC_FCFC_FCFC_FCFC, //  -6: two files right, one rank down
    0x003F_3F3F_3F3F_3F3F, // -10: two files left, one rank down
    0x0000_FEFE_FEFE_FEFE, // -15: one file right, two ranks down
    0x0000_7F7F_7F7F_7F7F, // -17: one file left, two ranks down
];

#[inline(always)]
fn load(values: &[i64; 8]) -> __m512i {
    // SAFETY: `values` is a valid, readable array of eight 64-bit integers.
    unsafe { _mm512_loadu_si512(values.as_ptr().cast()) }
}

#[inline(always)]
fn load_u64(values: &[u64; 8]) -> __m512i {
    // SAFETY: `values` is a valid, readable array of eight 64-bit integers.
    unsafe { _mm512_loadu_si512(values.as_ptr().cast()) }
}

#[inline(always)]
fn splat(value: u64) -> __m512i {
    // SAFETY: the module is only compiled with the `avx512f` target feature enabled.
    unsafe { _mm512_set1_epi64(value as i64) }
}

/// Broadcasts `orthogonal` to the orthogonal lanes and `diagonal` to the diagonal lanes.
#[inline(always)]
fn split(orthogonal: u64, diagonal: u64) -> __m512i {
    // SAFETY: the module is only compiled with the `avx512f` target feature enabled.
    unsafe { _mm512_mask_blend_epi64(DIAGONAL_LANES, splat(orthogonal), splat(diagonal)) }
}

/// For each of the eight directions, the squares attacked by the sliders in
/// `generators` (one bitboard per lane) through the `empty` squares. The first blocker
/// of every ray is included.
#[inline(always)]
fn ray_attacks(generators: __m512i, empty: u64) -> __m512i {
    // SAFETY: the module is only compiled with the `avx512f` target feature enabled.
    unsafe {
        let step: __m512i = load(&STEP);
        let step2: __m512i = load(&STEP2);
        let step4: __m512i = load(&STEP4);
        let avoid: __m512i = load_u64(&AVOID_WRAP);

        let mut generators: __m512i = generators;
        let mut propagators: __m512i = _mm512_and_si512(splat(empty), avoid);

        generators = _mm512_or_si512(
            generators,
            _mm512_and_si512(propagators, _mm512_rolv_epi64(generators, step)),
        );
        propagators = _mm512_and_si512(propagators, _mm512_rolv_epi64(propagators, step));
        generators = _mm512_or_si512(
            generators,
            _mm512_and_si512(propagators, _mm512_rolv_epi64(generators, step2)),
        );
        propagators = _mm512_and_si512(propagators, _mm512_rolv_epi64(propagators, step2));
        generators = _mm512_or_si512(
            generators,
            _mm512_and_si512(propagators, _mm512_rolv_epi64(generators, step4)),
        );

        _mm512_and_si512(_mm512_rolv_epi64(generators, step), avoid)
    }
}

/// [`ray_attacks`] for two sets of generators sharing the same `empty` squares: the
/// propagator masks are computed once for both fills.
#[inline(always)]
fn ray_attacks2(a: __m512i, b: __m512i, empty: u64) -> (__m512i, __m512i) {
    // SAFETY: the module is only compiled with the `avx512f` target feature enabled.
    unsafe {
        let step: __m512i = load(&STEP);
        let step2: __m512i = load(&STEP2);
        let step4: __m512i = load(&STEP4);
        let avoid: __m512i = load_u64(&AVOID_WRAP);

        let (mut a, mut b): (__m512i, __m512i) = (a, b);
        let mut propagators: __m512i = _mm512_and_si512(splat(empty), avoid);

        a = _mm512_or_si512(a, _mm512_and_si512(propagators, _mm512_rolv_epi64(a, step)));
        b = _mm512_or_si512(b, _mm512_and_si512(propagators, _mm512_rolv_epi64(b, step)));
        propagators = _mm512_and_si512(propagators, _mm512_rolv_epi64(propagators, step));
        a = _mm512_or_si512(
            a,
            _mm512_and_si512(propagators, _mm512_rolv_epi64(a, step2)),
        );
        b = _mm512_or_si512(
            b,
            _mm512_and_si512(propagators, _mm512_rolv_epi64(b, step2)),
        );
        propagators = _mm512_and_si512(propagators, _mm512_rolv_epi64(propagators, step2));
        a = _mm512_or_si512(
            a,
            _mm512_and_si512(propagators, _mm512_rolv_epi64(a, step4)),
        );
        b = _mm512_or_si512(
            b,
            _mm512_and_si512(propagators, _mm512_rolv_epi64(b, step4)),
        );

        (
            _mm512_and_si512(_mm512_rolv_epi64(a, step), avoid),
            _mm512_and_si512(_mm512_rolv_epi64(b, step), avoid),
        )
    }
}

/// The squares attacked by `knights`, one jump direction per lane.
#[inline(always)]
fn knight_attacks(knights: u64) -> __m512i {
    // SAFETY: the module is only compiled with the `avx512f` target feature enabled.
    unsafe {
        _mm512_and_si512(
            _mm512_rolv_epi64(splat(knights), load(&KNIGHT_STEP)),
            load_u64(&KNIGHT_AVOID_WRAP),
        )
    }
}

/// Total number of set bits over the lanes of `a` and `b`.
#[inline(always)]
fn count_bits(a: __m512i, b: __m512i) -> u64 {
    #[cfg(target_feature = "avx512vpopcntdq")]
    // SAFETY: the `avx512f` and `avx512vpopcntdq` target features are enabled.
    unsafe {
        _mm512_reduce_add_epi64(_mm512_add_epi64(
            _mm512_popcnt_epi64(a),
            _mm512_popcnt_epi64(b),
        )) as u64
    }
    #[cfg(not(target_feature = "avx512vpopcntdq"))]
    {
        // SAFETY: `__m512i` and `[u64; 8]` have the same size and any bit pattern is valid.
        let (a, b): ([u64; 8], [u64; 8]) =
            unsafe { (core::mem::transmute(a), core::mem::transmute(b)) };
        a.iter()
            .chain(b.iter())
            .map(|lane| lane.count_ones() as u64)
            .sum()
    }
}

/// Union of the squares attacked by the orthogonal sliders `rooks`, the diagonal
/// sliders `bishops` (queens belong to both) and the `knights`, with `empty` as the
/// empty squares. Attacked occupied squares (first blockers) are included.
#[inline(always)]
pub(crate) fn attack_map(rooks: u64, bishops: u64, knights: u64, empty: u64) -> u64 {
    // SAFETY: the module is only compiled with the `avx512f` target feature enabled.
    unsafe {
        let attacks: __m512i = _mm512_or_si512(
            ray_attacks(split(rooks, bishops), empty),
            knight_attacks(knights),
        );
        _mm512_reduce_or_epi64(attacks) as u64
    }
}

/// Number of moves of the orthogonal sliders `rooks`, the diagonal sliders `bishops`
/// and the `knights` to the `targets` squares, with `empty` as the empty squares.
///
/// The pieces must not be pinned. The count is exact: in a given direction the rays of
/// two different pieces never share a square (a ray stops at the first occupied one),
/// and a given knight jump moves every knight by the same offset.
#[inline(always)]
pub(crate) fn count_moves(rooks: u64, bishops: u64, knights: u64, empty: u64, targets: u64) -> u64 {
    // SAFETY: the module is only compiled with the `avx512f` target feature enabled.
    unsafe {
        let targets: __m512i = splat(targets);
        // Slider and knight lanes may share squares, so they are counted separately.
        count_bits(
            _mm512_and_si512(ray_attacks(split(rooks, bishops), empty), targets),
            _mm512_and_si512(knight_attacks(knights), targets),
        )
    }
}

/// [`attack_map`] of the enemy pieces and [`count_moves`] of our non-pinned pieces in one
/// pass, when both use the same `empty` squares (i.e. when we are not in check, so the
/// king never needs to be transparent to enemy rays).
#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub(crate) fn attack_map_and_count(
    enemy_rooks: u64,
    enemy_bishops: u64,
    enemy_knights: u64,
    rooks: u64,
    bishops: u64,
    knights: u64,
    empty: u64,
    targets: u64,
) -> (u64, u64) {
    // SAFETY: the module is only compiled with the `avx512f` target feature enabled.
    unsafe {
        let (enemy, ours) = ray_attacks2(
            split(enemy_rooks, enemy_bishops),
            split(rooks, bishops),
            empty,
        );
        let attacks: u64 =
            _mm512_reduce_or_epi64(_mm512_or_si512(enemy, knight_attacks(enemy_knights))) as u64;
        let targets: __m512i = splat(targets);
        let count: u64 = count_bits(
            _mm512_and_si512(ours, targets),
            _mm512_and_si512(knight_attacks(knights), targets),
        );
        (attacks, count)
    }
}

/// The attacks of the enemy pieces (unreduced: OR the lanes with [`reduce`] to get the
/// [`attack_map`]) and the rays of our sliders (one direction per lane), computed in
/// one pass sharing the `empty` squares.
#[inline(always)]
pub(crate) fn attacks_and_rays(
    enemy_rooks: u64,
    enemy_bishops: u64,
    enemy_knights: u64,
    rooks: u64,
    bishops: u64,
    empty: u64,
) -> (__m512i, __m512i) {
    // SAFETY: the module is only compiled with the `avx512f` target feature enabled.
    unsafe {
        let (enemy, ours) = ray_attacks2(
            split(enemy_rooks, enemy_bishops),
            split(rooks, bishops),
            empty,
        );
        (_mm512_or_si512(enemy, knight_attacks(enemy_knights)), ours)
    }
}

/// Whether any lane of `attacks` intersects `mask` (cheaper than reducing first).
#[inline(always)]
pub(crate) fn hits(attacks: __m512i, mask: u64) -> bool {
    // SAFETY: the module is only compiled with the `avx512f` target feature enabled.
    unsafe { _mm512_test_epi64_mask(attacks, splat(mask)) != 0 }
}

/// ORs the lanes of `attacks` together.
#[inline(always)]
pub(crate) fn reduce(attacks: __m512i) -> u64 {
    // SAFETY: the module is only compiled with the `avx512f` target feature enabled.
    unsafe { _mm512_reduce_or_epi64(attacks) as u64 }
}

/// Number of moves to `targets` given slider `rays` (from [`attacks_and_rays`]) and
/// the non-pinned `knights`.
#[inline(always)]
pub(crate) fn count_rays_and_knights(rays: __m512i, knights: u64, targets: u64) -> u64 {
    // SAFETY: the module is only compiled with the `avx512f` target feature enabled.
    unsafe {
        let targets: __m512i = splat(targets);
        count_bits(
            _mm512_and_si512(rays, targets),
            _mm512_and_si512(knight_attacks(knights), targets),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BitBoard, Square, get_bishop_attacks, get_knight_attacks, get_rook_attacks};

    /// Small xorshift generator for reproducible occupancies.
    fn next(state: &mut u64) -> u64 {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        *state
    }

    #[test]
    fn kernels_match_lookup_tables() {
        let mut state: u64 = 0x9E37_79B9_7F4A_7C15;
        for _ in 0..2_000 {
            let occupied: u64 = next(&mut state) & next(&mut state);
            for index in 0..Square::NUM_SQUARES {
                let square: Square = Square::from_index(index);
                let piece: u64 = 1 << index;
                let occ: BitBoard = BitBoard(occupied | piece);

                let rook: u64 = get_rook_attacks(square, occ).0;
                let bishop: u64 = get_bishop_attacks(square, occ).0;
                let knight: u64 = get_knight_attacks(square).0;

                assert_eq!(attack_map(piece, 0, 0, !occ.0), rook);
                assert_eq!(attack_map(0, piece, 0, !occ.0), bishop);
                assert_eq!(attack_map(0, 0, piece, !occ.0), knight);

                let targets: u64 = next(&mut state);
                assert_eq!(
                    count_moves(piece, piece, piece, !occ.0, targets),
                    ((rook & targets).count_ones()
                        + (bishop & targets).count_ones()
                        + (knight & targets).count_ones()) as u64
                );
            }
        }
    }
}
