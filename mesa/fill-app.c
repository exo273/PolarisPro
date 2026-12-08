// SPDX-License-Identifier: GPL-3.0-only
#include <dlfcn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <vulkan/vulkan.h>
#define CHECK(x) do { if (!(x)) { fprintf(stderr, "FALLA: %s\n", #x); return 1; } } while (0)
#define INST(T) PFN_vk##T T = (PFN_vk##T)get(instance, "vk" #T); CHECK(T)
#define DEV(T) PFN_vk##T T = (PFN_vk##T)GetDeviceProcAddr(device, "vk" #T); CHECK(T)
int main(int argc, char **argv) {
    const int sdma = argc == 3 && !strcmp(argv[2], "sdma1");
    if (argc != 2 && (argc != 3 || (!sdma && strcmp(argv[2], "denied")))) return 2;
    const char *mode = getenv("POLARIS_VK_SDMA1_TEST");
    CHECK(sdma == (mode && !strcmp(mode, "1")));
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
    if (argc == 3 && !sdma) {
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
    if (sdma) {
        void *data;
        CHECK(MapMemory(device,mem,0,VK_WHOLE_SIZE,0,&data)==VK_SUCCESS);
        volatile uint32_t *w = data;
        for (unsigned j=0; j<5; j++) w[j]=j+11;
        UnmapMemory(device,mem);
        VkCommandPool cp;
        CHECK(CreateCommandPool(device,&(VkCommandPoolCreateInfo){.sType=VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO},NULL,&cp)==VK_SUCCESS);
        VkCommandBuffer cmd;
        CHECK(AllocateCommandBuffers(device,&(VkCommandBufferAllocateInfo){.sType=VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO,.commandPool=cp,.commandBufferCount=1},&cmd)==VK_SUCCESS);
        CHECK(BeginCommandBuffer(cmd,&(VkCommandBufferBeginInfo){.sType=VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO})==VK_SUCCESS);
        CmdFillBuffer(cmd,b,8,4,0xa51937c2);
        CHECK(EndCommandBuffer(cmd)==VK_SUCCESS);
        CHECK(MapMemory(device,mem,0,VK_WHOLE_SIZE,0,&data)==VK_SUCCESS);
        w=data;
        for (unsigned j=0; j<5; j++) CHECK(w[j]==j+11);
        UnmapMemory(device,mem);
        VkFence done;
        CHECK(CreateFence(device,&(VkFenceCreateInfo){.sType=VK_STRUCTURE_TYPE_FENCE_CREATE_INFO},NULL,&done)==VK_SUCCESS);
        CHECK(GetFenceStatus(device,done)==VK_NOT_READY);
        CHECK(QueueSubmit(q,1,&(VkSubmitInfo){.sType=VK_STRUCTURE_TYPE_SUBMIT_INFO,.commandBufferCount=1,.pCommandBuffers=&cmd},done)==VK_SUCCESS);
        CHECK(WaitForFences(device,1,&done,VK_TRUE,1000000000)==VK_SUCCESS);
        CHECK(MapMemory(device,mem,0,VK_WHOLE_SIZE,0,&data)==VK_SUCCESS);
        w=data;
        for (unsigned j=0; j<5; j++) CHECK(w[j]==(j==2 ? 0xa51937c2u : j+11));
        UnmapMemory(device,mem);
        DestroyFence(device,done,NULL); DestroyCommandPool(device,cp,NULL);
        DestroyBuffer(device,b,NULL); FreeMemory(device,mem,NULL);
        DestroyDevice(device,NULL); DestroyInstance(instance,NULL); dlclose(lib);
        puts("OK: Vulkan -> polaris-drm -> SDMA1 -> VRAM -> lectura del buffer con vecinos intactos");
        return 0;
    }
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
    DEV(CreateImage); DEV(DestroyImage); DEV(GetImageMemoryRequirements); DEV(BindImageMemory);
    DEV(GetImageSubresourceLayout); DEV(CmdPipelineBarrier); DEV(CmdCopyBufferToImage); DEV(CmdCopyImageToBuffer);
    INST(GetPhysicalDeviceFormatProperties);
    VkFormatProperties format;
    GetPhysicalDeviceFormatProperties(physical,VK_FORMAT_R8G8B8A8_UINT,&format);
    CHECK((format.linearTilingFeatures & (VK_FORMAT_FEATURE_TRANSFER_SRC_BIT|VK_FORMAT_FEATURE_TRANSFER_DST_BIT)) ==
          (VK_FORMAT_FEATURE_TRANSFER_SRC_BIT|VK_FORMAT_FEATURE_TRANSFER_DST_BIT));
    VkImage img;
    CHECK(CreateImage(device,&(VkImageCreateInfo){.sType=VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO,.imageType=VK_IMAGE_TYPE_2D,
          .format=VK_FORMAT_R8G8B8A8_UINT,.extent={3,2,1},.mipLevels=1,.arrayLayers=1,.samples=VK_SAMPLE_COUNT_1_BIT,
          .tiling=VK_IMAGE_TILING_LINEAR,.usage=VK_IMAGE_USAGE_TRANSFER_SRC_BIT|VK_IMAGE_USAGE_TRANSFER_DST_BIT},NULL,&img)==VK_SUCCESS);
    GetImageMemoryRequirements(device,img,&req);
    VkDeviceMemory img_mem;
    CHECK(AllocateMemory(device,&(VkMemoryAllocateInfo){.sType=VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO,
          .allocationSize=req.size},NULL,&img_mem)==VK_SUCCESS);
    CHECK(BindImageMemory(device,img,img_mem,0)==VK_SUCCESS);
    VkSubresourceLayout sub;
    GetImageSubresourceLayout(device,img,&(VkImageSubresource){VK_IMAGE_ASPECT_COLOR_BIT,0,0},&sub);
    CHECK(sub.rowPitch>=12 && sub.rowPitch%4==0 && sub.size>=sub.rowPitch*2 && sub.size<=req.size);
    const uint32_t pitch = sub.rowPitch/4, texels = sub.size/4;
    VkBuffer rb;
    CHECK(CreateBuffer(device,&(VkBufferCreateInfo){.sType=VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO,.size=24,
          .usage=VK_BUFFER_USAGE_TRANSFER_DST_BIT},NULL,&rb)==VK_SUCCESS);
    GetBufferMemoryRequirements(device,rb,&req);
    VkDeviceMemory rb_mem;
    CHECK(AllocateMemory(device,&(VkMemoryAllocateInfo){.sType=VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO,
          .allocationSize=req.size},NULL,&rb_mem)==VK_SUCCESS);
    CHECK(BindBufferMemory(device,rb,rb_mem,0)==VK_SUCCESS);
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
        fprintf(stderr, "Iteración de relleno/copia/imagen/sincronización %u/16\n", i);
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
        /* Image round trip: b words 1..4 → texels (1,0),(2,0),(1,1),(2,1) → rb words 1,2,4,5. */
        CHECK(MapMemory(device,img_mem,0,VK_WHOLE_SIZE,0,&p)==VK_SUCCESS); words=p;
        for (uint32_t j=0; j<texels; j++) words[j]=0xa0000000u+j;
        UnmapMemory(device,img_mem);
        CHECK(MapMemory(device,rb_mem,0,VK_WHOLE_SIZE,0,&p)==VK_SUCCESS); words=p;
        for (unsigned j=0; j<6; j++) words[j]=0xb0000000u+j;
        UnmapMemory(device,rb_mem);
        CHECK(ResetCommandBuffer(cb[0],0)==VK_SUCCESS);
        CHECK(BeginCommandBuffer(cb[0],&begin)==VK_SUCCESS);
        VkImageMemoryBarrier barrier = {.sType=VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER,.image=img,
            .srcAccessMask=VK_ACCESS_TRANSFER_READ_BIT,.dstAccessMask=VK_ACCESS_TRANSFER_WRITE_BIT,
            .oldLayout=i==1 ? VK_IMAGE_LAYOUT_UNDEFINED : VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
            .newLayout=VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
            .srcQueueFamilyIndex=VK_QUEUE_FAMILY_IGNORED,.dstQueueFamilyIndex=VK_QUEUE_FAMILY_IGNORED,
            .subresourceRange={VK_IMAGE_ASPECT_COLOR_BIT,0,1,0,1}};
        CmdPipelineBarrier(cb[0],VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,0,0,NULL,0,NULL,1,&barrier);
        const VkBufferImageCopy upload = {.bufferOffset=4,.bufferRowLength=2,
            .imageSubresource={VK_IMAGE_ASPECT_COLOR_BIT,0,0,1},.imageOffset={1,0,0},.imageExtent={2,2,1}};
        CmdCopyBufferToImage(cb[0],b,img,VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,1,&upload);
        barrier.srcAccessMask=VK_ACCESS_TRANSFER_WRITE_BIT; barrier.dstAccessMask=VK_ACCESS_TRANSFER_READ_BIT;
        barrier.oldLayout=VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL; barrier.newLayout=VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL;
        CmdPipelineBarrier(cb[0],VK_PIPELINE_STAGE_TRANSFER_BIT,VK_PIPELINE_STAGE_TRANSFER_BIT,0,0,NULL,0,NULL,1,&barrier);
        const VkBufferImageCopy download = {.bufferOffset=4,.bufferRowLength=3,
            .imageSubresource={VK_IMAGE_ASPECT_COLOR_BIT,0,0,1},.imageOffset={1,0,0},.imageExtent={2,2,1}};
        CmdCopyImageToBuffer(cb[0],img,VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,rb,1,&download);
        CHECK(EndCommandBuffer(cb[0])==VK_SUCCESS);
        CHECK(MapMemory(device,img_mem,0,VK_WHOLE_SIZE,0,&p)==VK_SUCCESS); words=p;
        for (uint32_t j=0; j<texels; j++) CHECK(words[j]==0xa0000000u+j);
        UnmapMemory(device,img_mem);
        CHECK(MapMemory(device,rb_mem,0,VK_WHOLE_SIZE,0,&p)==VK_SUCCESS); words=p;
        for (unsigned j=0; j<6; j++) CHECK(words[j]==0xb0000000u+j);
        UnmapMemory(device,rb_mem);
        CHECK(QueueSubmit(q,1,&(VkSubmitInfo){.sType=VK_STRUCTURE_TYPE_SUBMIT_INFO,.commandBufferCount=1,.pCommandBuffers=cb},fence)==VK_SUCCESS);
        CHECK(WaitForFences(device,1,&fence,VK_TRUE,1000000000)==VK_SUCCESS);
        CHECK(ResetFences(device,1,&fence)==VK_SUCCESS);
        CHECK(MapMemory(device,img_mem,0,VK_WHOLE_SIZE,0,&p)==VK_SUCCESS); words=p;
        for (uint32_t j=0; j<texels; j++) {
            uint32_t expected = 0xa0000000u+j;
            if (j==1) expected=300+i; else if (j==2) expected=i;
            else if (j==pitch+1) expected=400+i; else if (j==pitch+2) expected=9;
            CHECK(words[j]==expected);
        }
        UnmapMemory(device,img_mem);
        CHECK(MapMemory(device,rb_mem,0,VK_WHOLE_SIZE,0,&p)==VK_SUCCESS); words=p;
        const uint32_t readback[] = {0xb0000000u,300+i,i,0xb0000003u,400+i,9};
        for (unsigned j=0; j<6; j++) CHECK(words[j]==readback[j]);
        UnmapMemory(device,rb_mem);
        CHECK(MapMemory(device,mem,0,VK_WHOLE_SIZE,0,&p)==VK_SUCCESS); words=p;
        for (unsigned j=0; j<5; j++) CHECK(words[j]==previous[j]);
        UnmapMemory(device,mem);
        CHECK(ResetCommandBuffer(cb[0],0)==VK_SUCCESS);
        CHECK(ResetCommandBuffer(cb[1],0)==VK_SUCCESS);
    }
    DestroyBuffer(device,dst,NULL); FreeMemory(device,dst_mem,NULL);
    DestroyBuffer(device,rb,NULL); FreeMemory(device,rb_mem,NULL);
    DestroyImage(device,img,NULL); FreeMemory(device,img_mem,NULL);
    DestroySemaphore(device,sem,NULL); DestroyFence(device,fence,NULL);
    DestroyCommandPool(device,pool,NULL); DestroyBuffer(device,b,NULL); FreeMemory(device,mem,NULL);
    DestroyDevice(device,NULL); DestroyInstance(instance,NULL); dlclose(lib);
    puts("OK: app Vulkan: 16 iteraciones: relleno, copias buffer/imagen, layouts, reset, semáforo y fence");
    return 0;
}
