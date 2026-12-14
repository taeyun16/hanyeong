// 실제 HID와 사용자 설정에 접근하지 않는 AppKit 확인용. 실행 방법은 docs/keyboard-settings.md.
#import "../crates/hanyeong-mac/src/Settings.m"

static NSString *sent;
static BOOL simulateSuccess, deferResult;
static NSUInteger submits;
static void save(const char *text) {
    ++submits;
    sent = [NSString stringWithUTF8String:text];
    if (deferResult) return;
    hy_settings_result(simulateSuccess, simulateSuccess ? @"이 키보드에 적용하고 저장했습니다." : @"테스트 실패");
}

static NSButton *ruleButton(NSView *list, NSString *key, SEL action) {
    for (NSButton *b in list.subviews) {
        if ([b.identifier isEqual:key] && b.action == action) return b;
    }
    return nil;
}

static void checkChanges(NSPopUpButton *target) {
    NSScrollView *changes = [editor valueForKey:@"changes"];
    NSView *list = changes.documentView;
    NSButton *alt = ruleButton(list, @"left-alt", @selector(key:));
    NSButton *remove = ruleButton(list, @"left-alt", @selector(remove:));
    assert(alt && remove && [alt.title containsString:@"Command"]);
    [list scrollPoint:NSMakePoint(0, 15)];
    NSPoint origin = changes.contentView.bounds.origin;
    assert(origin.y > 0);
    [editor key:alt];
    [target selectItemAtIndex:[target indexOfItemWithRepresentedObject:@"escape"]];
    [editor render];
    assert(changes.documentView == list && ruleButton(list, @"left-alt", @selector(key:)) == alt);
    assert(NSEqualPoints(changes.contentView.bounds.origin, origin));
    assert([alt.title containsString:@"Command"]);
    NSButton *other = ruleButton(list, @"right-alt", @selector(key:));
    [editor edit:[editor valueForKey:@"assign"]];
    assert([alt.title containsString:@"Escape"] && [remove.accessibilityLabel containsString:@"Escape"]);
    assert(other && ruleButton(list, @"right-alt", @selector(key:)) == other);
    assert(NSEqualPoints(changes.contentView.bounds.origin, origin));
    [editor remove:remove];
    assert(!alt.superview && !remove.superview);
    [editor cancel:nil];
    assert([ruleButton(list, @"left-alt", @selector(key:)).title containsString:@"Command"]);
    assert(list.subviews.count == 2 * editor.draft.count);
}

int main(int argc, const char *argv[]) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        NSString *devices = @"08ac:0301\tREALFORCE_2 · Bluetooth Low Energy\tleft-alt=left-win,left-win=left-alt,right-alt=hangul,right-win=right-alt\ninternal\tMacBook Pro\tright-win=hangul\n";
        NSString *names = @"left-control right-control left-alt left-win right-alt right-win caps-lock escape a b menu 1 0 minus equal";
        hy_settings_open(names, devices, @"right-win", save, false);
        NSWindow *win = [editor valueForKey:@"window"];
        NSPopUpButton *target = [editor valueForKey:@"target"];
        NSInteger idx = [target indexOfItemWithRepresentedObject:@"caps-lock"];
        assert(idx >= 0);
        [target selectItemAtIndex:idx];
        [editor render];
        [editor edit:[editor valueForKey:@"swap"]];
        deferResult = YES;
        [editor apply:nil];
        assert(![[editor valueForKey:@"apply"] isEnabled]);
        assert(![[editor valueForKey:@"model"] isEnabled]);
        assert(![[[editor valueForKey:@"board"] subviews].firstObject isEnabled]);
        [editor update:@"" front:NO];
        [editor apply:nil];
        assert(submits == 1 && [editor.draft[@"left-control"] isEqual:@"caps-lock"]);
        deferResult = NO;
        hy_settings_result(false, @"테스트 실패");
        assert([[editor valueForKey:@"apply"] isEnabled] && [[editor valueForKey:@"model"] isEnabled]);
        simulateSuccess = YES;
        [editor apply:nil];
        assert([sent containsString:@"caps-lock=left-control"]);
        assert([sent containsString:@"left-control=caps-lock"]);
        [editor revert:nil];
        assert(![sent containsString:@"left-control=caps-lock"]);
        [editor select:@"left-control"];
        [target selectItemAtIndex:idx];
        [editor edit:[editor valueForKey:@"assign"]];
        [editor apply:nil];
        assert([sent containsString:@"left-control=caps-lock"] && ![sent containsString:@"caps-lock=left-control"]);
        NSInteger fn = [target indexOfItemWithRepresentedObject:@"fn"];
        assert(fn >= 0);
        for (NSString *key in @[@"right-control", @"menu"]) {
            [editor select:key];
            [target selectItemAtIndex:fn];
            [editor render];
            assert(![[editor valueForKey:@"swap"] isEnabled]);
            [editor edit:[editor valueForKey:@"assign"]];
        }
        assert(!editor.draft[@"right-control"]);
        [editor apply:nil];
        assert([sent containsString:@"menu=fn"] && [sent containsString:@"right-alt=hangul"]);
        NSUInteger hints = 0;
        for (HYKey *key in [[editor valueForKey:@"board"] subviews]) {
            if ([key.title containsString:@"\nF"]) hints++;
            if ([key.identifier isEqual:@"equal"]) assert([key.title hasSuffix:@"F12"]);
        }
        assert(hints == 12);
        if (argc == 2) {
            NSView *v = win.contentView;
            NSBitmapImageRep *image = [v bitmapImageRepForCachingDisplayInRect:v.bounds];
            [win displayIfNeeded];
            [NSGraphicsContext saveGraphicsState];
            NSGraphicsContext *ctx = [NSGraphicsContext graphicsContextWithBitmapImageRep:image];
            NSGraphicsContext.currentContext = ctx;
            [NSColor.windowBackgroundColor setFill];
            NSRectFill(v.bounds);
            [v displayRectIgnoringOpacity:v.bounds inContext:ctx];
            [NSGraphicsContext restoreGraphicsState];
            NSData *png = [image representationUsingType:NSBitmapImageFileTypePNG properties:@{}];
            if (![png writeToFile:[NSString stringWithUTF8String:argv[1]] atomically:YES]) return 1;
        }
        checkChanges(target);
        [editor revert:nil];
        assert(![sent containsString:@"=fn"]);
        for (HYKey *key in [[editor valueForKey:@"board"] subviews]) assert(![key.title containsString:@"\nF"]);
        NSPopUpButton *model = [editor valueForKey:@"model"];
        [model selectItemAtIndex:[model indexOfItemWithRepresentedObject:@"internal"]];
        [editor chooseModel:nil];
        assert(!editor.draft[@"left-control"]);
        NSScrollView *changes = [editor valueForKey:@"changes"];
        assert([changes.documentView subviews].count == 2);
        assert([ruleButton(changes.documentView, @"right-win", @selector(key:)).title containsString:@"한영"]);
        [editor preset:nil];
        assert([editor.draft[@"right-alt"] isEqual:@"hangul"]);
        [editor cancel:nil];
        assert([editor.draft[@"right-win"] isEqual:@"hangul"]);
        [editor key:[[[editor valueForKey:@"board"] subviews] firstObject]];
        assert([[[editor valueForKey:@"source"] selectedItem].representedObject isEqual:@"escape"]);
        [editor reset:nil];
        [editor update:@"" front:NO];
        assert(![[editor valueForKey:@"apply"] isEnabled]);
        hy_settings_close();
        printf("PASS\n");
    }
}
