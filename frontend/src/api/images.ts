import { api } from './client'
import type { UploadedImage } from './types/UploadedImage'

// 그림 올리기. 브라우저에서 줄인 그림(lib/shrink-image.ts)을 보낸다. 서버는 다시 인코딩하지 않고 검사만 한다.
// 실패하면 ApiError: image_too_large(10MB, 4천만 픽셀 넘음), image_type_not_allowed(JPEG, PNG, WebP, GIF가 아님).

/** 그림을 올리고 그 그림(`url`, `width`, `height`)을 받는다. 블로그에 같은 그림이 있으면 그 그림을 받는다. */
export function uploadImage(image: Blob): Promise<UploadedImage> {
  const form = new FormData()
  // 파일 이름과 형식은 서버가 보지 않는다(파일 앞부분으로 형식을 본다).
  form.append('file', image, 'image')
  return api<UploadedImage>('POST', '/api/images', form)
}
