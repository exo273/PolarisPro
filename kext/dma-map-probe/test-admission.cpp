// SPDX-License-Identifier: GPL-3.0-only
#include "Admission.h"
#include <cassert>
int main() {
    assert(mapProbeBootAllowed("-v pci-dev-mapper=1002:67df polarispro_map_probe=1", 64));
    assert(!mapProbeBootAllowed("pci-dev-mapper=1002:67df", 25));
    assert(!mapProbeBootAllowed("pci-dev-mapper=1002:67df polarispro_map_probe=1 polarispro_map_probe=1", 80));
    assert(!mapProbeBootAllowed("pci-dev-mapper=1002:67df pci-dev-mapper=8086:1234 polarispro_map_probe=1", 90));
    assert(!mapProbeBootAllowed("pci-dev-mapper=1002:67df polarispro_map_probe=1 polarispro_hw=0", 80));
    assert(!mapProbeBootAllowed("pci-dev-mapper=1002:67df polarispro_map_probe=1 polarispro_own", 80));
    assert(!mapProbeBootAllowed("pci-dev-mapper=1002:67df polarispro_map_probe=1 polarispro_sdma1_write=0", 90));
    assert(!mapProbeBootAllowed("pci-dev-mapper=1002:67df polarispro_map_probe=1", 45));
}
