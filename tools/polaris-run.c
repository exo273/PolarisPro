// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
//
// Lanza un programa con el plugin polaris-mps cargado.
// Uso: polaris-run <programa> [args...]
//      POLARIS_MPS_LOG=1 polaris-run ...   (registro de cada GEMM)
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <libgen.h>
#include <mach-o/dyld.h>

int main(int argc, char **argv) {
    if (argc < 2) {
        fprintf(stderr, "uso: %s <programa> [args...]\n", argv[0]);
        return 2;
    }
    char self[4096]; uint32_t sz = sizeof self;
    if (_NSGetExecutablePath(self, &sz) != 0) return 1;
    char resolved[4096];
    if (!realpath(self, resolved)) return 1;
    char lib[4200];
    snprintf(lib, sizeof lib, "%s/libpolaris_mps.dylib", dirname(resolved));
    if (access(lib, R_OK) != 0) {
        fprintf(stderr, "no encuentro %s\n", lib);
        return 1;
    }
    const char *prev = getenv("DYLD_INSERT_LIBRARIES");
    char val[8400];
    if (prev && *prev) snprintf(val, sizeof val, "%s:%s", lib, prev);
    else snprintf(val, sizeof val, "%s", lib);
    setenv("DYLD_INSERT_LIBRARIES", val, 1);
    execvp(argv[1], argv + 1);
    perror(argv[1]);
    return 127;
}
