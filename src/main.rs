#![no_std]
#![no_main]
extern crate alloc;

mod framebuffer;
mod graphics;
mod taskbar;
mod keyboard;
mod memory;
mod engine;
mod mouse;
mod clock;
mod folder; // Naya module import

use uefi::prelude::*;
use uefi::proto::console::gop::GraphicsOutput;
use uefi::proto::console::pointer::Pointer;
use uefi::proto::console::text::Key;

#[entry]
fn main(_handle: Handle, mut system_table: SystemTable<Boot>) -> Status {
    uefi::helpers::init(&mut system_table).unwrap();
    
    // 1. Memory Init
    {
        let bt = system_table.boot_services();
        memory::init(bt);
    }

    // 2. Variables Setup
    let mut m_x: i32 = 400;
    let mut m_y: i32 = 300;
    let mut menu_open = false;
    let mut last_left_click = false;
    let mut last_right_click = false;
    
    let mut buffer = [' '; 20];
    let mut buffer_len = 0;

    // Context Menu (Right Click Popup) initialize
    let mut context_menu = folder::ContextMenu::new();

    loop {
        // --- STEP 1: Drawing & Mouse Logic (Scope to release system_table) ---
        {
            let bt = system_table.boot_services();
            
            if let Ok(gop_handle) = bt.get_handle_for_protocol::<GraphicsOutput>() {
                if let Ok(mut gop) = bt.open_protocol_exclusive::<GraphicsOutput>(gop_handle) {
                    
                    framebuffer::init(&mut gop, bt);

                    // A. UI Drawing
                    graphics::draw_background();
                    graphics::draw_mubashar_logo();
                    taskbar::draw_taskbar_ui();
                    taskbar::draw_search_text(&buffer, buffer_len);
                    
                    let (h, m, s) = clock::get_system_time(system_table.runtime_services());
                    taskbar::draw_clock_display(h, m, s);
                    
                    if menu_open { taskbar::draw_start_menu(); }

                    // B. Mouse Logic
                    if let Ok(m_handle) = bt.get_handle_for_protocol::<Pointer>() {
                        if let Ok(mut mouse_device) = bt.open_protocol_exclusive::<Pointer>(m_handle) {
                            if let Ok(Some(state)) = mouse_device.read_state() {
                                // Update positions
                                m_x += state.relative_movement[0] as i32;
                                m_y += state.relative_movement[1] as i32;

                                // Keep mouse in screen borders
                                if m_x < 0 { m_x = 0; } if m_x > 780 { m_x = 780; }
                                if m_y < 0 { m_y = 0; } if m_y > 580 { m_y = 580; }

                                let current_left_click = state.button[0];
                                let current_right_click = state.button[1];

                                // --- RIGHT CLICK LOGIC ---
                                if current_right_click && !last_right_click {
                                    context_menu.show(m_x as usize, m_y as usize);
                                }
                                last_right_click = current_right_click;

                                // --- LEFT CLICK LOGIC ---
                                if current_left_click && !last_left_click {
                                    // 1. Agar Popup khula hai aur us par click kiya
                                    if context_menu.visible {
                                        if context_menu.is_clicked(m_x as usize, m_y as usize) {
                                            // TODO: Agle step mein yahan folder creation code likhenge
                                            context_menu.hide(); 
                                        } else {
                                            context_menu.hide(); // Bahar click kiya toh menu band
                                        }
                                    } 
                                    // 2. Start Menu toggle
                                    else if m_x > 15 && m_x < 65 && m_y > 540 { 
                                        menu_open = !menu_open; 
                                    }
                                }
                                last_left_click = current_left_click;
                            }
                        }
                    }
                    
                    // C. Draw Popup & Cursor
                    context_menu.draw();
                    mouse::draw_cursor(m_x as usize, m_y as usize, last_left_click);
                    
                    // D. Push to screen
                    engine::refresh_screen(&mut gop);
                }
            }
        } 

        // --- STEP 2: Keyboard Input ---
        while let Ok(Some(key)) = system_table.stdin().read_key() {
            match key {
                Key::Printable(k) => {
                    let c_val = u16::from(k); 
                    if c_val == 0x08 { // Backspace
                        if buffer_len > 0 { buffer_len -= 1; }
                    } else if buffer_len < 15 {
                        let c = char::from(k);
                        buffer[buffer_len] = c;
                        buffer_len += 1;
                    }
                }
                _ => {} 
            }
        }

        system_table.boot_services().stall(1_000);
    }
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! { loop {} }