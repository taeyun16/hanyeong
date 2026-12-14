// Isolated NSTextInputClient contract check. No registered input method or event tap.
// The two fixed preedit strings are test fixtures, not a Hangul composition engine.
#import <AppKit/AppKit.h>

@interface Session : NSObject
@property(nonatomic) BOOL korean;
@property(nonatomic,copy) NSString *pending;
@property(nonatomic,strong) id<NSTextInputClient> client;
- (void)mark:(NSString *)preedit;
- (void)commit;
- (void)toggle;
- (void)latin:(NSString *)text;
@end

@implementation Session
- (void)mark:(NSString *)preedit {
    assert(_korean);
    NSRange replace = _pending ? _client.markedRange : _client.selectedRange;
    assert(replace.location!=NSNotFound);
    [_client setMarkedText:preedit selectedRange:NSMakeRange(preedit.length,0) replacementRange:replace];
    self.pending=preedit;
}
- (void)commit {
    if (!_pending) return;
    // An application may already have ended composition, e.g. after a click.
    if (_client.hasMarkedText) [_client insertText:_pending replacementRange:_client.markedRange];
    self.pending=nil;
}
- (void)toggle {
    [self commit];
    _korean=!_korean;
}
- (void)latin:(NSString *)text {
    assert(!_korean && !_pending);
    [_client insertText:text replacementRange:_client.selectedRange];
}
@end

static Session *session(void) {
    Session *s=[Session new];
    NSTextView *v=[[NSTextView alloc] initWithFrame:NSMakeRect(0,0,300,80)];
    v.richText=NO;
    v.allowsUndo=NO;
    s.client=v;
    return s;
}
static unsigned checks;
static void check(Session *s,NSString *expected,BOOL marked) {
    NSTextView *v=(NSTextView *)s.client;
    assert([v.string isEqual:expected]);
    assert(v.hasMarkedText==marked);
    checks++;
}
int main(void) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        Session *a=session(),*b=session();
        [a toggle];
        [a mark:@"ㄱ"]; check(a,@"ㄱ",YES);
        [a mark:@"가"]; check(a,@"가",YES);
        [b latin:@"r"]; check(b,@"r",NO);
        check(a,@"가",YES);
        [a toggle]; check(a,@"가",NO);
        [a latin:@"r"]; [a latin:@"k"]; check(a,@"가rk",NO);
        [a toggle]; [a mark:@"ㄱ"]; [a toggle]; [a latin:@"k"];
        check(a,@"가rkㄱk",NO);
        [a toggle]; [a toggle]; check(a,@"가rkㄱk",NO);
        NSTextView *v=(NSTextView *)a.client;
        [v setSelectedRange:NSMakeRange(1,2)];
        [a toggle]; [a mark:@"ㄱ"]; [a mark:@"가"]; [a commit]; [a commit];
        check(a,@"가가ㄱk",NO);
        [a mark:@"ㄱ"]; [v unmarkText]; [a toggle];
        check(a,@"가가ㄱㄱk",NO);
        check(b,@"r",NO);
        printf("PASS %u AppKit text and marked-range checks\n",checks);
    }
    return 0;
}
