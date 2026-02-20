use crate::graphics::{draw_rect, draw_char};
use crate::framebuffer::BACKBUFFER;

const SEARCH_BAR_X: usize = 20;

pub fn draw_taskbar_ui() {
    unsafe {
        if let Some(ref bf) = BACKBUFFER {
            let h = bf.height;
            let w = bf.width;
            // Taskbar (Dark)
            draw_rect(0, h - 50, w, 50, [25, 25, 25, 0]); 
            // Search Box
            draw_rect(SEARCH_BAR_X, h - 40, 250, 30, [50, 50, 50, 0]); 
            // Orange Start Button
            draw_rect(SEARCH_BAR_X + 5, h - 35, 20, 20, [233, 84, 32, 0]); 
        }
    }
}

pub fn draw_search_text(buffer: &[char], len: usize) {
    unsafe {
        if let Some(ref bf) = BACKBUFFER {
            let y_pos = bf.height - 35;
            for i in 0..len {
                draw_char(SEARCH_BAR_X + 45 + (i * 12), y_pos, buffer[i], [255, 255, 255, 0], 2);
            }
        }
    }
}

// 🕒 CLOCK: White Color and New Position
pub fn draw_clock_display(h: u8, m: u8, s: u8) {
    unsafe {
        if let Some(ref bf) = BACKBUFFER {
            // Position: bf.width / 2 + 80 (Center se thora right)
            // Taake agar laptop screen par QEMU cut bhi jaye, ghari nazar aaye
            let x = (bf.width / 2) + 80; 
            let y = bf.height - 35;
            let color = [255, 255, 255, 0]; // ⚪ WHITE COLOR

            let draw_digit = |val: u8, pos: usize| {
                let d1 = (val / 10) + 48; // Tens
                let d2 = (val % 10) + 48; // Units
                draw_char(pos, y, d1 as char, color, 2);
                draw_char(pos + 12, y, d2 as char, color, 2);
            };

            draw_digit(h, x);
            draw_char(x + 25, y, ':', color, 2);
            draw_digit(m, x + 40);
            draw_char(x + 65, y, ':', color, 2);
            draw_digit(s, x + 80);
        }
    }
}

pub fn draw_start_menu() {
    unsafe {
        if let Some(ref bf) = BACKBUFFER {
            let h = bf.height;
            draw_rect(20, h - 360, 250, 300, [40, 40, 40, 0]);
            draw_rect(20, h - 360, 250, 40, [233, 84, 32, 0]);
            let text = ['M', 'E', 'N', 'U'];
            for (i, &c) in text.iter().enumerate() {
                draw_char(30 + (i * 20), h - 350, c, [255, 255, 255, 0], 2);
            }
        }
    }
}