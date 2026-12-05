# Notice / Aviso

Copyright (c) 2026 Raimundo Gonzalez (https://github.com/exo273/PolarisPro)

The original PolarisPro code is licensed under GNU GPL version 3 only (`GPL-3.0-only`). You may use, modify and redistribute it under the terms in [LICENSE.md](LICENSE.md). This change applies to the current source; it does not erase the terms under which earlier versions were distributed.

El código original de PolarisPro se publica bajo GNU GPL versión 3 únicamente (`GPL-3.0-only`). Se puede usar, modificar y redistribuir con las condiciones de [LICENSE.md](LICENSE.md). El cambio se aplica al código actual; no borra las condiciones bajo las que se publicaron versiones anteriores.

## Third-party code / Código de terceros

Upstream copyright and license notices remain in the affected files. A repository-level GPL notice does not replace third-party licenses. / Los avisos originales de copyright y licencia siguen en los archivos afectados. La licencia general del repositorio no sustituye las licencias de terceros.

| Source / Origen | Upstream license / Licencia original | Current use / Uso actual |
|---|---|---|
| Linux `drivers/gpu/drm/amd` (register headers, clear-state data) | AMD MIT/X11 | Material adapted or generated from upstream; notice retained in the respective `.rs` / `.h` files. |
| Mesa (RADV, ACO) | MIT | Planned integration; no Mesa source bundled here. |
| ROCm (Tensile, MIOpen) | MIT | Planned or research reference; no ROCm source bundled here. |
| Apple SDK/frameworks, AMD firmware | Their respective terms / Sus propios términos | External build/runtime dependencies, not relicensed by PolarisPro. |

The project's own files carry `SPDX-License-Identifier: GPL-3.0-only` where applicable. The generated `polaris-regs` modules and `clearstate_vi.h` keep AMD's upstream MIT notices, without a project-owned GPL tag for the upstream text. Mixed/combined works must respect both the GPL and preserved upstream notices.
