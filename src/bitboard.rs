use crate::Square;
use std::iter::FusedIterator;
use std::ops::{BitAnd, BitOr, BitXor, Not};

/// A set of squares with one bit per square index.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BitBoard(u64);

impl BitBoard {
    pub const fn empty() -> Self {
        Self(0)
    }

    pub const fn full() -> Self {
        Self(u64::MAX)
    }

    pub const fn single(square: Square) -> Self {
        Self(1u64 << square.index())
    }

    pub const fn contains(self, square: Square) -> bool {
        self.0 & Self::single(square).0 != 0
    }

    pub const fn count(self) -> u32 {
        self.0.count_ones()
    }

    pub fn add(&mut self, square: Square) {
        self.0 |= Self::single(square).0;
    }

    pub fn remove(&mut self, square: Square) {
        self.0 &= !Self::single(square).0;
    }

    const FILE_A: u64 = 0x0101_0101_0101_0101;
    const FILE_H: u64 = Self::FILE_A << 7;

    pub const fn north(self) -> Self {
        Self(self.0 << 8)
    }

    pub const fn south(self) -> Self {
        Self(self.0 >> 8)
    }

    pub const fn east(self) -> Self {
        Self((self.0 & !Self::FILE_H) << 1)
    }

    pub const fn west(self) -> Self {
        Self((self.0 & !Self::FILE_A) >> 1)
    }

    pub const fn north_east(self) -> Self {
        self.north().east()
    }

    pub const fn north_west(self) -> Self {
        self.north().west()
    }

    pub const fn south_east(self) -> Self {
        self.south().east()
    }

    pub const fn south_west(self) -> Self {
        self.south().west()
    }

    /// Visits the included squares in increasing index order.
    pub fn iter(&self) -> Squares {
        Squares(self.0)
    }
}

pub struct Squares(u64);

impl Iterator for Squares {
    type Item = Square;

    fn next(&mut self) -> Option<Square> {
        if self.0 == 0 {
            return None;
        }
        let index = self.0.trailing_zeros() as u8;
        self.0 &= self.0 - 1; // Clear the lowest set bit.
        Square::from_index(index)
    }
}

impl FusedIterator for Squares {}

impl IntoIterator for BitBoard {
    type Item = Square;
    type IntoIter = Squares;

    fn into_iter(self) -> Squares {
        self.iter()
    }
}

impl BitOr for BitBoard {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl BitAnd for BitBoard {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self {
        Self(self.0 & rhs.0)
    }
}

impl BitXor for BitBoard {
    type Output = Self;

    fn bitxor(self, rhs: Self) -> Self {
        Self(self.0 ^ rhs.0)
    }
}

impl Not for BitBoard {
    type Output = Self;

    fn not(self) -> Self {
        Self(!self.0)
    }
}

/// Files and ranks are zero-based. Squares run from a1 (0) to h8 (63).
/// Square represnts one bit
impl Square {
    pub const fn from_file_rank(file: u8, rank: u8) -> Option<Self> {
        if file >= 8 || rank >= 8 {
            return None;
        }
        Self::from_index(rank * 8 + file)
    }

    pub const fn file(self) -> u8 {
        self.index() % 8
    }

    pub const fn rank(self) -> u8 {
        self.index() / 8
    }

    /// Accepts exactly one lowercase file and one rank digit.
    pub fn from_name(name: &str) -> Option<Self> {
        match name.as_bytes() {
            [file @ b'a'..=b'h', rank @ b'1'..=b'8'] => {
                Self::from_file_rank(file - b'a', rank - b'1')
            }
            _ => None,
        }
    }

    pub fn name(self) -> String {
        let file = char::from(b'a' + self.file());
        let rank = char::from(b'1' + self.rank());
        format!("{file}{rank}")
    }
}

#[cfg(test)]
mod tests {
    use super::{BitBoard, Square};

