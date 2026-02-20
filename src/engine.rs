pub fn refresh_screen(gop: &mut uefi::proto::console::gop::GraphicsOutput) {
    crate::framebuffer::flush(gop);
}

pub fn clear_engine() {
    crate::graphics::draw_background();
}