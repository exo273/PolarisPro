# Primera prueba de un shader real, no un test de PM4 solamente.
# gfx803, VMID 0. SGPR0/1: dirección MC del dword de salida, alineada a 4.
# Un único workgroup con un hilo: escribe 0x4b495100 y termina.
# Asamblea: llvm-mc -triple=amdgcn-amd-amdhsa -mcpu=gfx803 -filetype=obj
#           llvm-objcopy --only-section=.text -O binary
.text
.p2align 8
.globl polaris_probe
polaris_probe:
    v_mov_b32_e32 v0, s0
    v_mov_b32_e32 v1, s1
    v_mov_b32_e32 v2, 0x4b495100
    flat_store_dword v[0:1], v2
    s_waitcnt vmcnt(0)
    s_endpgm