    #[test]
    fn shifts_match_coordinate_steps() {
        for index in 0..64 {
            let square = Square::from_index(index).unwrap();
            let board = BitBoard::single(square);
            for (shifted, dx, dy) in [
                (board.north(), 0, 1),
                (board.south(), 0, -1),
                (board.east(), 1, 0),
                (board.west(), -1, 0),
                (board.north_east(), 1, 1),
                (board.north_west(), -1, 1),
                (board.south_east(), 1, -1),
                (board.south_west(), -1, -1),
            ] {
                let file = square.file() as i8 + dx;
                let rank = square.rank() as i8 + dy;
                let expected = Square::from_file_rank(file as u8, rank as u8)
                    .map(BitBoard::single)
                    .unwrap_or_default();
                assert_eq!(shifted, expected, "index {index}, step ({dx}, {dy})");
            }
        }
        assert_eq!(BitBoard::full().east().count(), 56);
        assert_eq!(BitBoard::full().south_west().count(), 49);
    }

    #[test]
    fn iteration_is_ordered_and_stays_finished() {
        let mut board = BitBoard::empty();
        for index in [63, 28, 0, 7] {
            board.add(Square::from_index(index).unwrap());
        }
        let mut squares = board.iter();
        assert_eq!(
            squares.by_ref().map(Square::index).collect::<Vec<_>>(),
            [0, 7, 28, 63]
        );
        assert_eq!(squares.next(), None);
        assert_eq!(squares.next(), None);
        assert_eq!(BitBoard::empty().iter().next(), None);
        assert!(BitBoard::full().into_iter().map(Square::index).eq(0..64));
    }

    #[test]
    fn overlapping_sets() {
        let a1 = Square::from_name("a1").unwrap();
        let e4 = Square::from_name("e4").unwrap();
        let h8 = Square::from_name("h8").unwrap();
        let mut left = BitBoard::single(a1);
        left.add(e4);
        let mut right = BitBoard::single(h8);
        right.add(e4);

        let mut either = left;
        either.add(h8);
        assert_eq!(left | right, either);
        assert_eq!(left & right, BitBoard::single(e4));
        either.remove(e4);
        assert_eq!(left ^ right, either);
    }

    #[test]
    fn complement_covers_all_64_squares() {
        assert_eq!(!BitBoard::empty(), BitBoard::full());
        assert_eq!(!BitBoard::full(), BitBoard::empty());
        let h8 = Square::from_name("h8").unwrap();
        let outside = !BitBoard::single(h8);
        assert_eq!(outside.count(), 63);
        assert!(!outside.contains(h8));
    }

    #[test]
    fn square_set_constructors() {
        assert_eq!(BitBoard::empty().count(), 0);
        assert_eq!(BitBoard::full().count(), 64);
        for index in 0..64 {
            let square = Square::from_index(index).unwrap();
            assert!(!BitBoard::empty().contains(square));
            assert!(BitBoard::full().contains(square));
            let single = BitBoard::single(square);
            assert_eq!(single.count(), 1);
            assert!(single.contains(square));
        }
    }

    #[test]
    fn repeated_updates_preserve_other_squares() {
        let mut board = BitBoard::empty();
        for index in 0..64 {
            let square = Square::from_index(index).unwrap();
            board.add(square);
            assert!(board.contains(square));
            assert_eq!(board.count(), u32::from(index) + 1);
            let before = board;
            board.add(square);
            assert_eq!(board, before);
        }
        assert_eq!(board, BitBoard::full());
        for index in 0..64 {
            let square = Square::from_index(index).unwrap();
            board.remove(square);
            assert!(!board.contains(square));
            assert_eq!(board.count(), 63 - u32::from(index));
            let before = board;
            board.remove(square);
            assert_eq!(board, before);
        }
        assert_eq!(board, BitBoard::empty());
    }

    const NAMES: [[&str; 8]; 8] = [
        ["a1", "b1", "c1", "d1", "e1", "f1", "g1", "h1"],
        ["a2", "b2", "c2", "d2", "e2", "f2", "g2", "h2"],
        ["a3", "b3", "c3", "d3", "e3", "f3", "g3", "h3"],
        ["a4", "b4", "c4", "d4", "e4", "f4", "g4", "h4"],
        ["a5", "b5", "c5", "d5", "e5", "f5", "g5", "h5"],
        ["a6", "b6", "c6", "d6", "e6", "f6", "g6", "h6"],
        ["a7", "b7", "c7", "d7", "e7", "f7", "g7", "h7"],
        ["a8", "b8", "c8", "d8", "e8", "f8", "g8", "h8"],
    ];

