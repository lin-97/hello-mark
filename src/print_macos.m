#import <AppKit/AppKit.h>
#import <WebKit/WebKit.h>

// The editor stays native. WebKit lays out the standalone document only for
// the lifetime of this system print operation.
typedef void (*HMCompletion)(void *, bool);
@interface HMPrintJob : NSObject <WKNavigationDelegate>
@property(nonatomic, strong) WKWebView *page;
@property(nonatomic, strong) NSURL *pdf;
@property(nonatomic) HMCompletion completion;
@property(nonatomic) void *context;
@end

@implementation HMPrintJob
- (void)finish:(BOOL)ok {
    self.page.navigationDelegate = nil;
    self.completion(self.context, ok);
    CFRelease((__bridge CFTypeRef)self);
}

- (void)webView:(WKWebView *)page didFinishNavigation:(WKNavigation *)navigation {
    NSPrintInfo *info = [NSPrintInfo.sharedPrintInfo copy];
    info.horizontalPagination = NSPrintingPaginationModeFit;
    info.verticalPagination = NSPrintingPaginationModeAutomatic;
    info.verticallyCentered = NO;
    info.topMargin = info.bottomMargin = 44;
    info.leftMargin = info.rightMargin = 48;
    if (self.pdf) {
        info.paperSize = NSMakeSize(595.28, 841.89);
        info.jobDisposition = NSPrintSaveJob;
        info.dictionary[NSPrintJobSavingURL] = self.pdf;
    }
    NSPrintOperation *operation = [page printOperationWithPrintInfo:info];
    // WebKit computes page ranges asynchronously. AppKit's modal API lets
    // the print worker wait for pagination without blocking the UI thread.
    operation.canSpawnSeparateThread = YES;
    operation.jobTitle = page.title;
    operation.showsPrintPanel = !self.pdf;
    operation.showsProgressPanel = !self.pdf;
    NSWindow *window = NSApp.keyWindow ?: NSApp.windows.firstObject;
    [operation runOperationModalForWindow:window delegate:self
                          didRunSelector:@selector(printOperation:didRun:contextInfo:)
                             contextInfo:NULL];
}

- (void)printOperation:(NSPrintOperation *)operation didRun:(BOOL)ok contextInfo:(void *)unused {
    [self finish:ok || (!self.pdf && [operation.printInfo.jobDisposition isEqual:NSPrintCancelJob])];
}

- (void)webView:(WKWebView *)page didFailNavigation:(WKNavigation *)nav withError:(NSError *)error {
    [self finish:NO];
}
- (void)webView:(WKWebView *)page didFailProvisionalNavigation:(WKNavigation *)nav withError:(NSError *)error {
    [self finish:NO];
}
@end

void hm_print(const unsigned char *bytes, size_t length, const char *path,
              void *context, HMCompletion completion) {
    NSString *html = [[NSString alloc] initWithBytes:bytes length:length encoding:NSUTF8StringEncoding];
    HMPrintJob *job = [HMPrintJob new];
    job.completion = completion;
    job.context = context;
    if (path) job.pdf = [NSURL fileURLWithFileSystemRepresentation:path isDirectory:NO relativeToURL:nil];
    WKWebViewConfiguration *config = [WKWebViewConfiguration new];
    config.websiteDataStore = WKWebsiteDataStore.nonPersistentDataStore;
    config.defaultWebpagePreferences.allowsContentJavaScript = NO;
    job.page = [[WKWebView alloc] initWithFrame:NSMakeRect(0, 0, 666, 1000) configuration:config];
    // navigationDelegate is weak. Balance this retain in finish:.
    CFRetain((__bridge CFTypeRef)job);
    job.page.navigationDelegate = job;
    [job.page loadHTMLString:html baseURL:nil];
}
