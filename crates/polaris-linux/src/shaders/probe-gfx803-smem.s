# Variante escalar: s_store_dword por la caché K$, sin VGPR ni FLAT.
# SGPR0/1: dirección MC de salida. Escribe 0x4b495102.
.text
.p2align 8
.globl polaris_probe_smem
polaris_probe_smem:
    s_mov_b32 s2, 0x4b495102
    s_store_dword s2, s[0:1], 0x0
    s_dcache_wb
    s_waitcnt lgkmcnt(0)
    s_endpgm