    #[test]
    fn reference_single_square_masks() {
        for (name, index, mask) in [
            ("a1", 0, 0x0000_0000_0000_0001),
            ("h1", 7, 0x80),
            ("a2", 8, 0x100),
            ("e4", 28, 0x0000_0000_1000_0000),
            ("h8", 63, 0x8000_0000_0000_0000),
        ] {
            let square = Square::from_name(name).unwrap();
            assert_eq!(square.index(), index, "{name}");
            assert_eq!(BitBoard::single(square).0, mask, "{name}");
        }
    }

    #[test]
    fn reference_file_rank_and_diagonal_masks() {
        for (names, mask) in [
            ("a1 a2 a3 a4 a5 a6 a7 a8", 0x0101_0101_0101_0101),
            ("a4 b4 c4 d4 e4 f4 g4 h4", 0x0000_0000_FF00_0000),
            ("a1 b2 c3 d4 e5 f6 g7 h8", 0x8040_2010_0804_0201),
        ] {
            let mut board = BitBoard::empty();
            for name in names.split_whitespace() {
                board.add(Square::from_name(name).unwrap());
            }
            assert_eq!(board.0, mask, "{names}");
        }
    }

    #[test]
    fn c01_indices_match_distinct_reference_squares() {
        let mut seen = std::collections::HashSet::new();
        for (index, name) in (0u8..64).zip(NAMES.into_iter().flatten()) {
            let square = Square::from_index(index).unwrap();
            assert_eq!(square.index(), index);
            assert_eq!(square.file(), name.as_bytes()[0] - b'a');
            assert_eq!(square.rank(), name.as_bytes()[1] - b'1');
            assert_eq!(square.name(), name);
            assert!(seen.insert(square), "duplicate at {index}");
        }
        assert_eq!(seen.len(), 64);
    }

    #[test]
    fn c02_pairs_and_names_match_reference_indices() {
        for (rank, row) in NAMES.into_iter().enumerate() {
            for (file, name) in row.into_iter().enumerate() {
                let index = (rank * 8 + file) as u8;
                let expected = Square::from_index(index).unwrap();
                let pair = Square::from_file_rank(file as u8, rank as u8).unwrap();
                let parsed = Square::from_name(name).unwrap();
                for square in [pair, parsed] {
                    assert_eq!(square.index(), index, "{name}");
                    assert_eq!(square, expected, "{name}");
                }
            }
        }
    }

    #[test]
    fn c03_all_coordinates_round_trip() {
        for (index, name) in (0u8..64).zip(NAMES.into_iter().flatten()) {
            let square = Square::from_index(index).unwrap();
            assert_eq!(Square::from_index(square.index()), Some(square));
            assert_eq!(
                Square::from_file_rank(square.file(), square.rank()),
                Some(square)
            );
            assert_eq!(square.name(), name);
            assert_eq!(Square::from_name(&square.name()), Some(square));
        }
    }

    #[test]
    fn c04_reject_invalid_indices() {
        for index in 64..=u8::MAX {
            assert_eq!(Square::from_index(index), None, "{index}");
        }
    }

    #[test]
    fn c05_reject_invalid_files_and_ranks() {
        for invalid in 8..=u8::MAX {
            for valid in 0..8 {
                assert_eq!(
                    Square::from_file_rank(invalid, valid),
                    None,
                    "{invalid}, {valid}"
                );
                assert_eq!(
                    Square::from_file_rank(valid, invalid),
                    None,
                    "{valid}, {invalid}"
                );
            }
        }
    }

    #[test]
    fn c06_reject_malformed_names() {
        for name in [
            "", "a", "1", "1a", "i1", "a0", "h9", "a10", "e2e4", "é4", "e", "e40", " e4", "e4 ",
            "e4\n", "\te4", "E4", "`1", "é",
        ] {
            assert_eq!(Square::from_name(name), None, "{name:?}");
        }
    }
}
