// SPDX-License-Identifier: GPL-3.0-only
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <vulkan/vulkan.h>

#define VK_CHECK(call) do { VkResult r = (call); if (r != VK_SUCCESS) { \
    fprintf(stderr, "%s: VkResult %d\n", #call, r); return 1; } } while (0)
#define REQUIRE(cond, message) do { if (!(cond)) { \
    fprintf(stderr, "%s\n", message); return 1; } } while (0)

enum { COUNT = 64, GUARD = 4, WORDS = COUNT + 2 * GUARD + 1 };

static uint32_t input(unsigned i) {
    return i == GUARD + COUNT / 2 ? UINT32_MAX : UINT32_C(0x93ab0010) + 17 * i;
}

int main(int argc, char **argv) {
    REQUIRE(argc == 2 || (argc == 3 && strcmp(argv[2], "--skip-dispatch") == 0),
            "Usage: run-increment FILE.spv [--skip-dispatch]");
    FILE *f = fopen(argv[1], "rb");
    REQUIRE(f, "Cannot open SPIR-V file");
    REQUIRE(fseek(f, 0, SEEK_END) == 0, "Cannot seek SPIR-V file");
    long size = ftell(f);
    REQUIRE(size >= 20 && size % 4 == 0 && size <= 1024 * 1024, "Invalid SPIR-V size");
    rewind(f);
    uint32_t *code = malloc((size_t)size);
    REQUIRE(code && fread(code, 1, (size_t)size, f) == (size_t)size &&
            code[0] == UINT32_C(0x07230203), "Invalid SPIR-V file");
    fclose(f);

    VkInstance instance;
    VkApplicationInfo app = {.sType = VK_STRUCTURE_TYPE_APPLICATION_INFO,
        .pApplicationName = "PolarisPro increment", .apiVersion = VK_API_VERSION_1_3};
    VkInstanceCreateInfo instance_info = {.sType = VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO,
        .pApplicationInfo = &app};
    VK_CHECK(vkCreateInstance(&instance_info, NULL, &instance));
    uint32_t n = 1;
    VkPhysicalDevice physical;
    VK_CHECK(vkEnumeratePhysicalDevices(instance, &n, &physical));
    REQUIRE(n == 1, "Select exactly one software device with VK_DRIVER_FILES");
    VkPhysicalDeviceDriverProperties driver = {
        .sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DRIVER_PROPERTIES};
    VkPhysicalDeviceProperties2 props = {.sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2,
        .pNext = &driver};
    vkGetPhysicalDeviceProperties2(physical, &props);
    REQUIRE(props.properties.deviceType == VK_PHYSICAL_DEVICE_TYPE_CPU &&
            (driver.driverID == VK_DRIVER_ID_MESA_LLVMPIPE ||
             driver.driverID == VK_DRIVER_ID_GOOGLE_SWIFTSHADER),
            "Refusing a device other than CPU lavapipe or SwiftShader");
    printf("CPU Vulkan: %s | %s | API %u.%u.%u\n", props.properties.deviceName,
           driver.driverInfo, VK_API_VERSION_MAJOR(props.properties.apiVersion),
           VK_API_VERSION_MINOR(props.properties.apiVersion),
           VK_API_VERSION_PATCH(props.properties.apiVersion));
    REQUIRE(props.properties.apiVersion >= VK_API_VERSION_1_3, "Vulkan 1.3 required");

    VkPhysicalDeviceBufferDeviceAddressFeatures bda = {
        .sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_BUFFER_DEVICE_ADDRESS_FEATURES};
    VkPhysicalDeviceFeatures2 features = {.sType = VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2,
        .pNext = &bda};
    vkGetPhysicalDeviceFeatures2(physical, &features);
    REQUIRE(bda.bufferDeviceAddress && features.features.shaderInt64,
            "Shader needs bufferDeviceAddress and shaderInt64");
    bda.bufferDeviceAddressCaptureReplay = VK_FALSE;
    bda.bufferDeviceAddressMultiDevice = VK_FALSE;
    features.features = (VkPhysicalDeviceFeatures){.shaderInt64 = VK_TRUE};

    vkGetPhysicalDeviceQueueFamilyProperties(physical, &n, NULL);
    VkQueueFamilyProperties *families = calloc(n, sizeof(*families));
    REQUIRE(families, "No queue families");
    vkGetPhysicalDeviceQueueFamilyProperties(physical, &n, families);
    uint32_t family = 0;
    while (family < n && !(families[family].queueFlags & VK_QUEUE_COMPUTE_BIT)) ++family;
    free(families);
    REQUIRE(family < n, "No compute queue");
    float priority = 1.f;
    VkDeviceQueueCreateInfo queue_info = {.sType = VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO,
        .queueFamilyIndex = family, .queueCount = 1, .pQueuePriorities = &priority};
    VkDeviceCreateInfo device_info = {.sType = VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO,
        .pNext = &features, .queueCreateInfoCount = 1, .pQueueCreateInfos = &queue_info};
    VkDevice device;
    VK_CHECK(vkCreateDevice(physical, &device_info, NULL, &device));
    VkQueue queue;
    vkGetDeviceQueue(device, family, 0, &queue);

    VkBuffer buffer;
    VkBufferCreateInfo buffer_info = {.sType = VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO,
        .size = WORDS * sizeof(uint32_t), .usage = VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT |
        VK_BUFFER_USAGE_STORAGE_BUFFER_BIT};
    VK_CHECK(vkCreateBuffer(device, &buffer_info, NULL, &buffer));
    VkMemoryRequirements req;
    vkGetBufferMemoryRequirements(device, buffer, &req);
    VkPhysicalDeviceMemoryProperties memory_props;
    vkGetPhysicalDeviceMemoryProperties(physical, &memory_props);
    const VkMemoryPropertyFlags coherent = VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT |
        VK_MEMORY_PROPERTY_HOST_COHERENT_BIT;
    uint32_t type;
    for (type = 0; type < memory_props.memoryTypeCount; ++type)
        if ((req.memoryTypeBits & (1u << type)) &&
            (memory_props.memoryTypes[type].propertyFlags & coherent) == coherent) break;
    REQUIRE(type < memory_props.memoryTypeCount, "No host-visible coherent memory");
    VkMemoryAllocateFlagsInfo flags = {.sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_FLAGS_INFO,
        .flags = VK_MEMORY_ALLOCATE_DEVICE_ADDRESS_BIT};
    VkMemoryAllocateInfo alloc = {.sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO,
        .pNext = &flags, .allocationSize = req.size, .memoryTypeIndex = type};
    VkDeviceMemory memory;
    VK_CHECK(vkAllocateMemory(device, &alloc, NULL, &memory));
    VK_CHECK(vkBindBufferMemory(device, buffer, memory, 0));
    VkBufferDeviceAddressInfo addr_info = {.sType = VK_STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_INFO,
        .buffer = buffer};
    VkDeviceAddress addr = vkGetBufferDeviceAddress(device, &addr_info);
    REQUIRE(addr && addr % 4 == 0, "Invalid buffer device address");
    void *mapped;
    VK_CHECK(vkMapMemory(device, memory, 0, VK_WHOLE_SIZE, 0, &mapped));
    uint32_t *words = mapped;
    for (unsigned i = 0; i < WORDS; ++i) words[i] = input(i);
    words[WORDS - 1] = 0;

    VkShaderModule shader;
    VkShaderModuleCreateInfo module = {.sType = VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO,
        .codeSize = (size_t)size, .pCode = code};
    VK_CHECK(vkCreateShaderModule(device, &module, NULL, &shader));
    free(code);
    // Metal2Vulkan encodes the slot address with a -2^31 bias; the zero address is raw.
    struct {
        uint32_t dispatch_region[8];
        uint64_t slot_guest_base, zero_address;
        uint32_t unused[6], slot_offset, slot_length;
    } push = {
        .slot_guest_base = addr + GUARD * 4 - (UINT64_C(1) << 31),
        .zero_address = addr + (WORDS - 1) * 4,
        .slot_length = COUNT * 4,
    };
    _Static_assert(sizeof(push) == 80 && offsetof(__typeof__(push), slot_guest_base) == 32 &&
        offsetof(__typeof__(push), zero_address) == 40 &&
        offsetof(__typeof__(push), slot_offset) == 72, "Unexpected increment push ABI");
    VkPushConstantRange range = {.stageFlags = VK_SHADER_STAGE_COMPUTE_BIT, .size = sizeof(push)};
    VkPipelineLayoutCreateInfo layout_info = {.sType = VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO,
        .pushConstantRangeCount = 1, .pPushConstantRanges = &range};
    VkPipelineLayout layout;
    VK_CHECK(vkCreatePipelineLayout(device, &layout_info, NULL, &layout));
    VkComputePipelineCreateInfo pipe_info = {.sType = VK_STRUCTURE_TYPE_COMPUTE_PIPELINE_CREATE_INFO,
        .stage = {.sType = VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO,
            .stage = VK_SHADER_STAGE_COMPUTE_BIT, .module = shader, .pName = "main"},
        .layout = layout};
    VkPipeline pipe;
    VK_CHECK(vkCreateComputePipelines(device, VK_NULL_HANDLE, 1, &pipe_info, NULL, &pipe));

    VkCommandPool pool;
    VkCommandPoolCreateInfo pool_info = {.sType = VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO,
        .queueFamilyIndex = family};
    VK_CHECK(vkCreateCommandPool(device, &pool_info, NULL, &pool));
    VkCommandBuffer cmd;
    VkCommandBufferAllocateInfo cmd_alloc = {.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO,
        .commandPool = pool, .level = VK_COMMAND_BUFFER_LEVEL_PRIMARY, .commandBufferCount = 1};
    VK_CHECK(vkAllocateCommandBuffers(device, &cmd_alloc, &cmd));
    VkCommandBufferBeginInfo begin = {.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO,
        .flags = VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT};
    VK_CHECK(vkBeginCommandBuffer(cmd, &begin));
    vkCmdBindPipeline(cmd, VK_PIPELINE_BIND_POINT_COMPUTE, pipe);
    vkCmdPushConstants(cmd, layout, VK_SHADER_STAGE_COMPUTE_BIT, 0, sizeof(push), &push);
    if (argc == 2) vkCmdDispatch(cmd, COUNT, 1, 1);
    VkMemoryBarrier readback = {.sType = VK_STRUCTURE_TYPE_MEMORY_BARRIER,
        .srcAccessMask = VK_ACCESS_SHADER_WRITE_BIT, .dstAccessMask = VK_ACCESS_HOST_READ_BIT};
    vkCmdPipelineBarrier(cmd, VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT, VK_PIPELINE_STAGE_HOST_BIT,
                         0, 1, &readback, 0, NULL, 0, NULL);
    VK_CHECK(vkEndCommandBuffer(cmd));
    VkFence fence;
    VkFenceCreateInfo fence_info = {.sType = VK_STRUCTURE_TYPE_FENCE_CREATE_INFO};
    VK_CHECK(vkCreateFence(device, &fence_info, NULL, &fence));
    VkSubmitInfo submit = {.sType = VK_STRUCTURE_TYPE_SUBMIT_INFO,
        .commandBufferCount = 1, .pCommandBuffers = &cmd};
    VK_CHECK(vkQueueSubmit(queue, 1, &submit, fence));
    VK_CHECK(vkWaitForFences(device, 1, &fence, VK_TRUE, UINT64_C(10000000000)));

    int status = 0;
    for (unsigned i = 0; i < WORDS; ++i) {
        uint32_t expected = i == WORDS - 1 ? 0 : input(i) + (i >= GUARD && i < GUARD + COUNT);
        if (words[i] != expected) {
            fprintf(stderr, "Readback mismatch: word %u: expected 0x%08" PRIx32
                    ", got 0x%08" PRIx32 "\n", i, expected, words[i]);
            status = 2;
            break;
        }
    }
    if (!status)
        printf("Readback: %u increments, wrap=%" PRIu32 ", %u guards and zero word intact\n",
               COUNT, words[GUARD + COUNT / 2], 2 * GUARD);
    vkDestroyFence(device, fence, NULL);
    vkDestroyCommandPool(device, pool, NULL);
    vkDestroyPipeline(device, pipe, NULL);
    vkDestroyPipelineLayout(device, layout, NULL);
    vkDestroyShaderModule(device, shader, NULL);
    vkUnmapMemory(device, memory);
    vkDestroyBuffer(device, buffer, NULL);
    vkFreeMemory(device, memory, NULL);
    vkDestroyDevice(device, NULL);
    vkDestroyInstance(instance, NULL);
    return status;
}
