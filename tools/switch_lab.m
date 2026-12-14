// Standalone, opt-in macOS experiment. Never changes mappings or shortcuts.
// Only our tagged F19 trigger is consumed. R and K are sent to this PID only.
#import <AppKit/AppKit.h>
#import <Carbon/Carbon.h>
#import <ApplicationServices/ApplicationServices.h>
#include <stdatomic.h>
#include <unistd.h>
#include <time.h>

enum { ABC, Korean, Unknown };
static const uint64_t ms = 1000000;
static uint64_t now(void) { return clock_gettime_nsec_np(CLOCK_UPTIME_RAW); }
static int language(TISInputSourceRef source) {
    if (!source) return Unknown;
    CFStringRef key = TISGetInputSourceProperty(source, kTISPropertyInputSourceID);
    if (key && CFEqual(key, CFSTR("com.apple.keylayout.ABC"))) return ABC;
    if (key && CFEqual(key, CFSTR("com.apple.inputmethod.Korean.2SetKorean"))) return Korean;
    return Unknown;
}
static int current(void) {
    TISInputSourceRef source = TISCopyCurrentKeyboardInputSource();
    int result = language(source);
    if (source) CFRelease(source);
    return result;
}
static bool sourcesOK(void) {
    CFArrayRef a = TISCreateInputSourceList(NULL, false);
    if (!a) return false;
    int count = 0, found = 0;
    for (CFIndex i = 0; i < CFArrayGetCount(a); i++) {
        TISInputSourceRef s = (TISInputSourceRef)CFArrayGetValueAtIndex(a,i);
        if (TISGetInputSourceProperty(s,kTISPropertyInputSourceIsSelectCapable) != kCFBooleanTrue) continue;
        CFTypeRef cat = TISGetInputSourceProperty(s,kTISPropertyInputSourceCategory);
        if (cat && CFEqual(cat,kTISCategoryKeyboardInputSource)) {
            count++;
            found |= 1 << language(s);
        }
    }
    CFRelease(a);
    return count == 2 && found == 3;
}
static bool shortcutOK(void) {
    NSDictionary *map = CFBridgingRelease(CFPreferencesCopyAppValue(CFSTR("AppleSymbolicHotKeys"),CFSTR("com.apple.symbolichotkeys")));
    NSDictionary *entry = map[@"60"];
    return [entry[@"enabled"] boolValue] && [entry[@"value"][@"parameters"] isEqual:@[@65535,@80,@0]];
}
static bool paused(void) {
    CGEventTapInformation taps[128];
    uint32_t n = 0;
    if (CGGetEventTapList(128,taps,&n) || n >= 128) return false;
    for (NSRunningApplication *app in NSWorkspace.sharedWorkspace.runningApplications) {
        if (![app.bundleIdentifier isEqual:@"dev.hanyeong"]) continue;
        for (unsigned i=0; i<n; i++)
            if (taps[i].tappingProcess == app.processIdentifier && taps[i].enabled &&
                (taps[i].eventsOfInterest & CGEventMaskBit(kCGEventKeyDown))) return false;
    }
    return true;
}

