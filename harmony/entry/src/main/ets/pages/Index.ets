import { webview } from '@kit.ArkWeb'
import { DocumentBridge } from '../DocumentBridge'

// A single origin keeps ES modules, lazy language parsers and IndexedDB together.
const ORIGIN = 'https://hellomark.invalid/'
const HOME = ORIGIN + 'index.html'
const BRIDGE_PERMISSION = '{"javascriptProxyPermission":{"urlPermissionList":[' +
  '{"scheme":"https","host":"hellomark.invalid","port":"","path":"/index.html"}]}}'

function localResource(url: string): WebResourceResponse {
  const response = new WebResourceResponse()
  const path = url.substring(ORIGIN.length)
  if (!url.startsWith(ORIGIN) || !/^(index\.html|mark\.png|assets\/[\w.-]+\.(js|css))$/.test(path)) {
    response.setResponseCode(404)
    response.setReasonMessage('Not Found')
    response.setResponseData('')
    return response
  }
  let type = 'text/html'
  if (path.endsWith('.js')) type = 'application/javascript'
  if (path.endsWith('.css')) type = 'text/css'
  if (path.endsWith('.png')) type = 'image/png'
  response.setResponseMimeType(type)
  response.setResponseEncoding('utf-8')
  response.setResponseCode(200)
  response.setReasonMessage('OK')
  response.setResponseData($rawfile('web/' + path))
  return response
}

@Entry
@Component
struct Index {
  private controller: webview.WebviewController = new webview.WebviewController()
  private documents: DocumentBridge = new DocumentBridge()

  build() {
    Column() {
      Web({ src: HOME, controller: this.controller })
        .width('100%')
        .height('100%')
        .javaScriptAccess(true)
        .domStorageAccess(true)
        .fileAccess(false)
        .javaScriptProxy({
          object: this.documents,
          name: 'helloMarkFiles',
          methodList: ['pick', 'read', 'write'],
          controller: this.controller,
          permission: BRIDGE_PERMISSION
        })
        .onOverrideUrlLoading((request: WebResourceRequest) => request.getRequestUrl() !== HOME)
        .onInterceptRequest((event: OnInterceptRequestEvent) => localResource(event.request.getRequestUrl()))
    }
  }
}
