#import <AppKit/AppKit.h>
#import <QuartzCore/QuartzCore.h>

// The editor has a single AppKit window. Both callbacks run on its main thread.
static __weak CAMetalLayer *inputLayer;
static BOOL burstPending;
static BOOL previousSync;
static NSUInteger previousBufferCount;
static CFTimeInterval lastEdit;

void hm_begin_input_frame(void) {
    NSWindow *window = NSApp.keyWindow;
    NSResponder *responder = window.firstResponder;
    if (![responder isKindOfClass:[NSView class]] || window.inLiveResize) return;
    CALayer *layer = ((NSView *)responder).layer;
    if (![layer isKindOfClass:[CAMetalLayer class]]) return;
    // An asynchronous layer has longer tail latency when the display is idle.
    // Use it only for bursts (15 edits/s or faster), including key repeats.
    CFTimeInterval now = CACurrentMediaTime();
    burstPending = now - lastEdit <= 1.0 / 15.0;
    lastEdit = now;
    if (!burstPending) {
        // Keep AppKit's transaction-backed presentation for isolated edits.
        // Flushing synchronously would re-enter the borrowed editor.
        if (layer.needsDisplay) return;
        [layer setNeedsDisplay];
        CFRunLoopPerformBlock(CFRunLoopGetMain(), kCFRunLoopCommonModes, ^{
            if (layer.needsDisplay) [CATransaction flush];
        });
        return;
    }
    // GPUI already schedules the draw. Avoid a second display request.
    if (!inputLayer) {
        CAMetalLayer *metal = (CAMetalLayer *)layer;
        previousSync = metal.displaySyncEnabled;
        previousBufferCount = metal.maximumDrawableCount;
        metal.maximumDrawableCount = 2;
        metal.displaySyncEnabled = NO;
        inputLayer = metal;
    }
}

// Restore before drawing a paused edit, scroll or resize.
void hm_prepare_frame(void) {
    CAMetalLayer *layer = inputLayer;
    if (!layer) return;
    if (!burstPending || NSApp.keyWindow.inLiveResize) {
        layer.displaySyncEnabled = previousSync;
        layer.maximumDrawableCount = previousBufferCount;
        inputLayer = nil;
    }
    burstPending = NO;
}
