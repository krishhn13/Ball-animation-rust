import MetalKit
import SwiftUI
import UIKit

/// One Metal view for every ball. Never one SwiftUI view per ball.
struct ArenaMetalView: UIViewRepresentable {
    var runtime: BallAnimationRuntime

    func makeUIView(context: Context) -> MTKView {
        let view = MTKView()
        view.device = MTLCreateSystemDefaultDevice()
        view.framebufferOnly = true
        view.isPaused = true
        view.enableSetNeedsDisplay = true
        view.preferredFramesPerSecond = 60
        view.clearColor = MTLClearColor(red: 0.03, green: 0.04, blue: 0.08, alpha: 1)
        context.coordinator.attach(view: view, runtime: runtime)
        view.delegate = context.coordinator
        view.setNeedsDisplay()
        return view
    }

    func updateUIView(_ uiView: MTKView, context: Context) {
        context.coordinator.runtime = runtime
        _ = runtime.current.count
        uiView.setNeedsDisplay()
    }

    func makeCoordinator() -> Coordinator {
        Coordinator()
    }

    final class Coordinator: NSObject, MTKViewDelegate {
        var runtime: BallAnimationRuntime?
        private var queue: MTLCommandQueue?
        private var pipeline: MTLRenderPipelineState?
        private let floatsPerVertex = 9

        func attach(view: MTKView, runtime: BallAnimationRuntime) {
            self.runtime = runtime
            guard let device = view.device else { return }
            queue = device.makeCommandQueue()
            let library = try? device.makeLibrary(source: Self.shader, options: nil)
            let descriptor = MTLRenderPipelineDescriptor()
            descriptor.vertexFunction = library?.makeFunction(name: "ball_vertex")
            descriptor.fragmentFunction = library?.makeFunction(name: "ball_fragment")
            descriptor.colorAttachments[0].pixelFormat = view.colorPixelFormat
            descriptor.colorAttachments[0].isBlendingEnabled = true
            descriptor.colorAttachments[0].sourceRGBBlendFactor = .sourceAlpha
            descriptor.colorAttachments[0].destinationRGBBlendFactor = .oneMinusSourceAlpha
            descriptor.colorAttachments[0].sourceAlphaBlendFactor = .one
            descriptor.colorAttachments[0].destinationAlphaBlendFactor = .oneMinusSourceAlpha
            pipeline = try? device.makeRenderPipelineState(descriptor: descriptor)
        }

        func mtkView(_ view: MTKView, drawableSizeWillChange size: CGSize) {}

        func draw(in view: MTKView) {
            guard
                let runtime,
                let drawable = view.currentDrawable,
                let descriptor = view.currentRenderPassDescriptor,
                let queue,
                let pipeline,
                let command = queue.makeCommandBuffer(),
                let encoder = command.makeRenderCommandEncoder(descriptor: descriptor)
            else { return }

            let balls = runtime.interpolatedBalls()
            let frame = runtime.current
            var trailVertices: [Float] = []
            var ballVertices: [Float] = []
            trailVertices.reserveCapacity(frame.trails ? balls.count * 6 * floatsPerVertex : 0)
            ballVertices.reserveCapacity(balls.count * 6 * floatsPerVertex)
            for ball in balls {
                let color = Self.color(id: ball.id, traits: view.traitCollection)
                if frame.trails {
                    appendTrail(ball: ball, frame: frame, color: color, into: &trailVertices)
                }
                appendBall(ball: ball, frame: frame, color: color, into: &ballVertices)
            }
            encoder.setRenderPipelineState(pipeline)
            draw(vertices: trailVertices, encoder: encoder, device: view.device)
            draw(vertices: ballVertices, encoder: encoder, device: view.device)
            encoder.endEncoding()
            command.present(drawable)
            command.commit()
        }

        private func draw(vertices: [Float], encoder: MTLRenderCommandEncoder, device: MTLDevice?) {
            guard !vertices.isEmpty, let device else { return }
            let buffer = device.makeBuffer(bytes: vertices, length: vertices.count * MemoryLayout<Float>.size)
            encoder.setVertexBuffer(buffer, offset: 0, index: 0)
            encoder.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: vertices.count / floatsPerVertex)
        }

