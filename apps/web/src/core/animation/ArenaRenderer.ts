import type { BallAnimationRuntime } from './BallAnimationRuntime'
import type { PackedBall, PackedFrame } from './packedFrame'

function token(name: string): string {
  if (typeof document === 'undefined') return ''
  return getComputedStyle(document.documentElement).getPropertyValue(name).trim()
}

function palette(): string[] {
  return [0, 1, 2, 3, 4, 5, 6, 7].map((index) => token(`--color-ball${index}`))
}

function ballColor(ball: PackedBall, colors: string[]): string {
  return colors[Math.abs(ball.id) % colors.length] || token('--color-primary')
}

function parseRgb(css: string): [number, number, number] {
  const hex = css.match(/^#([0-9a-f]{6})$/i)
  if (hex) {
    const value = hex[1]
    return [parseInt(value.slice(0, 2), 16) / 255, parseInt(value.slice(2, 4), 16) / 255, parseInt(value.slice(4, 6), 16) / 255]
  }
  const rgb = css.match(/rgba?\(\s*([\d.]+)\s*[, ]\s*([\d.]+)\s*[, ]\s*([\d.]+)/i)
  if (rgb) return [Number(rgb[1]) / 255, Number(rgb[2]) / 255, Number(rgb[3]) / 255]
  return [0, 0, 0]
}

function toClip(x: number, y: number, arenaWidth: number, arenaHeight: number): [number, number] {
  return [(x / arenaWidth) * 2 - 1, 1 - (y / arenaHeight) * 2]
}

const TRAIL_POINTS = 12

type TrailPoint = { x: number; y: number }

/** Draws every ball in one canvas pass. Prefers WebGL, falls back to Canvas 2D. */
export class ArenaRenderer {
  private gl: WebGLRenderingContext | null = null
  private ctx: CanvasRenderingContext2D | null = null
  private ballProgram: WebGLProgram | null = null
  private trailProgram: WebGLProgram | null = null
  private trailHistory = new Map<number, TrailPoint[]>()
  private trailRuntime: BallAnimationRuntime | null = null

  constructor(private readonly canvas: HTMLCanvasElement) {
    this.gl = canvas.getContext('webgl', { preserveDrawingBuffer: true, alpha: false })
    if (this.gl) {
      this.ballProgram = this.linkBalls(this.gl)
      this.trailProgram = this.linkTrails(this.gl)
    }
    if (!this.gl || !this.ballProgram || !this.trailProgram) {
      this.gl = null
      this.ballProgram = null
      this.trailProgram = null
      this.ctx = canvas.getContext('2d')
    }
  }

  draw(runtime: BallAnimationRuntime) {
    const balls = runtime.interpolatedBalls()
    const frame = runtime.current
    const width = this.canvas.clientWidth || 800
    const height = this.canvas.clientHeight || 600
    if (this.canvas.width !== width) this.canvas.width = width
    if (this.canvas.height !== height) this.canvas.height = height
    if (this.trailRuntime !== runtime) {
      this.trailHistory.clear()
      this.trailRuntime = runtime
    }
    this.rememberTrails(balls, frame.trails)
    if (this.gl && this.ballProgram && this.trailProgram) {
      this.drawGl(balls, frame, width, height)
      return
    }
    this.draw2d(balls, frame, width, height)
  }

  private draw2d(balls: PackedBall[], frame: PackedFrame, width: number, height: number) {
    const ctx = this.ctx
    if (!ctx) return
    ctx.fillStyle = token('--color-arena') || token('--color-background')
    ctx.fillRect(0, 0, width, height)
    const scaleX = width / frame.width
    const scaleY = height / frame.height
    const scale = (scaleX + scaleY) / 2
    const colors = palette()
    for (const ball of balls) {
      const color = ballColor(ball, colors)
      const radius = Math.max(2, ball.radius * scale)
      const x = ball.x * scaleX
      const y = ball.y * scaleY
      if (frame.trails) {
        this.strokeTrail2d(ctx, ball, color, radius, scaleX, scaleY)
      }
      ctx.beginPath()
      ctx.fillStyle = color
      ctx.arc(x, y, radius, 0, Math.PI * 2)
      ctx.fill()
    }
  }

  private compile(gl: WebGLRenderingContext, type: number, source: string): WebGLShader | null {
    const shader = gl.createShader(type)
    if (!shader) return null
    gl.shaderSource(shader, source)
    gl.compileShader(shader)
    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) return null
    return shader
  }

  private link(gl: WebGLRenderingContext, vsSource: string, fsSource: string): WebGLProgram | null {
    const vs = this.compile(gl, gl.VERTEX_SHADER, vsSource)
    const fs = this.compile(gl, gl.FRAGMENT_SHADER, fsSource)
    if (!vs || !fs) return null
    const program = gl.createProgram()
    if (!program) return null
    gl.attachShader(program, vs)
    gl.attachShader(program, fs)
    gl.linkProgram(program)
    return gl.getProgramParameter(program, gl.LINK_STATUS) ? program : null
  }

  private linkBalls(gl: WebGLRenderingContext): WebGLProgram | null {
    return this.link(
      gl,
      'attribute vec2 a; attribute vec3 c; attribute float s; varying vec3 v; void main(){ v=c; gl_Position=vec4(a,0.0,1.0); gl_PointSize=s; }',
      'precision mediump float; varying vec3 v; void main(){ vec2 p=gl_PointCoord*2.0-1.0; if(dot(p,p)>1.0) discard; gl_FragColor=vec4(v,1.0); }',
    )
  }

  private linkTrails(gl: WebGLRenderingContext): WebGLProgram | null {
    return this.link(
      gl,
      'attribute vec2 a; attribute vec4 c; varying vec4 v; void main(){ v=c; gl_Position=vec4(a,0.0,1.0); }',
      'precision mediump float; varying vec4 v; void main(){ gl_FragColor=v; }',
    )
  }

  private drawGl(balls: PackedBall[], frame: PackedFrame, width: number, height: number) {
    const gl = this.gl
    const ballProgram = this.ballProgram
    const trailProgram = this.trailProgram
    if (!gl || !ballProgram || !trailProgram) return
    const [arenaR, arenaG, arenaB] = parseRgb(token('--color-arena') || token('--color-background'))
    gl.viewport(0, 0, width, height)
    gl.clearColor(arenaR, arenaG, arenaB, 1)
    gl.clear(gl.COLOR_BUFFER_BIT)
    gl.enable(gl.BLEND)
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA)

    const colorsHex = palette()
    const scaleX = width / frame.width
    const scaleY = height / frame.height
    const scale = (scaleX + scaleY) / 2

    if (frame.trails && balls.length > 0) {
      this.drawGlTrails(gl, trailProgram, balls, frame, colorsHex, scaleX, scaleY)
    }

    const positions = new Float32Array(balls.length * 2)
    const colors = new Float32Array(balls.length * 3)
    const sizes = new Float32Array(balls.length)
    balls.forEach((ball, index) => {
      const [cx, cy] = toClip(ball.x, ball.y, frame.width, frame.height)
      positions[index * 2] = cx
      positions[index * 2 + 1] = cy
      const [r, g, b] = parseRgb(ballColor(ball, colorsHex))
      colors[index * 3] = r
      colors[index * 3 + 1] = g
      colors[index * 3 + 2] = b
      sizes[index] = Math.max(4, ball.radius * 2 * scale)
    })
    gl.useProgram(ballProgram)
    this.bindAttrib(gl, ballProgram, 'a', positions, 2)
    this.bindAttrib(gl, ballProgram, 'c', colors, 3)
    this.bindAttrib(gl, ballProgram, 's', sizes, 1)
    gl.drawArrays(gl.POINTS, 0, balls.length)
  }

  private drawGlTrails(
    gl: WebGLRenderingContext,
    program: WebGLProgram,
    balls: PackedBall[],
    frame: PackedFrame,
    colorsHex: string[],
    scaleX: number,
    scaleY: number,
  ) {
    const verts: number[] = []
    const cols: number[] = []
    for (const ball of balls) {
      const path = this.trailPath(ball)
      if (path.length < 2) continue
      const radius = Math.max(2, ball.radius * ((scaleX + scaleY) / 2))
      const [r, g, b] = parseRgb(ballColor(ball, colorsHex))
      for (let index = 1; index < path.length; index += 1) {
        const from = path[index - 1]
        const to = path[index]
        const dx = (to.x - from.x) * scaleX
        const dy = (to.y - from.y) * scaleY
        const length = Math.hypot(dx, dy)
        if (length < 0.5) continue
        const nx = (-dy / length) * radius
        const ny = (dx / length) * radius
        const startAlpha = ((index - 1) / (path.length - 1)) * 0.7
        const endAlpha = (index / (path.length - 1)) * 0.7
        const corners: [number, number, number][] = [
          [from.x * scaleX - nx, from.y * scaleY - ny, startAlpha],
          [from.x * scaleX + nx, from.y * scaleY + ny, startAlpha],
          [to.x * scaleX - nx, to.y * scaleY - ny, endAlpha],
          [to.x * scaleX + nx, to.y * scaleY + ny, endAlpha],
        ]
        const order = [0, 1, 2, 2, 1, 3]
        for (const corner of order) {
          const [px, py, alpha] = corners[corner]
          verts.push((px / (frame.width * scaleX)) * 2 - 1, 1 - (py / (frame.height * scaleY)) * 2)
          cols.push(r, g, b, alpha)
        }
      }
    }
    if (verts.length === 0) return
    gl.useProgram(program)
    this.bindAttrib(gl, program, 'a', new Float32Array(verts), 2)
    this.bindAttrib(gl, program, 'c', new Float32Array(cols), 4)
    gl.drawArrays(gl.TRIANGLES, 0, verts.length / 2)
  }

  private rememberTrails(balls: PackedBall[], trailsOn: boolean) {
    if (!trailsOn) {
      this.trailHistory.clear()
      return
    }
    const seen = new Set<number>()
    for (const ball of balls) {
      seen.add(ball.id)
      if (ball.prevX === ball.x && ball.prevY === ball.y) {
        this.trailHistory.delete(ball.id)
        continue
      }
      const path = this.trailHistory.get(ball.id) ?? [{ x: ball.prevX, y: ball.prevY }]
      const last = path[path.length - 1]
      const jump = last ? Math.hypot(ball.x - last.x, ball.y - last.y) : 0
      if (!last || jump > Math.max(ball.radius * 8, 24)) {
        this.trailHistory.set(ball.id, [
          { x: ball.prevX, y: ball.prevY },
          { x: ball.x, y: ball.y },
        ])
        continue
      }
      if (last.x !== ball.x || last.y !== ball.y) path.push({ x: ball.x, y: ball.y })
      while (path.length > TRAIL_POINTS) path.shift()
      this.trailHistory.set(ball.id, path)
    }
    for (const id of this.trailHistory.keys()) {
      if (!seen.has(id)) this.trailHistory.delete(id)
    }
  }

  private trailPath(ball: PackedBall): TrailPoint[] {
    const path = this.trailHistory.get(ball.id)
    if (path && path.length >= 2) return path
    if (ball.prevX === ball.x && ball.prevY === ball.y) return []
    return [
      { x: ball.prevX, y: ball.prevY },
      { x: ball.x, y: ball.y },
    ]
  }

  private strokeTrail2d(
    ctx: CanvasRenderingContext2D,
    ball: PackedBall,
    color: string,
    radius: number,
    scaleX: number,
    scaleY: number,
  ) {
    const path = this.trailPath(ball)
    if (path.length < 2) return
    const [r, g, b] = parseRgb(color)
    ctx.lineWidth = radius
    ctx.lineCap = 'round'
    ctx.lineJoin = 'round'
    for (let index = 1; index < path.length; index += 1) {
      const from = path[index - 1]
      const to = path[index]
      const alpha = index / (path.length - 1)
      ctx.strokeStyle = `rgba(${Math.round(r * 255)}, ${Math.round(g * 255)}, ${Math.round(b * 255)}, ${alpha})`
      ctx.beginPath()
      ctx.moveTo(from.x * scaleX, from.y * scaleY)
      ctx.lineTo(to.x * scaleX, to.y * scaleY)
      ctx.stroke()
    }
  }

  private bindAttrib(gl: WebGLRenderingContext, program: WebGLProgram, name: string, data: Float32Array, size: number) {
    const buffer = gl.createBuffer()
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer)
    gl.bufferData(gl.ARRAY_BUFFER, data, gl.DYNAMIC_DRAW)
    const location = gl.getAttribLocation(program, name)
    gl.enableVertexAttribArray(location)
    gl.vertexAttribPointer(location, size, gl.FLOAT, false, 0, 0)
  }
}
