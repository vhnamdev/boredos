use core::arch::global_asm;
use core::mem::size_of;

pub const KERNEL_CODE_SELECTOR: u16 = 0x08;
pub const KERNEL_DATA_SELECTOR: u16 = 0x10;

// Global Descriptor Table.
static GDT: [u64; 3] = [0x0000000000000000, 0x00AF9B000000FFFF, 0x00CF93000000FFFF];

// GDT register structure.
#[repr(C, packed)]
struct GdtPointer {
    limit: u16,
    base: u64,
}

// Assembly function for loading the GDT.
global_asm!(
    r#"
    .global boredos_load_gdt

    .type boredos_load_gdt, @function

boredos_load_gdt:
    lgdt [rdi]

    push 0x08
    lea rax, [rip + .Lgdt_reload_cs]
    push rax
    retfq

.Lgdt_reload_cs:
    mov ax, 0x10

    mov ds, ax
    mov es, ax
    mov ss, ax

    ret

    .size boredos_load_gdt, . - boredos_load_gdt
"#
);

unsafe extern "C" {
    fn boredos_load_gdt(pointer: *const GdtPointer);
}

/// Must be called in ring 0 with interrupts disabled.
pub unsafe fn init() {
    let pointer = GdtPointer {
        limit: (size_of::<[u64; 3]>() - 1) as u16,
        base: GDT.as_ptr() as u64,
    };

    unsafe {
        boredos_load_gdt(&pointer);
    }
}
