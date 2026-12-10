use core::ptr;

// Limine request start marker.
#[used]
#[unsafe(link_section = ".limine_requests_start")]
static REQUESTS_START: [u64; 4] = [
    0xf6b8f4b39de7d1ae,
    0xfab91a6940fcb9cf,
    0x785c6ed015d3e316,
    0x181e920a7852b9d9,
];

// Limine base revision.
#[used]
#[unsafe(link_section = ".limine_requests")]
static mut BASE_REVISION: [u64; 3] = [0xf9562b2d5c95a6c8, 0x6a7b384944536bdc, 3];

// Framebuffer information.
// Only the fields needed by our driver.
#[repr(C)]
pub struct Framebuffer {
    pub address: *mut u8,
    pub width: u64,
    pub height: u64,
    pub pitch: u64,
    pub bpp: u16,

    pub memory_model: u8,

    pub red_mask_size: u8,
    pub red_mask_shift: u8,

    pub green_mask_size: u8,
    pub green_mask_shift: u8,

    pub blue_mask_size: u8,
    pub blue_mask_shift: u8,
}

#[repr(C)]
struct FramebufferResponse {
    revision: u64,
    framebuffer_count: u64,
    framebuffers: *const *const Framebuffer,
}

#[repr(C)]
struct FramebufferRequest {
    id: [u64; 4],
    revision: u64,
    response: *const FramebufferResponse,
}

#[used]
#[unsafe(link_section = ".limine_requests")]
static mut FRAMEBUFFER_REQUEST: FramebufferRequest = FramebufferRequest {
    id: [
        0xc7b1dd30df4c8b88,
        0x0a82e883a194f07b,
        0x9d5827dcd881dd75,
        0xa3148604f6fab11b,
    ],
    revision: 0,
    response: ptr::null(),
};

// Limine request end marker.
#[used]
#[unsafe(link_section = ".limine_requests_end")]
static REQUESTS_END: [u64; 2] = [0xadc0e0531bb10d03, 0x9572709f31764c62];

pub fn is_supported() -> bool {
    unsafe {
        let ptr = ptr::addr_of!(BASE_REVISION).cast::<u64>().add(2);

        ptr::read_volatile(ptr) == 0
    }
}

/// Must be called after Limine has booted the kernel.
/// The bootloader response memory must remain mapped
/// and must not be reclaimed while this reference exists.
pub unsafe fn get_framebuffer() -> Option<&'static Framebuffer> {
    unsafe {
        let response_ptr = ptr::read_volatile(ptr::addr_of!(FRAMEBUFFER_REQUEST.response));

        let response = response_ptr.as_ref()?;

        if response.framebuffer_count == 0 || response.framebuffers.is_null() {
            return None;
        }

        let framebuffer_ptr = *response.framebuffers;

        framebuffer_ptr.as_ref()
    }
}
