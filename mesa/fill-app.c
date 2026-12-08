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
    CHECK(CreateBuffer(device,&(VkBufferCreateInfo){.sType=VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO,.size=20,.usage=VK_BUFFER_USAGE_TRANSFER_DST_BIT|VK_BUFFER_USAGE_TRANSFER_SRC_BIT},NULL,&b)==VK_SUCCESS);
    VkMemoryRequirements req; GetBufferMemoryRequirements(device,b,&req); CHECK(req.size>=20 && (req.memoryTypeBits&1));
    VkDeviceMemory mem;
    CHECK(AllocateMemory(device,&(VkMemoryAllocateInfo){.sType=VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO,.allocationSize=req.size},NULL,&mem)==VK_SUCCESS);
    CHECK(BindBufferMemory(device,b,mem,0)==VK_SUCCESS);
    DEV(CmdCopyBuffer);
    VkBuffer dst;
    CHECK(CreateBuffer(device,&(VkBufferCreateInfo){.sType=VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO,.size=20,
          .usage=VK_BUFFER_USAGE_TRANSFER_DST_BIT},NULL,&dst)==VK_SUCCESS);
    GetBufferMemoryRequirements(device,dst,&req);
    VkDeviceMemory dst_mem;
    CHECK(AllocateMemory(device,&(VkMemoryAllocateInfo){.sType=VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO,
          .allocationSize=req.size},NULL,&dst_mem)==VK_SUCCESS);
    CHECK(BindBufferMemory(device,dst,dst_mem,0)==VK_SUCCESS);
    const uint32_t seed[5] = {11,12,13,14,15};
    void *p; CHECK(MapMemory(device,mem,0,VK_WHOLE_SIZE,0,&p)==VK_SUCCESS);
    volatile uint32_t *words=p; words[0]=7; words[1]=0; words[2]=0; words[3]=0; words[4]=9;
    UnmapMemory(device,mem);
    DEV(ResetCommandBuffer); DEV(CreateSemaphore); DEV(DestroySemaphore);
    VkCommandPool pool;
    CHECK(CreateCommandPool(device,&(VkCommandPoolCreateInfo){.sType=VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO,
          .flags=VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT},NULL,&pool)==VK_SUCCESS);
    VkCommandBuffer cb[2];
    CHECK(AllocateCommandBuffers(device,&(VkCommandBufferAllocateInfo){.sType=VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO,
          .commandPool=pool,.commandBufferCount=2},cb)==VK_SUCCESS);
    VkFence fence;
    CHECK(CreateFence(device,&(VkFenceCreateInfo){.sType=VK_STRUCTURE_TYPE_FENCE_CREATE_INFO},NULL,&fence)==VK_SUCCESS);
    VkSemaphore sem;
    CHECK(CreateSemaphore(device,&(VkSemaphoreCreateInfo){.sType=VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO},NULL,&sem)==VK_SUCCESS);
    const VkCommandBufferBeginInfo begin = {.sType=VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO};
    const VkPipelineStageFlags stage = VK_PIPELINE_STAGE_TRANSFER_BIT;
    const VkSubmitInfo producer = {.sType=VK_STRUCTURE_TYPE_SUBMIT_INFO,.commandBufferCount=2,.pCommandBuffers=cb,
                                   .signalSemaphoreCount=1,.pSignalSemaphores=&sem};
    const VkSubmitInfo consumer = {.sType=VK_STRUCTURE_TYPE_SUBMIT_INFO,.commandBufferCount=1,.pCommandBuffers=cb+1,
                                   .waitSemaphoreCount=1,.pWaitSemaphores=&sem,.pWaitDstStageMask=&stage};
    uint32_t previous[5] = {7,0,0,0,9};
    for (uint32_t i=1; i<=16; i++) {
        fprintf(stderr, "Iteración de relleno/copia/sincronización %u/16\n", i);
        CHECK(MapMemory(device,dst_mem,0,VK_WHOLE_SIZE,0,&p)==VK_SUCCESS);
        words=p;
        for (unsigned j=0; j<5; j++) words[j]=seed[j];
        UnmapMemory(device,dst_mem);
        CHECK(GetFenceStatus(device,fence)==VK_NOT_READY);
        CHECK(WaitForFences(device,1,&fence,VK_TRUE,0)==VK_TIMEOUT);
        CHECK(BeginCommandBuffer(cb[0],&begin)==VK_SUCCESS);
        CmdFillBuffer(cb[0],b,8,4,i);
        CmdFillBuffer(cb[0],b,4,4,100+i);
        CHECK(EndCommandBuffer(cb[0])==VK_SUCCESS);
        CHECK(BeginCommandBuffer(cb[1],&begin)==VK_SUCCESS);
        CmdFillBuffer(cb[1],b,12,4,200+i);
        CHECK(EndCommandBuffer(cb[1])==VK_SUCCESS);
        CHECK(MapMemory(device,mem,0,VK_WHOLE_SIZE,0,&p)==VK_SUCCESS); words=p;
        for (unsigned j=0; j<5; j++) CHECK(words[j]==previous[j]);
        UnmapMemory(device,mem);
        CHECK(QueueSubmit(q,1,&producer,fence)==VK_SUCCESS);
        CHECK(WaitForFences(device,1,&fence,VK_TRUE,1000000000)==VK_SUCCESS);
        CHECK(ResetFences(device,1,&fence)==VK_SUCCESS);
        CHECK(MapMemory(device,mem,0,VK_WHOLE_SIZE,0,&p)==VK_SUCCESS); words=p;
        CHECK(words[0]==7 && words[1]==100+i && words[2]==i && words[3]==200+i && words[4]==9);
        UnmapMemory(device,mem);
        CHECK(ResetCommandBuffer(cb[1],0)==VK_SUCCESS);
        CHECK(BeginCommandBuffer(cb[1],&begin)==VK_SUCCESS);
        CmdFillBuffer(cb[1],b,4,4,300+i);
        const VkBufferCopy regions[] = {{12,12,4}, {8,4,4}};
        CmdCopyBuffer(cb[1],b,dst,2,regions);
        CHECK(EndCommandBuffer(cb[1])==VK_SUCCESS);
        CHECK(MapMemory(device,mem,0,VK_WHOLE_SIZE,0,&p)==VK_SUCCESS); words=p;
        CHECK(words[0]==7 && words[1]==100+i && words[2]==i && words[3]==200+i && words[4]==9);
        words[3]=400+i; /* Detect accidental replay of the old recording. */
        UnmapMemory(device,mem);
        CHECK(MapMemory(device,dst_mem,0,VK_WHOLE_SIZE,0,&p)==VK_SUCCESS); words=p;
        for (unsigned j=0; j<5; j++) CHECK(words[j]==seed[j]);
        UnmapMemory(device,dst_mem);
        CHECK(QueueSubmit(q,1,&consumer,fence)==VK_SUCCESS);
        CHECK(WaitForFences(device,1,&fence,VK_TRUE,1000000000)==VK_SUCCESS);
        CHECK(GetFenceStatus(device,fence)==VK_SUCCESS);
        CHECK(MapMemory(device,mem,0,VK_WHOLE_SIZE,0,&p)==VK_SUCCESS); words=p;
        previous[1]=300+i; previous[2]=i; previous[3]=400+i;
        for (unsigned j=0; j<5; j++) CHECK(words[j]==previous[j]);
        UnmapMemory(device,mem);
        CHECK(MapMemory(device,dst_mem,0,VK_WHOLE_SIZE,0,&p)==VK_SUCCESS); words=p;
        const uint32_t copied[] = {11,i,13,400+i,15};
        for (unsigned j=0; j<5; j++) CHECK(words[j]==copied[j]);
        UnmapMemory(device,dst_mem);
        CHECK(ResetFences(device,1,&fence)==VK_SUCCESS);
        CHECK(GetFenceStatus(device,fence)==VK_NOT_READY);
        CHECK(ResetCommandBuffer(cb[0],0)==VK_SUCCESS);
        CHECK(ResetCommandBuffer(cb[1],0)==VK_SUCCESS);
    }
    DestroyBuffer(device,dst,NULL); FreeMemory(device,dst_mem,NULL);
    DestroySemaphore(device,sem,NULL); DestroyFence(device,fence,NULL);
    DestroyCommandPool(device,pool,NULL); DestroyBuffer(device,b,NULL); FreeMemory(device,mem,NULL);
    DestroyDevice(device,NULL); DestroyInstance(instance,NULL); dlclose(lib);
    puts("OK: app Vulkan: 16 iteraciones: relleno, copia multirregión, reset, semáforo y fence");
    return 0;
}
