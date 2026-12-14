#import <AppKit/AppKit.h>
#import <InputMethodKit/InputMethodKit.h>

@protocol HYProcessor <NSObject>
@property(nonatomic,readonly) BOOL korean;
- (BOOL)handleEvent:(NSEvent *)event client:(id)sender;
- (void)commitComposition:(id)sender;
@end

@interface HYComposer : NSObject <HYProcessor>
@property(nonatomic,readonly) BOOL korean;
@end

@interface HYLabController : IMKInputController <HYProcessor>
@end

// The system IME owns one reporter. The local Composer demo never starts it.
@interface HYModeReporter : NSObject
- (void)activate:(HYComposer *)session;
- (void)deactivate:(HYComposer *)session;
- (NSString *)mode;
- (void)start;
@end

void HYStartModeReporter(void);

// IMKTextInput uses selectionRange: whereas NSTextInputClient uses selectedRange:.
@protocol HYTextClient <NSObject>
- (NSRange)selectedRange;
- (NSRange)markedRange;
- (void)insertText:(id)t replacementRange:(NSRange)r;
- (void)setMarkedText:(id)t selectionRange:(NSRange)s replacementRange:(NSRange)r;
@end

@interface HYLabClient : NSObject <HYTextClient>
@property(nonatomic,weak) NSTextView *view;
@end
