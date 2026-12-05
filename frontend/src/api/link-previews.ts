import { api } from './client'
import type { LinkPreview } from './types/LinkPreview'
import type { LinkPreviewRequest } from './types/LinkPreviewRequest'

export async function fetchLinkPreviewOrUrlOnly(url: string): Promise<LinkPreview> {
  const req: LinkPreviewRequest = { url }
  try {
    return await api<LinkPreview>('POST', '/api/link-previews', req)
  } catch {
    return { url }
  }
}
