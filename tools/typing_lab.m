// Default mode is local only. Timed runs optionally observe the switch key
// while this test field is focused. Never post events or select a source.
#import <AppKit/AppKit.h>
#import <Carbon/Carbon.h>
#include <mach/mach_time.h>
#include <time.h>

enum { ABC, KO, Other, Lab };
enum { Local, F19, IME };
static int route=Local;
static BOOL mapped;
static int reportedMode=Other;
enum { Warm, WaitForSwitch, Ready, Reading, Settling, Pause, Done };
enum { Controls=3, Trials=8 };
static int controls(void) { return mapped ? 1 : Controls; }
static int trials(void) { return mapped ? 4 : Trials; }
static int mode(void) {
    TISInputSourceRef s=TISCopyCurrentKeyboardInputSource();
    if (!s) return Other;
    NSString *key=(__bridge NSString *)TISGetInputSourceProperty(s,kTISPropertyInputSourceID);
    int result=[key isEqual:@"com.apple.keylayout.ABC"] ? ABC :
        [key isEqual:@"com.apple.inputmethod.Korean.2SetKorean"] ? KO :
        [key isEqual:@"dev.hanyeong.inputmethod.Lab"] ? Lab : Other;
    CFRelease(s);
    return result;
}
static double now(void) { return clock_gettime_nsec_np(CLOCK_UPTIME_RAW)/1e9; }
static NSString *name(int id) {
    return id==Lab ? @"Hanyeong Lab" : id==KO ? @"두벌식" : id==ABC ? @"ABC" : @"기타";
}
static BOOL validFirst(NSString *s,int dest) {
    if (dest==ABC) return [s isEqual:@"r"];
    return dest==KO && ([s isEqual:@"ㄱ"] || [s isEqual:@"ᄀ"]);
}
static BOOL validEnd(NSString *s,int dest) {
    return dest==ABC ? [s isEqual:@"rk"] : dest==KO && [s isEqual:@"가"];
}
static NSWindow *win;
static NSTextView *field;
static NSTextField *stage,*title,*detail,*result,*source;
static NSProgressIndicator *progress;
static int state=Warm,origin=Other,goal=Other,step,errors,correct;
static double deadline,activity,nextTick,observed,firstKey;
static BOOL firstMatch,firstSeen,reverted;
static int inputMode=Other;
static double switched,letter,firstText,armed;
static BOOL duplicate,spaceDelivered;
static CFMachPortRef listener;
static mach_timebase_info_data_t scale;

// See hanyeong-core/lag.rs. Reject ambiguous, stale or future timestamps.
static double eventTime(uint64_t raw,double at,mach_timebase_info_data_t base) {
    if (!raw || !base.denom || !base.numer) return 0;
    double ns=raw/1e9, ticks=ns*base.numer/base.denom;
    BOOL a=ns<=at && at-ns<10, b=ticks<=at && at-ticks<10;
    if (a && b && base.numer!=base.denom) return 0;
    return a ? ns : b ? ticks : 0;
}
static BOOL focused(void) {
    return NSApp.active && win.keyWindow && win.firstResponder==field;
}
static CGEventRef listenSwitch(CGEventTapProxy proxy,CGEventType type,CGEventRef e,void *info) {
    (void)proxy; (void)info;
    if (type!=kCGEventKeyDown || state<Ready || state>Settling ||
        !focused() || IsSecureEventInputEnabled()) return e;
    int64_t code=CGEventGetIntegerValueField(e,kCGKeyboardEventKeycode);
    // Exclude the second, process-generated F19 posted by hanyeong.
    if (code!=(route==F19 ? kVK_F19 : kVK_Space) ||
        (route==IME && !(CGEventGetFlags(e)&kCGEventFlagMaskShift)) ||
        CGEventGetIntegerValueField(e,kCGKeyboardEventAutorepeat) ||
        CGEventGetIntegerValueField(e,kCGEventSourceUserData)!=0 ||
        CGEventGetIntegerValueField(e,kCGEventSourceUnixProcessID)!=0) return e;
    double t=eventTime(CGEventGetTimestamp(e),now(),scale);
    if (t && t>=armed) {
        if (switched) duplicate=YES;
        else switched=t;
    }
    return e;
}
static BOOL startListener(void) {
    if (!CGPreflightListenEventAccess()) return NO;
    listener=CGEventTapCreate(kCGSessionEventTap,kCGHeadInsertEventTap,kCGEventTapOptionListenOnly,
                              CGEventMaskBit(kCGEventKeyDown),listenSwitch,NULL);
    if (!listener) return NO;
    CFRunLoopSourceRef src=CFMachPortCreateRunLoopSource(NULL,listener,0);
    if (!src) { CFRelease(listener); listener=NULL; return NO; }
    CFRunLoopAddSource(CFRunLoopGetMain(),src,kCFRunLoopCommonModes);
    CFRelease(src);
    return CGEventTapIsEnabled(listener);
}
static void stopListener(void) {
    if (!listener) return;
    CFMachPortInvalidate(listener);
    CFRelease(listener);
    listener=NULL;
}
static double elapsedMS(double a,double b) {
    return a>0 && b>=a && b-a<10 ? (b-a)*1000 : -1;
}
static void sample(void) {
    if (state==Reading && !firstSeen && field.string.length) {
        firstText=now();
        firstSeen=YES;
        firstMatch=validFirst(field.string,goal);
    }
}
@interface Input : NSTextView
@end
@implementation Input
- (void)setMarkedText:(id)t selectedRange:(NSRange)s replacementRange:(NSRange)r {
    [super setMarkedText:t selectedRange:s replacementRange:r];
    sample();
}
- (void)insertText:(id)t replacementRange:(NSRange)r {
    [super insertText:t replacementRange:r];
    sample();
}
@end

