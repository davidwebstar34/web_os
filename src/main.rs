#![feature(no_core, lang_items, auto_traits)]
#![allow(internal_features)]
#![allow(dead_code)]
#![allow(improper_ctypes_definitions)]
#![no_core]
#![no_main]

unsafe extern "C" {
    fn psci_system_off() -> !;
    fn uart_write(message: *const u8, len: usize);
    fn wait_forever() -> !;
}

#[lang = "pointee_sized"]
pub trait PointeeSized {}

#[lang = "meta_sized"]
pub trait MetaSized: PointeeSized {}

#[lang = "sized"]
pub trait Sized: MetaSized {}

#[lang = "copy"]
pub trait Copy {}

#[lang = "freeze"]
pub unsafe auto trait Freeze {}

#[lang = "sync"]
pub unsafe auto trait Sync {}

#[lang = "receiver"]
pub trait Receiver: PointeeSized {
    #[lang = "receiver_target"]
    type Target: ?Sized;
}

#[lang = "drop_in_place"]
pub unsafe fn drop_in_place<T: PointeeSized>(_: *mut T) {}

#[lang = "panic_info"]
pub struct PanicInfo;

#[lang = "panic_impl"]
fn panic_impl(_: &PanicInfo) -> ! {
    unsafe {
        uart_write((&*b"panic\r\n") as *const [u8; 7] as *const u8, 7);
        wait_forever()
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_main() -> ! {
    unsafe {
        uart_write(
            (&*b"web_os booted on aarch64\r\n") as *const [u8; 26] as *const u8,
            26,
        );
        uart_write(
            (&*b"console: pl011 @ 0x09000000\r\n") as *const [u8; 29] as *const u8,
            29,
        );
        psci_system_off()
    }
}
