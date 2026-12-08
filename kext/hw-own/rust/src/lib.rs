// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//! Rust del kext PolarisProOwn: reexporta la interfaz C de `sdma1_ffi` y define el
//! `panic_handler` del kernel.
#![no_std]

pub use polaris_pro_core::sdma1_ffi::*;

extern "C" {
    // xnu `panic(const char *, ...)`: un pánico de Rust es un bug del driver.
    fn panic(msg: *const u8, ...) -> !;
}

#[panic_handler]
fn on_panic(_: &core::panic::PanicInfo) -> ! {
    unsafe { panic(c"PolarisProOwn: panic de Rust".as_ptr().cast()) }
}
