#![no_std]
#![no_main]

mod arch;
mod boot;
mod drivers;
mod graphics;

use arch::x86_64::{exceptions, gdt, idt};

use core::fmt::Write;
use core::panic::PanicInfo;

use drivers::framebuffer::{Color, FramebufferDriver};
use graphics::console::Console;

// Operating system information.
const OS_NAME: &str = "BoredOS";
const OS_VERSION: &str = env!("CARGO_PKG_VERSION");

// CPU exception testing.
const TEST_INVALID_OPCODE: bool = true;

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {

    // 1. CPU initialization

    arch::x86_64::cpu::disable_interrupts();

    // 2. Serial driver initialization

    drivers::serial::init();

    serial_println!("");
    serial_println!("================================");
    serial_println!("           BOREDOS");
    serial_println!("================================");

    serial_println!("[BOOT] Kernel entry reached");
    serial_println!("[ OK ] Serial driver initialized");

    // 3. Boot protocol validation

    if !boot::is_supported() {
        panic!("Unsupported Limine boot protocol");
    }

    serial_println!("[ OK ] Boot protocol supported");

    // 4. GDT initialization

    serial_println!("[BOOT] Loading GDT...");

    unsafe {
        gdt::init();
    }

    serial_println!("[ OK ] GDT initialized");

    // 5. IDT initialization

    serial_println!("[BOOT] Loading IDT...");

    unsafe {
        idt::init();
    }

    serial_println!("[ OK ] IDT initialized");
    serial_println!("[ OK ] CPU exception handlers installed");

    serial_println!(
        "[INFO] Kernel code selector: {:#06x}",
        gdt::KERNEL_CODE_SELECTOR
    );

    serial_println!(
        "[INFO] Kernel data selector: {:#06x}",
        gdt::KERNEL_DATA_SELECTOR
    );

    // 6. Framebuffer initialization

    let framebuffer = unsafe { boot::get_framebuffer() }.expect("Framebuffer not available");

    let width = framebuffer.width;
    let height = framebuffer.height;
    let bpp = framebuffer.bpp;

    let mut display =
        unsafe { FramebufferDriver::new(framebuffer) }.expect("Unsupported framebuffer format");

    serial_println!("[ OK ] Framebuffer initialized");

    // 7. Console initialization

    let background = Color::new(15, 23, 42);
    let foreground = Color::new(226, 232, 240);
    let accent = Color::new(110, 231, 183);
    let secondary = Color::new(148, 163, 184);

    let mut console =
        Console::new(&mut display, foreground, background).expect("Console initialization failed");

    serial_println!("[ OK ] Graphical console initialized");

    let (columns, rows) = console.dimensions();

    // 8. Operating system banner

    console.set_color(accent);

    writeln!(console, "============================================").unwrap();

    writeln!(console, "                 BOREDOS").unwrap();

    writeln!(console, "============================================").unwrap();

    console.set_color(secondary);

    writeln!(console, "Built from scratch, born from boredom.").unwrap();

    writeln!(console).unwrap();

    // 9. Display boot status

    console.set_color(accent);

    writeln!(console, "[ OK ] Kernel initialized").unwrap();

    writeln!(console, "[ OK ] Serial driver initialized").unwrap();

    writeln!(console, "[ OK ] Boot protocol supported").unwrap();

    writeln!(console, "[ OK ] GDT initialized").unwrap();

    writeln!(console, "[ OK ] IDT initialized").unwrap();

    writeln!(console, "[ OK ] CPU exception handlers installed").unwrap();

    writeln!(console, "[ OK ] Framebuffer initialized").unwrap();

    writeln!(console, "[ OK ] Font renderer available").unwrap();

    writeln!(console, "[ OK ] Graphical console initialized").unwrap();

    writeln!(console).unwrap();

    // 10. Display system information

    console.set_color(foreground);

    writeln!(console, "OS Name      : {}", OS_NAME).unwrap();

    writeln!(console, "Version      : {}", OS_VERSION).unwrap();

    writeln!(console, "Architecture : x86_64").unwrap();

    writeln!(console, "Kernel Type  : Monolithic").unwrap();

    writeln!(console, "Language     : Rust").unwrap();

    writeln!(console, "Resolution   : {} x {}", width, height).unwrap();

    writeln!(console, "Color Depth  : {} bits", bpp).unwrap();

    writeln!(console, "Console Size : {} x {}", columns, rows).unwrap();

    writeln!(console, "Code Segment : {:#06x}", gdt::KERNEL_CODE_SELECTOR).unwrap();

    writeln!(console, "Data Segment : {:#06x}", gdt::KERNEL_DATA_SELECTOR).unwrap();

    writeln!(console).unwrap();

    console.set_color(accent);

    writeln!(console, "Welcome to BoredOS!").unwrap();

    // 11. Kernel initialization completed

    serial_println!("[ OK ] Graphics rendering completed");
    serial_println!("Kernel initialized successfully.");

    // 12. CPU exception test

    if TEST_INVALID_OPCODE {
        serial_println!("[TEST] Triggering invalid opcode exception...");

        exceptions::test_invalid_opcode();
    }

    // 13. Halt CPU

    serial_println!("CPU entering halt state.");

    arch::x86_64::cpu::halt_loop();
}

// Kernel panic handler

#[panic_handler]
fn panic(info: &PanicInfo<'_>) -> ! {
    arch::x86_64::cpu::disable_interrupts();

    serial_println!("");
    serial_println!("================================");
    serial_println!("         KERNEL PANIC");
    serial_println!("================================");

    serial_println!("{}", info);

    arch::x86_64::cpu::halt_loop();
}
