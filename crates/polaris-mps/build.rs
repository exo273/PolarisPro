// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
fn main() {
    println!("cargo:rustc-link-lib=framework=Metal");
    println!("cargo:rustc-link-lib=framework=Foundation");
    println!("cargo:rustc-link-lib=objc");
    println!("cargo:rerun-if-changed=src/gemm.metal");
    println!("cargo:rerun-if-changed=src/cnn.metal");
}
