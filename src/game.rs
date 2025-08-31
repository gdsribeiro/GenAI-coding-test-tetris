use macroquad::prelude::*;
use crate::types::*;
use rand;

pub struct GameState {
    pub board: [[bool; BOARD_WIDTH]; BOARD_HEIGHT],
    pub current_piece: Option<Piece>,
    pub score: u32,
    pub drop_timer: f32,
    pub drop_interval: f32,
    pub game_over: bool,
    pub lines_cleared: u32,
    pub level: u32,
    pub initial_drop_interval: f32,
    // Input repeat for horizontal movement
    pub left_repeat_timer: f32,
    pub right_repeat_timer: f32,
    pub input_repeat_delay: f32,
    pub input_repeat_interval: f32,
}

impl GameState {
    pub fn new() -> Self {
        Self {
            board: [[false; BOARD_WIDTH]; BOARD_HEIGHT],
            current_piece: None,
            score: 0,
            drop_timer: 0.0,
            drop_interval: 1.0,
            game_over: false,
            lines_cleared: 0,
            level: 1,
            initial_drop_interval: 1.0,
            left_repeat_timer: 0.0,
            right_repeat_timer: 0.0,
            input_repeat_delay: 0.15,  // Initial delay before repeat starts
            input_repeat_interval: 0.05, // Interval between repeats
        }
    }

    pub fn spawn_piece(&mut self) {
        if self.game_over {
            return;
        }
        
        let pieces = [
            PieceType::I, PieceType::O, PieceType::T, 
            PieceType::S, PieceType::Z, PieceType::J, PieceType::L
        ];
        let piece_type = pieces[rand::gen_range(0, pieces.len())];
        
        let new_piece = Piece {
            piece_type,
            position: Position { x: 4, y: 0 },
            rotation: 0,
        };
        
        // Check if we can place the new piece at spawn position
        if !self.can_place_piece(&new_piece, 0, 0) {
            self.game_over = true;
            return;
        }
        
        self.current_piece = Some(new_piece);
    }

    pub fn can_place_piece(&self, piece: &Piece, offset_x: i32, offset_y: i32) -> bool {
        let shape = piece.piece_type.get_shape(piece.rotation);
        
        for (dy, row) in shape.iter().enumerate() {
            for (dx, &cell) in row.iter().enumerate() {
                if cell {
                    let x = piece.position.x + dx as i32 + offset_x;
                    let y = piece.position.y + dy as i32 + offset_y;
                    
                    if x < 0 || x >= BOARD_WIDTH as i32 || y >= BOARD_HEIGHT as i32 {
                        return false;
                    }
                    
                    if y >= 0 && self.board[y as usize][x as usize] {
                        return false;
                    }
                }
            }
        }
        true
    }

    pub fn place_piece(&mut self) {
        if let Some(piece) = &self.current_piece {
            let shape = piece.piece_type.get_shape(piece.rotation);
            
            for (dy, row) in shape.iter().enumerate() {
                for (dx, &cell) in row.iter().enumerate() {
                    if cell {
                        let x = piece.position.x + dx as i32;
                        let y = piece.position.y + dy as i32;
                        
                        if y >= 0 && y < BOARD_HEIGHT as i32 && x >= 0 && x < BOARD_WIDTH as i32 {
                            self.board[y as usize][x as usize] = true;
                        }
                    }
                }
            }
        }
        self.current_piece = None;
    }

    pub fn clear_lines(&mut self) {
        let mut lines_cleared_now = 0;
        let mut y = BOARD_HEIGHT;
        
        while y > 0 {
            y -= 1;
            if self.board[y].iter().all(|&cell| cell) {
                // Remove the completed line
                for move_y in (1..=y).rev() {
                    self.board[move_y] = self.board[move_y - 1];
                }
                self.board[0] = [false; BOARD_WIDTH];
                lines_cleared_now += 1;
                y += 1; // Check the same position again since we moved lines down
            }
        }
        
        if lines_cleared_now > 0 {
            // Update total lines cleared
            self.lines_cleared += lines_cleared_now;
            
            // Calculate score bonus for multiple lines
            let score_bonus = match lines_cleared_now {
                1 => 100,
                2 => 300,
                3 => 500,
                4 => 800, // Tetris!
                _ => lines_cleared_now * 100,
            };
            self.score += score_bonus * self.level;
            
            // Increase difficulty every 10 lines
            let new_level = (self.lines_cleared / 10) + 1;
            if new_level > self.level {
                self.level = new_level;
                // Increase speed by reducing drop interval
                self.drop_interval = (self.initial_drop_interval * 0.8_f32.powf((self.level - 1) as f32)).max(0.05);
            }
        }
    }

