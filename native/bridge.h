#import <AppKit/AppKit.h>
#include <stdint.h>

typedef struct { double x, y, w, h; } Frame;
typedef struct { uint32_t key, mods; } Shortcut;

extern void retto_key(size_t index);
extern void retto_cli(bool firstLaunch);
extern void retto_activate(const char *bundle);
extern bool retto_tick(void);
void refreshClockDisplay(void);
extern void retto_event(int event);
extern void retto_request(void *request);
