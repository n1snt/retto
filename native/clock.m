#import "bridge.h"
#import <QuartzCore/CADisplayLink.h>

// All in-flight motions share the most recently targeted screen's refresh clock.
@interface RettoClock : NSObject
@end

static CADisplayLink *linkInUse;
static uint32_t displayID;

bool startClock(uint32_t requested) {
    if (linkInUse && requested == displayID) return true;
    [linkInUse invalidate];
    linkInUse = nil;
    NSScreen *screen = NSScreen.screens.firstObject;
    for (NSScreen *candidate in NSScreen.screens) {
        if ([candidate.deviceDescription[@"NSScreenNumber"] unsignedIntValue] == requested) {
            screen = candidate;
            break;
        }
    }
    if (!screen) return false;
    displayID = [screen.deviceDescription[@"NSScreenNumber"] unsignedIntValue];
    linkInUse = [screen displayLinkWithTarget:RettoClock.class selector:@selector(refresh:)];
    NSInteger rate = screen.maximumFramesPerSecond;
    if (rate > 0) {
        linkInUse.preferredFrameRateRange = CAFrameRateRangeMake(MIN(60, rate), rate, rate);
    }
    [linkInUse addToRunLoop:NSRunLoop.mainRunLoop forMode:NSRunLoopCommonModes];
    return linkInUse != nil;
}

@implementation RettoClock
+ (void)refresh:(CADisplayLink *)sender {
    if (sender == linkInUse && !retto_tick()) {
        [sender invalidate];
        linkInUse = nil;
    }
}
@end

void refreshClockDisplay(void) {
    if (!linkInUse) return;
    uint32_t previous = displayID;
    [linkInUse invalidate];
    linkInUse = nil;
    startClock(previous);
}
