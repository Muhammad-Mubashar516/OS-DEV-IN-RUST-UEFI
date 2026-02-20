use uefi::proto::console::gop::GraphicsOutput;
use uefi::table::boot::{BootServices, MemoryType};

pub struct FrameBuffer {
    pub ptr: *mut u32,
    pub width: usize,
    pub height: usize,
}

pub static mut BACKBUFFER: Option<FrameBuffer> = None;

pub fn init(gop: &mut GraphicsOutput, bt: &BootServices) {
    let (width, height) = gop.current_mode_info().resolution();
    let size_in_bytes = width * height * 4;

    // UEFI returns NonNull<u8>
    let buffer_ptr = bt.allocate_pool(MemoryType::LOADER_DATA, size_in_bytes)
        .expect("Failed to allocate Backbuffer");

    unsafe {
        // .as_ptr() se asli pointer milega
        let raw_ptr = buffer_ptr.as_ptr();
        
        BACKBUFFER = Some(FrameBuffer {
            ptr: raw_ptr as *mut u32,
            width,
            height,
        });
        
        core::ptr::write_bytes(raw_ptr, 0, size_in_bytes); 
    }
}

pub fn flush(gop: &mut GraphicsOutput) {
    unsafe {
        if let Some(ref bf) = BACKBUFFER {
            let mut fb = gop.frame_buffer();
            core::ptr::copy_nonoverlapping(
                bf.ptr as *const u8,
                fb.as_mut_ptr(),
                bf.width * bf.height * 4
            );
        }
    }
}