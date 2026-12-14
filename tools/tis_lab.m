// macOS TIS experiment. No event tap, global keystrokes, permissions or preference writes.
#import <AppKit/AppKit.h>
#import <Carbon/Carbon.h>
#include <poll.h>
#include <signal.h>
#include <time.h>
#include <unistd.h>

enum { ABC, Korean, Other };
static const uint64_t ms=1000000;
static TISInputSourceRef sources[2];
static uint64_t now(void) { return clock_gettime_nsec_np(CLOCK_UPTIME_RAW); }
static int lang(NSString *key) {
    if ([key isEqual:@"com.apple.keylayout.ABC"]) return ABC;
    if ([key isEqual:@"com.apple.inputmethod.Korean.2SetKorean"]) return Korean;
    return Other;
}
static int sourceID(TISInputSourceRef s) {
    return s ? lang((__bridge NSString *)TISGetInputSourceProperty(s,kTISPropertyInputSourceID)) : Other;
}
static int current(void) {
    TISInputSourceRef s=TISCopyCurrentKeyboardInputSource();
    int result=sourceID(s);
    if (s) CFRelease(s);
    return result;
}
static bool loadSources(void) {
    CFArrayRef list=TISCreateInputSourceList(NULL,false);
    if (!list) return false;
    int count=0;
    for (CFIndex i=0;i<CFArrayGetCount(list);++i) {
        TISInputSourceRef s=(TISInputSourceRef)CFArrayGetValueAtIndex(list,i);
        CFTypeRef cat=TISGetInputSourceProperty(s,kTISPropertyInputSourceCategory);
        if (!cat || !CFEqual(cat,kTISCategoryKeyboardInputSource) ||
            TISGetInputSourceProperty(s,kTISPropertyInputSourceIsSelectCapable)!=kCFBooleanTrue) continue;
        count++;
        int id=sourceID(s);
        if (id!=Other && !sources[id]) sources[id]=(TISInputSourceRef)CFRetain(s);
    }
    CFRelease(list);
    return count==2 && sources[0] && sources[1];
}
typedef struct { uint64_t begin, returned; int status, immediate; } Reply;
typedef struct { uint64_t start; int from; } Request;
static Reply selectSource(int from) {
    Reply r={0};
    r.begin=now();
    r.status=TISSelectInputSource(sources[1-from]);
    r.returned=now();
    r.immediate=current();
    return r;
}
static bool ready(int fd,int timeout) {
    struct pollfd p={.fd=fd,.events=POLLIN};
    return poll(&p,1,timeout)==1 && (p.revents & POLLIN);
}
// Separate process, TIS on its main thread. Only accept a fresh request for our foreground parent.
static int driver(void) {
    pid_t parent=getppid();
    if (!loadSources() || current()==Other) return 2;
    if (write(1,"+",1)!=1) return 2;
    for (int i=0;i<48 && getppid()==parent;++i) {
        @autoreleasepool {
            // DFFD leaves the driver idle for 24 foreground trials (~14 s).
            uint64_t deadline=now()+30000*ms;
            while (!ready(0,0)) {
                if (now()>deadline || getppid()!=parent) return 0;
                CFRunLoopRunInMode(kCFRunLoopDefaultMode,0.0005,false);
            }
            Request q;
            if (read(0,&q,sizeof q)!=sizeof q) return 0;
            if (q.from<ABC || q.from>Korean || current()!=q.from ||
                NSWorkspace.sharedWorkspace.frontmostApplication.processIdentifier!=parent ||
                IsSecureEventInputEnabled() || now()-q.start>100*ms) return 3;
            Reply r=selectSource(q.from);
            if (write(1,&r,sizeof r)!=sizeof r) return 4;
        }
    }
    return 0;
}
static NSWindow *win;
static NSTextView *text;
static NSTask *child;
static NSPipe *requests, *responses;
static bool interrupted;
static bool focusOK(void) {
    return !interrupted && NSApp.active && win.keyWindow && win.firstResponder==text && !IsSecureEventInputEnabled();
}
static void pump(void) {
    @autoreleasepool {
        NSEvent *event=[NSApp nextEventMatchingMask:NSEventMaskAny
            untilDate:[NSDate dateWithTimeIntervalSinceNow:0.001] inMode:NSDefaultRunLoopMode dequeue:YES];
        if (!event) return;
        if (event.type==NSEventTypeKeyDown || event.type==NSEventTypeLeftMouseDown) interrupted=true;
        [NSApp sendEvent:event];
    }
}
static void settle(int duration) {
    uint64_t end=now()+duration*ms;
    while (now()<end) pump();
}
static bool launchDriver(void) {
    requests=[NSPipe pipe]; responses=[NSPipe pipe];
    child=[NSTask new];
    child.executableURL=NSBundle.mainBundle.executableURL;
    child.arguments=@[@"--driver"];
    child.standardInput=requests;
    child.standardOutput=responses;
    if (![child launchAndReturnError:nil]) return false;
    char c=0;
    int fd=responses.fileHandleForReading.fileDescriptor;
    return ready(fd,2000) && read(fd,&c,1)==1 && c=='+';
}
static bool present(void) {
    [NSApplication sharedApplication];
    [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
    [NSApp finishLaunching];
    win=[[NSWindow alloc] initWithContentRect:NSMakeRect(0,0,480,100)
                styleMask:NSWindowStyleMaskTitled backing:NSBackingStoreBuffered defer:NO];
    win.title=@"한영 · 입력 소스 직접 선택 실험";
    win.restorable=NO;
    text=[[NSTextView alloc] initWithFrame:win.contentView.bounds];
    text.font=[NSFont systemFontOfSize:26];
    text.richText=NO;
    text.automaticSpellingCorrectionEnabled=NO;
    [win.contentView addSubview:text];
    [win center];
    [win makeKeyAndOrderFront:nil];
    [win makeFirstResponder:text];
    [NSApp activate];
    settle(700);
    for(int i=0;i<20 && !focusOK();++i) settle(50);
    return focusOK();
}
// Deliver an in-memory AppKit event only to the lab's own text view.
static void localKey(bool first) {
    NSString *chars=first ? @"r" : @"k";
    NSEvent *event=[NSEvent keyEventWithType:NSEventTypeKeyDown location:NSZeroPoint
        modifierFlags:0 timestamp:NSProcessInfo.processInfo.systemUptime windowNumber:win.windowNumber
        context:nil characters:chars charactersIgnoringModifiers:chars isARepeat:NO
        keyCode:first ? kVK_ANSI_R : kVK_ANSI_K];
    [text keyDown:event];
}
static bool firstOK(int dest) {
    return dest==ABC ? [text.string isEqual:@"r"] :
        ([text.string isEqual:@"ㄱ"] || [text.string isEqual:@"ᄀ"]);
}
static bool finalOK(int dest) { return [text.string isEqual:dest==ABC ? @"rk" : @"가"]; }
static void clearField(void) {
    [text.inputContext discardMarkedText];
    [text unmarkText];
    text.string=@"";
    settle(35);
}
static bool control(int dest) {
    clearField();
    if (!focusOK() || current()!=dest) return false;
    localKey(true);
    settle(30);
    bool first=firstOK(dest);
    if (!focusOK()) return false;
    localKey(false);
    settle(60);
    bool final=finalOK(dest);
    printf("CONTROL source=%d first=%d final=%d\n",dest,first,final);
    return first && final;
}
static double elapsed(uint64_t t,uint64_t base) {
    return t>=base ? (double)(t-base)/ms : -1;
}
static bool trial(char path,int from,int delay) {
    clearField();
    if (!focusOK() || current()!=from) { puts("ABORT focus or initial source changed"); return false; }
    int dest=1-from;
    Request q={.start=now(),.from=from};
    Reply r={0};
    if (path=='D') {
        if (write(requests.fileHandleForWriting.fileDescriptor,&q,sizeof q)!=sizeof q) {
            puts("ABORT driver pipe closed");
            return false;
        }
    } else r=selectSource(from);
    uint64_t selected=0,context=0,letter=0,second=0,last=0,maxGap=0;
    int first=-1,final=-1;
    bool reverted=false;
    while (now()-q.start<550*ms) {
        @autoreleasepool {
            if (!focusOK()) break;
            if (delay>=0 && !letter && now()-q.start>=delay*ms) {
                letter=now();
                localKey(true);
            }
            if (letter && !second && now()-letter>=30*ms) {
                first=firstOK(dest);
                second=now();
                localKey(false);
            }
            int id=current();
            uint64_t t=now();
            if (last && t-last>maxGap) maxGap=t-last;
            last=t;
            if (!selected && id==dest) selected=t;
            if (selected && id!=dest) reverted=true;
            if (!context && lang(text.inputContext.selectedKeyboardInputSource)==dest) context=now();
            pump();
        }
    }
    if (path=='D') {
        int fd=responses.fileHandleForReading.fileDescriptor;
        if (!ready(fd,200) || read(fd,&r,sizeof r)!=sizeof r) {
            puts("ABORT no safe driver response"); return false;
        }
    }
    if (second) final=finalOK(dest);
    bool ok=focusOK() && r.status==noErr && current()==dest && selected && !reverted;
    printf("ROW,%c,%d,%d,%llu,%.6f,%.6f,%d,%d,%.6f,%.6f,%d,%d,%.6f,%.6f,%d,%d\n",
        path,from,delay,(unsigned long long)q.start,elapsed(r.begin,q.start),elapsed(r.returned,r.begin),
        r.status,r.immediate==dest,elapsed(selected,q.start),elapsed(context,q.start),reverted,ok,
        (double)maxGap/ms,elapsed(letter,q.start),first,final);
    return ok;
}
int main(int argc,const char *argv[]) {
    @autoreleasepool {
        signal(SIGPIPE,SIG_IGN);
        setbuf(stdout,NULL);
        if (argc!=2) return 2;
        NSString *mode=[NSString stringWithUTF8String:argv[1]];
        if ([mode isEqual:@"--driver"]) return driver();
        bool smoke=[mode isEqual:@"--smoke"], letters=[mode isEqual:@"--letters"];
        if (!smoke && !letters && ![mode isEqual:@"--timing"]) return 2;
        if (!present() || !loadSources()) { puts("ABORT focus, secure input or source list"); return 2; }
        int origin=current();
        if (origin==Other || !launchDriver()) { puts("ABORT startup"); return 2; }
        printf("origin=%d (0=ABC 1=Korean) mode=%s\n",origin,argv[1]);
        puts("type,path,from,gap,start,dispatch,api,status,immediate,app,context,reverted,ok,maxPoll,actual,first,final");
        bool ok=true, controls=true;
        if (smoke) {
            controls=control(origin);
            for (const char *p="FD"; *p && ok; p++) {
                ok=trial(*p,origin,-1);
                if (ok) {
                    if (!control(1-origin)) controls=false;
                    ok=trial(*p,1-origin,-1);
                }
            }
        } else {
            const char *schedule=letters ? "DD" : "DFFD";
            const int gaps[]={0,2,5,10,20,40};
            for (int block=0;schedule[block] && ok;++block) {
                for (int i=0;i<6 && ok;++i) {
                    int gap=letters ? gaps[block%2 ? 5-i : i] : -1;
                    ok=trial(schedule[block],origin,gap) && trial(schedule[block],1-origin,gap);
                }
            }
        }
        [requests.fileHandleForWriting closeFile];
        settle(200);
        if (current()!=origin && focusOK()) {
            printf("restoreStatus=%d\n",(int)TISSelectInputSource(sources[origin]));
            settle(600);
        }
        bool restored=current()==origin;
        printf("DONE completed=%d restored=%d controls=%d\n",ok,restored,smoke ? controls : -1);
        for (int i=0;i<2;i++) CFRelease(sources[i]);
        return (ok && restored) ? 0 : 1;
    }
}
