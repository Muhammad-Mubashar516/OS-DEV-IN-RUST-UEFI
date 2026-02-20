use linked_list_allocator::LockedHeap;
use uefi::table::boot::{BootServices, MemoryType};

#[global_allocator]
static ALLOCATOR: LockedHeap = LockedHeap::empty();

pub fn init(bt: &BootServices) {
    let heap_size = 2 * 1024 * 1024; // 2MB
    let heap_ptr = bt.allocate_pool(MemoryType::LOADER_DATA, heap_size)
        .expect("Failed to allocate Heap");

    unsafe {
        // .as_ptr() use kar ke NonNull ka masla hal ho gaya
        ALLOCATOR.lock().init(heap_ptr.as_ptr(), heap_size);
    }
}