// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Rust del kext PolarisProUC: reexporta la interfaz C de `uapi::ffi` y define
//! el `panic_handler` del kernel.
#![no_std]

pub use polaris_pro_core::uapi::ffi::*;

extern "C" {
    // xnu `panic(const char *, ...)`: un pánico de Rust es un bug del driver y
    // detenerse es mejor que seguir con el estado corrupto.
    fn panic(msg: *const u8, ...) -> !;
}

#[panic_handler]
fn on_panic(_: &core::panic::PanicInfo) -> ! {
    unsafe { panic(c"PolarisProUC: panic de Rust".as_ptr().cast()) }
}
