# Carga de la fase 4: cada hilo itera un LCG de 32 bits y escribe el resultado.
# Datos de usuario: s[0:1] = dirección MC de salida, s2 = sal del lote, s3 = vueltas.
# s4 = TGID.x (COMPUTE_PGM_RSRC2.TGID_X_EN), v0 = id local (64 hilos por grupo).
# out[gid] = lcg^vueltas(gid ^ sal), con lcg(x) = x * 1664525 + 1013904223.
.text
.p2align 8
.globl polaris_load
polaris_load:
    s_lshl_b32 s5, s4, 6
    v_add_u32_e32 v2, vcc, s5, v0
    v_xor_b32_e32 v1, s2, v2
    s_mov_b32 s7, 1664525
    s_mov_b32 s8, 1013904223
    s_mov_b32 s6, s3
    s_cmp_eq_u32 s6, 0
    s_cbranch_scc1 done
loop:
    v_mul_lo_u32 v1, v1, s7
    v_add_u32_e32 v1, vcc, s8, v1
    s_sub_u32 s6, s6, 1
    s_cmp_lg_u32 s6, 0
    s_cbranch_scc1 loop
done:
    v_lshlrev_b32_e32 v3, 2, v2
    v_mov_b32_e32 v4, s1
    v_add_u32_e32 v3, vcc, s0, v3
    v_addc_u32_e32 v4, vcc, 0, v4, vcc
    flat_store_dword v[3:4], v1
    s_waitcnt vmcnt(0) lgkmcnt(0)
    s_endpgm