    pub fn move_piece(&mut self, dx: i32, dy: i32) -> bool {
        if let Some(piece) = &self.current_piece {
            if self.can_place_piece(piece, dx, dy) {
                self.current_piece.as_mut().unwrap().position.x += dx;
                self.current_piece.as_mut().unwrap().position.y += dy;
                return true;
            }
        }
        false
    }

    pub fn rotate_piece(&mut self) {
        if let Some(mut piece) = self.current_piece {
            let _old_rotation = piece.rotation;
            piece.rotation = (piece.rotation + 1) % 4;
            
            if self.can_place_piece(&piece, 0, 0) {
                self.current_piece = Some(piece);
            }
        }
    }

    pub fn hard_drop(&mut self) {
        if self.current_piece.is_some() {
            let mut drop_distance = 0;
            
            // Keep moving down until we can't
            while self.move_piece(0, 1) {
                drop_distance += 1;
            }
            
            // Add bonus points for hard drop
            self.score += drop_distance as u32 * 2;
            
            // Place the piece immediately
            self.place_piece();
            self.clear_lines();
            self.spawn_piece();
            
            // Reset drop timer to prevent double drop
            self.drop_timer = 0.0;
        }
    }

    pub fn get_ghost_piece_position(&self) -> Option<Position> {
        if let Some(piece) = &self.current_piece {
            let mut ghost_piece = *piece;
            
            // Move down until we can't place the piece anymore
            while self.can_place_piece(&ghost_piece, 0, 1) {
                ghost_piece.position.y += 1;
            }
            
            Some(ghost_piece.position)
        } else {
            None
        }
    }

    pub fn update(&mut self, dt: f32) {
        if self.game_over {
            return;
        }
        
        self.drop_timer += dt;
        
        if self.drop_timer >= self.drop_interval {
            self.drop_timer = 0.0;
            
            if let Some(_) = &self.current_piece {
                if !self.move_piece(0, 1) {
                    self.place_piece();
                    self.clear_lines();
                    self.spawn_piece();
                }
            } else {
                self.spawn_piece();
            }
        }
    }

    pub fn handle_input(&mut self, dt: f32) {
        if self.game_over {
            if is_key_pressed(KeyCode::R) || is_key_pressed(KeyCode::Enter) {
                self.restart();
            }
            return;
        }
        
        // Handle horizontal movement with repeat
        let left_down = is_key_down(KeyCode::Left);
        let right_down = is_key_down(KeyCode::Right);
        
        // Left movement
        if left_down {
            if is_key_pressed(KeyCode::Left) {
                // First press
                self.move_piece(-1, 0);
                self.left_repeat_timer = 0.0;
            } else {
                // Held down
                self.left_repeat_timer += dt;
                if self.left_repeat_timer >= self.input_repeat_delay {
                    self.move_piece(-1, 0);
                    self.left_repeat_timer = self.input_repeat_delay - self.input_repeat_interval;
                }
            }
        } else {
            self.left_repeat_timer = 0.0;
        }
        
        // Right movement
        if right_down {
            if is_key_pressed(KeyCode::Right) {
                // First press
                self.move_piece(1, 0);
                self.right_repeat_timer = 0.0;
            } else {
                // Held down
                self.right_repeat_timer += dt;
                if self.right_repeat_timer >= self.input_repeat_delay {
                    self.move_piece(1, 0);
                    self.right_repeat_timer = self.input_repeat_delay - self.input_repeat_interval;
                }
            }
        } else {
            self.right_repeat_timer = 0.0;
        }
        
        // Other controls (press only)
        if is_key_pressed(KeyCode::Down) {
            self.hard_drop();
        }
        if is_key_pressed(KeyCode::Space) {
            self.rotate_piece();
        }
    }

    pub fn restart(&mut self) {
        self.board = [[false; BOARD_WIDTH]; BOARD_HEIGHT];
        self.current_piece = None;
        self.score = 0;
        self.drop_timer = 0.0;
        self.drop_interval = self.initial_drop_interval;
        self.game_over = false;
        self.lines_cleared = 0;
        self.level = 1;
        self.left_repeat_timer = 0.0;
        self.right_repeat_timer = 0.0;
        self.spawn_piece();
    }

