use crate::Square;

struct BitBoard(u64);

impl BitBoard {}

/// Files and ranks are zero-based. Squares run from a1 (0) to h8 (63).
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
    use super::Square;

    #[test]
    fn all_coordinates_round_trip() {
        for index in 0..64 {
            let square = Square::from_index(index).unwrap();
            assert_eq!(square.index(), index);
            assert_eq!(
                Square::from_file_rank(square.file(), square.rank()),
                Some(square)
            );
            assert_eq!(Square::from_name(&square.name()), Some(square));
        }
    }

    #[test]
    fn ranks_start_at_one_in_names() {
        for (name, index, file, rank) in [("a1", 0, 0, 0), ("e4", 28, 4, 3), ("h8", 63, 7, 7)] {
            let square = Square::from_name(name).unwrap();
            assert_eq!(
                (square.index(), square.file(), square.rank()),
                (index, file, rank)
            );
            assert_eq!(square.name(), name);
        }
    }

    #[test]
    fn invalid_coordinates_never_wrap() {
        for index in 64..=u8::MAX {
            assert_eq!(Square::from_index(index), None);
        }
        for invalid in 8..=u8::MAX {
            assert_eq!(Square::from_file_rank(invalid, 0), None);
            assert_eq!(Square::from_file_rank(0, invalid), None);
        }
        for name in [
            "", "e", "e40", " e4", "e4 ", "E4", "i1", "`1", "a0", "h9", "é",
        ] {
            assert_eq!(Square::from_name(name), None);
        }
    }
}
