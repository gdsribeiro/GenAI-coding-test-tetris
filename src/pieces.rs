use macroquad::prelude::*;
use crate::types::PieceType;

impl PieceType {
    pub fn get_shape(&self, rotation: usize) -> Vec<Vec<bool>> {
        match self {
            PieceType::I => match rotation % 2 {
                0 => vec![
                    vec![true, true, true, true]
                ],
                _ => vec![
                    vec![true],
                    vec![true],
                    vec![true],
                    vec![true],
                ],
            },
            PieceType::O => vec![
                vec![true, true],
                vec![true, true],
            ],
            PieceType::T => match rotation % 4 {
                0 => vec![
                    vec![false, true, false],
                    vec![true, true, true],
                ],
                1 => vec![
                    vec![true, false],
                    vec![true, true],
                    vec![true, false],
                ],
                2 => vec![
                    vec![true, true, true],
                    vec![false, true, false],
                ],
                _ => vec![
                    vec![false, true],
                    vec![true, true],
                    vec![false, true],
                ],
            },
            PieceType::S => match rotation % 2 {
                0 => vec![
                    vec![false, true, true],
                    vec![true, true, false],
                ],
                _ => vec![
                    vec![true, false],
                    vec![true, true],
                    vec![false, true],
                ],
            },
            PieceType::Z => match rotation % 2 {
                0 => vec![
                    vec![true, true, false],
                    vec![false, true, true],
                ],
                _ => vec![
                    vec![false, true],
                    vec![true, true],
                    vec![true, false],
                ],
            },
            PieceType::J => match rotation % 4 {
                0 => vec![
                    vec![true, false, false],
                    vec![true, true, true],
                ],
                1 => vec![
                    vec![true, true],
                    vec![true, false],
                    vec![true, false],
                ],
                2 => vec![
                    vec![true, true, true],
                    vec![false, false, true],
                ],
                _ => vec![
                    vec![false, true],
                    vec![false, true],
                    vec![true, true],
                ],
            },
            PieceType::L => match rotation % 4 {
                0 => vec![
                    vec![false, false, true],
                    vec![true, true, true],
                ],
                1 => vec![
                    vec![true, false],
                    vec![true, false],
                    vec![true, true],
                ],
                2 => vec![
                    vec![true, true, true],
                    vec![true, false, false],
                ],
                _ => vec![
                    vec![true, true],
                    vec![false, true],
                    vec![false, true],
                ],
            },
        }
    }

    pub fn get_color(&self) -> Color {
        match self {
            PieceType::I => SKYBLUE,
            PieceType::O => YELLOW,
            PieceType::T => PURPLE,
            PieceType::S => GREEN,
            PieceType::Z => RED,
            PieceType::J => BLUE,
            PieceType::L => ORANGE,
        }
    }
}