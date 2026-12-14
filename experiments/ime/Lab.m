// App-local harness. No registration with TIS, no event tap, no CGEventPost.
#import "Controller.h"
#import <Carbon/Carbon.h>
#include <time.h>



@interface LabView : NSTextView
@property(nonatomic,strong) id<HYProcessor> controller;
@property(nonatomic,strong) HYLabClient *bridge;
@property(nonatomic,weak) NSTextField *indicator;
@end
@implementation LabView
- (instancetype)initWithFrame:(NSRect)frame {
    self=[super initWithFrame:frame];
    if (!self) return nil;
    _bridge=[HYLabClient new];
    _bridge.view=self;
    _controller=[HYComposer new];
    if (!_controller) return nil;
    self.richText=NO;
    self.automaticSpellingCorrectionEnabled=NO;
    self.automaticTextReplacementEnabled=NO;
    self.continuousSpellCheckingEnabled=NO;
    self.font=[NSFont systemFontOfSize:22];
    return self;
}
- (BOOL)process:(NSEvent *)e {
    BOOL handled=[_controller handleEvent:e client:_bridge];
    if (_indicator) _indicator.stringValue=_controller.korean ? @"한글  ·  두벌식" : @"영문  ·  ABC";
    return handled;
}
- (void)seal { [_controller commitComposition:_bridge]; }
- (void)mouseDown:(NSEvent *)event { [self seal]; [super mouseDown:event]; }
- (BOOL)resignFirstResponder { [self seal]; return [super resignFirstResponder]; }
- (BOOL)performKeyEquivalent:(NSEvent *)event {
    if ((event.modifierFlags & NSEventModifierFlagCommand) && self.window.firstResponder==self) [self seal];
    return [super performKeyEquivalent:event];
}
@end

static NSEvent *stroke(unsigned short key,NSEventModifierFlags flags,BOOL repeat) {
    return [NSEvent keyEventWithType:NSEventTypeKeyDown location:NSZeroPoint modifierFlags:flags
        timestamp:0 windowNumber:0 context:nil characters:@"" charactersIgnoringModifiers:@""
        isARepeat:repeat keyCode:key];
}
static void hit(LabView *v,unsigned short key) {
    assert([v process:stroke(key,0,NO)]);
}
static void toggle(LabView *v) {
    assert([v process:stroke(kVK_Space,NSEventModifierFlagShift,NO)]);
}
static unsigned checks;
static void check(LabView *v,NSString *value,BOOL marked) {
    if (![v.string isEqual:value] || v.hasMarkedText!=marked) {
        fprintf(stderr,"fixture %u failed: expected %s/%d, got %s/%d\n",checks+1,
            value.UTF8String,marked,v.string.UTF8String,v.hasMarkedText);
        exit(1);
    }
    checks++;
}
static void runTests(void) {
    puts("Local sessions");
    LabView *a=[[LabView alloc] initWithFrame:NSMakeRect(0,0,450,100)];
    LabView *b=[[LabView alloc] initWithFrame:NSMakeRect(0,0,450,100)];
    assert(a && b);
    HYModeReporter *indicator=[HYModeReporter new];
    assert([indicator.mode isEqual:@"idle"]);
    [indicator activate:(HYComposer *)a.controller];
    assert([indicator.mode isEqual:@"en"]);
    puts("Testing local events");
    toggle(a);
    assert([indicator.mode isEqual:@"ko"]);
    [indicator activate:(HYComposer *)b.controller];
    [indicator deactivate:(HYComposer *)a.controller];
    assert([indicator.mode isEqual:@"en"]);
    [indicator deactivate:(HYComposer *)b.controller];
    assert([indicator.mode isEqual:@"idle"]);
    [indicator activate:(HYComposer *)a.controller];
    assert([indicator.mode isEqual:@"ko"]);
    puts("PASS 6 mode checks including late deactivation");
    assert([a process:stroke(kVK_Space,NSEventModifierFlagShift,YES)] && a.controller.korean);
    hit(a,kVK_ANSI_R); check(a,@"ㄱ",YES);
    hit(a,kVK_ANSI_K); check(a,@"가",YES);
    hit(b,kVK_ANSI_R); hit(b,kVK_ANSI_K); check(b,@"rk",NO);
    hit(a,kVK_ANSI_Q); hit(a,kVK_ANSI_T); check(a,@"값",YES);
    hit(a,kVK_ANSI_K); check(a,@"갑사",YES);
    toggle(a); check(a,@"갑사",NO);
    hit(a,kVK_ANSI_R); hit(a,kVK_ANSI_K); check(a,@"갑사rk",NO);
    toggle(a); hit(a,kVK_ANSI_R); toggle(a); hit(a,kVK_ANSI_K); check(a,@"갑사rkㄱk",NO);
    toggle(a);
    [a setSelectedRange:NSMakeRange(2,4)];
    hit(a,kVK_ANSI_R); hit(a,kVK_ANSI_H); hit(a,kVK_ANSI_K);
    check(a,@"갑사과",YES);
    hit(a,kVK_Delete); check(a,@"갑사고",YES);
    hit(a,kVK_Delete); check(a,@"갑사ㄱ",YES);
    hit(a,kVK_Delete); check(a,@"갑사",NO);
    assert(![a process:stroke(kVK_Delete,0,NO)]);
    assert([a process:stroke(kVK_ANSI_R,NSEventModifierFlagShift,NO)]);
    hit(a,kVK_ANSI_K); check(a,@"갑사까",YES);
    assert(![a process:stroke(kVK_ANSI_C,NSEventModifierFlagCommand,NO)]);
    check(a,@"갑사까",NO);
    hit(a,kVK_ANSI_R); [a unmarkText]; toggle(a);
    check(a,@"갑사까ㄱ",NO);
    assert(![a process:stroke(kVK_Space,NSEventModifierFlagOption|NSEventModifierFlagShift,NO)]);
    assert(![a process:stroke(kVK_F19,0,NO)]);
    assert(!a.controller.korean);
    toggle(b); hit(b,kVK_ANSI_G); hit(b,kVK_ANSI_K); hit(b,kVK_ANSI_S);
    hit(b,kVK_ANSI_D); hit(b,kVK_ANSI_U); hit(b,kVK_ANSI_D);
    check(b,@"rk한영",YES);
    [b seal]; [b seal]; check(b,@"rk한영",NO);
    printf("PASS %u text/mark checks, two sessions\n",checks);
}
@interface LabWindow : NSWindow
@end
@implementation LabWindow
- (void)sendEvent:(NSEvent *)event {
    // Inspect only the demo's key downs before handing non-letter commands back to AppKit.
    if (event.type==NSEventTypeKeyDown && [self.firstResponder isKindOfClass:LabView.class]
        && [(LabView *)self.firstResponder process:event]) return;
    [super sendEvent:event];
}
- (void)resignKeyWindow {
    if ([self.firstResponder isKindOfClass:LabView.class]) [(LabView *)self.firstResponder seal];
    [super resignKeyWindow];
}
@end

