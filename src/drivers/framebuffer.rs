use crate::boot::Framebuffer;
use core::ptr;

#[derive(Clone, Copy)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub const BLACK: Self = Self::new(0, 0, 0);
    pub const WHITE: Self = Self::new(255, 255, 255);
    pub const RED: Self = Self::new(255, 0, 0);
    pub const GREEN: Self = Self::new(0, 255, 0);
    pub const BLUE: Self = Self::new(0, 0, 255);
}

pub struct FramebufferDriver {
    framebuffer: &'static Framebuffer,
}

impl FramebufferDriver {
    /// Caller must have exclusive access to framebuffer
    /// memory and keep it mapped for the driver's lifetime.
    pub unsafe fn new(framebuffer: &'static Framebuffer) -> Option<Self> {
        if framebuffer.address.is_null()
            || framebuffer.width == 0
            || framebuffer.height == 0
            || framebuffer.bpp != 32
            || framebuffer.memory_model != 1
            || framebuffer.red_mask_size != 8
            || framebuffer.green_mask_size != 8
            || framebuffer.blue_mask_size != 8
            || framebuffer.red_mask_shift > 24
            || framebuffer.green_mask_shift > 24
            || framebuffer.blue_mask_shift > 24
        {
            return None;
        }

        let row_bytes = framebuffer.width.checked_mul(4)?;

        if framebuffer.pitch < row_bytes
            || framebuffer.pitch % 4 != 0
            || framebuffer.address as usize % 4 != 0
        {
            return None;
        }

        let size = framebuffer.pitch.checked_mul(framebuffer.height)?;

        if size > isize::MAX as u64 {
            return None;
        }

        Some(Self { framebuffer })
    }

    pub fn width(&self) -> usize {
        self.framebuffer.width as usize
    }

    pub fn height(&self) -> usize {
        self.framebuffer.height as usize
    }

    fn encode_color(&self, color: Color) -> u32 {
        let fb = self.framebuffer;

        ((color.r as u32) << fb.red_mask_shift)
            | ((color.g as u32) << fb.green_mask_shift)
            | ((color.b as u32) << fb.blue_mask_shift)
    }

    pub fn put_pixel(&mut self, x: usize, y: usize, color: Color) {
        if x >= self.width() || y >= self.height() {
            return;
        }

        let offset = y * self.framebuffer.pitch as usize + x * 4;

        let value = self.encode_color(color);

        unsafe {
            let pixel = self.framebuffer.address.wrapping_add(offset).cast::<u32>();

            ptr::write_volatile(pixel, value);
        }
    }

    pub fn clear(&mut self, color: Color) {
        for y in 0..self.height() {
            for x in 0..self.width() {
                self.put_pixel(x, y, color);
            }
        }
    }

    pub fn draw_rect(&mut self, x: usize, y: usize, width: usize, height: usize, color: Color) {
        let end_x = x.saturating_add(width).min(self.width());

        let end_y = y.saturating_add(height).min(self.height());

        for py in y..end_y {
            for px in x..end_x {
                self.put_pixel(px, py, color);
            }
        }
    }
    pub fn scroll_up(&mut self, rows: usize, background: Color) {
        let width = self.width();
        let height = self.height();

        if rows == 0 {
            return;
        }

        if rows >= height {
            self.clear(background);
            return;
        }

        let pitch = self.framebuffer.pitch as usize;
        let base = self.framebuffer.address;

        // Move framebuffer contents upward.
        for y in 0..(height - rows) {
            for x in 0..width {
                let source_offset = (y + rows) * pitch + x * 4;

                let destination_offset = y * pitch + x * 4;

                unsafe {
                    let source = base.wrapping_add(source_offset).cast::<u32>();

                    let destination = base.wrapping_add(destination_offset).cast::<u32>();

                    let pixel = ptr::read_volatile(source);

                    ptr::write_volatile(destination, pixel);
                }
            }
        }

        // Clear the newly available bottom rows.
        self.draw_rect(0, height - rows, width, rows, background);
    }
}
