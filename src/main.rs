#![no_std]
#![no_main]

use core::panic::PanicInfo;

mod vga_buffer;

/// This function is called on panic.
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    write_to_vga();
}

/// Writes a test Hello world to the vga buffer
fn write_to_vga() -> !{
    println!("Hello World!");
    loop {}
}