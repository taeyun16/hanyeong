#import "Controller.h"
#import <Carbon/Carbon.h>
#include "dubeol.h"
#ifdef HY_LAB_METRICS
#include "system/metrics.h"
#endif

@implementation HYLabClient
- (NSRange)markedRange { return _view.markedRange; }
- (NSRange)selectedRange { return _view.selectedRange; }
- (void)insertText:(id)t replacementRange:(NSRange)r {
    [_view insertText:t replacementRange:r];
}
- (void)setMarkedText:(id)t selectionRange:(NSRange)s replacementRange:(NSRange)r {
    [_view setMarkedText:t selectedRange:s replacementRange:r];
}
@end

static char ansiPosition(unsigned short code) {
    // Physical ANSI positions also work when another input source is selected.
    static const char letters[] = {
        [kVK_ANSI_A]='a', [kVK_ANSI_B]='b', [kVK_ANSI_C]='c', [kVK_ANSI_D]='d',
        [kVK_ANSI_E]='e', [kVK_ANSI_F]='f', [kVK_ANSI_G]='g', [kVK_ANSI_H]='h',
        [kVK_ANSI_I]='i', [kVK_ANSI_J]='j', [kVK_ANSI_K]='k', [kVK_ANSI_L]='l',
        [kVK_ANSI_M]='m', [kVK_ANSI_N]='n', [kVK_ANSI_O]='o', [kVK_ANSI_P]='p',
        [kVK_ANSI_Q]='q', [kVK_ANSI_R]='r', [kVK_ANSI_S]='s', [kVK_ANSI_T]='t',
        [kVK_ANSI_U]='u', [kVK_ANSI_V]='v', [kVK_ANSI_W]='w', [kVK_ANSI_X]='x',
        [kVK_ANSI_Y]='y', [kVK_ANSI_Z]='z'
    };
    return code<sizeof letters ? letters[code] : 0;
}
static NSString *glyph(uint16_t c) {
    return c ? [NSString stringWithCharacters:&c length:1] : @"";
}

// IMK clients such as terminals may not expose document ranges. Let the
// client replace its active composition or selection using the IMK sentinel.
@interface HYComposer ()
@property(nonatomic) BOOL implicitRanges;
@end

@implementation HYComposer {
    Dubeol _block;
}

- (void)commitComposition:(id<HYTextClient>)client {
    uint16_t pending=dubeol_mark(&_block);
    if (!pending) return;
    _block=(Dubeol){0};
    NSRange mark=_implicitRanges ? NSMakeRange(NSNotFound,NSNotFound) : client.markedRange;
    if (_implicitRanges || (mark.location!=NSNotFound && mark.length)) {
        [client insertText:glyph(pending) replacementRange:mark];
    }
}
- (BOOL)handleEvent:(NSEvent *)event client:(id)sender {
    if (event.type!=NSEventTypeKeyDown) return NO;
    id<HYTextClient> client=sender;
    NSEventModifierFlags flags=event.modifierFlags;
    BOOL shift=(flags & NSEventModifierFlagShift)!=0;
    if (flags & (NSEventModifierFlagCommand|NSEventModifierFlagControl|NSEventModifierFlagOption)) {
        [self commitComposition:client];
        return NO;
    }
    if (shift && event.keyCode==kVK_Space) {
        if (!event.isARepeat) {
            [self commitComposition:client];
            _korean=!_korean;
        }
        return YES;
    }
    BOOL editing=dubeol_mark(&_block)!=0;
    NSRange automatic=NSMakeRange(NSNotFound,NSNotFound);
    NSRange range=_implicitRanges ? automatic : (editing ? client.markedRange : client.selectedRange);
    if (!_implicitRanges && editing && (range.location==NSNotFound || !range.length)) {
        // The client already committed or cancelled its marked text.
        _block=(Dubeol){0};
        range=client.selectedRange;
    }
    if (event.keyCode==kVK_Delete) {
        if (!dubeol_erase(&_block)) return NO;
        if (!dubeol_mark(&_block)) {
            [client insertText:@"" replacementRange:range];
            return YES;
        }
    } else {
        char key=ansiPosition(event.keyCode);
        if (!key) {
            [self commitComposition:client];
            return NO;
        }
        if (!_korean) {
            BOOL caps=(flags & NSEventModifierFlagCapsLock)!=0;
            [client insertText:glyph(shift!=caps ? key-'a'+'A' : key) replacementRange:range];
            return YES;
        }
        uint16_t commit=dubeol_feed(&_block,shift ? key-'a'+'A' : key);
        if (commit) {
            [client insertText:glyph(commit) replacementRange:range];
            range=_implicitRanges ? automatic : client.selectedRange;
        }
    }
    [client setMarkedText:glyph(dubeol_mark(&_block))
           selectionRange:NSMakeRange(1,0) replacementRange:range];
    return YES;
}
@end

