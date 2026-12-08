// SPDX-License-Identifier: GPL-3.0-only
#include <dlfcn.h>
#include <errno.h>
#include <stdio.h>
#include <string.h>
#include <vulkan/vulkan.h>

#define REQUIRE(expr) do { if (!(expr)) { fprintf(stderr, "FALLA: %s\n", #expr); return 1; } } while (0)

int main(int argc, char **argv) {
    if (argc != 2 && argc != 3) return 2;
    void *lib = dlopen(argv[1], RTLD_NOW | RTLD_LOCAL);
    if (!lib) { fprintf(stderr, "%s\n", dlerror()); return 1; }
    PFN_vkGetInstanceProcAddr get = dlsym(lib, "vk_icdGetInstanceProcAddr");
    REQUIRE(get);
    PFN_vkCreateInstance create = (PFN_vkCreateInstance)get(NULL, "vkCreateInstance");
    VkInstanceCreateInfo ci = { .sType = VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO };
    VkInstance instance = VK_NULL_HANDLE;
    REQUIRE(create && create(&ci, NULL, &instance) == VK_SUCCESS);
    PFN_vkEnumeratePhysicalDevices enumerate = (PFN_vkEnumeratePhysicalDevices)get(instance, "vkEnumeratePhysicalDevices");
    PFN_vkDestroyInstance destroy = (PFN_vkDestroyInstance)get(instance, "vkDestroyInstance");
    REQUIRE(enumerate && destroy);
    uint32_t count = UINT32_MAX;
    VkResult result = enumerate(instance, &count, NULL);
    destroy(instance, NULL);
    REQUIRE(result == VK_SUCCESS && count == 0);
    puts("OK: RADV cargado, instancia Vulkan creada, ningún dispositivo GPU anunciado");
    if (argc == 3) {
        int (*winsys_probe)(void) = dlsym(lib, "polaris_radv_winsys_probe");
        REQUIRE(winsys_probe);
        int (*contract_probe)(void) = dlsym(lib, "polaris_radv_winsys_contract_probe");
        REQUIRE(contract_probe && contract_probe() == 0);
        int (*submit_contract)(void) = dlsym(lib, "polaris_radv_submit_contract_probe");
        REQUIRE(submit_contract && submit_contract() == 0);
        int (*queue_contract)(void) = dlsym(lib, "polaris_radv_queue_contract_probe");
        REQUIRE(queue_contract && queue_contract() == 0);
        puts("OK: contrato privado CmdFillBuffer → QueueSubmit → driver_submit");
        int (*fence_contract)(void) = dlsym(lib, "polaris_radv_fence_contract_probe");
        REQUIRE(fence_contract && fence_contract() == 0);
        puts("OK: contrato VkFence: espera, señal y reset");
        int (*batch)(void) = dlsym(lib, "polaris_radv_batch_contract_probe");
        REQUIRE(batch && batch() == 0);
        puts("OK: lote de rellenos y dependencias binarias");
        int (*copy_contract)(void) = dlsym(lib, "polaris_radv_copy_contract_probe");
        REQUIRE(copy_contract && copy_contract() == 0);
        puts("OK: copia CPU multirregión y rechazo sin escrituras");
        int (*image_contract)(void) = dlsym(lib, "polaris_radv_image_contract_probe");
        REQUIRE(image_contract && image_contract() == 0);
        puts("OK: imagen lineal: buffer ↔ imagen, padding y layouts");
        int rc = winsys_probe();
        if (rc != 0 && !(rc == -EACCES && !strcmp(argv[2], "denied"))) {
            fprintf(stderr, "FALLA: sonda winsys (%d)\n", rc);
            return 1;
        }
        if (!strcmp(argv[2], "denied")) {
            REQUIRE(rc == -EACCES);
            puts("OK: winsys Darwin presente; apertura sin privilegios rechazada");
        } else {
            REQUIRE(!strcmp(argv[2], "winsys") && rc == 0);
            puts("OK: winsys RADV vía IOKit: BO/VA, mapa CPU, relleno, fence y timeline");
        }
    }
    return 0;
}
