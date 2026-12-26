#import "bridge.h"
#import <ApplicationServices/ApplicationServices.h>

bool trusted(bool ask) {
    NSDictionary *opts = @{(__bridge NSString *)kAXTrustedCheckOptionPrompt: @(ask)};
    return AXIsProcessTrustedWithOptions((__bridge CFDictionaryRef)opts);
}

static id attribute(AXUIElementRef el, CFStringRef key) {
    CFTypeRef value = NULL;
    if (AXUIElementCopyAttributeValue(el, key, &value) != kAXErrorSuccess) return nil;
    return CFBridgingRelease(value);
}

AXUIElementRef focused(void) {
    pid_t pid = NSWorkspace.sharedWorkspace.frontmostApplication.processIdentifier;
    if (pid <= 0) return NULL;
    AXUIElementRef app = AXUIElementCreateApplication(pid);
    AXUIElementSetMessagingTimeout(app, 0.3);
    id value = attribute(app, kAXFocusedWindowAttribute);
    CFRelease(app);
    if (!value || CFGetTypeID((__bridge CFTypeRef)value) != AXUIElementGetTypeID()) return NULL;
    AXUIElementRef win = (__bridge AXUIElementRef)value;
    AXUIElementSetMessagingTimeout(win, 0.3);
    Boolean movable = false, sizable = false;
    if (![attribute(win, kAXSubroleAttribute) isEqual:@"AXStandardWindow"] ||
        [attribute(win, CFSTR("AXFullScreen")) boolValue] ||
        AXUIElementIsAttributeSettable(win, kAXPositionAttribute, &movable) ||
        AXUIElementIsAttributeSettable(win, kAXSizeAttribute, &sizable) ||
        !movable || !sizable) return NULL;
    CFRetain(win);
    return win;
}

static bool readValue(AXUIElementRef win, CFStringRef key, AXValueType type, void *out) {
    id value = attribute(win, key);
    AXValueRef v = (__bridge AXValueRef)value;
    return v && CFGetTypeID(v) == AXValueGetTypeID() && AXValueGetValue(v, type, out);
}

bool readSize(AXUIElementRef win, Frame *frame) {
    CGSize size;
    if (!readValue(win, kAXSizeAttribute, kAXValueCGSizeType, &size)) return false;
    frame->w = size.width;
    frame->h = size.height;
    return isfinite(size.width) && isfinite(size.height) && size.width > 0 && size.height > 0;
}

bool readFrame(AXUIElementRef win, Frame *frame) {
    CGPoint pos;
    if (!readValue(win, kAXPositionAttribute, kAXValueCGPointType, &pos)) return false;
    frame->x = pos.x;
    frame->y = pos.y;
    return isfinite(pos.x) && isfinite(pos.y) && readSize(win, frame);
}

static AXError setValue(AXUIElementRef win, CFStringRef key, AXValueType type, const void *data) {
    AXValueRef value = AXValueCreate(type, data);
    if (!value) return kAXErrorIllegalArgument;
    AXError result = AXUIElementSetAttributeValue(win, key, value);
    CFRelease(value);
    return result;
}

int32_t applyFrame(AXUIElementRef win, Frame frame, bool resize, bool reposition, bool final) {
    CGSize size = CGSizeMake(round(frame.w), round(frame.h));
    CGPoint pos = CGPointMake(round(frame.x), round(frame.y));
    // Reapply size on the destination screen after crossing monitors.
    AXError result = kAXErrorSuccess;
    if (resize) result = setValue(win, kAXSizeAttribute, kAXValueCGSizeType, &size);
    if (reposition) {
        AXError move = setValue(win, kAXPositionAttribute, kAXValueCGPointType, &pos);
        if (move) return move;
    }
    return final ? setValue(win, kAXSizeAttribute, kAXValueCGSizeType, &size) : result;
}

void raiseWindow(AXUIElementRef win) {
    AXError err = AXUIElementPerformAction(win, kAXRaiseAction);
    if (err) NSLog(@"Retto: AXRaise failed (%d)", err);
}

const char *screenInfo(size_t index, Frame *area, uint32_t *number) {
    NSArray<NSScreen *> *screens = NSScreen.screens;
    if (index >= screens.count) return NULL;
    NSScreen *s = screens[index];
    NSRect r = s.visibleFrame;
    *area = (Frame){NSMinX(r), NSHeight(screens.firstObject.frame)-NSMaxY(r),
                    NSWidth(r), NSHeight(r)};
    *number = [s.deviceDescription[@"NSScreenNumber"] unsignedIntValue];
    return s.localizedName.UTF8String;
}

bool reduced(void) {
    return NSWorkspace.sharedWorkspace.accessibilityDisplayShouldReduceMotion;
}
