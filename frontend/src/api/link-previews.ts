import { api } from './client'
import type { LinkPreview } from './types/LinkPreview'
import type { LinkPreviewRequest } from './types/LinkPreviewRequest'

/**
 * 이 주소의 링크 미리보기(제목, 대표 그림 주소, 사이트 이름)를 서버가 한 번 가져온다.
 * 서버가 가져오지 못하면 주소만 온다. 요청이 실패해도(연결 끊김 등) 주소만 돌려준다: 메모에는 주소라도 남긴다.
 */
export async function fetchLinkPreview(url: string): Promise<LinkPreview> {
  const req: LinkPreviewRequest = { url }
  try {
    return await api<LinkPreview>('POST', '/api/link-previews', req)
  } catch {
    return { url }
  }
}
