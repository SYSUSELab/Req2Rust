pub use crate::*;

// 定义 UriMemoryManager trait 和默认实现，提供管理器的验证、装饰和测试功能。

use std::alloc::Layout;
use std::ptr::NonNull;


// unit_id: unit.rust.memory.trait_def
// description: 定义 URI 库的内存管理抽象 trait，声明五个分配和释放方法，其中 calloc 和 reallocarray 提供默认实现（基于 malloc/realloc 和清零/溢出检查）。所有方法为 unsafe，调用者需保证安全。
// requirements_refs: requirements://uriparser/files/include_uriparser_uribase_h, requirements://uriparser/files/src_urimemory_c, requirements://uriparser/files/src_urimemory_h
// BEGIN GENERATED BODY unit.rust.memory.trait_def
pub unsafe trait UriMemoryManager {
    unsafe fn malloc(&mut self, size: usize) -> *mut u8;

    unsafe fn free(&mut self, ptr: *mut u8);

    unsafe fn calloc(&mut self, nmemb: usize, size: usize) -> *mut u8 {
        let total = match nmemb.checked_mul(size) {
            Some(t) => t,
            None => return std::ptr::null_mut(),
        };
        let ptr = self.malloc(total);
        if ptr.is_null() {
            return ptr;
        }
        unsafe {
            std::ptr::write_bytes(ptr, 0, total);
        }
        ptr
    }

    unsafe fn realloc(&mut self, ptr: *mut u8, new_size: usize) -> *mut u8;

    unsafe fn reallocarray(&mut self, ptr: *mut u8, nmemb: usize, size: usize) -> *mut u8 {
        let total = match nmemb.checked_mul(size) {
            Some(t) => t,
            None => return std::ptr::null_mut(),
        };
        self.realloc(ptr, total)
    }
}
// END GENERATED BODY unit.rust.memory.trait_def

// unit_id: unit.rust.memory.default_manager
// description: 提供基于系统默认分配器的 UriMemoryManager 实现，所有方法直接委托给标准 C 内存函数（malloc, free, calloc, realloc, reallocarray），高效且无额外状态。
// requirements_refs: requirements://uriparser/files/include_uriparser_uribase_h, requirements://uriparser/files/src_urimemory_c, requirements://uriparser/files/src_urimemory_h
// BEGIN GENERATED BODY unit.rust.memory.default_manager
use std::sync::OnceLock;
use std::cell::UnsafeCell;

pub struct DefaultMemoryManager;

// SAFETY: DefaultMemoryManager has no state, so it can be shared safely.
unsafe impl Sync for DefaultMemoryManager {}

extern "C" {
    fn malloc(size: usize) -> *mut std::ffi::c_void;
    fn free(ptr: *mut std::ffi::c_void);
    fn calloc(nmemb: usize, size: usize) -> *mut std::ffi::c_void;
    fn realloc(ptr: *mut std::ffi::c_void, size: usize) -> *mut std::ffi::c_void;
}

unsafe impl UriMemoryManager for DefaultMemoryManager {
    unsafe fn malloc(&mut self, size: usize) -> *mut u8 {
        unsafe { malloc(size) as *mut u8 }
    }
    unsafe fn free(&mut self, ptr: *mut u8) {
        if !ptr.is_null() {
            unsafe { free(ptr as *mut std::ffi::c_void) }
        }
    }
    unsafe fn calloc(&mut self, nmemb: usize, size: usize) -> *mut u8 {
        unsafe { calloc(nmemb, size) as *mut u8 }
    }
    unsafe fn realloc(&mut self, ptr: *mut u8, size: usize) -> *mut u8 {
        if ptr.is_null() {
            self.malloc(size)
        } else if size == 0 {
            self.free(ptr);
            std::ptr::null_mut()
        } else {
            unsafe { realloc(ptr as *mut std::ffi::c_void, size) as *mut u8 }
        }
    }
    unsafe fn reallocarray(&mut self, ptr: *mut u8, nmemb: usize, size: usize) -> *mut u8 {
        match nmemb.checked_mul(size) {
            Some(total) => self.realloc(ptr, total),
            None => std::ptr::null_mut(),
        }
    }
}

struct DefaultManagerHolder(UnsafeCell<DefaultMemoryManager>);
unsafe impl Sync for DefaultManagerHolder {}

static DEFAULT: OnceLock<DefaultManagerHolder> = OnceLock::new();

pub fn default_memory_manager() -> &'static mut DefaultMemoryManager {
    let holder = DEFAULT.get_or_init(|| DefaultManagerHolder(UnsafeCell::new(DefaultMemoryManager)));
    unsafe { &mut *holder.0.get() }
}
// END GENERATED BODY unit.rust.memory.default_manager

// Safe allocation helper: creates a new TextRange by copying the given slice.
// For empty slices, allocates 1 byte to match original C++ behavior (malloc(1)) and
// returns a TextRange where after_last points to the allocated buffer.
pub fn alloc_text_range(memory: &mut dyn UriMemoryManager, src: &[u8]) -> Result<crate::types::TextRange, crate::error::UriError> {
    let len = src.len();
    let alloc_size = if len == 0 { 1 } else { len };
    let buffer = unsafe { memory.malloc(alloc_size) };
    if buffer.is_null() {
        return Err(crate::error::UriError::Malloc);
    }
    if len > 0 {
        unsafe {
            std::slice::from_raw_parts_mut(buffer, len).copy_from_slice(src);
        }
    }
    let after_last = if len == 0 { buffer } else { unsafe { buffer.add(len) } };
    Ok(crate::types::TextRange { first: buffer, after_last })
}

// Safe helper to free a TextRange using the given memory manager.
pub fn free_text_range(memory: &mut dyn UriMemoryManager, range: &mut Option<crate::types::TextRange>) {
    if let Some(r) = range.take() {
        if !r.first.is_null() {
            unsafe { memory.free(r.first as *mut u8); }
        }
    }
}

// Safe helper to free a TextRange by value (consumes the range).
pub fn free_text_range_val(memory: &mut dyn UriMemoryManager, r: crate::types::TextRange) {
    if !r.first.is_null() {
        unsafe { memory.free(r.first as *mut u8); }
    }
}
