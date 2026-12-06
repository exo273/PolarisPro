# Phase 1: Metal plugin with a fake backend

[Roadmap](roadmap.md) · [Technical plan](plan.md)

## C1: Metal 3 and Metal 4 families in a test process (done)

`plugin/family-shim/` is a library loaded only into a test app using `DYLD_INSERT_LIBRARIES`. It is not installed in `/Library/GPUBundles` and does not touch WindowServer.

```sh
plugin/family-shim/run.sh
```

| Family | Without shim | With shim |
|---|---|---|
| Common3, Mac2 | yes | yes |
| Metal3 (5001) | no | yes |
| Metal4 (5002) | no | yes |
| Apple7 | no | no |

How it works on Tahoe 26.7.3:

1. `-[_MTLDevice initGPUFamilySupport]` builds the family list using `-[device featureProfile]`.
2. Polaris Bronze returns `0x2711`. The shim changes it to `0x2712`, the Vega/Navi profile that includes Metal3. The hook runs just before the list is built because `BronzeMtlDevice` is loaded when the device is created.
3. No Mac profile includes Metal4. The shim answers yes to `supportsFamily:` for 5002. It only changes that response: the internal family array still lacks 5002, so a different query path will not see it.

**This is only the label.** The existing driver has no mesh shaders, ray tracing or MTL4 objects. An app that trusts the label and uses those features will fail. The shim is for developing the plugin in C2, not for running Metal 3 or Metal 4 workloads.

If a macOS version changes `_MTLDevice`, the shim installs nothing and reports that in its log.

## C2: MTL4 objects backed by CPU memory (done)

`plugin/mtl4-fake/` replaces `_MTLDevice`'s MTL4 constructors in the test process only. On Tahoe 26.7.3, Bronze implements none of them and Metal returns `nil`.

```sh
plugin/mtl4-fake/run.sh
```

| Object | Fake backend behavior |
|---|---|
| `MTL4CommandQueue` | counts commits; `signalEvent` on `MTLSharedEvent` applies immediately |
| `MTL4CommandAllocator` | `allocatedSize` grows while recording; `reset` returns it to zero |
| `MTL4CommandBuffer` | checks begin/end and debug groups; encoders return `nil` |
| `MTL4ArgumentTable` | CPU arrays sized from the descriptor; Mac limits 31/128/16 |
| `MTL4Compiler` | uses the Bronze compiler for libraries; pipelines return a clear error |

Result: 15/15 checks pass with the shims; without them, the app fails as a control.

An unimplemented MTL4 method does not crash the app: it is logged once (`PolarisMTL4: no implementado: …`) and returns zero. This identifies missing calls when testing a real app.

Limits:

- No GPU is behind the backend and nothing executes. The feedback handlers of `commit:…options:` are not called.
- The probe is Objective-C. It is a test layer; the actual plugin logic will be in Rust (plan §3) once a real backend exists.

## Pending

- C3: how MPSCore discovers a driver's MPS plugin. This is now covered by the implemented [MPS plugin](polaris-mps.md).