// IMK can deactivate the old session after activating a new one. Only the
// focused session owns the indicator. Never pass client or text data to IPC.
static HYModeReporter *reporter;
@implementation HYModeReporter {
    __weak HYComposer *_active;
    BOOL _started, _queued;
}
- (NSString *)mode {
    HYComposer *active=_active;
    return active ? (active.korean ? @"ko" : @"en") : @"idle";
}
- (void)queueUpdate {
    if (!_started || _queued) return;
    _queued=YES;
    dispatch_async(dispatch_get_main_queue(), ^{
        self->_queued=NO;
        [NSDistributedNotificationCenter.defaultCenter
            postNotificationName:@"dev.hanyeong.inputmethod.Lab.mode" object:self.mode
            userInfo:nil deliverImmediately:YES];
    });
}
- (void)activate:(HYComposer *)session {
    _active=session;
    [self queueUpdate];
}
- (void)deactivate:(HYComposer *)session {
    if (_active==session) {
        _active=nil;
        [self queueUpdate];
    }
}
- (void)query:(NSNotification *)note {
    (void)note;
    [self queueUpdate];
}
- (void)start {
    if (_started) return;
    _started=YES;
    [NSDistributedNotificationCenter.defaultCenter
        addObserver:self selector:@selector(query:) name:@"dev.hanyeong.inputmethod.Lab.query"
        object:nil suspensionBehavior:NSNotificationSuspensionBehaviorDeliverImmediately];
}
@end
void HYStartModeReporter(void) {
    reporter=[HYModeReporter new];
    [reporter start];
}

// Each IMK client owns a separate composition. The lab can also use HYComposer directly.
@implementation HYLabController {
    HYComposer *_session;
#ifdef HY_LAB_METRICS
    BOOL _waiting;
    uint64_t _switchTime;
#endif
}
- (instancetype)initWithServer:(IMKServer *)server delegate:(id)delegate client:(id)client {
    self = [super initWithServer:server delegate:delegate client:client];
    if (self) {
        _session=[HYComposer new];
        _session.implicitRanges=YES;
    }
    return self;
}
- (BOOL)korean { return _session.korean; }
- (void)activateServer:(id)sender {
    [super activateServer:sender];
    [reporter activate:_session];
}
- (BOOL)handleEvent:(NSEvent *)event client:(id)sender {
    BOOL before=_session.korean;
#ifdef HY_LAB_METRICS
    uint64_t start=clock_gettime_nsec_np(CLOCK_UPTIME_RAW);
#endif
    BOOL handled=[_session handleEvent:event client:sender];
#ifdef HY_LAB_METRICS
    uint64_t elapsed=clock_gettime_nsec_np(CLOCK_UPTIME_RAW)-start;
    if (before!=_session.korean) {
        _switchTime=elapsed;
        _waiting=YES;
    } else if (_waiting && event.type==NSEventTypeKeyDown) {
        _waiting=NO;
        if (handled && ansiPosition(event.keyCode) && !IsSecureEventInputEnabled()) {
            HYRecordCost(sender,_switchTime,elapsed);
        }
    }
#endif
    if (before!=_session.korean) [reporter activate:_session];
    return handled;
}
- (void)commitComposition:(id)sender {
    [_session commitComposition:sender];
}
- (void)deactivateServer:(id)sender {
    [reporter deactivate:_session];
#ifdef HY_LAB_METRICS
    _waiting=NO;
#endif
    [self commitComposition:self.client];
    [super deactivateServer:sender];
}
@end
