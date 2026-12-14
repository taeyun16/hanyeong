// Limit installation and testing to this user and the experiment bundle.
#import <AppKit/AppKit.h>
#import <Carbon/Carbon.h>
#include <time.h>
static NSString *const lab=@"dev.hanyeong.inputmethod.Lab";
static NSString *const abc=@"com.apple.keylayout.ABC";
static NSString *const korean=@"com.apple.inputmethod.Korean.2SetKorean";
static NSString *sourceID(TISInputSourceRef s) {
    return s ? (__bridge NSString *)TISGetInputSourceProperty(s,kTISPropertyInputSourceID) : nil;
}
static NSString *current(void) {
    TISInputSourceRef s=TISCopyCurrentKeyboardInputSource();
    NSString *key=[sourceID(s) copy];
    if (s) CFRelease(s);
    return key;
}
static bool prop(TISInputSourceRef s,CFStringRef k) {
    return s && TISGetInputSourceProperty(s,k)==kCFBooleanTrue;
}
static TISInputSourceRef find(NSString *key) {
    NSDictionary *filter=@{(__bridge NSString *)kTISPropertyInputSourceID:key};
    CFArrayRef list=TISCreateInputSourceList((__bridge CFDictionaryRef)filter,true);
    if (!list) return NULL;
    TISInputSourceRef found=NULL;
    if (CFArrayGetCount(list)==1) {
        TISInputSourceRef s=(TISInputSourceRef)CFArrayGetValueAtIndex(list,0);
        NSString *bundle=(__bridge NSString *)TISGetInputSourceProperty(s,kTISPropertyBundleID);
        if ([sourceID(s) isEqual:key] && (![key isEqual:lab] || [bundle isEqual:lab]))
            found=(TISInputSourceRef)CFRetain(s);
    }
    CFRelease(list);
    return found;
}
static void settle(double seconds) {
    CFRunLoopRunInMode(kCFRunLoopDefaultMode,seconds,false);
}
// TIS can acknowledge the write before a fresh source list reflects it.
// Poll only the read side, never repeat the user's enable/disable request.
static bool waitForState(bool (^confirmed)(void), void (*pauseFor)(double)) {
    for (int attempt=0; attempt<30; ++attempt) {
        if (confirmed()) return true;
        pauseFor(0.1);
    }
    return confirmed();
}
static bool enabledIs(bool expected) {
    TISInputSourceRef s=find(lab);
    if (!s) return false;
    bool matches=prop(s,kTISPropertyInputSourceIsEnabled)==expected;
    CFRelease(s);
    return matches;
}
static void noWait(double seconds) { (void)seconds; }
static int testWait(void) {
    __block unsigned reads=0;
    if (!waitForState(^bool{ return ++reads==9; },noWait) || reads!=9) return 1;
    reads=0;
    if (waitForState(^bool{ ++reads; return false; },noWait) || reads!=31) return 1;
    reads=0;
    if (!waitForState(^bool{ ++reads; return true; },noWait) || reads!=1) return 1;
    puts("PASS delayed, missing and immediate state changes");
    return 0;
}
static void status(void) {
    TISInputSourceRef s=find(lab);
    printf("current=%s registered=%d enabled=%d selectable=%d secure=%d running=%lu\n",
        current().UTF8String ?: "unknown",s!=NULL,prop(s,kTISPropertyInputSourceIsEnabled),
        prop(s,kTISPropertyInputSourceIsSelectCapable),IsSecureEventInputEnabled(),
        (unsigned long)[NSRunningApplication runningApplicationsWithBundleIdentifier:lab].count);
    NSURL *icon=s ? (__bridge NSURL *)TISGetInputSourceProperty(s,kTISPropertyIconImageURL) : nil;
    if (icon.isFileURL) {
        NSImage *image=[[NSImage alloc] initWithContentsOfURL:icon];
        printf("menu=%s size=%.1fx%.1fpt\n",icon.lastPathComponent.UTF8String,image.size.width,image.size.height);
    }
    if (s) CFRelease(s);
}
static int command(NSString *action) {
    if ([action isEqual:@"status"]) return 0;
    if ([action isEqual:@"register"]) {
        NSString *path=[NSHomeDirectory() stringByAppendingPathComponent:@"Library/Input Methods/Hanyeong Lab.app"];
        NSBundle *bundle=[NSBundle bundleWithPath:path];
        if (![bundle.bundleIdentifier isEqual:lab]) return 2;
        OSStatus rc=TISRegisterInputSource((__bridge CFURLRef)bundle.bundleURL);
        printf("register=%d\n",(int)rc);
        settle(0.6);
        TISInputSourceRef s=find(lab);
        bool ok=rc==noErr && s;
        if (s) CFRelease(s);
        return ok ? 0 : 3;
    }
    if ([action isEqual:@"enable"] || [action isEqual:@"disable"]) {
        bool enable=[action isEqual:@"enable"];
        if (!enable && [current() isEqual:lab]) return 4;
        TISInputSourceRef s=find(lab);
        if (!s) return 3;
        OSStatus rc=noErr;
        if (prop(s,kTISPropertyInputSourceIsEnabled)!=enable)
            rc=enable ? TISEnableInputSource(s) : TISDisableInputSource(s);
        CFRelease(s);
        printf("%s=%d\n",action.UTF8String,(int)rc);
        bool ok=rc==noErr && waitForState(^bool{ return enabledIs(enable); },settle);
        return ok ? 0 : 4;
    }
    NSString *dest=@{@"select":lab,@"abc":abc,@"korean":korean}[action];
    if (!dest || IsSecureEventInputEnabled()) return 2;
    TISInputSourceRef s=find(dest);
    if (!s) return 3;
    bool available=prop(s,kTISPropertyInputSourceIsEnabled) && prop(s,kTISPropertyInputSourceIsSelectCapable);
    if (!available) { CFRelease(s); return 4; }
    OSStatus rc=TISSelectInputSource(s);
    CFRelease(s);
    printf("select=%d\n",(int)rc);
    settle(1.0);
    return rc==noErr && [current() isEqual:dest] ? 0 : 5;
}
int main(int argc,const char **argv) {
    @autoreleasepool {
        if (argc!=2) return 2;
        if (!strcmp(argv[1],"--test")) return testWait();
        int rc=command([NSString stringWithUTF8String:argv[1]]);
        status();
        return rc;
    }
}
