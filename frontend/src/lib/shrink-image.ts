export const MAX_LONG_SIDE = 2560

const REENCODE_QUALITY = 0.85

export class UnreadableImageError extends Error {
  constructor(cause: unknown) {
    super('그림으로 읽을 수 없는 파일', { cause })
    this.name = 'UnreadableImageError'
  }
}

export async function shrinkImage(file: Blob): Promise<Blob> {
  if (await hasGifSignature(file)) return file

  let uprightBitmap: ImageBitmap
  try {
    uprightBitmap = await createImageBitmap(file)
  } catch (e) {
    throw new UnreadableImageError(e)
  }
  return reencodeWithoutExif(uprightBitmap)
}

async function reencodeWithoutExif(bitmap: ImageBitmap): Promise<Blob> {
  const scale = Math.min(1, MAX_LONG_SIDE / Math.max(bitmap.width, bitmap.height))
  const canvas = document.createElement('canvas')
  canvas.width = Math.max(1, Math.round(bitmap.width * scale))
  canvas.height = Math.max(1, Math.round(bitmap.height * scale))
  const ctx = canvas.getContext('2d')
  if (!ctx) throw new Error('canvas 2d를 쓸 수 없다')
  ctx.imageSmoothingQuality = 'high'
  ctx.drawImage(bitmap, 0, 0, canvas.width, canvas.height)
  bitmap.close()

  const webpOrPngFallback = await toBlob(canvas, 'image/webp')
  if (webpOrPngFallback?.type === 'image/webp') return webpOrPngFallback

  paintWhiteBehindTransparency(ctx, canvas)
  const jpeg = await toBlob(canvas, 'image/jpeg')
  if (!jpeg) throw new Error('그림을 JPEG로 만들지 못했다')
  return jpeg
}

function paintWhiteBehindTransparency(ctx: CanvasRenderingContext2D, canvas: HTMLCanvasElement) {
  ctx.globalCompositeOperation = 'destination-over'
  ctx.fillStyle = '#fff'
  ctx.fillRect(0, 0, canvas.width, canvas.height)
}

async function hasGifSignature(file: Blob): Promise<boolean> {
  const head = new Uint8Array(await file.slice(0, 4).arrayBuffer())
  return String.fromCharCode(...head) === 'GIF8'
}

function toBlob(canvas: HTMLCanvasElement, type: string): Promise<Blob | null> {
  return new Promise((resolve) => canvas.toBlob(resolve, type, REENCODE_QUALITY))
}
