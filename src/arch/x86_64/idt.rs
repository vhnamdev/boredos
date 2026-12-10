use core::arch::asm;
use core::mem::size_of;
use core::ptr;

use super::exceptions;
use super::gdt::KERNEL_CODE_SELECTOR;

const IDT_SIZE: usize = 256;

#[derive(Clone, Copy)]
#[repr(C)]
struct IdtEntry {
    offset_low: u16,
    selector: u16,
    ist: u8,
    attributes: u8,
    offset_middle: u16,
    offset_high: u32,
    reserved: u32,
}

impl IdtEntry {
    const fn missing() -> Self {
        Self {
            offset_low: 0,
            selector: 0,
            ist: 0,
            attributes: 0,
            offset_middle: 0,
            offset_high: 0,
            reserved: 0,
        }
    }

    fn new(handler: usize) -> Self {
        let address = handler as u64;

        Self {
            offset_low: address as u16,

            selector: KERNEL_CODE_SELECTOR,

            ist: 0,

            attributes: 0x8E,

            offset_middle: (address >> 16) as u16,

            offset_high: (address >> 32) as u32,

            reserved: 0,
        }
    }
}

#[repr(C, packed)]
struct IdtPointer {
    limit: u16,
    base: u64,
}

#[repr(C, align(16))]
struct Idt {
    entries: [IdtEntry; IDT_SIZE],
}

static mut IDT: Idt = Idt {
    entries: [IdtEntry::missing(); IDT_SIZE],
};

// Verify the hardware data structure sizes.
const _: () = assert!(size_of::<IdtEntry>() == 16);
const _: () = assert!(size_of::<Idt>() == 4096);
const _: () = assert!(size_of::<IdtPointer>() == 10);

/// Must be called once in ring 0, with maskable
/// interrupts disabled, after initializing the GDT.
pub unsafe fn init() {
    let base = ptr::addr_of_mut!(IDT.entries).cast::<IdtEntry>();

    // Register CPU exception handlers.
    for vector in 0..32 {
        let handler = exceptions::handler_address(vector);

        unsafe {
            base.add(vector).write(IdtEntry::new(handler));
        }
    }

    let pointer = IdtPointer {
        limit: (size_of::<Idt>() - 1) as u16,
        base: base as u64,
    };

    unsafe {
        asm!(
            "lidt [{}]",
            in(reg) &pointer,
            options(readonly, nostack, preserves_flags)
        );
    }
}
