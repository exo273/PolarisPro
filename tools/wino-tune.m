// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
// Winograd F(2x2,3x3) aislado: filtro + entrada + GEMM por lotes (gemm.metal) + salida.
// Verifica contra convolucion directa en CPU y mide cada etapa. Uso: wino-tune (desde la raiz del repo)
#import <Metal/Metal.h>
#include <mach/mach_time.h>
#include <math.h>
typedef struct { uint32_t C,H,W,K,P,Q; int32_t pt,pl; uint32_t tilesW,tilesPerImg,T,_pad; uint64_t offX,offW,offY,strideX,strideY,planeU,planeV,planeM; } WinoParams;
typedef struct { uint32_t M,N,K,lda,ldb,ldc; uint64_t offA,offB,offC,strideA,strideB,strideC; float alpha,beta; } GemmParams;
static double now(void){ static mach_timebase_info_data_t tb; if(!tb.denom) mach_timebase_info(&tb); return (double)mach_absolute_time()*tb.numer/tb.denom/1e9; }
static id<MTLComputePipelineState> pso(id<MTLDevice> d, NSString*file, NSString*fn){ NSError*e;
  id<MTLLibrary> L=[d newLibraryWithSource:[NSString stringWithContentsOfFile:file encoding:NSUTF8StringEncoding error:&e] options:nil error:&e]; if(!L){NSLog(@"%@",e);exit(1);}
  id<MTLComputePipelineState> p=[d newComputePipelineStateWithFunction:[L newFunctionWithName:fn] error:&e]; if(!p){NSLog(@"%@",e);exit(1);} return p; }