static int64_t tag;
static _Atomic uint64_t arrival, sent, start, letter;
static _Atomic int reentry;
static _Atomic bool armed, proxyMode, failed, sentBoth;
static CGEventSourceRef pulse;
static CFMachPortRef port;
static CGEventRef makeKey(CGEventSourceRef source, CGKeyCode code, bool down, int64_t marker) {
    CGEventRef e = CGEventCreateKeyboardEvent(source,code,down);
    if (e) {
        if (code==kVK_ANSI_R || code==kVK_ANSI_K) {
            UniChar ch=code==kVK_ANSI_R ? 'r' : 'k';
            CGEventKeyboardSetUnicodeString(e,1,&ch);
        }
        CGEventSetFlags(e, code == kVK_F19 ? kCGEventFlagMaskSecondaryFn : 0);
        CGEventSetIntegerValueField(e,kCGEventSourceUserData,marker);
    }
    return e;
}
static CGEventRef tap(CGEventTapProxy proxy, CGEventType kind, CGEventRef event, void *context) {
    (void)context;
    if (kind != kCGEventKeyDown && kind != kCGEventKeyUp) { failed=true; return event; }
    int64_t marker = CGEventGetIntegerValueField(event,kCGEventSourceUserData);
    if (marker == tag+1) { reentry++; return event; }
    if (marker != tag || CGEventGetIntegerValueField(event,kCGKeyboardEventKeycode) != kVK_F19)
        return event;
    if (kind == kCGEventKeyUp || !atomic_exchange(&armed,false)) return NULL;
    arrival = now();
    CGEventRef down = makeKey(pulse,kVK_F19,true,tag+1);
    CGEventRef up = makeKey(pulse,kVK_F19,false,tag+1);
    if (!down || !up) failed=true;
    else {
        if (proxyMode) {
            CGEventTapPostEvent(proxy,down);
            CGEventTapPostEvent(proxy,up);
        } else {
            CGEventPost(kCGHIDEventTap,down);
            CGEventPost(kCGHIDEventTap,up);
        }
        sent=now();
    }
    if (down) CFRelease(down);
    if (up) CFRelease(up);
    return NULL;
}
static bool installTap(void) {
    pulse = CGEventSourceCreate(kCGEventSourceStateHIDSystemState);
    if (!pulse) return false;
    CGEventSourceSetUserData(pulse,tag+1);
    port = CGEventTapCreate(kCGSessionEventTap,kCGHeadInsertEventTap,kCGEventTapOptionDefault,
            CGEventMaskBit(kCGEventKeyDown)|CGEventMaskBit(kCGEventKeyUp),tap,NULL);
    if (!port) return false;
    CFRunLoopSourceRef src=CFMachPortCreateRunLoopSource(NULL,port,0);
    if (!src) return false;
    dispatch_semaphore_t ready=dispatch_semaphore_create(0);
    [NSThread detachNewThreadWithBlock:^{
        @autoreleasepool {
            NSThread.currentThread.qualityOfService=NSQualityOfServiceUserInteractive;
            CFRunLoopAddSource(CFRunLoopGetCurrent(),src,kCFRunLoopCommonModes);
            CFRelease(src);
            CGEventTapEnable(port,true);
            dispatch_semaphore_signal(ready);
            CFRunLoopRun();
        }
    }];
    dispatch_semaphore_wait(ready,DISPATCH_TIME_FOREVER);
    return CGEventTapIsEnabled(port);
}

// No global text observer. Only the fixed test input's result is classified.
static uint64_t first, complete;
static int expected;
static bool correctFirst;
@interface LabText : NSTextView
@end
@implementation LabText
- (void)sample {
    NSString *value=self.string;
    if (!value.length) return;
    if (!first) {
        first=now();
        correctFirst = expected==ABC ? [value isEqual:@"r"] :
            ([value isEqual:@"ㄱ"] || [value isEqual:@"ᄀ"]);
    }
    if (!complete && [value isEqual:expected==ABC ? @"rk" : @"가"]) complete=now();
}
- (void)setMarkedText:(id)text selectedRange:(NSRange)range replacementRange:(NSRange)replacement {
    [super setMarkedText:text selectedRange:range replacementRange:replacement];
    [self sample];
}
- (void)insertText:(id)text replacementRange:(NSRange)range {
    [super insertText:text replacementRange:range];
    [self sample];
}
@end

