use crate::PixelMap;

// FFI bindings to c2rust_adapter/render_service_adapter.cpp
extern "C" {
    fn capture_surface_snapshot(
        node_id: u64,
        out_pixels: *mut *mut u8,
        out_width: *mut i32,
        out_height: *mut i32,
        out_stride: *mut i32,
        timeout_ms: u32,
    ) -> i32;

    fn free_pixel_data(pixels: *mut u8);
}

/// Capture a surface snapshot for the given node id.
/// Returns PixelMap on success, or None on failure.
pub fn capture_snapshot(node_id: u64, timeout_ms: u32) -> Option<PixelMap> {
    let mut out_pixels: *mut u8 = std::ptr::null_mut();
    let mut out_width: i32 = 0;
    let mut out_height: i32 = 0;
    let mut out_stride: i32 = 0;

    let out_pixels_ptr = &mut out_pixels as *mut *mut u8;
    let out_width_ptr = &mut out_width as *mut i32;
    let out_height_ptr = &mut out_height as *mut i32;
    let out_stride_ptr = &mut out_stride as *mut i32;
    let ret = unsafe {
        capture_surface_snapshot(
            node_id,
            out_pixels_ptr,
            out_width_ptr,
            out_height_ptr,
            out_stride_ptr,
            timeout_ms,
        )
    };

    if ret != 0 || out_pixels.is_null() {
        return None;
    }

    let width = out_width as u32;
    let height = out_height as u32;
    let stride = out_stride as usize;
    // Assuming RGBA8888 format; pixel count = width * height, bytes = width * height * 4
    let byte_count = width as usize * height as usize * 4;
    if stride < byte_count {
        // Invalid stride
        unsafe { free_pixel_data(out_pixels); }
        return None;
    }

    let slice = unsafe { std::slice::from_raw_parts(out_pixels, byte_count) };
    let pixels = {
        let pixels_vec = slice.to_vec();
        unsafe { free_pixel_data(out_pixels); }
        pixels_vec
    };

    // Convert RGBA bytes to u32 pixels (little-endian assumed)
    let pixel_u32_count = (width * height) as usize;
    let mut pixel_vec = Vec::with_capacity(pixel_u32_count);
    for chunk in pixels.chunks_exact(4) {
        let b = chunk[0] as u32;
        let g = chunk[1] as u32;
        let r = chunk[2] as u32;
        let a = chunk[3] as u32;
        pixel_vec.push((a << 24) | (r << 16) | (g << 8) | b);
    }

    Some(PixelMap {
        width,
        height,
        pixels: pixel_vec,
    })
}
