// Copyright (c) 2026 Raimundo Gonzalez. PolyForm Strict 1.0.0, see LICENSE.md.
// Declaracion de modulo + glue de arranque para el kext de laboratorio x86_64.
//
// El SDK de Xcode 26.5 trae libkmodc++.a con el slice x86_64 VACIO, asi que no
// define _realmain / _antimain, que c_start.o / c_stop.o (libkmod.a) referencian.
// En Intel los aportamos nosotros. Desensamblado de c_start.o:
//     rax = *(void**)_realmain ; jmp *((kmod_info_t*)rax)->start
// Es decir _realmain y _antimain son punteros a nuestro kmod_info.
//
// Sin clase IOKit no hay constructores de OSMetaClass, asi que no hace falta
// correr __mod_init_func: kmod_info.start/stop apuntan directo a las funciones C.
#include <mach/kmod.h>

extern "C" kern_return_t PolarisProLabStart(kmod_info_t *, void *);
extern "C" kern_return_t PolarisProLabStop(kmod_info_t *, void *);

extern "C" {
KMOD_EXPLICIT_DECL(cl.polarispro.lab.load, "0.1.0", PolarisProLabStart, PolarisProLabStop)

kmod_info_t *_realmain = &kmod_info;
kmod_info_t *_antimain = &kmod_info;
}
