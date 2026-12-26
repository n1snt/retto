#import "bridge.h"
#import <Carbon/Carbon.h>
#import <ServiceManagement/ServiceManagement.h>
#include <fcntl.h>

static NSMutableDictionary<NSData *, NSValue *> *registered;
static NSArray<NSData *> *order;
static uint32_t serial;
static NSMutableDictionary<NSNumber *, NSData *> *hotIDs;
static NSStatusItem *icon;
static dispatch_source_t source;
static dispatch_source_t fileSource;
static uint64_t revision;
static NSString *configPath;
static BOOL paused;
static BOOL watching;

static OSStatus pressed(EventHandlerCallRef next, EventRef event, void *data) {
    (void)next;
    (void)data;
    EventHotKeyID key;
    if (GetEventParameter(event, kEventParamDirectObject, typeEventHotKeyID,
                          NULL, sizeof(key), NULL, &key) || key.signature != 'Rtto')
        return eventNotHandledErr;
    NSData *item = hotIDs[@(key.id)];
    if (!item) return eventNotHandledErr;
    NSUInteger i = [order indexOfObject:item];
    if (i != NSNotFound) retto_key(i);
    return noErr;
}

static void removeKeysExcept(NSArray *keep) {
    for (NSNumber *identifier in hotIDs.allKeys) {
        NSData *key = hotIDs[identifier];
        if ([keep containsObject:key]) continue;
        OSStatus err = UnregisterEventHotKey(registered[key].pointerValue);
        if (err) NSLog(@"Retto: could not unregister hotkey (%d)", err);
        [registered removeObjectForKey:key];
        [hotIDs removeObjectForKey:identifier];
    }
}

// Keep existing grabs until every new key has been acquired.
size_t hotkeys(const Shortcut *items, size_t count) {
    NSMutableArray *wanted = [NSMutableArray array];
    for (size_t i = 0; i < count; ++i) {
        NSData *key = [NSData dataWithBytes:&items[i] length:sizeof(Shortcut)];
        [wanted addObject:key];
        if (registered[key]) continue;
        EventHotKeyRef ref;
        EventHotKeyID identifier = {'Rtto', ++serial};
        if (RegisterEventHotKey(items[i].key, items[i].mods, identifier,
                                GetApplicationEventTarget(), 0, &ref)) {
            removeKeysExcept(order);
            return i + 1;
        }
        registered[key] = [NSValue valueWithPointer:ref];
        hotIDs[@(serial)] = key;
    }
    removeKeysExcept(wanted);
    order = wanted;
    return 0;
}

void onMain(void *request) {
    dispatch_sync(dispatch_get_main_queue(), ^{ retto_request(request); });
}

void stopHost(void) {
    dispatch_async(dispatch_get_main_queue(), ^{ [NSApp terminate:nil]; });
}

bool dirWritable(const char *path) {
    return access(path, W_OK | X_OK) == 0;
}

bool cliAlert(const char *title, const char *message, bool confirm) {
    NSAlert *alert = [NSAlert new];
    alert.messageText = [NSString stringWithUTF8String:title];
    alert.informativeText = [NSString stringWithUTF8String:message];
    [alert addButtonWithTitle:confirm ? @"Install" : @"OK"];
    if (confirm) [alert addButtonWithTitle:@"Not Now"].keyEquivalent = @"\e";
    [NSApp activate];
    return [alert runModal] == NSAlertFirstButtonReturn;
}

@interface RettoDelegate : NSObject <NSApplicationDelegate>
@end
@implementation RettoDelegate
- (void)applicationDidChangeScreenParameters:(NSNotification *)notification {
    (void)notification;
    refreshClockDisplay();
}
- (void)activate:(NSNotification *)notification {
    (void)notification;
    retto_activate(NSWorkspace.sharedWorkspace.frontmostApplication.bundleIdentifier.UTF8String);
}
- (void)applicationDidFinishLaunching:(NSNotification *)notification {
    retto_cli(true);
    [NSWorkspace.sharedWorkspace.notificationCenter addObserver:self selector:@selector(activate:)
        name:NSWorkspaceDidActivateApplicationNotification object:nil];
    [self activate:notification];
}
- (void)select:(NSMenuItem *)sender {
    switch (sender.tag) {
    case 0:
        retto_event(4);
        if (![NSWorkspace.sharedWorkspace openURL:[NSURL fileURLWithPath:configPath]])
            NSLog(@"Retto: no TOML editor");
        break;
    case 1: retto_event(1); break;
    case 2: retto_event(2); break;
    case 3: retto_event(3); break;
    case 4: retto_cli(false); break;
    case 5: [NSApp orderFrontStandardAboutPanel:nil]; break;
    case 6: stopHost(); break;
    }
}
@end

