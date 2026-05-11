#![no_std]
#![no_main]

#[macro_use]
mod console;
mod lang_items;
mod sbi;

use core::arch::global_asm;

// Link the entry assembly code
global_asm!(include_str!("entry.asm"));

/// Clear the .bss section to ensure a clean memory state
fn clear_bss() {
    // In new Rust versions, extern blocks must be marked as unsafe
    unsafe extern "C" {
        fn sbss();
        fn ebss();
    }
    // Cast to pointer first to avoid function_casts_as_integer warning
    (sbss as *const () as usize..ebss as *const () as usize).for_each(|a| unsafe {
        (a as *mut u8).write_volatile(0)
    });
}

#[unsafe(no_mangle)] // New syntax for no_mangle in recent Rust
pub fn rust_main() -> ! {
    // Import layout symbols defined in linker.ld
    unsafe extern "C" {
        fn stext();
        fn etext();
        fn srodata();
        fn erodata();
        fn sdata();
        fn edata();
        fn sbss();
        fn ebss();
        fn boot_stack();
        fn boot_stack_top();
    }

    clear_bss();

    println!("Hello, GardenerOS!");

    // Print memory layout information to verify linker.ld
    println!(".text [{:#x}, {:#x})", stext as usize, etext as usize);
    println!(".rodata [{:#x}, {:#x})", srodata as usize, erodata as usize);
    println!(".data [{:#x}, {:#x})", sdata as usize, edata as usize);
    println!(
        "boot_stack [{:#x}, {:#x})",
        boot_stack as usize, boot_stack_top as usize
    );
    println!(".bss [{:#x}, {:#x})", sbss as usize, ebss as usize);

    println!("Hello, world!");

    // Trigger panic to test the detailed panic handler
    panic!("Shutdown machine!");
}