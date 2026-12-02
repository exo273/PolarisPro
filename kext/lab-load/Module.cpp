// Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
// Declaracion de modulo + glue de arranque C++ para el kext de laboratorio x86_64.
//
// El SDK de Xcode 26.5 trae libkmodc++.a con el slice x86_64 VACIO, asi que no
// define _realmain / _antimain, que c_start.o / c_stop.o (libkmod.a) referencian.
// En Intel hay que aportarlos nosotros. Segun el desensamblado de c_start.o:
//     rax = *(void**)_realmain;      // _realmain es una variable con un puntero
//     jmp  *((kmod_info_t*)rax)->start
// Es decir _realmain y _antimain son punteros a nuestro kmod_info. El loader del
// kernel corre los constructores estaticos (registro de OSMetaClass) por su cuenta.
#include <mach/kmod.h>

extern "C" kern_return_t _start(kmod_info_t *, void *);
extern "C" kern_return_t _stop(kmod_info_t *, void *);

extern "C" {
KMOD_EXPLICIT_DECL(cl.polarispro.lab.load, "0.1.0", _start, _stop)

// c_start.o / c_stop.o esperan estos punteros al kmod_info del modulo.
kmod_info_t *_realmain = &kmod_info;
kmod_info_t *_antimain = &kmod_info;
}
