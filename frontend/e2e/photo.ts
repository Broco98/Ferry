import type { Page } from '@playwright/test'

const EXIF_HEADER = Buffer.from('Exif\0\0', 'latin1')
const SEOUL_LATITUDE = [37, 33, 1234]
const SEOUL_LONGITUDE = [126, 58, 5678]

const JFIF_APP0 = 0xe0
const EXIF_APP1 = 0xffe1
const TIFF_BIG_ENDIAN = 'MM'
const TIFF_MAGIC = 42
const IFD0_AT = 8
const GPS_IFD_AT = 26
const GPS_LATITUDE_AT = 80
const GPS_LONGITUDE_AT = 104
const NO_NEXT_IFD = 0

const TAG_GPS_INFO = 0x8825
const TAG_GPS_LATITUDE_REF = 0x0001
const TAG_GPS_LATITUDE = 0x0002
const TAG_GPS_LONGITUDE_REF = 0x0003
const TAG_GPS_LONGITUDE = 0x0004
const TYPE_ASCII = 2
const TYPE_LONG = 4
const TYPE_RATIONAL = 5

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

export function hasExif(bytes: Buffer): boolean {
  return bytes.includes(EXIF_HEADER)
}

export async function decodedSize(page: Page, src: string): Promise<[number, number]> {
  return page.evaluate(async (url) => {
    const res = await fetch(url)
    if (!res.ok) throw new Error(`${url}: ${res.status}`)
    const bitmap = await createImageBitmap(await res.blob())
    return [bitmap.width, bitmap.height] as [number, number]
  }, src)
}

function withExifGps(jpeg: Buffer): Buffer {
  if (jpeg[0] !== 0xff || jpeg[1] !== 0xd8) throw new Error('JPEG가 아니다')
  const hasJfifApp0 = jpeg[2] === 0xff && jpeg[3] === JFIF_APP0
  const afterSoiAndJfif = hasJfifApp0 ? 4 + jpeg.readUInt16BE(4) : 2
  const app1 = exifSegment()
  return Buffer.concat([jpeg.subarray(0, afterSoiAndJfif), app1, jpeg.subarray(afterSoiAndJfif)])
}

function exifSegment(): Buffer {
  const tiff = Buffer.alloc(128)
  tiff.write(TIFF_BIG_ENDIAN, 0, 'latin1')
  tiff.writeUInt16BE(TIFF_MAGIC, 2)
  tiff.writeUInt32BE(IFD0_AT, 4)
  tiff.writeUInt16BE(1, IFD0_AT)
  ifdEntry(tiff, 10, TAG_GPS_INFO, TYPE_LONG, 1, GPS_IFD_AT)
  tiff.writeUInt32BE(NO_NEXT_IFD, 22)
  tiff.writeUInt16BE(4, GPS_IFD_AT)
  ifdEntry(tiff, 28, TAG_GPS_LATITUDE_REF, TYPE_ASCII, 2, 0)
  tiff.write('N\0', 36, 'latin1')
  ifdEntry(tiff, 40, TAG_GPS_LATITUDE, TYPE_RATIONAL, 3, GPS_LATITUDE_AT)
  ifdEntry(tiff, 52, TAG_GPS_LONGITUDE_REF, TYPE_ASCII, 2, 0)
  tiff.write('E\0', 60, 'latin1')
  ifdEntry(tiff, 64, TAG_GPS_LONGITUDE, TYPE_RATIONAL, 3, GPS_LONGITUDE_AT)
  tiff.writeUInt32BE(NO_NEXT_IFD, 76)
  rationals(tiff, GPS_LATITUDE_AT, SEOUL_LATITUDE)
  rationals(tiff, GPS_LONGITUDE_AT, SEOUL_LONGITUDE)

  const body = Buffer.concat([EXIF_HEADER, tiff])
  const head = Buffer.alloc(4)
  head.writeUInt16BE(EXIF_APP1, 0)
  head.writeUInt16BE(body.length + 2, 2)
  return Buffer.concat([head, body])
}

function ifdEntry(tiff: Buffer, at: number, tag: number, type: number, count: number, value: number) {
  tiff.writeUInt16BE(tag, at)
  tiff.writeUInt16BE(type, at + 2)
  tiff.writeUInt32BE(count, at + 4)
  tiff.writeUInt32BE(value, at + 8)
}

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