static NSTextField *label(NSView *parent,NSString *text,NSRect frame,CGFloat size,NSFontWeight weight) {
    NSTextField *v=[NSTextField labelWithString:text];
    v.frame=frame;
    v.font=[NSFont systemFontOfSize:size weight:weight];
    [parent addSubview:v];
    return v;
}

static LabWindow *demo;
static void present(BOOL visible) {
    demo=[[LabWindow alloc] initWithContentRect:NSMakeRect(0,0,620,372)
        styleMask:NSWindowStyleMaskTitled|NSWindowStyleMaskClosable|NSWindowStyleMaskMiniaturizable
        backing:NSBackingStoreBuffered defer:NO];
    demo.title=@"한영 · 두벌식 조합 실험";
    demo.releasedWhenClosed=NO;
    demo.restorable=NO;
    NSView *v=demo.contentView;
    label(v,@"한영 전환 실험",NSMakeRect(26,306,330,38),25,NSFontWeightBold);
    NSTextField *mode=label(v,@"영문  ·  ABC",NSMakeRect(354,309,238,28),17,NSFontWeightSemibold);
    mode.textColor=NSColor.controlAccentColor;
    mode.alignment=NSTextAlignmentRight;
    label(v,@"Shift + Space로 이 창 안에서만 한글과 영문을 전환합니다.",NSMakeRect(26,272,570,26),15,NSFontWeightRegular);
    NSScrollView *scroll=[[NSScrollView alloc] initWithFrame:NSMakeRect(26,90,568,166)];
    scroll.borderType=NSBezelBorder;
    scroll.hasVerticalScroller=YES;
    LabView *field=[[LabView alloc] initWithFrame:(NSRect){NSZeroPoint,scroll.contentSize}];
    field.textContainerInset=NSMakeSize(10,10);
    field.verticallyResizable=YES;
    field.horizontallyResizable=NO;
    field.autoresizingMask=NSViewWidthSizable;
    field.textContainer.widthTracksTextView=YES;
    field.indicator=mode;
    scroll.documentView=field;
    [v addSubview:scroll];
    label(v,@"한글 모드에서 R K Q T → 값     ·     이어서 K → 갑사",NSMakeRect(26,47,568,24),14,NSFontWeightMedium);
    label(v,@"Shift 없이 영문 키 위치를 누르세요. 창을 닫으면 입력 내용이 사라집니다.",
        NSMakeRect(26,19,568,24),13,NSFontWeightRegular).textColor=NSColor.secondaryLabelColor;
    [demo center];
    if (visible) [demo makeKeyAndOrderFront:nil];
    [demo makeFirstResponder:field];
    [NSNotificationCenter.defaultCenter addObserverForName:NSWindowWillCloseNotification object:demo
        queue:nil usingBlock:^(NSNotification *n) { (void)n; [NSApp terminate:nil]; }];
    if (visible) [NSApp activate];
}

