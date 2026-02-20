use uefi::proto::console::pointer::Pointer;
use crate::graphics::draw_rect;

pub struct MouseState {
    pub x_move: i32,
    pub y_move: i32,
    pub clicked: bool,
}

pub fn draw_cursor(x: usize, y: usize, is_clicked: bool) {
    // Click par cursor RED hoga
    let color = if is_clicked { [255, 0, 0, 0] } else { [255, 255, 255, 0] };
    
    // Mota cursor taake saaf nazar aaye
    draw_rect(x, y, 6, 20, color);       
    draw_rect(x, y, 16, 6, color);       
    draw_rect(x + 6, y + 6, 6, 6, color); 
}

pub fn get_state(mouse: &mut Pointer) -> Option<MouseState> {
    if let Ok(Some(state)) = mouse.read_state() {
        let mut dx = state.relative_movement[0];
        let mut dy = state.relative_movement[1];

        // 🔥 THE JUMP SHIELD: 
        // Agar click ke waqt achanak 40 pixel se bada jump aaye (jo ke ghalti hoti hai),
        // toh usay bilkul ignore kar do.
        if dx.abs() > 40 { dx = 0; }
        if dy.abs() > 40 { dy = 0; }

        return Some(MouseState {
            x_move: dx,
            y_move: dy,
            clicked: state.button[0], // Left Click
        });
    }
    None
}