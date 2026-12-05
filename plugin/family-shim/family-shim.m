// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//
// Fase 1, paso C1: hace que UN proceso de prueba vea las familias Metal 3 y Metal 4.
// Solo se carga con DYLD_INSERT_LIBRARIES en binarios propios; no se instala en
// /Library/GPUBundles ni toca WindowServer.
//
// Cómo arma Metal la lista de familias (medido en Tahoe 26.7.3, ver plan.md §1):
//   -[_MTLDevice initGPUFamilySupport] pide -[device featureProfile] y llama a
//   getSupportedFamilies(profile). Polaris (Bronze) devuelve 0x2711: sin Metal 3.
//
// Lo que hace este shim:
//   1. featureProfile -> 0x2712, el perfil de Vega/Navi, que trae Metal3 (5001).
//   2. supportsFamily:MTLGPUFamilyMetal4 (5002) -> YES. Ningún perfil Mac incluye
//      Metal4; el plan prevé añadirlo con este hook en el plugin propio.
//
// ES SOLO LA ETIQUETA. El driver Bronze actual no implementa mesh, ray tracing ni
// los objetos MTL4: sirve para desarrollar el plugin, no para usar Metal 3/4.
#import <Foundation/Foundation.h>
#import <Metal/Metal.h>
#import <objc/runtime.h>

static const uint64_t kProfileMetal3 = 0x2712; // Vega/Navi
static const NSInteger kFamilyMetal4 = 5002;

static IMP gOrigInitFamilies;
static IMP gOrigSupportsFamily;
static IMP gOrigFeatureProfile;
static uint64_t gOriginalProfile;

static uint64_t PolarisFeatureProfile(id self, SEL _cmd) {
    gOriginalProfile = ((uint64_t (*)(id, SEL))gOrigFeatureProfile)(self, _cmd);
    return gOriginalProfile < kProfileMetal3 ? kProfileMetal3 : gOriginalProfile;
}

// La clase del driver (BronzeMtlDevice) se carga recién al crear el dispositivo, así
// que el hook de featureProfile se pone aquí, justo antes de armar la lista.
static void PolarisInitFamilies(id self, SEL _cmd) {
    static dispatch_once_t once;
    dispatch_once(&once, ^{
        Method m = class_getInstanceMethod(object_getClass(self), @selector(featureProfile));
        if (m) {
            gOrigFeatureProfile = method_setImplementation(m, (IMP)PolarisFeatureProfile);
        } else {
            NSLog(@"PolarisFamilyShim: %s no tiene featureProfile; no lo cambio",
                  class_getName(object_getClass(self)));
        }
    });
    ((void (*)(id, SEL))gOrigInitFamilies)(self, _cmd);
}

static BOOL PolarisSupportsFamily(id self, SEL _cmd, NSInteger family) {
    if (family == kFamilyMetal4 && gOrigFeatureProfile) {
        return YES;
    }
    return ((BOOL (*)(id, SEL, NSInteger))gOrigSupportsFamily)(self, _cmd, family);
}

__attribute__((constructor)) static void PolarisFamilyShimInstall(void) {
    Class base = NSClassFromString(@"_MTLDevice");
    Method init = class_getInstanceMethod(base, NSSelectorFromString(@"initGPUFamilySupport"));
    Method supports = class_getInstanceMethod(base, @selector(supportsFamily:));
    if (!init || !supports) {
        NSLog(@"PolarisFamilyShim: _MTLDevice cambió en esta versión de macOS; no instalo nada");
        return;
    }
    gOrigInitFamilies = method_setImplementation(init, (IMP)PolarisInitFamilies);
    gOrigSupportsFamily = method_setImplementation(supports, (IMP)PolarisSupportsFamily);
}

// Para que la app de prueba sepa qué perfil reportaba el driver antes del shim.
uint64_t PolarisFamilyShimOriginalProfile(void) {
    return gOriginalProfile;
}
