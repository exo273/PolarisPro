// SPDX-License-Identifier: GPL-3.0-only
#include <dlfcn.h>
#include <stdio.h>
#include <vulkan/vulkan.h>

#define REQUIRE(expr) do { if (!(expr)) { fprintf(stderr, "FALLA: %s\n", #expr); return 1; } } while (0)

int main(int argc, char **argv) {
    if (argc != 2) return 2;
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
    return 0;
}
