import { analyze } from './document'

self.onmessage = ({ data }: MessageEvent<{ revision: number; text: string }>) => {
  self.postMessage({ revision: data.revision, ...analyze(data.text) })
}
