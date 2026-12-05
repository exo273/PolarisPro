// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
// Declaracion de modulo + glue de arranque para el kext de laboratorio x86_64.
//
// El SDK de Xcode 26.5 trae libkmodc++.a con el slice x86_64 VACIO, asi que no
// define _realmain / _antimain, que c_start.o / c_stop.o (libkmod.a) referencian.
// En Intel los aportamos nosotros. Desensamblado de c_start.o:
//     jmp *_realmain
// _realmain/_antimain guardan las funciones de arranque/parada.
//
// Sin clase IOKit no hay constructores de OSMetaClass, asi que no hace falta
// correr __mod_init_func: kmod_info.start/stop apuntan directo a las funciones C.
#include <mach/kmod.h>

extern "C" kern_return_t PolarisProLabStart(kmod_info_t *, void *);
extern "C" kern_return_t PolarisProLabStop(kmod_info_t *, void *);

extern "C" {
KMOD_EXPLICIT_DECL(cl.polarispro.lab.load, "0.1.0", PolarisProLabStart, PolarisProLabStop)

// Corregido: c_start.o hace `jmp *_realmain`, o sea _realmain guarda la FUNCION
// de arranque, no &kmod_info. Apuntarlo a kmod_info (datos, NX) fue el NX fault
// del primer panic. Hoy kmod_info.start ya apunta directo a nuestras funciones,
// asi que c_start no se usa; esto queda correcto por si se enlaza.
kmod_start_func_t *_realmain = PolarisProLabStart;
kmod_stop_func_t *_antimain = PolarisProLabStop;
}