void updateMenu(bool show, bool pause, bool reload) {
    paused = pause;
    watching = reload;
    if (!show) {
        if (icon) [NSStatusBar.systemStatusBar removeStatusItem:icon];
        icon = nil;
        return;
    }
    if (!icon) icon = [NSStatusBar.systemStatusBar statusItemWithLength:NSVariableStatusItemLength];
    icon.button.title = paused ? @"Retto ‖" : @"Retto";
    NSMenu *menu = [NSMenu new];
    NSArray *labels = @[@"Open Configuration", @"Reload Configuration",
        paused ? @"Resume Shortcuts" : @"Pause Shortcuts",
        @"Launch at Login", @"Install or Repair CLI…", @"About Retto", @"Quit Retto"];
    for (NSUInteger i = 0; i < labels.count; ++i) {
        NSMenuItem *item = [menu addItemWithTitle:labels[i] action:@selector(select:) keyEquivalent:@""];
        item.tag = i;
        item.target = NSApp.delegate;
        if (i == 3 && SMAppService.mainAppService.status == SMAppServiceStatusEnabled)
            item.state = NSControlStateValueOn;
    }
    icon.menu = menu;
}

bool loginItem(bool enable) {
    SMAppService *service = SMAppService.mainAppService;
    if (enable && service.status == SMAppServiceStatusEnabled) return true;
    if (!enable && service.status != SMAppServiceStatusEnabled &&
        service.status != SMAppServiceStatusRequiresApproval) return true;
    NSError *error = nil;
    BOOL ok = enable ? [service registerAndReturnError:&error] : [service unregisterAndReturnError:&error];
    if (!ok) NSLog(@"Retto login item: %@", error);
    return ok && (!enable || service.status == SMAppServiceStatusEnabled);
}

static void watchFile(void);

static void changed(void) {
    uint64_t ticket = ++revision;
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 80 * NSEC_PER_MSEC),
                   dispatch_get_main_queue(), ^{
        if (ticket != revision) return;
        watchFile();
        if (watching) retto_event(0);
    });
}

static void watchFile(void) {
    if (fileSource) dispatch_source_cancel(fileSource);
    fileSource = nil;
    int fd = open(configPath.fileSystemRepresentation, O_EVTONLY);
    if (fd < 0) return; // The parent watcher covers creation and atomic saves.
    fileSource = dispatch_source_create(DISPATCH_SOURCE_TYPE_VNODE, fd,
        DISPATCH_VNODE_WRITE | DISPATCH_VNODE_RENAME | DISPATCH_VNODE_DELETE,
        dispatch_get_main_queue());
    dispatch_source_set_cancel_handler(fileSource, ^{ close(fd); });
    dispatch_source_set_event_handler(fileSource, ^{ changed(); });
    dispatch_resume(fileSource);
}

static bool watchDirectory(void) {
    int fd = open(configPath.stringByDeletingLastPathComponent.fileSystemRepresentation, O_EVTONLY);
    if (fd < 0) return false;
    source = dispatch_source_create(DISPATCH_SOURCE_TYPE_VNODE, fd,
            DISPATCH_VNODE_WRITE | DISPATCH_VNODE_RENAME | DISPATCH_VNODE_DELETE,
            dispatch_get_main_queue());
    dispatch_source_set_cancel_handler(source, ^{ close(fd); });
    dispatch_source_set_event_handler(source, ^{ changed(); });
    watchFile();
    dispatch_resume(source);
    return true;
}

int runHost(const char *path) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory];
        __attribute__((objc_precise_lifetime)) RettoDelegate *delegate = [RettoDelegate new];
        NSApp.delegate = delegate;
        configPath = [NSString stringWithUTF8String:path];
        registered = [NSMutableDictionary dictionary];
        hotIDs = [NSMutableDictionary dictionary];
        EventTypeSpec event = {kEventClassKeyboard, kEventHotKeyPressed};
        if (InstallApplicationEventHandler(pressed, 1, &event, NULL, NULL)) return 1;
        if (!watchDirectory()) return 2;
        [NSApp run];
        NSApp.delegate = nil;
        (void)delegate;
        return 0;
    }
}