static void finish(NSString *why) {
    if (state==Done) return;
    stopListener();
    state=Done;
    deadline=now()+4;
    int last=mode();
    printf("DONE controls=%d trials=%d correct=%d sameSource=%d reason=%s\n",
           MIN(step,controls())-(route!=Local),MAX(0,step-controls()),correct,last==origin,why.UTF8String);
    stage.stringValue=@"측정 종료";
    title.stringValue=why;
    detail.stringValue=last==origin ? @"처음 입력 언어로 돌아왔습니다. 잠시 후 창이 닫힙니다." :
        [NSString stringWithFormat:@"처음 언어는 %@입니다. 한영 키로 돌아갈 수 있습니다.",name(origin)];
}
static void observe(void) {
    int id=mode();
    if (id!=inputMode) {
        inputMode=id;
        source.stringValue=[NSString stringWithFormat:@"현재 입력기   %@",name(id)];
        activity=now();
    }
    if (id==goal && !observed) observed=now();
    if (observed && id!=goal) reverted=YES;
}
static void prompt(void) {
    armed=now();
    state=Ready;
    if (mapped) {
        title.stringValue=step<=2 ? @"오른쪽 ⌘  →  R  →  K" : @"오른쪽 Alt  →  R  →  K";
        detail.stringValue=@"키를 차례로 한 번씩 누르세요. Shift와 Enter는 필요 없습니다.";
    } else if (route!=Local) {
        title.stringValue=route==IME ? @"Shift + Space  →  R  →  K" : @"한영 키  →  R  →  K";
        detail.stringValue=route==IME ? @"전환한 뒤 Shift를 떼고 R과 K를 차례로 누르세요." :
            @"평소 한영 키를 누르고 바로 R과 K를 차례로 누르세요.";
    } else if (step<Controls) {
        title.stringValue=@"R  →  K";
        detail.stringValue=@"한영 키 없이 R, K 위치를 차례로 한 번씩 누르세요.";
    } else {
        title.stringValue=@"한영 키  →  R  →  K";
        detail.stringValue=@"평소 속도로 한영 키를 누르고 곧바로 R, K를 누르세요.";
    }
}
// Step 0 keeps the starting source. Every subsequent step begins with a toggle.
static int beforeStep(int start,int index) {
    return index==0 || index%2==1 ? start : 1-start;
}
static void begin(void) {
    state=Pause;
    [field.inputContext discardMarkedText];
    [field unmarkText];
    field.string=@"";
    int initial=mode();
    if (step==(route==Local ? 0 : 1)) origin=initial;
    if (route==IME ? initial!=Lab : (origin>KO || initial!=beforeStep(origin,step))) {
        finish(@"입력기가 바뀌어 중단했습니다"); return;
    }
    goal=route==IME ? (step%2 ? KO : ABC) : step==0 ? origin : 1-initial;
    switched=letter=firstText=0;
    reportedMode=Other;
    duplicate=spaceDelivered=NO;
    firstMatch=firstSeen=reverted=NO;
    observed=firstKey=0;
    observe();
    progress.doubleValue=step-(route!=Local);
    stage.stringValue=step<Controls ?
        [NSString stringWithFormat:@"준비   %d / %d",step+1,Controls] :
        [NSString stringWithFormat:@"첫 글자 측정   %d / %d",step-Controls+1,Trials];
    if (mapped) {
        stage.stringValue=[NSString stringWithFormat:@"%@   ·   %@   %d / 4",
            route==IME ? @"자체 입력기" : @"기본 입력기", step<=2 ? @"맥북 내장" : @"REALFORCE_2",step];
        prompt();
    } else if (route!=Local) {
        stage.stringValue=[NSString stringWithFormat:@"%@   ·   %@   %d / %d",
            route==F19 ? @"기존 한영" : @"Hanyeong Lab",step<Controls ? @"연습" : @"측정",
            step<Controls ? step : step-Controls+1,step<Controls ? Controls-1 : Trials];
        prompt();
    } else if (step>0 && step<Controls) {
        state=WaitForSwitch;
        title.stringValue=@"한영 키 한 번";
        detail.stringValue=@"입력 언어를 바꾸고 다음 안내가 나타날 때까지 기다리세요.";
    } else prompt();
}
static void evaluate(void) {
    observe();
    BOOL changed=route==IME ? inputMode==Lab && spaceDelivered : inputMode==goal && !reverted;
    BOOL final=validEnd(field.string,goal);
    BOOL ok=changed && firstSeen && firstMatch && final;
    if (mapped) {
        if (route==IME) printf("MODE step=%d received=%d match=%d\n",step,reportedMode!=Other,reportedMode==goal);
        printf("MAPPED route=%s step=%d target=%d sourceOK=%d firstOK=%d finalOK=%d\n",
               route==IME ? "ime" : "f19",step,goal,changed,firstMatch,final);
    } else if (route!=Local) {
        double start=duplicate ? 0 : switched;
        double gap=elapsedMS(start,letter);
        printf("%s route=%s target=%d sourceOK=%d firstSeen=%d firstOK=%d finalOK=%d "
               "gap_ms=%.6f delivery_ms=%.6f client_ms=%.6f letter_ms=%.6f total_ms=%.6f\n",
               step<Controls ? "WARM" : "TRIAL",route==IME ? "ime" : "f19",
               goal,changed,firstSeen,firstMatch,final,gap,elapsedMS(letter,firstKey),
               elapsedMS(firstKey,firstText),elapsedMS(letter,firstText),
               gap<0 ? -1 : elapsedMS(start,firstText));
    } else printf("%s target=%d sourceOK=%d firstSeen=%d firstOK=%d finalOK=%d order=%s\n",
           step<Controls ? "CONTROL" : "TRIAL",goal,changed,firstSeen,firstMatch,final,
           !observed ? "unknown" : (firstKey<observed ? "key-first" : "source-first"));
    if (!changed) { finish(@"목표 언어가 확인되지 않았습니다"); return; }
    if (step<controls() && !ok) {
        if (route!=Local) { finish(@"연습에서 첫 글자 또는 조합이 달랐습니다"); return; }
        if (++errors>2) { finish(@"기본 입력을 확인하지 못했습니다"); return; }
        result.stringValue=@"기본 입력을 다시 확인합니다. Shift와 Caps Lock을 꺼 주세요.";
        [field.inputContext discardMarkedText]; field.string=@"";
        firstSeen=firstMatch=NO;
        prompt(); return;
    }
    if (step>=controls() && ok) correct++;
    step++;
    progress.doubleValue=step-(route!=Local);
    result.stringValue=ok ? @"정상 입력" : @"첫 글자 또는 조합 불일치";
    if (step==controls()+trials()) {
        finish([NSString stringWithFormat:@"%d회 중 %d회 일치",trials(),correct]);
        return;
    }
    state=Pause;
    title.stringValue=@"잠시만 기다리세요";
    detail.stringValue=@"다음 안내가 자동으로 나타납니다.";
    deadline=now()+0.4;
}
static void tick(void) {
    double t=now();
    if (state==Done) {
        if (t>deadline) [NSApp terminate:nil];
        return;
    }
    if (t>activity+150) { finish(@"대기 시간이 끝났습니다"); return; }
    if (route!=Local && (IsSecureEventInputEnabled() || (listener && !CGEventTapIsEnabled(listener)))) {
        finish(@"보안 입력 또는 관찰 중단"); return;
    }
    if (!focused()) {
        if (route!=Local && state!=Warm) finish(@"창을 벗어나 측정을 중단했습니다");
        return;
    }
    if (state==Warm) { begin(); return; }
    if (state==Pause) { if(t>=deadline) begin(); return; }
    if (route==Local && t>=nextTick) { observe(); nextTick=t+0.004; }
    if (state==WaitForSwitch && observed && t>=observed+0.45 && inputMode==goal) prompt();
    if (state==Settling && t>=deadline) evaluate();
}
@interface LabWindow : NSWindow
@end
@implementation LabWindow
- (void)sendEvent:(NSEvent *)e {
    if (e.type!=NSEventTypeKeyDown || self.firstResponder!=field) { [super sendEvent:e]; return; }
    if (e.keyCode==kVK_Escape) { [NSApp terminate:nil]; return; }
    if (state==Warm) begin();
    if (route!=Local && (!focused() || IsSecureEventInputEnabled())) return;
    if (mapped && route==IME && state==Ready && (e.keyCode==kVK_F19 || mode()!=Lab)) {
        finish(@"입력 소스가 바뀌었거나 F19가 그대로 전달됐습니다");
        return;
    }
    if (route==IME && state==Ready && !e.isARepeat && !spaceDelivered && e.keyCode==kVK_Space &&
        (e.modifierFlags & (NSEventModifierFlagCommand|NSEventModifierFlagOption|NSEventModifierFlagControl|
                            NSEventModifierFlagShift|NSEventModifierFlagCapsLock))==NSEventModifierFlagShift) {
        spaceDelivered=YES;
        [super sendEvent:e];
        return;
    }
    if (e.isARepeat || (e.modifierFlags & (NSEventModifierFlagCommand|NSEventModifierFlagOption|
        NSEventModifierFlagControl|NSEventModifierFlagShift|NSEventModifierFlagCapsLock))) return;
    activity=now();
    if (state==Ready && e.keyCode==kVK_ANSI_R) {
        if (route==IME && !spaceDelivered) {
            if (mapped) finish(@"한영 전환 키가 입력란에 도착하지 않았습니다");
            return;
        }
        firstKey=now();
        if (route!=Local) {
            if (e.CGEvent) letter=eventTime(CGEventGetTimestamp(e.CGEvent),firstKey,scale);
            if (!letter && elapsedMS(e.timestamp,firstKey)>=0) letter=e.timestamp;
        }
        state=Reading;
        [super sendEvent:e];
        sample();
        if (state==Reading) title.stringValue=@"K";
    } else if (state==Reading && e.keyCode==kVK_ANSI_K) {
        sample();
        state=Settling;
        [super sendEvent:e];
        deadline=now()+0.45;
        title.stringValue=@"확인 중…";
        detail.stringValue=@"Enter를 누르지 않아도 됩니다.";
    }
}
@end

