// 올리기 전에 브라우저에서 그림을 줄인다. 카드 그림(#20)과 글 그림(#25)이 같이 쓴다.
//
// - 긴 변을 MAX_LONG_SIDE(2560px)로 줄이고, 브라우저가 지원하면 WebP, 아니면 JPEG로 다시 인코딩한다.
//   canvas로 다시 인코딩하면 EXIF(위치 정보 등)가 빠진다. 그래서 작은 사진도 늘 다시 인코딩한다.
// - GIF(움직이는 그림)는 줄이지 않고 그대로 둔다. 너무 크면 서버가 image_too_large로 거절한다.
// - 원본은 어디에도 남기지 않는다.
// - Safari(iOS 포함)는 canvas에서 WebP를 내보내지 못해 JPEG가 된다.

export const MAX_LONG_SIDE = 2560

/** 다시 인코딩할 때의 품질(WebP, JPEG). */
const QUALITY = 0.85

/** 브라우저가 이 파일을 그림으로 읽지 못했다(HEIC를 못 읽는 브라우저, 그림이 아닌 파일 등). */
export class UnreadableImageError extends Error {
  constructor(cause: unknown) {
    super('그림으로 읽을 수 없는 파일', { cause })
    this.name = 'UnreadableImageError'
  }
}

/**
 * 올릴 그림을 만든다: GIF는 그대로, 그 밖은 긴 변 2560px 이하의 WebP나 JPEG.
 * 브라우저가 읽지 못하는 파일이면 UnreadableImageError.
 */
export async function shrinkImage(file: Blob): Promise<Blob> {
  // 파일 형식(file.type)은 브라우저가 이름으로 붙인 값이라 믿지 않고, 앞부분(GIF8)으로 본다.
  if (await isGif(file)) return file

  let bitmap: ImageBitmap
  try {
    // EXIF 회전을 반영해서 읽는다(imageOrientation 기본값 'from-image').
    bitmap = await createImageBitmap(file)
  } catch (e) {
    throw new UnreadableImageError(e)
  }
  const scale = Math.min(1, MAX_LONG_SIDE / Math.max(bitmap.width, bitmap.height))
  const canvas = document.createElement('canvas')
  canvas.width = Math.max(1, Math.round(bitmap.width * scale))
  canvas.height = Math.max(1, Math.round(bitmap.height * scale))
  const ctx = canvas.getContext('2d')
  if (!ctx) throw new Error('canvas 2d를 쓸 수 없다')
  ctx.imageSmoothingQuality = 'high'
  ctx.drawImage(bitmap, 0, 0, canvas.width, canvas.height)
  bitmap.close()

  // WebP를 지원하지 않는 브라우저는 조용히 PNG를 준다. 그래서 받은 형식을 본다.
  const webp = await toBlob(canvas, 'image/webp')
  if (webp?.type === 'image/webp') return webp

  // JPEG에는 투명이 없다. 투명한 곳이 검게 나오지 않게 흰 바탕을 뒤에 깐다.
  ctx.globalCompositeOperation = 'destination-over'
  ctx.fillStyle = '#fff'
  ctx.fillRect(0, 0, canvas.width, canvas.height)
  const jpeg = await toBlob(canvas, 'image/jpeg')
  if (!jpeg) throw new Error('그림을 JPEG로 만들지 못했다')
  return jpeg
}

async function isGif(file: Blob): Promise<boolean> {
  const head = new Uint8Array(await file.slice(0, 4).arrayBuffer())
  return String.fromCharCode(...head) === 'GIF8'
}

function toBlob(canvas: HTMLCanvasElement, type: string): Promise<Blob | null> {
  return new Promise((resolve) => canvas.toBlob(resolve, type, QUALITY))
}
