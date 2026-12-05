// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//
// Llamadas minimas al runtime de Objective-C, sin dependencias externas.

#![allow(non_camel_case_types)]

use std::ffi::{c_char, c_void, CStr, CString};

pub type Id = *mut c_void;
pub type Sel = *const c_void;
pub type Class = *mut c_void;
pub type Imp = *const c_void;

#[link(name = "objc")]
extern "C" {
    pub fn objc_getClass(name: *const c_char) -> Class;
    pub fn sel_registerName(name: *const c_char) -> Sel;
    pub fn class_addMethod(cls: Class, name: Sel, imp: Imp, types: *const c_char) -> i8;
    pub fn objc_allocateClassPair(superclass: Class, name: *const c_char, extra: usize) -> Class;
    pub fn objc_registerClassPair(cls: Class);
    pub fn class_createInstance(cls: Class, extra: usize) -> Id;
    pub fn object_getIndexedIvars(obj: Id) -> *mut c_void;
    pub fn object_getClass(obj: Id) -> Class;
    pub fn class_getName(cls: Class) -> *const c_char;
    pub fn objc_msgSend();
    pub fn objc_msgSend_stret();
    pub fn objc_msgSendSuper();
    pub fn class_getSuperclass(cls: Class) -> Class;
    pub fn objc_release(obj: Id);
    pub fn class_addIvar(
        cls: Class,
        name: *const c_char,
        size: usize,
        align: u8,
        types: *const c_char,
    ) -> i8;
    pub fn class_getInstanceVariable(cls: Class, name: *const c_char) -> *mut c_void;
    pub fn ivar_getOffset(ivar: *mut c_void) -> isize;
}

pub fn sel(name: &str) -> Sel {
    let c = CString::new(name).unwrap();
    unsafe { sel_registerName(c.as_ptr()) }
}

pub fn class(name: &str) -> Class {
    let c = CString::new(name).unwrap();
    unsafe { objc_getClass(c.as_ptr()) }
}

pub fn class_name_of(obj: Id) -> String {
    unsafe {
        let cls = object_getClass(obj);
        if cls.is_null() {
            return String::new();
        }
        CStr::from_ptr(class_getName(cls))
            .to_string_lossy()
            .into_owned()
    }
}

/// `msg!(Ret; receiver, selector, Tipo = arg, ...)` llama a objc_msgSend con la firma exacta.
#[macro_export]
macro_rules! msg {
    ($ret:ty; $obj:expr, $sel:expr $(, $t:ty = $a:expr)* $(,)?) => {{
        let f: unsafe extern "C" fn($crate::objc::Id, $crate::objc::Sel $(, $t)*) -> $ret =
            core::mem::transmute($crate::objc::objc_msgSend as *const core::ffi::c_void);
        f($obj, $sel $(, $a)*)
    }};
}

/// NSString a partir de &str (autoreleased).
pub unsafe fn nsstring(s: &str) -> Id {
    let c = CString::new(s).unwrap();
    msg!(Id; class("NSString"), sel("stringWithUTF8String:"), *const c_char = c.as_ptr())
}

pub unsafe fn describe(obj: Id) -> String {
    if obj.is_null() {
        return "nil".into();
    }
    let d: Id = msg!(Id; obj, sel("description"));
    let p: *const c_char = msg!(*const c_char; d, sel("UTF8String"));
    if p.is_null() {
        String::new()
    } else {
        CStr::from_ptr(p).to_string_lossy().into_owned()
    }
}
