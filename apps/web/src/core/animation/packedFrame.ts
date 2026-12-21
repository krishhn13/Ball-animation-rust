export interface PackedBall {
  id: number
  x: number
  y: number
  prevX: number
  prevY: number
  radius: number
  generation: number
}

export interface PackedFrame {
  count: number
  trails: boolean
  glow: boolean
  width: number
  height: number
  balls: PackedBall[]
}

export function decodePackedFrame(packed: number[]): PackedFrame {
  if (packed.length < 7) {
    return { count: 0, trails: false, glow: false, width: 800, height: 600, balls: [] }
  }
  const balls: PackedBall[] = []
  for (let index = 7; index + 6 < packed.length; index += 7) {
    balls.push({
      id: packed[index],
      x: packed[index + 1],
      y: packed[index + 2],
      prevX: packed[index + 3],
      prevY: packed[index + 4],
      radius: packed[index + 5],
      generation: packed[index + 6],
    })
  }
  return {
    count: balls.length,
    trails: packed[2] > 0.5,
    glow: packed[3] > 0.5,
    width: Math.max(packed[4], 1),
    height: Math.max(packed[5], 1),
    balls,
  }
}
