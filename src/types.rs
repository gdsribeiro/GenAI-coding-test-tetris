pub const BOARD_WIDTH: usize = 10;
pub const BOARD_HEIGHT: usize = 20;
pub const CELL_SIZE: f32 = 30.0;

// Centralization constants
pub const BOARD_PIXEL_WIDTH: f32 = BOARD_WIDTH as f32 * CELL_SIZE;
pub const BOARD_PIXEL_HEIGHT: f32 = BOARD_HEIGHT as f32 * CELL_SIZE;
pub const SCREEN_WIDTH: f32 = 800.0;
pub const SCREEN_HEIGHT: f32 = 600.0;
pub const BOARD_OFFSET_X: f32 = (SCREEN_WIDTH - BOARD_PIXEL_WIDTH) / 2.0 - 100.0; // Slightly left for UI space
pub const BOARD_OFFSET_Y: f32 = (SCREEN_HEIGHT - BOARD_PIXEL_HEIGHT) / 2.0;

#[derive(Clone, Copy, PartialEq)]
pub enum PieceType {
    I, O, T, S, Z, J, L,
}

#[derive(Clone, Copy)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy)]
pub struct Piece {
    pub piece_type: PieceType,
    pub position: Position,
    pub rotation: usize,
}