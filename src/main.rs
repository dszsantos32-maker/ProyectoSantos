#![no_std]
#![no_main]

use core::panic::PanicInfo;

// Dirección de memoria donde empieza la consola VGA de texto en PCs x86
const VGA_BUFFER: *mut u8 = 0xb8000 as *mut u8;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    // Texto a mostrar
    let mensaje = b"Proyecto Santos Kernel v0.1 - OK";
    // Color: 0x0f representa texto blanco con fondo negro
    let color = 0x0f;

    // Escribimos cada letra directamente en la memoria de video
    for (i, &byte) in mensaje.iter().enumerate() {
        unsafe {
            *VGA_BUFFER.offset(i as isize * 2) = byte;
            *VGA_BUFFER.offset(i as isize * 2 + 1) = color;
        }
    }

    loop {}
}