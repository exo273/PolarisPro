# Variante MUBUF con el descriptor de libdrm basic_tests (s[2:3] = -1, 0xf000).
# SGPR0/1: dirección MC de salida. Escribe 0x4b495101.
.text
.p2align 8
.globl polaris_probe_mubuf
polaris_probe_mubuf:
    s_mov_b32 s2, -1
    s_mov_b32 s3, 0xf000
    v_mov_b32_e32 v0, 0x4b495101
    buffer_store_dword v0, off, s[0:3], 0
    s_waitcnt vmcnt(0)
    s_endpgm
