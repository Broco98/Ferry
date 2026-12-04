import type { Page } from '@playwright/test'

// E2E에서 올릴 사진을 만들고, 보관된 그림을 잰다. 그림 도구(ImageMagick, exiftool) 없이 브라우저와 Node만 쓴다.
// 카드 그림(#20)과 글 그림(#25)이 같이 쓴다.

/**
 * 위치 정보(EXIF GPS)가 든 width×height JPEG 사진.
 * 브라우저 canvas로 JPEG를 만든 뒤, Node에서 EXIF(APP1) 세그먼트를 끼워 넣는다.
 */
export async function photoWithLocation(page: Page, width: number, height: number): Promise<Buffer> {
  const base64 = await page.evaluate(
    async ([w, h]) => {
      const canvas = document.createElement('canvas')
      canvas.width = w
      canvas.height = h
      const ctx = canvas.getContext('2d')!
      const sky = ctx.createLinearGradient(0, 0, w, h)
      sky.addColorStop(0, '#3b82f6')
      sky.addColorStop(1, '#f59e0b')
      ctx.fillStyle = sky
      ctx.fillRect(0, 0, w, h)
      const blob = await new Promise<Blob>((resolve) => canvas.toBlob((b) => resolve(b!), 'image/jpeg', 0.9))
      const bytes = new Uint8Array(await blob.arrayBuffer())
      let text = ''
      for (const b of bytes) text += String.fromCharCode(b)
      return btoa(text)
    },
    [width, height] as const,
  )
  return withExifGps(Buffer.from(base64, 'base64'))
}

/** 바이트 안에 EXIF 세그먼트(`Exif\0\0`)가 있는가. */
export function hasExif(bytes: Buffer): boolean {
  return bytes.includes(Buffer.from('Exif\0\0', 'latin1'))
}

/** 브라우저가 디코딩한 그림의 가로·세로. 같은 출처라 로그인한 쿠키로 받는다. */
export async function decodedSize(page: Page, src: string): Promise<[number, number]> {
  return page.evaluate(async (url) => {
    const res = await fetch(url)
    if (!res.ok) throw new Error(`${url}: ${res.status}`)
    const bitmap = await createImageBitmap(await res.blob())
    return [bitmap.width, bitmap.height] as [number, number]
  }, src)
}

/** 서울 어딘가의 위도·경도: [도, 분, 초×100]. */
const LATITUDE = [37, 33, 1234]
const LONGITUDE = [126, 58, 5678]

/** JPEG의 SOI(와 JFIF APP0) 뒤에 GPS 위치가 든 EXIF APP1 세그먼트를 끼워 넣는다. */
function withExifGps(jpeg: Buffer): Buffer {
  if (jpeg[0] !== 0xff || jpeg[1] !== 0xd8) throw new Error('JPEG가 아니다')
  let at = 2
  if (jpeg[2] === 0xff && jpeg[3] === 0xe0) at = 4 + jpeg.readUInt16BE(4) // JFIF APP0 다음
  const app1 = exifSegment()
  return Buffer.concat([jpeg.subarray(0, at), app1, jpeg.subarray(at)])
}

/** APP1: `Exif\0\0` + TIFF(빅 엔디언). IFD0에 GPSInfo 하나, GPS IFD에 위도·경도. */
function exifSegment(): Buffer {
  const tiff = Buffer.alloc(128)
  tiff.write('MM', 0, 'latin1')
  tiff.writeUInt16BE(42, 2)
  tiff.writeUInt32BE(8, 4) // IFD0
  // IFD0(8): 항목 하나 GPSInfo(0x8825, LONG) → GPS IFD(26)
  tiff.writeUInt16BE(1, 8)
  entry(tiff, 10, 0x8825, 4, 1, 26)
  tiff.writeUInt32BE(0, 22)
  // GPS IFD(26): 항목 넷, 값은 80부터
  tiff.writeUInt16BE(4, 26)
  entry(tiff, 28, 0x0001, 2, 2, 0) // GPSLatitudeRef 'N'
  tiff.write('N\0', 36, 'latin1')
  entry(tiff, 40, 0x0002, 5, 3, 80) // GPSLatitude
  entry(tiff, 52, 0x0003, 2, 2, 0) // GPSLongitudeRef 'E'
  tiff.write('E\0', 60, 'latin1')
  entry(tiff, 64, 0x0004, 5, 3, 104) // GPSLongitude
  tiff.writeUInt32BE(0, 76)
  rationals(tiff, 80, LATITUDE)
  rationals(tiff, 104, LONGITUDE)

  const body = Buffer.concat([Buffer.from('Exif\0\0', 'latin1'), tiff])
  const head = Buffer.alloc(4)
  head.writeUInt16BE(0xffe1, 0)
  head.writeUInt16BE(body.length + 2, 2)
  return Buffer.concat([head, body])
}

function entry(tiff: Buffer, at: number, tag: number, type: number, count: number, value: number) {
  tiff.writeUInt16BE(tag, at)
  tiff.writeUInt16BE(type, at + 2)
  tiff.writeUInt32BE(count, at + 4)
  tiff.writeUInt32BE(value, at + 8)
}

/** [도, 분, 초×100]을 RATIONAL 셋으로. */
function rationals(tiff: Buffer, at: number, [degrees, minutes, centiseconds]: number[]) {
  const pairs = [
    [degrees, 1],
    [minutes, 1],
    [centiseconds, 100],
  ]
  pairs.forEach(([numerator, denominator], i) => {
    tiff.writeUInt32BE(numerator, at + i * 8)
    tiff.writeUInt32BE(denominator, at + i * 8 + 4)
  })
}
