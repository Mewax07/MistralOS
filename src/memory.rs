const ALIGNMENT: usize = 16;
const HEADER_SIZE: usize = core::mem::size_of::<BlockHeader>();

#[repr(C)]
struct BlockHeader {
    size: usize,
    free: usize,
}

pub struct Heap {
    start: usize,
    capacity: usize,
    ready: bool,
}

impl Heap {
    pub const fn new() -> Self {
        Self {
            start: 0,
            capacity: 0,
            ready: false,
        }
    }

    pub fn init(&mut self, memory: &mut [u8]) {
        let raw = memory.as_mut_ptr() as usize;
        let start = (raw + ALIGNMENT - 1) & !(ALIGNMENT - 1);
        let end = (raw + memory.len()) & !(ALIGNMENT - 1);
        if end <= start + HEADER_SIZE {
            self.ready = false;
            return;
        }
        self.start = start;
        self.capacity = end - start;
        self.ready = true;
        unsafe {
            self.write_header(0, self.capacity, true);
        }
    }

    pub fn capacity(&self) -> usize {
        if self.ready {
            self.capacity
        } else {
            0
        }
    }

    pub fn allocate(&mut self, size: usize) -> Option<*mut u8> {
        if !self.ready || size == 0 {
            return None;
        }
        let needed = size.checked_add(ALIGNMENT - 1)? & !(ALIGNMENT - 1);
        let required = needed.checked_add(HEADER_SIZE)?;
        let mut offset = 0usize;
        while offset + HEADER_SIZE <= self.capacity {
            let header = self.header(offset);
            let block_size = unsafe { (*header).size };
            if block_size < HEADER_SIZE || block_size > self.capacity - offset {
                return None;
            }
            if unsafe { (*header).free } != 0 && block_size >= required {
                let remainder = block_size - required;
                if remainder >= HEADER_SIZE + ALIGNMENT {
                    let allocated_size = required;
                    unsafe {
                        (*header).size = allocated_size;
                        self.write_header(offset + allocated_size, remainder, true);
                    }
                }
                unsafe {
                    (*header).free = 0;
                }
                return Some((self.start + offset + HEADER_SIZE) as *mut u8);
            }
            offset += block_size;
        }
        None
    }

    pub fn deallocate(&mut self, pointer: *mut u8) {
        if !self.ready || pointer.is_null() {
            return;
        }
        let address = pointer as usize;
        if address < self.start + HEADER_SIZE {
            return;
        }
        let offset = address - self.start - HEADER_SIZE;
        if offset >= self.capacity || (address - self.start) & (ALIGNMENT - 1) != 0 {
            return;
        }
        let header = self.header(offset);
        if unsafe { (*header).size } < HEADER_SIZE
            || unsafe { (*header).size } > self.capacity - offset
        {
            return;
        }
        if unsafe { (*header).free } != 0 {
            return;
        }
        unsafe {
            (*header).free = 1;
        }
        self.coalesce();
    }

    pub fn used_bytes(&self) -> usize {
        self.stat(false)
    }

    pub fn free_bytes(&self) -> usize {
        self.stat(true)
    }

    fn stat(&self, free: bool) -> usize {
        if !self.ready {
            return 0;
        }
        let mut total = 0usize;
        let mut offset = 0usize;
        while offset + HEADER_SIZE <= self.capacity {
            let header = self.header(offset);
            let size = unsafe { (*header).size };
            if size < HEADER_SIZE || size > self.capacity - offset {
                break;
            }
            if (unsafe { (*header).free } != 0) == free {
                total += size;
            }
            offset += size;
        }
        total
    }

    fn coalesce(&mut self) {
        let mut offset = 0usize;
        while offset + HEADER_SIZE <= self.capacity {
            let header = self.header(offset);
            let size = unsafe { (*header).size };
            if size < HEADER_SIZE || size > self.capacity - offset {
                return;
            }
            let next = offset + size;
            if unsafe { (*header).free } != 0 && next + HEADER_SIZE <= self.capacity {
                let next_header = self.header(next);
                if unsafe { (*next_header).free } != 0 {
                    unsafe {
                        (*header).size = size + (*next_header).size;
                    }
                    continue;
                }
            }
            offset += size;
        }
    }

    fn header(&self, offset: usize) -> *mut BlockHeader {
        (self.start + offset) as *mut BlockHeader
    }

    unsafe fn write_header(&self, offset: usize, size: usize, free: bool) {
        let header = self.header(offset);
        (*header).size = size;
        (*header).free = if free { 1 } else { 0 };
    }
}

impl Default for Heap {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(target_os = "none")]
const HEAP_SIZE: usize = 256 * 1024;

#[cfg(target_os = "none")]
#[repr(align(16))]
struct HeapMemory([u8; HEAP_SIZE]);

#[cfg(target_os = "none")]
static mut HEAP_MEMORY: HeapMemory = HeapMemory([0; HEAP_SIZE]);
#[cfg(target_os = "none")]
static mut GLOBAL_HEAP: Heap = Heap::new();

#[cfg(target_os = "none")]
pub fn init() {
    unsafe {
        let heap = &mut *core::ptr::addr_of_mut!(GLOBAL_HEAP);
        let memory = &mut (*core::ptr::addr_of_mut!(HEAP_MEMORY)).0;
        heap.init(memory);
    }
}

#[cfg(target_os = "none")]
pub fn allocate(size: usize) -> Option<*mut u8> {
    unsafe { (&mut *core::ptr::addr_of_mut!(GLOBAL_HEAP)).allocate(size) }
}

#[cfg(target_os = "none")]
pub fn deallocate(pointer: *mut u8) {
    unsafe { (&mut *core::ptr::addr_of_mut!(GLOBAL_HEAP)).deallocate(pointer) }
}

#[cfg(target_os = "none")]
pub fn stats() -> (usize, usize, usize) {
    unsafe {
        let heap = &*core::ptr::addr_of!(GLOBAL_HEAP);
        (heap.capacity(), heap.used_bytes(), heap.free_bytes())
    }
}

#[cfg(not(target_os = "none"))]
pub fn init() {}
#[cfg(not(target_os = "none"))]
pub fn allocate(_size: usize) -> Option<*mut u8> {
    None
}
#[cfg(not(target_os = "none"))]
pub fn deallocate(_pointer: *mut u8) {}
#[cfg(not(target_os = "none"))]
pub fn stats() -> (usize, usize, usize) {
    (0, 0, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocates_reuses_and_coalesces_blocks() {
        let mut bytes = [0u8; 4096];
        let mut heap = Heap::new();
        heap.init(&mut bytes);
        let first = heap.allocate(100).unwrap();
        let second = heap.allocate(200).unwrap();
        assert!(!first.is_null());
        assert!(!second.is_null());
        assert!(heap.used_bytes() >= 336);

        heap.deallocate(first);
        let reused = heap.allocate(90).unwrap();
        assert_eq!(reused, first);
        heap.deallocate(reused);
        heap.deallocate(second);

        let whole = heap.allocate(3000).unwrap();
        assert!(!whole.is_null());
        heap.deallocate(whole);
    }

    #[test]
    fn rejects_invalid_sizes() {
        let mut bytes = [0u8; 128];
        let mut heap = Heap::new();
        heap.init(&mut bytes);
        assert!(heap.allocate(0).is_none());
        assert!(heap.allocate(4096).is_none());
        assert!(heap.allocate(usize::MAX).is_none());
        assert!(heap.allocate(usize::MAX - 15).is_none());
    }
}
