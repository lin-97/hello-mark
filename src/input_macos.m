#import <AppKit/AppKit.h>
#import <QuartzCore/QuartzCore.h>

// Ask GPUI's layer to draw the new glyphs as soon as this input event
// finishes. A synchronous display here would re-enter the borrowed editor.
void hm_request_input_frame(void) {
    NSResponder *responder = NSApp.keyWindow.firstResponder;
    if (![responder isKindOfClass:[NSView class]]) return;
    CALayer *layer = ((NSView *)responder).layer;
    if (![layer isKindOfClass:[CAMetalLayer class]] || layer.needsDisplay) return;
    [layer setNeedsDisplay];
    CFRunLoopPerformBlock(CFRunLoopGetMain(), kCFRunLoopCommonModes, ^{
        if (layer.needsDisplay) [CATransaction flush];
    });
}