    pub fn draw(&self) {
        clear_background(BLACK);
        
        // Draw board
        for y in 0..BOARD_HEIGHT {
            for x in 0..BOARD_WIDTH {
                let screen_x = BOARD_OFFSET_X + x as f32 * CELL_SIZE;
                let screen_y = BOARD_OFFSET_Y + y as f32 * CELL_SIZE;
                
                if self.board[y][x] {
                    draw_rectangle(screen_x, screen_y, CELL_SIZE, CELL_SIZE, WHITE);
                }
                
                draw_rectangle_lines(screen_x, screen_y, CELL_SIZE, CELL_SIZE, 1.0, GRAY);
            }
        }
        
        // Draw ghost piece (preview)
        if let Some(piece) = &self.current_piece {
            if let Some(ghost_pos) = self.get_ghost_piece_position() {
                let shape = piece.piece_type.get_shape(piece.rotation);
                let mut ghost_fill_color = piece.piece_type.get_color();
                ghost_fill_color.a = 0.15; // Semi-transparent fill
                let ghost_outline_color = Color::new(1.0, 1.0, 1.0, 0.8); // White outline with transparency
                
                for (dy, row) in shape.iter().enumerate() {
                    for (dx, &cell) in row.iter().enumerate() {
                        if cell {
                            let x = ghost_pos.x + dx as i32;
                            let y = ghost_pos.y + dy as i32;
                            
                            if x >= 0 && x < BOARD_WIDTH as i32 && y >= 0 && y < BOARD_HEIGHT as i32 {
                                let screen_x = BOARD_OFFSET_X + x as f32 * CELL_SIZE;
                                let screen_y = BOARD_OFFSET_Y + y as f32 * CELL_SIZE;
                                
                                // Only draw ghost if it's not overlapping with current piece
                                if y != piece.position.y + dy as i32 || x != piece.position.x + dx as i32 {
                                    // Draw semi-transparent fill
                                    draw_rectangle(screen_x, screen_y, CELL_SIZE, CELL_SIZE, ghost_fill_color);
                                    // Draw strong white outline
                                    draw_rectangle_lines(screen_x, screen_y, CELL_SIZE, CELL_SIZE, 3.0, ghost_outline_color);
                                    // Draw inner dashed pattern for better visibility
                                    draw_rectangle_lines(screen_x + 4.0, screen_y + 4.0, CELL_SIZE - 8.0, CELL_SIZE - 8.0, 1.0, ghost_outline_color);
                                }
                            }
                        }
                    }
                }
            }
        }

        // Draw current piece
        if let Some(piece) = &self.current_piece {
            let shape = piece.piece_type.get_shape(piece.rotation);
            let color = piece.piece_type.get_color();
            
            for (dy, row) in shape.iter().enumerate() {
                for (dx, &cell) in row.iter().enumerate() {
                    if cell {
                        let x = piece.position.x + dx as i32;
                        let y = piece.position.y + dy as i32;
                        
                        if x >= 0 && x < BOARD_WIDTH as i32 && y >= 0 && y < BOARD_HEIGHT as i32 {
                            let screen_x = BOARD_OFFSET_X + x as f32 * CELL_SIZE;
                            let screen_y = BOARD_OFFSET_Y + y as f32 * CELL_SIZE;
                            
                            draw_rectangle(screen_x, screen_y, CELL_SIZE, CELL_SIZE, color);
                            draw_rectangle_lines(screen_x, screen_y, CELL_SIZE, CELL_SIZE, 1.0, WHITE);
                        }
                    }
                }
            }
        }
        
        // Calculate UI position (right side of board)
        let ui_x = BOARD_OFFSET_X + BOARD_PIXEL_WIDTH + 20.0;
        
        // Draw game stats
        draw_text(&format!("Score: {}", self.score), ui_x, 100.0, 30.0, WHITE);
        draw_text(&format!("Level: {}", self.level), ui_x, 140.0, 24.0, YELLOW);
        draw_text(&format!("Lines: {}", self.lines_cleared), ui_x, 175.0, 20.0, LIGHTGRAY);
        
        // Draw game over screen if needed
        if self.game_over {
            // Semi-transparent overlay
            draw_rectangle(0.0, 0.0, 800.0, 600.0, Color::new(0.0, 0.0, 0.0, 0.8));
            
            // Game Over text
            draw_text("GAME OVER", 200.0, 250.0, 80.0, RED);
            draw_text(&format!("Final Score: {}", self.score), 250.0, 320.0, 32.0, WHITE);
            draw_text(&format!("Final Level: {}", self.level), 250.0, 360.0, 24.0, YELLOW);
            draw_text(&format!("Lines Cleared: {}", self.lines_cleared), 220.0, 400.0, 24.0, LIGHTGRAY);
            
            // Restart instructions
            draw_text("Press R or Enter to Restart", 180.0, 480.0, 32.0, GREEN);
            
            return; // Don't draw controls when game is over
        }
        
        // Draw controls
        draw_text("Controls:", ui_x, 220.0, 20.0, LIGHTGRAY);
        draw_text("← → Move (hold)", ui_x, 245.0, 16.0, LIGHTGRAY);
        draw_text("↓ Hard Drop", ui_x, 265.0, 16.0, LIGHTGRAY);
        draw_text("Space Rotate", ui_x, 285.0, 16.0, LIGHTGRAY);
        draw_text("White outline = Preview", ui_x, 305.0, 16.0, WHITE);
    }
}