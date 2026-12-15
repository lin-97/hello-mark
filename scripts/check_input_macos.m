// Standalone AppKit test. Use a private window so CI needs no keyboard focus.
#import <AppKit/AppKit.h>
#import <QuartzCore/QuartzCore.h>
#include <assert.h>

void hm_begin_input_frame(void);
void hm_prepare_frame(void);

@interface TestApp : NSApplication
@property (strong) NSWindow *editorWindow;
@end
@implementation TestApp
- (NSWindow *)keyWindow { return self.editorWindow; }
@end

@interface TestView : NSView
@end
@implementation TestView
- (BOOL)acceptsFirstResponder { return YES; }
@end

int main(void) {
    @autoreleasepool {
        TestApp *app = (TestApp *)[TestApp sharedApplication];
        NSWindow *window = [[NSWindow alloc] initWithContentRect:NSMakeRect(0, 0, 400, 300)
                                                      styleMask:NSWindowStyleMaskTitled
                                                        backing:NSBackingStoreBuffered
                                                          defer:NO];
        app.editorWindow = window;
        TestView *view = [[TestView alloc] initWithFrame:window.contentView.bounds];
        CAMetalLayer *layer = [CAMetalLayer layer];
        view.layer = layer;
        view.wantsLayer = YES;
        window.contentView = view;
        assert([window makeFirstResponder:view]);

        hm_prepare_frame();
        assert(layer.maximumDrawableCount == 3 && layer.displaySyncEnabled);
        hm_begin_input_frame();
        hm_prepare_frame();
        assert(layer.maximumDrawableCount == 3 && layer.displaySyncEnabled);
        // Several composition events may precede the same draw.
        hm_begin_input_frame();
        hm_begin_input_frame();
        hm_prepare_frame();
        assert(layer.maximumDrawableCount == 2 && !layer.displaySyncEnabled);
        hm_begin_input_frame();
        hm_prepare_frame();
        assert(layer.maximumDrawableCount == 2 && !layer.displaySyncEnabled);
        [NSThread sleepForTimeInterval:0.12];
        hm_begin_input_frame();
        hm_prepare_frame();
        assert(layer.maximumDrawableCount == 3 && layer.displaySyncEnabled);

        layer.maximumDrawableCount = 2;
        hm_begin_input_frame();
        hm_prepare_frame();
        assert(layer.maximumDrawableCount == 2 && !layer.displaySyncEnabled);
        hm_prepare_frame();
        assert(layer.maximumDrawableCount == 2 && layer.displaySyncEnabled);
        puts("PASS macOS input, coalesced edits and display sync restoration");
    }
    return 0;
}
