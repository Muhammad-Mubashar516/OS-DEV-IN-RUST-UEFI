use uefi::proto::console::text::Key;

pub enum KeyAction {
    AddChar(char),
    Backspace,
    None,
}

pub fn handle_key(key: Key) -> KeyAction {
    match key {
        Key::Printable(k) => {
            let c = char::from(k);
            // UEFI mein backspace character code 0x08 hota hai
            if c == '\x08' || c == '\u{0008}' {
                KeyAction::Backspace
            } else {
                KeyAction::AddChar(c)
            }
        }
        // Agar ScanCode mein delete key ho toh wo bhi backspace ki tarah use ho sakti hai
        Key::Special(uefi::proto::console::text::ScanCode::DELETE) => KeyAction::Backspace,
        _ => KeyAction::None,
    }
}