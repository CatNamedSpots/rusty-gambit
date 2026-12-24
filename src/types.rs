pub struct Square(u8);

pub enum Color {
    White,
    Black,
}

pub enum PieceKind {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

pub struct Piece {
    pub color: Color,
    pub kind: PieceKind,
}
