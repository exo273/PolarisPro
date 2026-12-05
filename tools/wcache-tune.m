// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
// Cache de U de Winograd aislada: correccion (frio, sin cambios, 1 peso modificado en el
// mismo buffer) y tiempo de recalcular siempre frente a validar con snap_check. Desde la raiz.
#import <Metal/Metal.h>
typedef struct { uint32_t C,H,W,K,P,Q; int32_t pt,pl; uint32_t tilesW,tilesPerImg,T,ldv; uint64_t offX,offW,offY,strideX,strideY,planeU,planeV,planeM; } WinoParams;
typedef struct { uint32_t n,gx,gy,_pad; uint64_t offW; } WinoCheck;
int main(){@autoreleasepool{
  id<MTLDevice> d=MTLCreateSystemDefaultDevice(); id<MTLCommandQueue> q=[d newCommandQueue]; NSError*e;
  id<MTLLibrary> L=[d newLibraryWithSource:[NSString stringWithContentsOfFile:@"crates/polaris-mps/src/wino.metal" encoding:4 error:nil] options:nil error:&e]; if(!L){NSLog(@"%@",e);return 1;}
  id<MTLComputePipelineState> pf=[d newComputePipelineStateWithFunction:[L newFunctionWithName:@"polaris_wino_filter_t"] error:&e],
    pr=[d newComputePipelineStateWithFunction:[L newFunctionWithName:@"polaris_wino_fill"] error:&e],
    pc=[d newComputePipelineStateWithFunction:[L newFunctionWithName:@"polaris_wino_snap_check"] error:&e];
  int cs[][2]={{64,64},{128,128},{256,256},{512,512}}; int bad=0;
  for(int i=0;i<4;i++){ uint32_t C=cs[i][0],K=cs[i][1]; uint64_t pu=((uint64_t)K*C+63)/64*64; uint32_t n=K*C*9;
    WinoParams wp={C,8,8,K,8,8,1,1,4,16,16,0, 0,0,0,0,0, pu,0,0};
    WinoCheck ck={n,(K+63)/64,(C+3)/4,0,0};
    id<MTLBuffer> Ws=[d newBufferWithLength:n*4 options:MTLResourceStorageModeShared], W=[d newBufferWithLength:n*4 options:MTLResourceStorageModePrivate];
    id<MTLBuffer> Uref=[d newBufferWithLength:16*pu*4 options:MTLResourceStorageModeShared], Uc=[d newBufferWithLength:16*pu*4 options:MTLResourceStorageModeShared], Ucp=[d newBufferWithLength:16*pu*4 options:MTLResourceStorageModePrivate];
    id<MTLBuffer> S=[d newBufferWithLength:n*4 options:MTLResourceStorageModePrivate], A=[d newBufferWithLength:16 options:MTLResourceStorageModePrivate];
    float*w=Ws.contents; for(uint32_t j=0;j<n;j++) w[j]=(float)drand48()-0.5f;
    void (^upload)(void)=^{ id<MTLCommandBuffer> cb=[q commandBuffer]; id<MTLBlitCommandEncoder> b=[cb blitCommandEncoder]; [b copyFromBuffer:Ws sourceOffset:0 toBuffer:W destinationOffset:0 size:n*4]; [b endEncoding]; [cb commit]; [cb waitUntilCompleted]; };
    void (^cached)(id<MTLComputeCommandEncoder>, id<MTLBuffer>, int)=^(id<MTLComputeCommandEncoder> en, id<MTLBuffer> U, int first){
      { uint32_t nv[2]={3,0}; [en setComputePipelineState:pr]; [en setBuffer:A offset:0 atIndex:0]; [en setBytes:nv length:8 atIndex:1]; [en dispatchThreads:MTLSizeMake(3,1,1) threadsPerThreadgroup:MTLSizeMake(3,1,1)]; }
      [en memoryBarrierWithScope:MTLBarrierScopeBuffers];
      [en setComputePipelineState:pc]; [en setBuffer:W offset:0 atIndex:0]; [en setBuffer:S offset:0 atIndex:1]; [en setBuffer:A offset:0 atIndex:2]; [en setBytes:&ck length:sizeof ck atIndex:3];
      [en dispatchThreads:MTLSizeMake(n,1,1) threadsPerThreadgroup:MTLSizeMake(256,1,1)];
      [en memoryBarrierWithScope:MTLBarrierScopeBuffers];
      [en setComputePipelineState:pf]; [en setBuffer:W offset:0 atIndex:0]; [en setBuffer:U offset:0 atIndex:1]; [en setBytes:&wp length:sizeof wp atIndex:2];
      if(first) [en dispatchThreads:MTLSizeMake(K,C,1) threadsPerThreadgroup:MTLSizeMake(64,4,1)];
      else [en dispatchThreadgroupsWithIndirectBuffer:A indirectBufferOffset:0 threadsPerThreadgroup:MTLSizeMake(64,4,1)];
      [en memoryBarrierWithScope:MTLBarrierScopeBuffers]; };
    void (^ref)(void)=^{ id<MTLCommandBuffer> cb=[q commandBuffer]; id<MTLComputeCommandEncoder> en=[cb computeCommandEncoder];
      [en setComputePipelineState:pf]; [en setBuffer:W offset:0 atIndex:0]; [en setBuffer:Uref offset:0 atIndex:1]; [en setBytes:&wp length:sizeof wp atIndex:2];
      [en dispatchThreads:MTLSizeMake(K,C,1) threadsPerThreadgroup:MTLSizeMake(64,4,1)]; [en endEncoding]; [cb commit]; [cb waitUntilCompleted]; };
    void (^once)(int)=^(int first){ id<MTLCommandBuffer> cb=[q commandBuffer]; id<MTLComputeCommandEncoder> en=[cb computeCommandEncoder]; cached(en,Uc,first); [en endEncoding]; [cb commit]; [cb waitUntilCompleted]; };
    int ok=1;
    { id<MTLCommandBuffer> cb=[q commandBuffer]; id<MTLComputeCommandEncoder> en=[cb computeCommandEncoder]; uint32_t nv[2]={n,0xFFFFFFFFu};
      [en setComputePipelineState:pr]; [en setBuffer:S offset:0 atIndex:0]; [en setBytes:nv length:8 atIndex:1]; [en dispatchThreads:MTLSizeMake(n,1,1) threadsPerThreadgroup:MTLSizeMake(256,1,1)]; [en endEncoding]; [cb commit]; [cb waitUntilCompleted]; }
    upload(); ref(); once(0); ok&=!memcmp(Uref.contents,Uc.contents,16*pu*4);        // frio
    once(0); ok&=!memcmp(Uref.contents,Uc.contents,16*pu*4);                          // sin cambios
    memset(Uc.contents,0x7f,16*pu*4); once(0); int skipped=!memcmp(Uc.contents,(char[16]){0x7f,0x7f,0x7f,0x7f},4); // sin cambios: no debe escribir
    w[n/2]+=1.0f; upload(); ref(); once(0); ok&=!memcmp(Uref.contents,Uc.contents,16*pu*4);  // un solo peso cambiado
    ok&=skipped; bad+=!ok;
    // tiempos (Private), 50 repeticiones en un command buffer
    int reps=50; double t[2];
    { id<MTLCommandBuffer> cb=[q commandBuffer]; id<MTLComputeCommandEncoder> en=[cb computeCommandEncoder]; cached(en,Ucp,1); [en endEncoding]; [cb commit]; [cb waitUntilCompleted]; }
    for(int m=0;m<2;m++){ id<MTLCommandBuffer> cb=[q commandBuffer]; id<MTLComputeCommandEncoder> en=[cb computeCommandEncoder];
      for(int r=0;r<reps;r++){ if(m) cached(en,Ucp,0); else { [en setComputePipelineState:pf]; [en setBuffer:W offset:0 atIndex:0]; [en setBuffer:Ucp offset:0 atIndex:1]; [en setBytes:&wp length:sizeof wp atIndex:2]; [en dispatchThreads:MTLSizeMake(K,C,1) threadsPerThreadgroup:MTLSizeMake(64,4,1)]; [en memoryBarrierWithScope:MTLBarrierScopeBuffers]; } }
      [en endEncoding]; [cb commit]; [cb waitUntilCompleted]; t[m]=(cb.GPUEndTime-cb.GPUStartTime)/reps*1e3; }
    printf("%s C=K=%3u: recalcular siempre %.3f ms | cache (pesos sin cambios) %.3f ms | omitio escritura: %s\n",ok?"OK  ":"FAIL",C,t[0],t[1],skipped?"si":"NO"); }
  printf(bad?"FALLO\n":"correccion OK: frio, sin cambios y con 1 peso modificado en el mismo buffer\n"); return bad;
}}