// Time only synchronous work on our hidden input view. Excludes hardware,
// WindowServer, IMK transport and drawing. Reuse identical in-memory events.
static int compareTime(const void *a,const void *b) {
    uint64_t x=*(const uint64_t *)a, y=*(const uint64_t *)b;
    return (x>y)-(x<y);
}
static void measure(void) {
    present(NO);
    LabView *v=(LabView *)demo.firstResponder;
    assert([v isKindOfClass:LabView.class]);
    NSEvent *shiftSpace=stroke(kVK_Space,NSEventModifierFlagShift,NO);
    NSEvent *r=stroke(kVK_ANSI_R,0,NO), *k=stroke(kVK_ANSI_K,0,NO);
    enum { count=200, warm=20 };
    uint64_t times[2][count];
    v.allowsUndo=NO;
    for (int i=0;i<warm+count;i++) {
        @autoreleasepool {
            v.string=@"";
            for (int phase=0;phase<2;phase++) {
                uint64_t start=clock_gettime_nsec_np(CLOCK_UPTIME_RAW);
                [demo sendEvent:shiftSpace];
                [demo sendEvent:r];
                uint64_t dt=clock_gettime_nsec_np(CLOCK_UPTIME_RAW)-start;
                if (i>=warm) times[phase][i-warm]=dt;
                check(v,phase ? @"가r" : @"ㄱ",phase==0);
                [demo sendEvent:k];
                check(v,phase ? @"가rk" : @"가",phase==0);
            }
        }
    }
    for (int phase=0;phase<2;phase++) {
        uint64_t *t=times[phase];
        qsort(t,count,sizeof(*t),compareTime);
        printf("%s n=%d median=%.3f p95=%.3f max=%.3f us\n",
            phase ? "commit Hangul + switch + r" : "switch + initial consonant",
            count,(t[99]+t[100])/2000.0,t[189]/1000.0,t[199]/1000.0);
    }
    printf("PASS %u text/mark checks including warmup\n",checks);
}

int main(int argc,const char *argv[]) {
    @autoreleasepool {
        setbuf(stdout,NULL);
        [NSApplication sharedApplication];
        BOOL imk=argc==2 && !strcmp(argv[1],"--server-test");
        if (imk || (argc==2 && !strcmp(argv[1],"--test"))) {
            @try {
                if (imk) {
                    NSBundle *bundle=NSBundle.mainBundle;
                    NSString *name=[bundle objectForInfoDictionaryKey:@"InputMethodConnectionName"];
                    if (!name || !bundle.bundleIdentifier) return 2;
                    puts("Creating IMKServer from bundle");
                    IMKServer *server=[[IMKServer alloc] initWithName:name bundleIdentifier:bundle.bundleIdentifier];
                    if (!server || ![[server.bundle bundleIdentifier] isEqual:bundle.bundleIdentifier]) return 2;
                    puts("PASS IMKServer initialization only; no system client attached");
                    return 0;
                }
                runTests();
                return 0;
            } @catch (NSException *e) {
                fprintf(stderr,"Test failed: %s: %s\n",e.name.UTF8String,e.reason.UTF8String);
                return 3;
            }
        }
        [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
        [NSApp finishLaunching];
        if (argc==2 && !strcmp(argv[1],"--bench")) { measure(); return 0; }
        if (argc==2 && !strcmp(argv[1],"--view-test")) {
            present(NO);
            LabView *editor=(LabView *)demo.firstResponder;
            assert([editor isKindOfClass:LabView.class]);
            [demo sendEvent:stroke(kVK_Space,NSEventModifierFlagShift,NO)];
            [demo sendEvent:stroke(kVK_ANSI_R,0,NO)];
            [demo sendEvent:stroke(kVK_ANSI_K,0,NO)];
            check(editor,@"가",YES);
            [demo sendEvent:stroke(kVK_Space,NSEventModifierFlagShift,NO)];
            [demo sendEvent:stroke(kVK_ANSI_R,0,NO)];
            [demo sendEvent:stroke(kVK_ANSI_K,0,NO)];
            check(editor,@"가rk",NO);
            puts("PASS window Shift+Space, R K, Shift+Space, R K");
            return 0;
        }
        present(YES);
        [NSApp run];
    }
    return 0;
}