static NSTextField *label(CGFloat y,CGFloat size,NSFontWeight weight) {
    NSTextField *v=[NSTextField labelWithString:@""];
    v.frame=NSMakeRect(16,y,528,size+14);
    v.font=[NSFont systemFontOfSize:size weight:weight];
    v.alignment=NSTextAlignmentCenter;
    [win.contentView addSubview:v];
    return v;
}
static void display(void) {
    win=[[LabWindow alloc] initWithContentRect:NSMakeRect(0,0,560,350)
         styleMask:NSWindowStyleMaskTitled|NSWindowStyleMaskClosable backing:NSBackingStoreBuffered defer:NO];
    win.title=@"한영  ·  실제 키보드 확인";
    win.restorable=NO;
    win.releasedWhenClosed=NO;
    stage=label(298,15,NSFontWeightSemibold);
    stage.textColor=NSColor.controlAccentColor;
    progress=[[NSProgressIndicator alloc] initWithFrame:NSMakeRect(40,288,480,6)];
    progress.indeterminate=NO;
    progress.maxValue=controls()+trials()-(route!=Local);
    [win.contentView addSubview:progress];
    title=label(214,29,NSFontWeightBold);
    title.stringValue=@"이 창을 클릭해 시작하세요";
    detail=label(178,15,NSFontWeightRegular);
    detail.stringValue=@"Caps Lock과 Shift를 끄고 화면 안내를 따라 주세요.";
    field=[[Input alloc] initWithFrame:NSMakeRect(192,110,176,56)];
    field.font=[NSFont systemFontOfSize:30 weight:NSFontWeightSemibold];
    field.richText=NO;
    field.automaticSpellingCorrectionEnabled=NO;
    field.continuousSpellCheckingEnabled=NO;
    field.automaticTextReplacementEnabled=NO;
    field.alignment=NSTextAlignmentCenter;
    field.textContainerInset=NSMakeSize(4,8);
    field.allowsUndo=NO;
    [win.contentView addSubview:field];
    source=label(76,13,NSFontWeightMedium);
    result=label(46,14,NSFontWeightSemibold);
    NSTextField *tip=label(10,12,NSFontWeightRegular);
    tip.stringValue=@"입력 내용은 저장하지 않습니다.   ·   Esc로 종료";
    tip.textColor=NSColor.secondaryLabelColor;
    [win center];
    [win makeKeyAndOrderFront:nil];
    [win makeFirstResponder:field];
    [NSApp activate];
    activity=now();
}
static void selfTest(void) {
    mach_timebase_info_data_t base={125,3};
    assert(eventTime(2400000000,101,base)==100);
    assert(eventTime(100000000000,101,base)==100);
    assert(!eventTime(101000000000,100,base) && !eventTime(0,100,base));
    assert(!eventTime(90000000000,101,base));
    assert(elapsedMS(1,1.25)==250 && elapsedMS(0,1)==-1 && elapsedMS(2,1)==-1);
    assert(validFirst(@"ㄱ",KO) && validFirst(@"ᄀ",KO) && validEnd(@"가",KO));
    assert(validFirst(@"r",ABC) && validEnd(@"rk",ABC));
    assert(!validFirst(@"r",KO) && !validEnd(@"가",ABC) && !validEnd(@"rㅏ",KO));
    assert(!validEnd(@"가가",KO) && !validFirst(@"ㄲ",KO));
    for(int start=0;start<2;++start) {
        int id=start;
        for (int i=0;i<Controls+Trials;i++) {
            assert(id==beforeStep(start,i));
            if (i>0) id=1-id;
        }
        assert(id==start);
    }
    puts("PASS timestamps, classifiers and source order");
}
int main(int argc,const char *argv[]) {
    @autoreleasepool {
        setbuf(stdout,NULL);
        if (argc==2 && !strcmp(argv[1],"--test")) { selfTest(); return 0; }
        [NSApplication sharedApplication];
        if (argc==2 && (!strcmp(argv[1],"--request") || !strcmp(argv[1],"--check"))) {
            if (!strcmp(argv[1],"--request") && !CGPreflightListenEventAccess())
                CGRequestListenEventAccess();
            printf("listen=%d secure=%d source=%d\n",CGPreflightListenEventAccess(),IsSecureEventInputEnabled(),mode());
            return 0;
        }
        if (argc==2 && !strcmp(argv[1],"--f19")) route=F19;
        else if (argc==2 && !strcmp(argv[1],"--ime")) route=IME;
        else if (argc==2 && !strcmp(argv[1],"--mapped-ime")) { mapped=YES; route=IME; }
        else if (argc==2 && !strcmp(argv[1],"--mapped-system")) { mapped=YES; route=F19; }
        else if (argc!=1) return 2;
        if (route!=Local) {
            if (IsSecureEventInputEnabled() || mach_timebase_info(&scale)!=KERN_SUCCESS) return 3;
            step=1; // two warm-up switches, then eight timed switches
            printf("START route=%s listener=%d\n",route==F19 ? "f19" : "ime",!mapped && startListener());
        }
        [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
        [NSApp finishLaunching];
        if (mapped && route==IME) {
            [NSDistributedNotificationCenter.defaultCenter
                addObserverForName:@"dev.hanyeong.inputmethod.Lab.mode"
                object:nil queue:NSOperationQueue.mainQueue usingBlock:^(NSNotification *note) {
                    if (!spaceDelivered || state<Ready || state>Settling) return;
                    reportedMode=[note.object isEqual:@"ko"] ? KO :
                        [note.object isEqual:@"en"] ? ABC : Other;
                }];
        }
        display();
        [NSNotificationCenter.defaultCenter addObserverForName:NSWindowWillCloseNotification object:win
            queue:nil usingBlock:^(NSNotification *note){ (void)note; [NSApp terminate:nil]; }];
        [NSTimer scheduledTimerWithTimeInterval:0.005 repeats:YES block:^(NSTimer *t) { (void)t; tick(); }];
        [NSApp run];
    }
    return 0;
}
