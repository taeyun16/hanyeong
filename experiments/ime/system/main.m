// Standalone InputMethodKit service. Never installs a tap or changes system hotkeys.
#import "../Controller.h"

int main(void) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        NSBundle *bundle=NSBundle.mainBundle;
        NSString *name=[bundle objectForInfoDictionaryKey:@"InputMethodConnectionName"];
        if (!name || !bundle.bundleIdentifier) return 2;
        __attribute__((objc_precise_lifetime)) IMKServer *server =
            [[IMKServer alloc] initWithName:name bundleIdentifier:bundle.bundleIdentifier];
        if (!server) return 3;
        HYStartModeReporter();
        [NSApp run];
    }
    return 0;
}