static NSWindow *window;
static LabText *field;
static bool focused(void) {
    return NSApp.active && window.keyWindow && window.firstResponder==field;
}
static void pump(void) {
    @autoreleasepool {
        NSEvent *e=[NSApp nextEventMatchingMask:NSEventMaskAny untilDate:[NSDate dateWithTimeIntervalSinceNow:0.001]
                                        inMode:NSDefaultRunLoopMode dequeue:YES];
        if(e) {
            [NSApp sendEvent:e];
            if (letter) [field sample];
        }
        [NSApp updateWindows];
    }
}
static void settle(int duration) {
    uint64_t end=now()+duration*ms;
    while (now()<end) pump();
}
static bool sendLetter(CGKeyCode key) {
    CGEventRef down=makeKey(NULL,key,true,tag+2), up=makeKey(NULL,key,false,tag+2);
    bool ok=down && up;
    if (ok) {
        if (key==kVK_ANSI_R) letter=now();
        CGEventPostToPid(getpid(),down);
        CGEventPostToPid(getpid(),up);
    }
    if (down) CFRelease(down);
    if (up) CFRelease(up);
    return ok;
}
static double delta(uint64_t t,uint64_t base) {
    return t && base && t>=base ? (double)(t-base)/ms : -1.;
}
// A and B differ only in the two post calls above. C verifies the text path
// without switching. No automatic retry when a shortcut appears to fail.
static bool trial(char path, int delay, int from) {
    [field unmarkText];
    field.string=@"";
    settle(35);
    if (!focused() || failed || IsSecureEventInputEnabled() || !paused() ||
        !shortcutOK() || current()!=from || !CGEventTapIsEnabled(port)) {
        puts("ABORT precondition changed");
        return false;
    }
    expected = path=='C' ? from : 1-from;
    first=complete=0; correctFirst=false;
    letter=arrival=sent=0; reentry=0;
    proxyMode=path=='B';
    if (path!='C') {
        CGEventRef down=makeKey(NULL,kVK_F19,true,tag), up=makeKey(NULL,kVK_F19,false,tag);
        if (!down || !up) {
            if (down) CFRelease(down);
            if (up) CFRelease(up);
            return false;
        }
        armed=true;
        start=now();
        CGEventPost(kCGHIDEventTap,down);
        CGEventPost(kCGHIDEventTap,up);
        CFRelease(down);
        CFRelease(up);
    } else start=now();
    uint64_t selected=0, maxPoll=0, last=0;
    bool reverted=false;
    sentBoth=delay<0;
    if (delay>=0) {
        uint64_t due=start+delay*ms;
        dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INTERACTIVE,0), ^{
            uint64_t t=now();
            if (due>t) usleep((useconds_t)((due-t)/1000));
            if (!sendLetter(kVK_ANSI_R)) failed=true;
            usleep(30000);
            if (!sendLetter(kVK_ANSI_K)) failed=true;
            sentBoth=true;
        });
    }
    while (now()<start+550*ms) {
        if (!focused() || failed) return false;
        int lang=current();
        uint64_t t=now();
        if (last && t-last>maxPoll) maxPoll=t-last;
        last=t;
        if (lang==expected && !selected) selected=t;
        if (lang!=expected && selected) reverted=true;
        pump();
    }
    armed=false;
    int end=current();
    bool final=[field.string isEqual:expected==ABC ? @"rk" : @"가"];
    bool switched=sentBoth && end==expected && selected && !reverted && (path=='C' || (arrival && sent));
    printf("ROW,%c,%d,%d,%.3f,%.3f,%.3f,%d,%.3f,%.3f,%.3f,%d,%d,%d,%d,%.3f,%llu\n",
        path,from,delay,delta(letter,start),delta(arrival,start),delta(sent,arrival),
        (int)reentry,delta(selected,start),delta(first,letter),delta(complete,letter),
        switched,correctFirst,final,reverted,(double)maxPoll/ms,(unsigned long long)start);
    return switched && !failed && (path!='C' || (correctFirst && final));
}
static bool restore(TISInputSourceRef original) {
    if (current()==language(original)) return true;
    if (!focused() || IsSecureEventInputEnabled()) return false;
    if (TISSelectInputSource(original)!=noErr) return false;
    settle(500);
    return current()==language(original);
}
static int run(NSString *mode) {
    window=[[NSWindow alloc] initWithContentRect:NSMakeRect(0,0,470,104)
        styleMask:NSWindowStyleMaskTitled backing:NSBackingStoreBuffered defer:NO];
    window.title=@"한영 전환 실험 · 이 창을 유지하세요";
    window.restorable=NO;
    field=[[LabText alloc] initWithFrame:window.contentView.bounds];
    field.font=[NSFont systemFontOfSize:30];
    field.richText=NO;
    field.automaticSpellingCorrectionEnabled=NO;
    [window.contentView addSubview:field];
    [window center];
    [window makeKeyAndOrderFront:nil];
    [window makeFirstResponder:field];
    [NSApp activate];
    settle(700);
    for (int i=0; i<20 && !focused(); i++) settle(50);
    TISInputSourceRef original=TISCopyCurrentKeyboardInputSource();
    int origin=language(original);
    if (!focused() || origin==Unknown || !sourcesOK() || !shortcutOK() || !paused() ||
        IsSecureEventInputEnabled() || !installTap()) {
        printf("ABORT focus=%d original=%d F19=%d paused=%d secure=%d tap=%d\n",
            focused(),origin,shortcutOK(),paused(),IsSecureEventInputEnabled(),port!=NULL);
        if (original) CFRelease(original);
        return 2;
    }
    printf("origin=%d (0=ABC 1=Korean)\n",origin);
    puts("columns,path,from,gap,actual,arrival,post,reentry,selected,first,complete,switchOK,firstOK,finalOK,reverted,maxPoll,syntheticStart");
    bool ok=true;
    if ([mode isEqual:@"--smoke"]) {
        for (const char *p="AB"; *p; p++) {
            bool firstSwitch=trial(*p,-1,origin);
            bool control=firstSwitch && trial('C',0,1-origin);
            bool pair=firstSwitch && trial(*p,-1,1-origin);
            if (!control) ok=false;
            if (!pair) {
                ok=false;
                if (failed || !focused() || !restore(original)) break;
            }
        }
    } else if ([mode isEqual:@"--control"]) {
        ok=trial('C',0,origin);
    } else {
        const int gaps[]={0,2,5,10,20,40};
        const char *schedule = [mode isEqual:@"--baseline"] ? "AA" :
                               [mode isEqual:@"--candidate"] ? "BB" : "ABBA";
        for (int block=0;schedule[block] && ok;block++)
            for (int i=0;i<6 && ok;i++) {
                int gap=gaps[block%2 ? 5-i : i];
                char path=schedule[block];
                ok=trial(path,gap,origin) && trial(path,gap,1-origin);
            }
    }
    CGEventTapEnable(port,false);
    CFMachPortInvalidate(port);
    settle(180);
    bool same=restore(original);
    CFRelease(original);
    printf("DONE completed=%d restored=%d\n",ok,same);
    return ok && same ? 0 : 1;
}
int main(int argc,const char *argv[]) {
    @autoreleasepool {
        setbuf(stdout,NULL);
        NSString *mode = argc==2 ? [NSString stringWithUTF8String:argv[1]] : @"--check";
        tag=((int64_t)arc4random()<<30) | 0x1555;
        BOOL ask=[mode isEqual:@"--request"];
        NSDictionary *options=@{(__bridge NSString *)kAXTrustedCheckOptionPrompt:@(ask)};
        bool trusted=AXIsProcessTrustedWithOptions((__bridge CFDictionaryRef)options);
        bool post=CGPreflightPostEventAccess();
        [NSApplication sharedApplication];
        printf("AX=%d post=%d sources=%d F19=%d paused=%d secure=%d\n",
               trusted,post,sourcesOK(),shortcutOK(),paused(),IsSecureEventInputEnabled());
        if (ask || [mode isEqual:@"--check"]) return 0;
        if (!trusted || !post || !sourcesOK() || !shortcutOK() || !paused() ||
            IsSecureEventInputEnabled() || !([mode isEqual:@"--smoke"] ||
            [mode isEqual:@"--compare"] || [mode isEqual:@"--control"] ||
            [mode isEqual:@"--baseline"] || [mode isEqual:@"--candidate"])) return 2;
        [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
        [NSApp finishLaunching];
        return run(mode);
    }
}
