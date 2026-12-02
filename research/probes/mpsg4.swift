import Metal
import MetalPerformanceShadersGraph
let dev = MTLCreateSystemDefaultDevice()!
let q = dev.makeCommandQueue()!
for n in [2048, 4096, 8192] {
  let g = MPSGraph()
  let a = g.placeholder(shape: [n as NSNumber, n as NSNumber], dataType: .float32, name: "a")
  let c = g.matrixMultiplication(primary: a, secondary: a, name: nil)
  let buf = dev.makeBuffer(length: n*n*4, options: .storageModeManaged)!
  let p = buf.contents().bindMemory(to: Float.self, capacity: n*n); for i in 0..<(n*n) { p[i] = Float(i % 7) * 0.01 }; buf.didModifyRange(0..<(n*n*4))
  let ta = MPSGraphTensorData(buf, shape: [n as NSNumber, n as NSNumber], dataType: .float32)
  let exe = g.compile(with: MPSGraphDevice(mtlDevice: dev), feeds: [a: MPSGraphShapedType(shape: [n as NSNumber, n as NSNumber], dataType: .float32)], targetTensors: [c], targetOperations: nil, compilationDescriptor: nil)
  do { let cb = MPSCommandBuffer(from: q); _ = exe.encode(to: cb, inputs: [ta], results: nil, executionDescriptor: nil); cb.commit(); cb.waitUntilCompleted() }
  let reps = n >= 8192 ? 3 : 10
  let t0 = Date(); var last: MPSCommandBuffer? = nil
  for _ in 0..<reps { let cb = MPSCommandBuffer(from: q); _ = exe.encode(to: cb, inputs: [ta], results: nil, executionDescriptor: nil); cb.commit(); last = cb }
  last!.waitUntilCompleted()
  let dt = Date().timeIntervalSince(t0) / Double(reps)
  print("MPSGraph matmul N=\(n): \(String(format: "%.2f", 2.0*Double(n*n*n)/dt/1e12)) TFLOPS (wall-clock)")
}
