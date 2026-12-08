// SPDX-License-Identifier: GPL-3.0-only
#include <dlfcn.h>
#include <stdio.h>
#include <string.h>
#include <vulkan/vulkan.h>
#define CHECK(x) do { if (!(x)) { fprintf(stderr, "FALLA: %s\n", #x); return 1; } } while (0)
#define INST(T) PFN_vk##T T = (PFN_vk##T)get(instance, "vk" #T); CHECK(T)
#define DEV(T) PFN_vk##T T = (PFN_vk##T)GetDeviceProcAddr(device, "vk" #T); CHECK(T)
int main(int argc, char **argv) {
    if (argc != 2 && (argc != 3 || strcmp(argv[2], "denied"))) return 2;
    void *lib = dlopen(argv[1], RTLD_NOW | RTLD_LOCAL);
    if (!lib) { fprintf(stderr, "%s\n", dlerror()); return 1; }
    PFN_vkGetInstanceProcAddr get = dlsym(lib, "vk_icdGetInstanceProcAddr"); CHECK(get);
    VkInstance instance = VK_NULL_HANDLE;
    INST(CreateInstance);
    VkApplicationInfo app = {.sType=VK_STRUCTURE_TYPE_APPLICATION_INFO,.pApplicationName="PolarisPro fill test",.apiVersion=VK_API_VERSION_1_0};
    CHECK(CreateInstance(&(VkInstanceCreateInfo){.sType=VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO,.pApplicationInfo=&app}, NULL, &instance) == VK_SUCCESS);
    INST(EnumeratePhysicalDevices); INST(GetPhysicalDeviceProperties); INST(CreateDevice);
    INST(GetDeviceProcAddr); INST(DestroyInstance);
    VkPhysicalDevice physical; uint32_t n = 1;
    CHECK(EnumeratePhysicalDevices(instance, &n, &physical) == VK_SUCCESS && n == 1);
    VkPhysicalDeviceProperties props; GetPhysicalDeviceProperties(physical, &props);
    CHECK(props.deviceType == VK_PHYSICAL_DEVICE_TYPE_CPU && !strcmp(props.deviceName, "PolarisPro experimental fill"));
    float priority = 1;
    VkDeviceQueueCreateInfo qi = {.sType=VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO,.queueCount=1,.pQueuePriorities=&priority};
    VkDevice device;
    VkResult result = CreateDevice(physical, &(VkDeviceCreateInfo){.sType=VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO,.queueCreateInfoCount=1,.pQueueCreateInfos=&qi}, NULL, &device);
    if (argc == 3) {
        DestroyInstance(instance, NULL);
        dlclose(lib);
        CHECK(result == VK_ERROR_INITIALIZATION_FAILED);
        puts("OK: dispositivo CPU experimental enumerado; apertura IOKit sin privilegios rechazada");
        return 0;
    }
    if (result != VK_SUCCESS) { fprintf(stderr, "vkCreateDevice: %d\n", result); return 1; }
    DEV(GetDeviceQueue); DEV(CreateBuffer); DEV(AllocateMemory); DEV(BindBufferMemory); DEV(MapMemory); DEV(UnmapMemory);
    DEV(GetBufferMemoryRequirements); DEV(CreateCommandPool); DEV(AllocateCommandBuffers); DEV(BeginCommandBuffer); DEV(CmdFillBuffer);
    DEV(EndCommandBuffer); DEV(QueueSubmit); DEV(CreateFence); DEV(DestroyFence);
    DEV(GetFenceStatus); DEV(WaitForFences); DEV(ResetFences); DEV(DestroyCommandPool); DEV(DestroyBuffer); DEV(FreeMemory); DEV(DestroyDevice);
    VkQueue q; GetDeviceQueue(device,0,0,&q); CHECK(q);
    VkBuffer b;
    CHECK(CreateBuffer(device,&(VkBufferCreateInfo){.sType=VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO,.size=16,.usage=VK_BUFFER_USAGE_TRANSFER_DST_BIT},NULL,&b)==VK_SUCCESS);
    VkMemoryRequirements req; GetBufferMemoryRequirements(device,b,&req); CHECK(req.size>=16 && (req.memoryTypeBits&1));
    VkDeviceMemory mem;
    CHECK(AllocateMemory(device,&(VkMemoryAllocateInfo){.sType=VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO,.allocationSize=req.size},NULL,&mem)==VK_SUCCESS);
    CHECK(BindBufferMemory(device,b,mem,0)==VK_SUCCESS);
    void *p; CHECK(MapMemory(device,mem,0,VK_WHOLE_SIZE,0,&p)==VK_SUCCESS);
    volatile uint32_t *words=p; words[0]=7; words[1]=0; words[2]=0; words[3]=9;
    UnmapMemory(device,mem);
    VkCommandPool pool;
    CHECK(CreateCommandPool(device,&(VkCommandPoolCreateInfo){.sType=VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO},NULL,&pool)==VK_SUCCESS);
    VkCommandBuffer cb;
    CHECK(AllocateCommandBuffers(device,&(VkCommandBufferAllocateInfo){.sType=VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO,.commandPool=pool,.commandBufferCount=1},&cb)==VK_SUCCESS);
    CHECK(BeginCommandBuffer(cb,&(VkCommandBufferBeginInfo){.sType=VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO})==VK_SUCCESS);
    CmdFillBuffer(cb,b,4,8,0xabcdef01);
    CHECK(EndCommandBuffer(cb)==VK_SUCCESS);
    CHECK(MapMemory(device,mem,0,VK_WHOLE_SIZE,0,&p)==VK_SUCCESS); words=p;
    CHECK(words[0]==7 && words[1]==0 && words[2]==0 && words[3]==9);
    UnmapMemory(device,mem);
    VkFence fence;
    CHECK(CreateFence(device,&(VkFenceCreateInfo){.sType=VK_STRUCTURE_TYPE_FENCE_CREATE_INFO},NULL,&fence)==VK_SUCCESS);
    CHECK(GetFenceStatus(device,fence)==VK_NOT_READY);
    CHECK(WaitForFences(device,1,&fence,VK_TRUE,0)==VK_TIMEOUT);
    CHECK(QueueSubmit(q,1,&(VkSubmitInfo){.sType=VK_STRUCTURE_TYPE_SUBMIT_INFO,.commandBufferCount=1,.pCommandBuffers=&cb},fence)==VK_SUCCESS);
    CHECK(WaitForFences(device,1,&fence,VK_TRUE,1000000000)==VK_SUCCESS);
    CHECK(GetFenceStatus(device,fence)==VK_SUCCESS);
    CHECK(MapMemory(device,mem,0,VK_WHOLE_SIZE,0,&p)==VK_SUCCESS); words=p;
    CHECK(words[0]==7 && words[1]==0xabcdef01 && words[2]==0xabcdef01 && words[3]==9);
    UnmapMemory(device,mem); DestroyCommandPool(device,pool,NULL); DestroyBuffer(device,b,NULL); FreeMemory(device,mem,NULL);
    CHECK(ResetFences(device,1,&fence)==VK_SUCCESS);
    CHECK(GetFenceStatus(device,fence)==VK_NOT_READY);
    DestroyFence(device,fence,NULL);
    DestroyDevice(device,NULL); DestroyInstance(instance,NULL); dlclose(lib);
    puts("OK: app Vulkan → CmdFillBuffer → QueueSubmit → VkFence → lectura exacta y reset");
    return 0;
}
