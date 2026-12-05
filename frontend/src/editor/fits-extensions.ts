import { getSchema, type Extensions, type JSONContent } from '@tiptap/core'

/**
 * 문서가 이 확장 목록의 노드와 마크만으로 되어 있고 모양도 맞는가.
 *
 * 글 에디터와 메모 에디터가 처음 문서를 열기 전에 본다. 맞지 않으면(더 새 Ferry를 쓰는 다른 기기가 저장한 문서)
 * 고치지 못하게 열고 알린다. Tiptap은 그런 문서를 빈 문서로 여는데, 그대로 고치면 자동 저장이 문서 전체를 덮어쓰기 때문이다.
 */
export function fitsExtensions(extensions: Extensions, doc: JSONContent): boolean {
  try {
    getSchema(extensions).nodeFromJSON(doc).check()
    return true
  } catch {
    return false
  }
}
