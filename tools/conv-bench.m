// Copyright (c) 2026 Raimundo Gonzalez.
// SPDX-License-Identifier: GPL-3.0-only
// Convolucion 2D fp32 NCHW/OIHW con MPSGraph: rendimiento y (con CHECK=1) correccion contra CPU.
#import <Metal/Metal.h>
#import <MetalPerformanceShadersGraph/MetalPerformanceShadersGraph.h>
#include <mach/mach_time.h>
#include <math.h>
static double now(void){ static mach_timebase_info_data_t tb; if(!tb.denom) mach_timebase_info(&tb); return (double)mach_absolute_time()*tb.numer/tb.denom/1e9; }
typedef struct { int N,C,H,W,K,R,S,stride,dil,pad; } Case; // pad: 1 = SAME, 0 = VALID

static int run(id<MTLDevice> d, id<MTLCommandQueue> q, Case c, int check) {
  MPSGraph*g=[MPSGraph new];
  NSArray*xs=@[@(c.N),@(c.C),@(c.H),@(c.W)], *ws=@[@(c.K),@(c.C),@(c.R),@(c.S)];
  MPSGraphTensor*x=[g placeholderWithShape:xs dataType:MPSDataTypeFloat32 name:nil];
  MPSGraphTensor*w=[g placeholderWithShape:ws dataType:MPSDataTypeFloat32 name:nil];
  MPSGraphConvolution2DOpDescriptor*od=[MPSGraphConvolution2DOpDescriptor descriptorWithStrideInX:c.stride strideInY:c.stride dilationRateInX:c.dil dilationRateInY:c.dil groups:1
     paddingStyle:c.pad?MPSGraphPaddingStyleTF_SAME:MPSGraphPaddingStyleTF_VALID dataLayout:MPSGraphTensorNamedDataLayoutNCHW weightsLayout:MPSGraphTensorNamedDataLayoutOIHW];
  MPSGraphTensor*y=[g convolution2DWithSourceTensor:x weightsTensor:w descriptor:od name:nil];
  size_t nx=(size_t)c.N*c.C*c.H*c.W, nw=(size_t)c.K*c.C*c.R*c.S;
  id<MTLBuffer> xb=[d newBufferWithLength:nx*4 options:MTLResourceStorageModeManaged], wb=[d newBufferWithLength:nw*4 options:MTLResourceStorageModeManaged];
  float*px=xb.contents,*pw=wb.contents; srand48(c.C*7+c.K);
  for(size_t i=0;i<nx;i++) px[i]=(float)(drand48()-0.5); for(size_t i=0;i<nw;i++) pw[i]=(float)(drand48()-0.5)*0.2f;
  [xb didModifyRange:NSMakeRange(0,xb.length)]; [wb didModifyRange:NSMakeRange(0,wb.length)];
  MPSGraphTensorData*xd=[[MPSGraphTensorData alloc] initWithMTLBuffer:xb shape:xs dataType:MPSDataTypeFloat32];
  MPSGraphTensorData*wd=[[MPSGraphTensorData alloc] initWithMTLBuffer:wb shape:ws dataType:MPSDataTypeFloat32];
  MPSGraphExecutable*ex=[g compileWithDevice:[MPSGraphDevice deviceWithMTLDevice:d] feeds:@{x:[[MPSGraphShapedType alloc] initWithShape:xs dataType:MPSDataTypeFloat32], w:[[MPSGraphShapedType alloc] initWithShape:ws dataType:MPSDataTypeFloat32]} targetTensors:@[y] targetOperations:nil compilationDescriptor:nil];
  NSArray*shp=[ex.feedTensors count]?nil:nil; (void)shp;
  NSArray<MPSGraphTensorData*>*out=nil;
  MPSCommandBuffer*cb=[MPSCommandBuffer commandBufferFromCommandQueue:q];
  NSArray*inputs = [ex.feedTensors[0] isEqual:x] ? @[xd,wd] : @[wd,xd];
  out=[ex encodeToCommandBuffer:cb inputsArray:inputs resultsArray:nil executionDescriptor:nil]; [cb commit]; [cb waitUntilCompleted];
  int P=(int)[out[0].shape[2] intValue], Q=(int)[out[0].shape[3] intValue];
  double flops=2.0*c.N*c.K*P*Q*c.C*c.R*c.S;
  int reps = flops>2e10?5:(flops>2e9?20:100);
  __block double gpu=0; double tenc=0;
  double t0=now(); for(int r=0;r<reps;r++){ cb=[MPSCommandBuffer commandBufferFromCommandQueue:q]; double e0=now(); [ex encodeToCommandBuffer:cb inputsArray:inputs resultsArray:nil executionDescriptor:nil]; tenc+=now()-e0;
    [cb.rootCommandBuffer addCompletedHandler:^(id<MTLCommandBuffer> c){ gpu+=c.GPUEndTime-c.GPUStartTime; }]; [cb commit]; } [cb waitUntilCompleted]; usleep(2000);
  double t=(now()-t0)/reps;
  if(getenv("GPUTIME")) printf("     [cpu encode %.3f ms, gpu %.3f ms por iteracion]\n",tenc/reps*1e3,gpu/reps*1e3);
  int ok=1; double maxerr=0;
  // Con CHECK, se verifica dos veces: con los pesos originales y despues de modificar
  // pesos dentro del MISMO MTLBuffer (como en entrenamiento), lo que debe invalidar
  // cualquier cache de pesos transformados.
  for(int pass=0; check && pass<2; pass++){
    if(pass==1){
      for(size_t i=0;i<nw;i+=13) pw[i]=-pw[i]+0.05f;
      [wb didModifyRange:NSMakeRange(0,wb.length)];
      cb=[MPSCommandBuffer commandBufferFromCommandQueue:q];
      out=[ex encodeToCommandBuffer:cb inputsArray:inputs resultsArray:nil executionDescriptor:nil]; [cb commit]; [cb waitUntilCompleted];
    }
    size_t ny=(size_t)c.N*c.K*P*Q; float*py=malloc(ny*4); [out[0].mpsndarray readBytes:py strideBytes:nil];
    int padT = c.pad ? ((P-1)*c.stride + (c.R-1)*c.dil + 1 - c.H)/2 : 0, padL = c.pad ? ((Q-1)*c.stride + (c.S-1)*c.dil + 1 - c.W)/2 : 0;
    if(padT<0)padT=0; if(padL<0)padL=0;
    for(int n=0;n<c.N;n++) for(int k=0;k<c.K;k+= (c.K>16?7:1)) for(int p=0;p<P;p+=(P>16?5:1)) for(int qq=0;qq<Q;qq+=(Q>16?3:1)){
      double s=0; for(int ch=0;ch<c.C;ch++) for(int r=0;r<c.R;r++) for(int u=0;u<c.S;u++){
        int h=p*c.stride - padT + r*c.dil, ww=qq*c.stride - padL + u*c.dil; if(h<0||h>=c.H||ww<0||ww>=c.W) continue;
        s+=(double)px[(((size_t)n*c.C+ch)*c.H+h)*c.W+ww]*pw[(((size_t)k*c.C+ch)*c.R+r)*c.S+u]; }
      double e=fabs(s-py[(((size_t)n*c.K+k)*P+p)*Q+qq])/(1+fabs(s)); if(e>maxerr) maxerr=e; }
    ok = ok && maxerr<1e-4; free(py);
  }
  printf("%s N=%d C=%3d H=%3d W=%3d K=%3d %dx%d s%d d%d %s -> %dx%d  %6.2f TFLOPS  %8.3f ms%s",
    check?(ok?"OK  ":"FAIL"):"    ", c.N,c.C,c.H,c.W,c.K,c.R,c.S,c.stride,c.dil,c.pad?"SAME ":"VALID",P,Q, flops/t/1e12, t*1e3, check?"":"\n");
  if(check) printf("  err=%.1e\n",maxerr);
  return ok;
}
int main(int argc,char**argv){@autoreleasepool{
  id<MTLDevice> d=MTLCreateSystemDefaultDevice(); id<MTLCommandQueue> q=[d newCommandQueue];
  int check = getenv("CHECK")!=NULL, fails=0;
  Case perf[] = {
    {1, 64,224,224, 64,3,3,1,1,1}, {1,128,112,112,128,3,3,1,1,1}, {1,256, 56, 56,256,3,3,1,1,1}, {1,512, 28, 28,512,3,3,1,1,1},
    {8, 64, 56, 56, 64,3,3,1,1,1}, {1,  3,224,224, 64,3,3,1,1,1},
    {1,512, 56, 56,512,3,3,1,1,1}, {4,256, 56, 56,256,3,3,1,1,1},
    {1, 64, 56, 56,256,1,1,1,1,1}, {1,256, 56, 56, 64,1,1,1,1,1}, {1,512, 28, 28,512,1,1,1,1,1}, {8,256, 28, 28,256,1,1,1,1,1},
    // 3x3 con C y K >= 128 en imagenes chicas: donde el Winograd puede quedarse corto
    {1,128, 56, 56,128,3,3,1,1,1}, {1,128, 28, 28,128,3,3,1,1,1}, {4,128, 28, 28,128,3,3,1,1,1},
    {1,256, 28, 28,256,3,3,1,1,1}, {1,256, 14, 14,256,3,3,1,1,1}, {8,256, 14, 14,256,3,3,1,1,1},
  };
  Case chk[] = {
    {1, 32, 64, 48, 64,3,3,1,1,1}, {2, 16, 33, 17,  8,3,3,1,1,1}, {1,  3, 31, 29, 16,3,3,1,1,1}, {1, 40, 20, 20, 24,3,3,1,1,0},
    {2, 64, 28, 28, 96,1,1,1,1,1}, {1, 17, 13, 11,  5,1,1,1,1,1},
    {1,128, 20, 18,128,3,3,1,1,1}, {2,160, 13, 11,136,3,3,1,1,1}, {1,256, 15, 16,200,3,3,1,1,0},
    {1,128, 56, 56,128,3,3,1,1,1}, {2,256, 28, 30,192,3,3,1,1,1},
  };
  if(check) for(size_t i=0;i<sizeof chk/sizeof chk[0];i++) fails+=!run(d,q,chk[i],1);
  else for(size_t i=0;i<sizeof perf/sizeof perf[0];i++){ if(getenv("ONLY") && (int)i!=atoi(getenv("ONLY"))) continue; run(d,q,perf[i],0); }
  if(check) printf(fails?"%d casos FALLARON\n":"todos los casos OK\n",fails);
  return fails!=0;
}}
