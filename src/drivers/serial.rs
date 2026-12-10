use crate::arch::x86_64::port::{inb, outb};
use core::fmt::{self, Write};

const COM1: u16 = 0x3F8;

pub fn init() {
    unsafe {
        // Disable serial interrupts.
        outb(COM1 + 1, 0x00);

        // Enable divisor latch.
        outb(COM1 + 3, 0x80);

        // Baud rate: 38400.
        outb(COM1, 0x03);
        outb(COM1 + 1, 0x00);

        // 8 bits, no parity, one stop bit.
        outb(COM1 + 3, 0x03);

        // Enable FIFO.
        outb(COM1 + 2, 0xC7);

        // Modem control.
        outb(COM1 + 4, 0x0B);
    }
}

fn is_transmit_empty() -> bool {
    unsafe { inb(COM1 + 5) & 0x20 != 0 }
}

pub fn write_byte(byte: u8) {
    while !is_transmit_empty() {
        core::hint::spin_loop();
    }

    unsafe {
        outb(COM1, byte);
    }
}

struct SerialWriter;

impl Write for SerialWriter {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        for byte in text.bytes() {
            if byte == b'\n' {
                write_byte(b'\r');
            }

            write_byte(byte);
        }

        Ok(())
    }
}

pub fn print(args: fmt::Arguments<'_>) {
    let mut writer = SerialWriter;
    let _ = writer.write_fmt(args);
}

#[macro_export]
macro_rules! serial_print {
    ($($arg:tt)*) => {
        $crate::drivers::serial::print(
            core::format_args!($($arg)*)
        )
    };
}

#[macro_export]
macro_rules! serial_println {
    () => {
        $crate::serial_print!("\n")
    };

    ($($arg:tt)*) => {
        $crate::serial_print!(
            "{}\n",
            core::format_args!($($arg)*)
        )
    };
}
