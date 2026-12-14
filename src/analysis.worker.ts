import type { AnalysisInput } from './analysis'
import { DocumentIndex } from './document'

let index: DocumentIndex
self.onmessage = ({ data }: MessageEvent<AnalysisInput & { revision: number }>) => {
  if ('text' in data) index = new DocumentIndex(data.text)
  else index.update(data.edits)
  self.postMessage({ revision: data.revision, ...index.result() })
}
