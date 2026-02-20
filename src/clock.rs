use uefi::table::runtime::RuntimeServices;

pub fn get_system_time(rs: &RuntimeServices) -> (u8, u8, u8) {
    // Agar UEFI time nahi de raha toh 00:00:00 dikhayega
    match rs.get_time() {
        Ok(time) => (time.hour(), time.minute(), time.second()),
        Err(_) => (0, 0, 0),
    }
}