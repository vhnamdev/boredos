use core::arch::{asm, global_asm};
use core::ptr;

use super::cpu;

// Exception entry points.
global_asm!(
    r#"

    .pushsection .text.boredos_exceptions,"ax",@progbits

    .macro EXCEPTION vector, has_error=0

boredos_exception_\vector:

    .if \has_error == 0
        push 0
    .endif

    push \vector

    jmp boredos_exception_common

    .endm

    EXCEPTION 0
    EXCEPTION 1
    EXCEPTION 2
    EXCEPTION 3
    EXCEPTION 4
    EXCEPTION 5
    EXCEPTION 6
    EXCEPTION 7
    EXCEPTION 8, 1
    EXCEPTION 9
    EXCEPTION 10, 1
    EXCEPTION 11, 1
    EXCEPTION 12, 1
    EXCEPTION 13, 1
    EXCEPTION 14, 1
    EXCEPTION 15
    EXCEPTION 16
    EXCEPTION 17, 1
    EXCEPTION 18
    EXCEPTION 19
    EXCEPTION 20
    EXCEPTION 21, 1
    EXCEPTION 22
    EXCEPTION 23
    EXCEPTION 24
    EXCEPTION 25
    EXCEPTION 26
    EXCEPTION 27
    EXCEPTION 28
    EXCEPTION 29, 1
    EXCEPTION 30, 1
    EXCEPTION 31

boredos_exception_common:

    cli
    cld

    mov rdi, [rsp]
    mov rsi, [rsp + 8]
    mov rdx, [rsp + 16]

    and rsp, -16

    call boredos_exception_dispatch

.Lexception_halt:
    cli
    hlt
    jmp .Lexception_halt

    .popsection

    .pushsection .rodata.boredos_exceptions,"a",@progbits

    .balign 8

    .global boredos_exception_table

boredos_exception_table:

    .quad boredos_exception_0
    .quad boredos_exception_1
    .quad boredos_exception_2
    .quad boredos_exception_3
    .quad boredos_exception_4
    .quad boredos_exception_5
    .quad boredos_exception_6
    .quad boredos_exception_7
    .quad boredos_exception_8
    .quad boredos_exception_9
    .quad boredos_exception_10
    .quad boredos_exception_11
    .quad boredos_exception_12
    .quad boredos_exception_13
    .quad boredos_exception_14
    .quad boredos_exception_15
    .quad boredos_exception_16
    .quad boredos_exception_17
    .quad boredos_exception_18
    .quad boredos_exception_19
    .quad boredos_exception_20
    .quad boredos_exception_21
    .quad boredos_exception_22
    .quad boredos_exception_23
    .quad boredos_exception_24
    .quad boredos_exception_25
    .quad boredos_exception_26
    .quad boredos_exception_27
    .quad boredos_exception_28
    .quad boredos_exception_29
    .quad boredos_exception_30
    .quad boredos_exception_31

    .popsection
"#,
    options(raw)
);

unsafe extern "C" {
    static boredos_exception_table: [usize; 32];
}

pub(super) fn handler_address(vector: usize) -> usize {
    assert!(vector < 32);

    unsafe {
        ptr::addr_of!(boredos_exception_table)
            .cast::<usize>()
            .add(vector)
            .read()
    }
}

fn exception_name(vector: u64) -> &'static str {
    match vector {
        0 => "Divide Error",
        1 => "Debug Exception",
        2 => "Non-Maskable Interrupt",
        3 => "Breakpoint",
        4 => "Overflow",
        5 => "Bound Range Exceeded",
        6 => "Invalid Opcode",
        7 => "Device Not Available",
        8 => "Double Fault",
        10 => "Invalid TSS",
        11 => "Segment Not Present",
        12 => "Stack Segment Fault",
        13 => "General Protection Fault",
        14 => "Page Fault",
        16 => "x87 Floating Point Exception",
        17 => "Alignment Check",
        18 => "Machine Check",
        19 => "SIMD Floating Point Exception",
        20 => "Virtualization Exception",
        21 => "Control Protection Exception",
        28 => "Hypervisor Injection Exception",
        29 => "VMM Communication Exception",
        30 => "Security Exception",
        _ => "Reserved or Unknown Exception",
    }
}

fn read_cr2() -> u64 {
    let address: u64;

    unsafe {
        asm!(
            "mov {}, cr2",
            out(reg) address,
            options(nomem, nostack, preserves_flags)
        );
    }

    address
}

#[unsafe(no_mangle)]
pub extern "C" fn boredos_exception_dispatch(
    vector: u64,
    error_code: u64,
    instruction_pointer: u64,
) -> ! {
    // Capture the fault address before logging.
    let fault_address = if vector == 14 { Some(read_cr2()) } else { None };

    crate::serial_println!("");
    crate::serial_println!("================================");

    crate::serial_println!("       CPU EXCEPTION");

    crate::serial_println!("================================");

    crate::serial_println!("Vector     : {}", vector);

    crate::serial_println!("Exception  : {}", exception_name(vector));

    crate::serial_println!("Error Code : {:#018x}", error_code);

    crate::serial_println!("RIP        : {:#018x}", instruction_pointer);

    if let Some(address) = fault_address {
        crate::serial_println!("CR2        : {:#018x}", address);
    }

    crate::serial_println!("");
    crate::serial_println!("System halted.");

    cpu::halt_loop();
}

pub fn test_invalid_opcode() -> ! {
    unsafe {
        asm!("ud2", options(noreturn));
    }
}
