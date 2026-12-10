#![no_std]
#![no_main]

mod arch;
mod boot;
mod drivers;

use core::panic::PanicInfo;

const OS_NAME: &str = "BORED OS";
const OS_VERSION: &str = env!("CARGO_PKG_VERSION");

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    arch::x86_64::cpu::disable_interrupts();

    drivers::serial::init();

    serial_println!("");
    serial_println!("================================");
    serial_println!("          BOREDOS");
    serial_println!("================================");
    serial_println!("");

    serial_println!("[BOOT] Kernel entry reached");
    serial_println!("[ OK ] Serial driver initialized");

    if !boot::is_supported() {
        panic!("Unsupported Limine boot protocol");
    }

    serial_println!("[ OK ] Boot protocol supported");

    serial_println!("");
    serial_println!("OS Name      : {}", OS_NAME);
    serial_println!("Version      : {}", OS_VERSION);
    serial_println!("Architecture : x86_64");
    serial_println!("Kernel Type  : Monolithic");
    serial_println!("Language     : Rust");

    serial_println!("");
    serial_println!("Welcome to BOREDOS!");
    serial_println!("Kernel initialized successfully.");
    serial_println!("CPU entering halt state.");

    arch::x86_64::cpu::halt_loop();
}

#[panic_handler]
fn panic(info: &PanicInfo<'_>) -> ! {
    arch::x86_64::cpu::disable_interrupts();

    serial_println!("");
    serial_println!("[ KERNEL PANIC ]");
    serial_println!("{}", info);

    arch::x86_64::cpu::halt_loop();
}
