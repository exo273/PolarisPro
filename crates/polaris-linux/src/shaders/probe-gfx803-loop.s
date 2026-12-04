# Diagnóstico: wave que no termina. Sirve para leer su estado por SQ_IND_INDEX
# (VALID, PC, HW_ID) mientras corre; luego se mata con SQ_CMD.
.text
.p2align 8
.globl polaris_probe_loop
polaris_probe_loop:
loop:
    s_sleep 2
    s_branch loop
