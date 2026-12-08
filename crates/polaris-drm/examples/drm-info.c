// SPDX-License-Identifier: GPL-3.0-only
#include <assert.h>
#include <dlfcn.h>
#include <errno.h>
#include <stdio.h>
#include <string.h>
#include <amdgpu.h>
#include <amdgpu_drm.h>

int main(int argc, char **argv) {
    if (argc != 3) return 2;
    void *lib = dlopen(argv[1], RTLD_NOW | RTLD_LOCAL);
    if (!lib) { fprintf(stderr, "%s\n", dlerror()); return 1; }
    int (*open_uc)(amdgpu_device_handle *) = dlsym(lib, "polaris_drm_open");
    int (*close_uc)(amdgpu_device_handle) = dlsym(lib, "amdgpu_device_deinitialize");
    int (*query)(amdgpu_device_handle, unsigned, unsigned, void *) = dlsym(lib, "amdgpu_query_info");
    int (*present)(void) = dlsym(lib, "polaris_drm_service_present");
    assert(open_uc && close_uc && query && present);
    assert(present() == 1);
    struct drm_amdgpu_memory_info m;
    assert(query(NULL, AMDGPU_INFO_MEMORY, sizeof m, &m) == -EINVAL);
    amdgpu_device_handle dev = NULL;
    int rc = open_uc(&dev);
    if (!strcmp(argv[2], "denied")) {
        assert(rc == -EACCES && dev == NULL);
        puts("OK: símbolos C, handle nulo y apertura sin privilegios rechazada");
        return 0;
    }
    if (rc != 0) { fprintf(stderr, "polaris_drm_open: %d\n", rc); return 1; }
    assert(query(dev, AMDGPU_INFO_MEMORY, sizeof m, &m) == 0);
    assert(m.vram.total_heap_size == 0 && m.cpu_accessible_vram.total_heap_size == 0);
    assert(m.gtt.total_heap_size == (256u << 20) && m.gtt.max_allocation == (16u << 20));
    unsigned accel = 1;
    assert(query(dev, AMDGPU_INFO_ACCEL_WORKING, sizeof accel, &accel) == 0 && accel == 0);
    assert(query(dev, AMDGPU_INFO_DEV_INFO, sizeof accel, &accel) == -ENOTSUP);
    assert(close_uc(dev) == 0);
    puts("OK: libdrm INFO vía IOKit: GTT 256 MiB, BO máximo 16 MiB, sin aceleración");
    return 0;
}