        private func appendBall(
            ball: PackedBall,
            frame: PackedFrame,
            color: (Float, Float, Float),
            into vertices: inout [Float]
        ) {
            let radiusX = Float(ball.radius / frame.width * 2)
            let radiusY = Float(ball.radius / frame.height * 2)
            let cx = Float(ball.x / frame.width * 2 - 1)
            let cy = Float(1 - ball.y / frame.height * 2)
            let corners: [(Float, Float)] = [(-1, -1), (1, -1), (-1, 1), (1, -1), (1, 1), (-1, 1)]
            for corner in corners {
                vertices.append(contentsOf: [
                    cx + corner.0 * radiusX,
                    cy + corner.1 * radiusY,
                    corner.0,
                    corner.1,
                    color.0,
                    color.1,
                    color.2,
                    frame.glow ? 1 : 0,
                    1,
                ])
            }
        }

        private func appendTrail(
            ball: PackedBall,
            frame: PackedFrame,
            color: (Float, Float, Float),
            into vertices: inout [Float]
        ) {
            let dx = ball.x - ball.prevX
            let dy = ball.y - ball.prevY
            let length = hypot(dx, dy)
            guard length > 0.5 else { return }
            let nx = -dy / length * ball.radius
            let ny = dx / length * ball.radius
            let prev = ndc(x: ball.prevX, y: ball.prevY, frame: frame)
            let curr = ndc(x: ball.x, y: ball.y, frame: frame)
            let offset = ndcOffset(x: nx, y: ny, frame: frame)
            let corners: [(Float, Float, Float)] = [
                (prev.0 - offset.0, prev.1 - offset.1, 0.12),
                (prev.0 + offset.0, prev.1 + offset.1, 0.12),
                (curr.0 - offset.0, curr.1 - offset.1, 0.7),
                (prev.0 + offset.0, prev.1 + offset.1, 0.12),
                (curr.0 + offset.0, curr.1 + offset.1, 0.7),
                (curr.0 - offset.0, curr.1 - offset.1, 0.7),
            ]
            for corner in corners {
                vertices.append(contentsOf: [
                    corner.0,
                    corner.1,
                    -2,
                    0,
                    color.0,
                    color.1,
                    color.2,
                    0,
                    corner.2,
                ])
            }
        }

        private func ndc(x: Double, y: Double, frame: PackedFrame) -> (Float, Float) {
            (Float(x / frame.width * 2 - 1), Float(1 - y / frame.height * 2))
        }

        private func ndcOffset(x: Double, y: Double, frame: PackedFrame) -> (Float, Float) {
            (Float(x / frame.width * 2), Float(-y / frame.height * 2))
        }

        private static func color(id: Double, traits: UITraitCollection) -> (Float, Float, Float) {
            let palette = [
                AppColors.ball0, AppColors.ball1, AppColors.ball2, AppColors.ball3,
                AppColors.ball4, AppColors.ball5, AppColors.ball6, AppColors.ball7,
            ]
            let index = abs(Int(id)) % palette.count
            let resolved = UIColor(palette[index]).resolvedColor(with: traits)
            var red: CGFloat = 0
            var green: CGFloat = 0
            var blue: CGFloat = 0
            var alpha: CGFloat = 0
            resolved.getRed(&red, green: &green, blue: &blue, alpha: &alpha)
            return (Float(red), Float(green), Float(blue))
        }

        private static let shader = """
        #include <metal_stdlib>
        using namespace metal;
        struct VertexOut { float4 position [[position]]; float2 uv; float3 color; float glow; float alpha; };
        vertex VertexOut ball_vertex(const device float *data [[buffer(0)]], uint vid [[vertex_id]]) {
            uint base = vid * 9;
            VertexOut out;
            out.position = float4(data[base], data[base+1], 0, 1);
            out.uv = float2(data[base+2], data[base+3]);
            out.color = float3(data[base+4], data[base+5], data[base+6]);
            out.glow = data[base+7];
            out.alpha = data[base+8];
            return out;
        }
        fragment float4 ball_fragment(VertexOut in [[stage_in]]) {
            if (in.uv.x < -1.5) {
                return float4(in.color, in.alpha);
            }
            float d = length(in.uv);
            if (d > 1.0) discard_fragment();
            float edge = smoothstep(1.0, 0.75, d);
            float glow = in.glow > 0.5 ? smoothstep(1.0, 0.2, d) * 0.35 : 0.0;
            return float4(in.color * (edge + glow), edge);
        }
        """
    }
}
