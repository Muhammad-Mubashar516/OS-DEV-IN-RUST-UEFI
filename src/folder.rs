use crate::graphics::{draw_rect, draw_char};

pub struct ContextMenu {
    pub x: usize,
    pub y: usize,
    pub visible: bool,
}

impl ContextMenu {
    pub const fn new() -> Self {
        Self { x: 0, y: 0, visible: false }
    }

    pub fn show(&mut self, x: usize, y: usize) {
        self.x = x;
        self.y = y;
        self.visible = true;
    }

    pub fn hide(&mut self) {
        self.visible = false;
    }

    pub fn draw(&self) {
        if !self.visible { return; }

        // 1. White Background Box
        draw_rect(self.x, self.y, 130, 40, [255, 255, 255, 0]);
        
        // 2. Black Border (Simple Lines)
        draw_rect(self.x, self.y, 130, 1, [0, 0, 0, 0]); // Top
        draw_rect(self.x, self.y + 39, 130, 1, [0, 0, 0, 0]); // Bottom
        draw_rect(self.x, self.y, 1, 40, [0, 0, 0, 0]); // Left
        draw_rect(self.x + 129, self.y, 1, 40, [0, 0, 0, 0]); // Right

        // 3. Text "NEW FOLDER" (Black color)
        let text = "NEW FOLDER";
        for (i, c) in text.chars().enumerate() {
            // Scale 1 for small menu text
            draw_char(self.x + 10 + (i * 9), self.y + 12, c, [0, 0, 0, 0], 1);
        }
    }

    // Check if mouse clicked inside this white box
    pub fn is_clicked(&self, mx: usize, my: usize) -> bool {
        if !self.visible { return false; }
        mx >= self.x && mx <= self.x + 130 && my >= self.y && my <= self.y + 40
    }
}