int main(int argc,char**argv){@autoreleasepool{
  id<MTLDevice> d=MTLCreateSystemDefaultDevice(); id<MTLCommandQueue> q=[d newCommandQueue];
  NSString*wf=@"crates/polaris-mps/src/wino.metal", *gf=@"crates/polaris-mps/src/gemm.metal";
  id<MTLComputePipelineState> pf=pso(d,wf,@"polaris_wino_filter"), pi=pso(d,wf,@"polaris_wino_input"), po=pso(d,wf,@"polaris_wino_output"), pg=pso(d,gf,@"polaris_sgemm_nn"), pwg=pso(d,wf,[NSString stringWithFormat:@"polaris_wino_gemm_%s",(getenv("GEMM")&&strcmp(getenv("GEMM"),"sgemm"))?getenv("GEMM"):"64x128"]);
  const char*G=getenv("GEMM")?getenv("GEMM"):"64x128"; int fused=getenv("FUSED")!=NULL;
  id<MTLComputePipelineState> pfu=pso(d,wf,getenv("NP")?@"polaris_wino_fused_np":@"polaris_wino_fused"), pft=pso(d,wf,@"polaris_wino_filter_t"); int TM=atoi(G), TN=atoi(strchr(G,'x')?strchr(G,'x')+1:"64");
  int cases[][5]={{1,512,56,56,512},{4,256,56,56,256},{1,64,224,224,64},{1,128,112,112,128},{1,256,56,56,256},{1,512,28,28,512},{8,64,56,56,64},{2,16,33,17,8},{1,3,31,29,16}};
  int ncase=sizeof cases/sizeof cases[0], fails=0;
  for(int ci=0;ci<ncase;ci++){ int N=cases[ci][0],C=cases[ci][1],H=cases[ci][2],W=cases[ci][3],K=cases[ci][4];
    int P=H,Q=W; uint32_t tw=(Q+1)/2, th=(P+1)/2, tpi=tw*th, T=N*tpi;
    #define PL(x) ((((uint64_t)(x)+63)/64)*64)
    WinoParams wp={C,H,W,K,P,Q,1,1,tw,tpi,T,0,0,0,0,(uint64_t)C*H*W,(uint64_t)K*P*Q, PL((uint64_t)K*C), PL((uint64_t)C*T), PL((uint64_t)K*T)};
    size_t nx=(size_t)N*C*H*W, nw=(size_t)K*C*9, ny=(size_t)N*K*P*Q;
    id<MTLBuffer> X=[d newBufferWithLength:nx*4 options:MTLResourceStorageModeManaged], Wb=[d newBufferWithLength:nw*4 options:MTLResourceStorageModeManaged], Y=[d newBufferWithLength:ny*4 options:MTLResourceStorageModeManaged];
    id<MTLBuffer> U=[d newBufferWithLength:16ul*wp.planeU*4 options:MTLResourceStorageModePrivate], V=[d newBufferWithLength:16ul*wp.planeV*4 options:MTLResourceStorageModePrivate], M=[d newBufferWithLength:16ul*wp.planeM*4 options:MTLResourceStorageModePrivate];
    float*px=X.contents,*pw=Wb.contents; srand48(ci+1); for(size_t i=0;i<nx;i++)px[i]=drand48()-0.5; for(size_t i=0;i<nw;i++)pw[i]=(drand48()-0.5)*0.2;
    [X didModifyRange:NSMakeRange(0,X.length)]; [Wb didModifyRange:NSMakeRange(0,Wb.length)];
    GemmParams gp={K,T,C, C,T,T, 0,0,0, wp.planeU,wp.planeV,wp.planeM, 1.0f,0.0f};
    void (^stage)(id<MTLComputeCommandEncoder>,int)=^(id<MTLComputeCommandEncoder> en,int s){
      if(s==0 && fused){ [en setComputePipelineState:pft]; [en setBuffer:Wb offset:0 atIndex:0]; [en setBuffer:U offset:0 atIndex:1]; [en setBytes:&wp length:sizeof wp atIndex:2];
        [en dispatchThreads:MTLSizeMake(K,C,1) threadsPerThreadgroup:MTLSizeMake(64,4,1)]; return; }
      if(s==0){ [en setComputePipelineState:pf]; [en setBuffer:Wb offset:0 atIndex:0]; [en setBuffer:U offset:0 atIndex:1]; [en setBytes:&wp length:sizeof wp atIndex:2];
        [en dispatchThreads:MTLSizeMake(C,K,1) threadsPerThreadgroup:MTLSizeMake(64,4,1)]; }
      if(fused && (s==1||s==3)) return;
      if(fused && s==2){ [en setComputePipelineState:pfu]; [en setBuffer:U offset:0 atIndex:0]; [en setBuffer:X offset:0 atIndex:1]; [en setBuffer:Y offset:0 atIndex:2]; [en setBytes:&wp length:sizeof wp atIndex:3];
        [en dispatchThreadgroups:MTLSizeMake((T+31)/32,(K+31)/32,1) threadsPerThreadgroup:MTLSizeMake(256,1,1)]; return; }
      if(s==1){ [en setComputePipelineState:pi]; [en setBuffer:X offset:0 atIndex:0]; [en setBuffer:V offset:0 atIndex:1]; [en setBytes:&wp length:sizeof wp atIndex:2];
        [en dispatchThreads:MTLSizeMake(T,C,1) threadsPerThreadgroup:MTLSizeMake(64,4,1)]; }
      if(s==2 && !strcmp(G,"sgemm")){ [en setComputePipelineState:pg]; [en setBuffer:U offset:0 atIndex:0]; [en setBuffer:V offset:0 atIndex:1]; [en setBuffer:M offset:0 atIndex:2]; [en setBytes:&gp length:sizeof gp atIndex:3];
        [en dispatchThreadgroups:MTLSizeMake((T+127)/128,(K+127)/128,16) threadsPerThreadgroup:MTLSizeMake(16,16,1)]; }
      else if(s==2){ [en setComputePipelineState:pwg]; [en setBuffer:U offset:0 atIndex:0]; [en setBuffer:V offset:0 atIndex:1]; [en setBuffer:M offset:0 atIndex:2]; [en setBytes:&wp length:sizeof wp atIndex:3];
        [en dispatchThreadgroups:MTLSizeMake((T+TN-1)/TN,(K+TM-1)/TM,16) threadsPerThreadgroup:MTLSizeMake(16,16,1)]; }
      if(s==3){ [en setComputePipelineState:po]; [en setBuffer:M offset:0 atIndex:0]; [en setBuffer:Y offset:0 atIndex:1]; [en setBytes:&wp length:sizeof wp atIndex:2];
        [en dispatchThreads:MTLSizeMake(T,K,1) threadsPerThreadgroup:MTLSizeMake(64,4,1)]; } };
    // correccion
    id<MTLCommandBuffer> cb=[q commandBuffer]; id<MTLComputeCommandEncoder> en=[cb computeCommandEncoder]; for(int s=0;s<4;s++) stage(en,s); [en endEncoding];
    id<MTLBlitCommandEncoder> bl=[cb blitCommandEncoder]; [bl synchronizeResource:Y]; [bl endEncoding]; [cb commit]; [cb waitUntilCompleted];
    float*py=Y.contents; double maxerr=0;
    for(int n=0;n<N;n++) for(int k=0;k<K;k+=(K>16?7:1)) for(int p=0;p<P;p+=(P>16?5:1)) for(int qq=0;qq<Q;qq+=(Q>16?3:1)){
      double s=0; for(int c=0;c<C;c++) for(int r=0;r<3;r++) for(int u=0;u<3;u++){ int h=p-1+r,w=qq-1+u; if(h<0||h>=H||w<0||w>=W)continue;
        s+=(double)px[(((size_t)n*C+c)*H+h)*W+w]*pw[(((size_t)k*C+c)*3+r)*3+u]; }
      double e=fabs(s-py[(((size_t)n*K+k)*P+p)*Q+qq])/(1+fabs(s)); if(e>maxerr)maxerr=e; }
    int ok=maxerr<1e-4; fails+=!ok;
    // tiempo por etapa y total
    double ts[5]; int reps=20;
    for(int s=0;s<5;s++){ id<MTLCommandBuffer> last=nil; double t0=0;
      for(int r=-1;r<reps;r++){ if(r==0)t0=now(); last=[q commandBuffer]; id<MTLComputeCommandEncoder> e2=[last computeCommandEncoder];
        if(s<4) stage(e2,s); else for(int k2=0;k2<4;k2++) stage(e2,k2); [e2 endEncoding]; [last commit]; if(r<0)[last waitUntilCompleted]; }
      [last waitUntilCompleted]; ts[s]=(now()-t0)/reps; }
    double gst[4];
    for(int s=0;s<4;s++){ id<MTLCommandBuffer> c2=[q commandBuffer]; id<MTLComputeCommandEncoder> e3=[c2 computeCommandEncoder];
      for(int r=0;r<reps;r++) stage(e3,s); [e3 endEncoding]; [c2 commit]; [c2 waitUntilCompleted]; gst[s]=(c2.GPUEndTime-c2.GPUStartTime)/reps; }
    double gall; { id<MTLCommandBuffer> c2=[q commandBuffer]; id<MTLComputeCommandEncoder> e3=[c2 computeCommandEncoder];
      for(int r=0;r<reps;r++) for(int s=0;s<4;s++) stage(e3,s); [e3 endEncoding]; [c2 commit]; [c2 waitUntilCompleted]; gall=(c2.GPUEndTime-c2.GPUStartTime)/reps; }
    double flops=2.0*N*K*P*Q*C*9;
    printf("     GPU: filtro %.3f entrada %.3f gemm/fusionado %.3f salida %.3f | total %.3f ms = %.2f TFLOPS efectivos (GPU)\n",
      gst[0]*1e3,gst[1]*1e3,gst[2]*1e3,gst[3]*1e3,gall*1e3,flops/gall/1e12);
    printf("%s N=%d C=%3d %3dx%3d K=%3d err=%.1e | filtro %.3f entrada %.3f gemm %.3f (%.2f TF) salida %.3f | total %.3f ms = %.2f TFLOPS efectivos\n",
      ok?"OK  ":"FAIL",N,C,H,W,K,maxerr,ts[0]*1e3,ts[1]*1e3,ts[2]*1e3,2.0*16*K*T*C/ts[2]/1e12,ts[3]*1e3,ts[4]*1e3,flops/ts[4]/1e12);
  }
  printf(fails?"%d casos FALLARON\n":"todos los casos OK\n",fails); return fails!=0;
}}
