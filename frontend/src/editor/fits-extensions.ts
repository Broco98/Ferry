import { getSchema, type Extensions, type JSONContent } from '@tiptap/core'

export function fitsExtensions(extensions: Extensions, doc: JSONContent): boolean {
  try {
    getSchema(extensions).nodeFromJSON(doc).check()
    return true
  } catch {
    return false
  }
}
