// SPDX-License-Identifier: GPL-3.0-only
// Link-only compatibility for the inactive Linux winsys on Darwin.
#include <errno.h>
#include <stddef.h>
#include <xf86drm.h>
#include <amdgpu.h>

#define UNAVAILABLE(name, args) int name args { return -ENOTSUP; }
UNAVAILABLE(amdgpu_device_initialize, (int fd, uint32_t *major, uint32_t *minor, amdgpu_device_handle *dev))
UNAVAILABLE(amdgpu_device_get_fd, (amdgpu_device_handle dev))
UNAVAILABLE(amdgpu_bo_alloc, (amdgpu_device_handle dev, struct amdgpu_bo_alloc_request *req, amdgpu_bo_handle *bo))
UNAVAILABLE(amdgpu_bo_cpu_map, (amdgpu_bo_handle bo, void **cpu))
UNAVAILABLE(amdgpu_bo_cpu_unmap, (amdgpu_bo_handle bo))
UNAVAILABLE(amdgpu_bo_export, (amdgpu_bo_handle bo, enum amdgpu_bo_handle_type type, uint32_t *result))
UNAVAILABLE(amdgpu_bo_free, (amdgpu_bo_handle bo))
UNAVAILABLE(amdgpu_bo_import, (amdgpu_device_handle dev, enum amdgpu_bo_handle_type type, uint32_t handle, struct amdgpu_bo_import_result *out))
UNAVAILABLE(amdgpu_create_bo_from_user_mem, (amdgpu_device_handle dev, void *cpu, uint64_t size, amdgpu_bo_handle *bo))
UNAVAILABLE(amdgpu_query_sw_info, (amdgpu_device_handle dev, enum amdgpu_sw_info info, void *value))
UNAVAILABLE(amdgpu_va_range_alloc, (amdgpu_device_handle dev, enum amdgpu_gpu_va_range type, uint64_t size, uint64_t alignment, uint64_t requested, uint64_t *base, amdgpu_va_handle *out, uint64_t flags))
UNAVAILABLE(amdgpu_va_range_free, (amdgpu_va_handle va))
UNAVAILABLE(amdgpu_va_range_query, (amdgpu_device_handle dev, enum amdgpu_gpu_va_range type, uint64_t *start, uint64_t *end))
const char *amdgpu_get_marketing_name(amdgpu_device_handle dev) { return NULL; }

UNAVAILABLE(drmGetDevice2, (int fd, uint32_t flags, drmDevicePtr *dev))
UNAVAILABLE(drmGetDeviceFromDevId, (dev_t id, uint32_t flags, drmDevicePtr *dev))
int drmGetDevices2(uint32_t flags, drmDevicePtr devices[], int n) { return 0; }
int drmDevicesEqual(drmDevicePtr a, drmDevicePtr b) { return 0; }
void drmFreeDevice(drmDevicePtr *dev) { }
void drmFreeDevices(drmDevicePtr devs[], int n) { }
void drmFreeVersion(drmVersionPtr version) { }
drmVersionPtr drmGetVersion(int fd) { errno = ENOTSUP; return NULL; }
char *drmGetFormatModifierName(uint64_t modifier) { return NULL; }
int drmIoctl(int fd, unsigned long request, void *arg) { errno = ENOTSUP; return -1; }
UNAVAILABLE(drmGetCap, (int fd, uint64_t cap, uint64_t *value))
UNAVAILABLE(drmSyncobjCreate, (int fd, uint32_t flags, uint32_t *handle))
UNAVAILABLE(drmSyncobjDestroy, (int fd, uint32_t handle))
UNAVAILABLE(drmSyncobjExportSyncFile, (int fd, uint32_t handle, int *out))
UNAVAILABLE(drmSyncobjFDToHandle, (int fd, int obj, uint32_t *out))
UNAVAILABLE(drmSyncobjHandleToFD, (int fd, uint32_t handle, int *out))
UNAVAILABLE(drmSyncobjImportSyncFile, (int fd, uint32_t handle, int file))
UNAVAILABLE(drmSyncobjQuery2, (int fd, uint32_t *handles, uint64_t *points, uint32_t n, uint32_t flags))
UNAVAILABLE(drmSyncobjReset, (int fd, const uint32_t *handles, uint32_t n))
UNAVAILABLE(drmSyncobjSignal, (int fd, const uint32_t *handles, uint32_t n))
UNAVAILABLE(drmSyncobjTimelineSignal, (int fd, const uint32_t *handles, uint64_t *points, uint32_t n))
UNAVAILABLE(drmSyncobjTimelineWait, (int fd, uint32_t *handles, uint64_t *points, unsigned n, int64_t timeout, unsigned flags, uint32_t *first))
UNAVAILABLE(drmSyncobjTransfer, (int fd, uint32_t dst, uint64_t dst_point, uint32_t src, uint64_t src_point, uint32_t flags))
UNAVAILABLE(drmSyncobjWait, (int fd, uint32_t *handles, unsigned n, int64_t timeout, unsigned flags, uint32_t *first))
