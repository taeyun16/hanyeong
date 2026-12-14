// AppKit은 메인 스레드에서 모델별 초안과 표시만 관리한다.
// 적용 버튼이 보내는 값은 CLI와 같은 문법이며 Rust가 검증하고 저장한다.
#import <AppKit/AppKit.h>

typedef void (*HYSubmit)(const char *);
typedef NSDictionary<NSString *, NSString *> HYRules;
static const CGFloat Height = 610, Width = 870;
static NSRect frame(CGFloat x, CGFloat y, CGFloat w, CGFloat h) {
    return NSMakeRect(x, Height - y - h, w, h);
}

static NSString *caption(NSString *key) {
    static NSDictionary *names;
    if (!names) names = @{
        @"left-control":@"왼쪽 Control", @"right-control":@"오른쪽 Control",
        @"left-shift":@"왼쪽 Shift", @"right-shift":@"오른쪽 Shift",
        @"left-alt":@"왼쪽 Option (Alt)", @"right-alt":@"오른쪽 Option (Alt)",
        @"left-win":@"왼쪽 Command (Win)", @"right-win":@"오른쪽 Command (Win)",
        @"hangul":@"한영 전환", @"fn":@"숫자열 Fn", @"left":@"←", @"right":@"→", @"up":@"↑", @"down":@"↓",
        @"minus":@"−", @"equal":@"=", @"left-bracket":@"[", @"right-bracket":@"]",
        @"backslash":@"\\", @"semicolon":@";", @"quote":@"'", @"grave":@"`",
        @"comma":@",", @"period":@".", @"slash":@"/"
    };
    return names[key] ?: [[key stringByReplacingOccurrencesOfString:@"-" withString:@" "] capitalizedString];
}

static NSString *cap(NSString *key, BOOL pc) {
    if ([key hasSuffix:@"-win"]) return pc ? @"Win" : @"⌘";
    if ([key hasSuffix:@"-alt"]) return pc ? @"Alt" : @"⌥";
    if ([key hasSuffix:@"-control"]) return @"Ctrl";
    if ([key hasSuffix:@"-shift"]) return @"Shift";
    if ([key isEqual:@"hangul"]) return @"한영";
    if ([key isEqual:@"fn"]) return @"Fn";
    if ([key isEqual:@"escape"]) return @"Esc";
    if ([key isEqual:@"backspace"]) return @"⌫";
    return caption(key);
}

// 기본 NSButton의 비활성 창 색상에서도 선택·변경 상태를 구분한다.
@interface HYKey : NSButton
@property BOOL chosen;
@property BOOL mapped;
@end

@implementation HYKey
- (void)drawRect:(NSRect)dirty {
    BOOL focus = self.chosen || self.highlighted;
    NSColor *blue = NSColor.systemBlueColor;
    NSColor *fill = focus ? blue : (_mapped ? [blue colorWithAlphaComponent:0.13] :
        [NSColor.labelColor colorWithAlphaComponent:0.055]);
    NSBezierPath *shape = [NSBezierPath bezierPathWithRoundedRect:NSInsetRect(self.bounds,0.5,0.5)
        xRadius:6 yRadius:6];
    [fill setFill];
    [shape fill];
    [[(self.mapped || focus ? blue : NSColor.labelColor) colorWithAlphaComponent:0.2] setStroke];
    [shape stroke];
    NSMutableParagraphStyle *style = [NSMutableParagraphStyle new];
    style.alignment = NSTextAlignmentCenter;
    style.lineBreakMode = NSLineBreakByTruncatingTail;
    NSDictionary *attributes = @{NSFontAttributeName:self.font, NSParagraphStyleAttributeName:style,
        NSForegroundColorAttributeName:focus ? NSColor.whiteColor : NSColor.labelColor};
    CGFloat h = [self.title containsString:@"\n"] ? 28 : 14;
    [self.title drawInRect:NSMakeRect(2,round((NSHeight(self.bounds)-h)/2),NSWidth(self.bounds)-4,h)
            withAttributes:attributes];
}
@end

static NSTextField *label(NSView *root, NSString *title, NSRect rect, BOOL heading) {
    NSTextField *field = [NSTextField labelWithString:title];
    field.frame = rect;
    field.font = [NSFont systemFontOfSize:heading ? 14 : 12
                                  weight:heading ? NSFontWeightSemibold : NSFontWeightRegular];
    if (!heading) field.textColor = NSColor.secondaryLabelColor;
    field.lineBreakMode = NSLineBreakByTruncatingTail;
    [root addSubview:field];
    return field;
}

static NSButton *button(NSView *view, NSString *title, NSRect rect, id target, SEL action) {
    NSButton *b = [NSButton buttonWithTitle:title target:target action:action];
    b.frame = rect;
    [view addSubview:b];
    return b;
}

// 행을 위에서 아래로 쌓아 목록 길이가 바뀌어도 위쪽 스크롤 기준을 유지한다.
@interface HYChangeList : NSView
@end
@implementation HYChangeList
- (BOOL)isFlipped { return YES; }
@end

@interface HYSettings : NSObject {
    NSWindow *_window;
    NSPopUpButton *_model, *_layout, *_source, *_target;
    NSView *_board;
    NSScrollView *_changes;
    NSMutableDictionary<NSString *, NSButton *> *_ruleButtons, *_removeButtons;
    HYRules *_renderedRules;
    BOOL _boardDirty;
    NSTextField *_note, *_status, *_count, *_deviceInfo;
    NSButton *_assign, *_swap, *_apply, *_reset, *_cancel, *_revert, *_preset;
    NSArray<NSString *> *_catalog;
    NSString *_defaultKey, *_scope, *_snapshot;
    NSMutableDictionary<NSString *, NSString *> *_devices;
    NSMutableDictionary<NSString *, HYRules *> *_saved, *_previous;
    NSMutableDictionary<NSString *, NSMutableDictionary *> *_drafts;
    NSMutableDictionary<NSString *, NSNumber *> *_pc;
    BOOL _saving;
    HYSubmit _submit;
}
- (void)update:(NSString *)models front:(BOOL)front;
- (void)feedback:(BOOL)ok text:(NSString *)text;
- (BOOL)visible;
- (void)close;
@end

@implementation HYSettings
- (NSPopUpButton *)popup:(NSRect)rect action:(SEL)action {
    NSPopUpButton *p = [[NSPopUpButton alloc] initWithFrame:rect pullsDown:NO];
    p.target = self;
    p.action = action;
    [p setAutoenablesItems:NO];
    [_window.contentView addSubview:p];
    return p;
}

- (instancetype)initWithKeys:(NSString *)keys defaultKey:(NSString *)source submit:(HYSubmit)submit {
    if (!(self = [super init])) return nil;
    _catalog = [keys componentsSeparatedByString:@" "];
    _defaultKey = source;
    _submit = submit;
    _devices = [NSMutableDictionary dictionary];
    _drafts = [NSMutableDictionary dictionary];
    _saved = [NSMutableDictionary dictionary];
    _previous = [NSMutableDictionary dictionary];
    _pc = [NSMutableDictionary dictionary];
    _window = [[NSWindow alloc] initWithContentRect:NSMakeRect(0, 0, Width, Height)
        styleMask:NSWindowStyleMaskTitled | NSWindowStyleMaskClosable | NSWindowStyleMaskMiniaturizable
        backing:NSBackingStoreBuffered defer:NO];
    _window.releasedWhenClosed = NO;
    _window.title = @"한영  ·  키보드 설정";
    [_window center];
    NSView *v = _window.contentView;
    label(v, @"키보드", frame(24,21,62,22), YES);
    _model = [self popup:frame(85,15,490,30) action:@selector(chooseModel:)];
    [_model setAccessibilityLabel:@"키보드 선택"];
    _layout = [self popup:frame(598,15,112,30) action:@selector(changeLayout:)];
    [_layout addItemsWithTitles:@[@"Mac 배열", @"PC 배열"]];
    [_layout setAccessibilityLabel:@"키보드 그림의 배열"];
    _preset = button(v, @"PC → Mac 예시", frame(717,14,132,32), self, @selector(preset:));
    _deviceInfo = label(v, @"", frame(25,53,817,20), NO);
    _board = [[NSView alloc] initWithFrame:frame(20,79,830,245)];
    [v addSubview:_board];
    label(v, @"누르는 키", frame(24,345,180,20), YES);
    label(v, @"새 기능", frame(250,345,180,20), YES);
    _source = [self popup:frame(20,369,201,30) action:@selector(changeSource:)];
    [_source setAccessibilityLabel:@"누르는 키"];
    label(v, @"→", frame(226,375,20,22), YES);
    _target = [self popup:frame(246,369,201,30) action:@selector(render)];
    [_target setAccessibilityLabel:@"새 기능"];
    for (NSString *action in @[@"hangul", @"fn"]) {
        [_target addItemWithTitle:caption(action)];
        _target.lastItem.representedObject = action;
    }
    for (NSString *key in _catalog) {
        for (NSPopUpButton *p in @[_source,_target]) {
            [p addItemWithTitle:caption(key)];
            p.lastItem.representedObject = key;
        }
    }
    _assign = button(v, @"이 키만 변경", frame(19,408,138,32), self, @selector(edit:));
    _swap = button(v, @"두 키 맞바꾸기", frame(156,408,141,32), self, @selector(edit:));
    _reset = button(v, @"기본값으로", frame(323,408,126,32), self, @selector(reset:));
    _note = label(v, @"", frame(25,451,420,76), NO);
    _note.lineBreakMode = NSLineBreakByWordWrapping;
    _note.maximumNumberOfLines = 4;
    _count = label(v, @"변경 목록", frame(489,345,200,21), YES);
    label(v, @"× 로 개별 해제", frame(755,347,93,20), NO);
    _changes = [[NSScrollView alloc] initWithFrame:frame(489,369,356,153)];
    _changes.hasVerticalScroller = YES;
    _changes.autohidesScrollers = YES;
    _changes.borderType = NSBezelBorder;
    _changes.documentView = [[HYChangeList alloc] initWithFrame:NSMakeRect(0,0,330,_changes.contentSize.height)];
    _ruleButtons = [NSMutableDictionary dictionary];
    _removeButtons = [NSMutableDictionary dictionary];
    [v addSubview:_changes];
    NSBox *separator = [[NSBox alloc] initWithFrame:frame(23,542,823,1)];
    separator.boxType = NSBoxSeparator;
    [v addSubview:separator];
    _status = label(v, @"", frame(25,559,463,40), NO);
    _status.lineBreakMode = NSLineBreakByWordWrapping;
    _status.maximumNumberOfLines = 2;
    _revert = button(v, @"이전 설정 복원", frame(496,557,135,34), self, @selector(revert:));
    _cancel = button(v, @"변경 취소", frame(631,557,111,34), self, @selector(cancel:));
    _apply = button(v, @"적용", frame(744,557,105,34), self, @selector(apply:));
    _apply.keyEquivalent = @"\r";
    return self;
}

- (BOOL)visible { return _window.isVisible; }
- (void)close { [_window close]; }
- (NSMutableDictionary *)draft { return _scope ? _drafts[_scope] : nil; }
- (HYRules *)defaults { return @{_defaultKey:@"hangul"}; }

- (void)update:(NSString *)models front:(BOOL)front {
    if (!_saving && ![_snapshot isEqual:models]) {
        _snapshot = [models copy];
        [_devices removeAllObjects];
        for (NSString *line in [models componentsSeparatedByString:@"\n"]) {
            NSArray *parts = [line componentsSeparatedByString:@"\t"];
            if (parts.count != 3) continue;
            NSString *scope = parts[0];
            _devices[scope] = parts[1];
            if (_drafts[scope]) continue;
            NSMutableDictionary *rules = [NSMutableDictionary dictionary];
            for (NSString *assignment in [parts[2] componentsSeparatedByString:@","]) {
                NSArray *pair = [assignment componentsSeparatedByString:@"="];
                if (pair.count == 2) rules[pair.firstObject] = pair.lastObject;
            }
            _saved[scope] = [rules copy];
            _drafts[scope] = rules;
            _pc[scope] = @(![scope isEqual:@"internal"]);
        }
        // 연결 해제 중에도 미완성 편집을 버리지 않는다.
        for (NSString *scope in _drafts.allKeys) {
            if (!_devices[scope] && ![_drafts[scope] isEqual:_saved[scope]]) _devices[scope] = @"";
            if (!_devices[scope]) {
                [_drafts removeObjectForKey:scope];
                [_saved removeObjectForKey:scope];
                [_previous removeObjectForKey:scope];
                [_pc removeObjectForKey:scope];
            }
        }
        [_model removeAllItems];
        for (NSString *scope in [_devices.allKeys sortedArrayUsingSelector:@selector(compare:)]) {
            NSString *name = _devices[scope].length ? _devices[scope] : @"연결 대기";
            NSString *identifier = [scope isEqual:@"internal"] ? @"내장" : scope;
            [_model addItemWithTitle:[NSString stringWithFormat:@"%@   (%@)", name, identifier]];
            _model.lastItem.representedObject = scope;
        }
        if (_scope && _devices[_scope]) [_model selectItemAtIndex:[_model indexOfItemWithRepresentedObject:_scope]];
        if (!_model.numberOfItems) [_model addItemWithTitle:@"식별할 수 있는 키보드가 없습니다"];
        if (![_scope isEqual:_model.selectedItem.representedObject]) [self chooseModel:nil];
        else [self render];
    }
    if (front) {
        // Rust 릴리스의 -nodefaultlibs 링크에서 Clang의 버전 검사 런타임을 요구하지 않는다.
        if ([NSApp respondsToSelector:@selector(activate)]) [NSApp performSelector:@selector(activate)];
        else [NSApp activateIgnoringOtherApps:YES];
        [_window makeKeyAndOrderFront:nil];
    }
}

- (void)chooseModel:(id)sender {
    _scope = _model.selectedItem.representedObject;
    [_changes.documentView scrollPoint:NSZeroPoint];
    [_layout selectItemAtIndex:(_scope && _pc[_scope].boolValue) ? 1 : 0];
    for (NSControl *c in @[_source,_target,_layout,_preset]) c.enabled = _scope != nil;
    _deviceInfo.stringValue = !_scope ? @"키보드를 연결한 뒤 메뉴에서 설정을 다시 여세요." :
        ([_scope isEqual:@"internal"] ? @"내장 키보드에만 적용됩니다." :
        @"동일한 모델 ID의 외장 키보드는 설정을 공유합니다. 그림은 표준 배열 예시입니다.");
    [self buildBoard];
    [self select:@"left-control"];
}

- (void)changeLayout:(id)sender {
    if (!_scope) return;
    _pc[_scope] = @(_layout.indexOfSelectedItem == 1);
    [self buildBoard];
    [self render];
}

- (void)buildBoard {
    _boardDirty = YES;
    for (NSView *view in _board.subviews.copy) [view removeFromSuperview];
    if (!_scope) return;
    NSArray *rows = @[
        @"escape f1 f2 f3 f4 f5 f6 f7 f8 f9 f10 f11 f12",
        @"grave 1 2 3 4 5 6 7 8 9 0 minus equal backspace:2",
        @"tab:1.5 q w e r t y u i o p left-bracket right-bracket backslash:1.5",
        @"caps-lock:1.9 a s d f g h j k l semicolon quote return:2.1",
        @"left-shift:2.3 z x c v b n m comma period slash right-shift:2.7",
        _pc[_scope].boolValue ?
        @"left-control:1.4 left-win:1.4 left-alt:1.4 space:5.2 right-alt:1.4 right-win:1.4 menu:1.4 right-control:1.4" :
        @"left-control:1.4 left-alt:1.4 left-win:1.6 space:5 right-win:1.6 right-alt:1.4 left up down right"
    ];
    CGFloat y = 245;
    for (NSString *line in rows) {
        NSArray *entries = [line componentsSeparatedByString:@" "];
        CGFloat units = 0;
        for (NSString *entry in entries) {
            NSArray *parts = [entry componentsSeparatedByString:@":"];
            units += parts.count == 2 ? [parts.lastObject doubleValue] : 1;
        }
        y -= 41;
        CGFloat x = 0;
        for (NSString *entry in entries) {
            NSArray *parts = [entry componentsSeparatedByString:@":"];
            CGFloat w = 830 * (parts.count == 2 ? [parts.lastObject doubleValue] : 1) / units;
            HYKey *b = [[HYKey alloc] initWithFrame:NSMakeRect(round(x)+2,y+2,round(w)-4,37)];
            b.target = self;
            b.action = @selector(key:);
            b.bordered = NO;
            [_board addSubview:b];
            b.identifier = parts.firstObject;
            b.font = [NSFont systemFontOfSize:11 weight:NSFontWeightMedium];
            x += w;
        }
    }
}

- (void)key:(NSButton *)sender { [self select:sender.identifier]; }
- (void)select:(NSString *)key {
    [_source selectItemAtIndex:[_source indexOfItemWithRepresentedObject:key]];
    [self changeSource:nil];
}
- (void)changeSource:(id)sender {
    NSString *key = _source.selectedItem.representedObject;
    [_target selectItemAtIndex:[_target indexOfItemWithRepresentedObject:self.draft[key] ?: key]];
    [self render];
}

- (void)showChanges {
    HYRules *draft = self.draft;
    _count.stringValue = [NSString stringWithFormat:@"변경 목록 · %lu", (unsigned long)draft.count];
    NSView *list = _changes.documentView;
    CGFloat height = MAX(_changes.contentSize.height, draft.count * 30);
    CGFloat y = 0;
    for (NSString *src in _catalog) {
        NSButton *row = _ruleButtons[src], *remove = _removeButtons[src];
        if (!draft[src]) {
            if (row) {
                [row removeFromSuperview];
                [remove removeFromSuperview];
                [_ruleButtons removeObjectForKey:src];
                [_removeButtons removeObjectForKey:src];
            }
            continue;
        }
        if (!row) {
            row = button(list,@"",NSMakeRect(9,y,282,30),self,@selector(key:));
            row.bordered = NO;
            row.alignment = NSTextAlignmentLeft;
            row.identifier = src;
            row.font = [NSFont systemFontOfSize:12];
            remove = button(list,@"×",NSMakeRect(292,y,35,30),self,@selector(remove:));
            remove.bordered = NO;
            remove.identifier = src;
            _ruleButtons[src] = row;
            _removeButtons[src] = remove;
        } else if (row.frame.origin.y != y) {
            [row setFrameOrigin:NSMakePoint(9,y)];
            [remove setFrameOrigin:NSMakePoint(292,y)];
        }
        if (![draft[src] isEqual:_renderedRules[src]]) {
            row.title = [NSString stringWithFormat:@"%@  →  %@",caption(src),caption(draft[src])];
            [remove setAccessibilityLabel:[row.title stringByAppendingString:@" 해제"]];
        }
        y += 30;
    }
    if (list.frame.size.height != height) [list setFrameSize:NSMakeSize(330,height)];
}

- (void)render {
    if (_saving) return;
    HYRules *rules = self.draft ?: @{};
    NSString *src = _source.selectedItem.representedObject, *dst = _target.selectedItem.representedObject;
    BOOL same = [src isEqual:dst], language = [dst isEqual:@"hangul"];
    BOOL function = [dst isEqual:@"fn"];
    BOOL dirty = _scope && ![rules isEqual:_saved[_scope]];
    BOOL valid = [rules.allValues containsObject:@"hangul"] && rules.count <= 64;
    _assign.enabled = _scope && ![(rules[src] ?: src) isEqual:dst];
    _swap.enabled = _scope && !language && !function && !same && (_assign.enabled || ![rules[dst] isEqual:src]);
    _reset.enabled = _scope && ![rules isEqual:self.defaults];
    _cancel.enabled = dirty;
    _apply.enabled = dirty && valid;
    _revert.enabled = _scope && _previous[_scope] && !dirty;
    _note.stringValue = @"";
    _status.stringValue = !_scope ? @"기기 정보를 기다리고 있습니다." :
        !valid ? @"한영 키 하나를 지정하고 변경 목록을 64개 이내로 맞춰 주세요." :
        dirty ? @"적용을 누르면 이 모델의 설정이 바뀝니다." :
        _devices[_scope].length ? @"저장된 설정입니다." : @"이 모델을 연결하면 적용됩니다.";
    if (_scope) {
        NSString *old = [rules allKeysForObject:@"hangul"].firstObject;
        if (function) {
            _note.stringValue = @"이 키를 누른 채 1~9를 누르면 F1~F9로 동작합니다.\n0은 F10, −는 F11, =는 F12입니다.\n단독으로 누르면 아무 동작도 하지 않습니다.\n누르는 동안 다른 키보드의 숫자열에도 적용됩니다.";
        } else if (language && old && ![old isEqual:src]) {
            _note.stringValue = [NSString stringWithFormat:@"한영 전환 키 이동   %@ → %@",caption(old),caption(src)];
        } else if (!same && !language && [rules[src] isEqual:dst]) {
            _note.stringValue = [NSString stringWithFormat:@"지정한 키   %@ → %@\n맞바꾸면 추가로   %@ → %@",
                caption(src),caption(dst),caption(dst),caption(src)];
        } else if (!same && !language) {
            _note.stringValue = [NSString stringWithFormat:@"%@   ·   %@ → %@\n맞바꾸면 %@   ·   %@ → %@",
                caption(src),caption(rules[src] ?: src),caption(dst),
                caption(dst),caption(rules[dst] ?: dst),caption(src)];
        } else {
            _note.stringValue = @"그림이나 목록에서 키를 선택하세요. 목록에서 이름을 입력해 찾을 수도 있습니다.";
        }
        NSSet *outputs = [NSSet setWithArray:rules.allValues];
        for (NSString *modifier in @[@"control",@"win",@"shift",@"alt"]) {
            NSString *l = [@"left-" stringByAppendingString:modifier], *r = [@"right-" stringByAppendingString:modifier];
            if (rules[l] && rules[r] && ![outputs containsObject:l] && ![outputs containsObject:r]) {
                _status.stringValue = [NSString stringWithFormat:@"주의 · %@ 및 오른쪽 키의 원래 기능을 쓸 수 없게 됩니다.",caption(l)];
                break;
            }
        }
    }
    BOOL changed = ![_renderedRules isEqual:rules];
    BOOL hasFn = [rules.allValues containsObject:@"fn"];
    BOOL redraw = _boardDirty || (changed && hasFn != [_renderedRules.allValues containsObject:@"fn"]);
    NSArray *row = hasFn ?
        @[@"1",@"2",@"3",@"4",@"5",@"6",@"7",@"8",@"9",@"0",@"minus",@"equal"] : @[];
    for (HYKey *b in _board.subviews) {
        NSString *key = b.identifier, *to = rules[key];
        BOOL chosen = [key isEqual:src];
        if (chosen != b.chosen) {
            b.chosen = chosen;
            b.needsDisplay = YES;
        }
        if (!redraw && (!changed || (to ? [to isEqual:_renderedRules[key]] : !_renderedRules[key]))) continue;
        NSString *text = cap(key,_pc[_scope].boolValue);
        if (to) {
            NSString *target = [to isEqual:@"caps-lock"] ? @"⇪" : cap(to, NO);
            text = [NSString stringWithFormat:@"%@\n→ %@",text,target];
        }
        NSUInteger idx = [row indexOfObject:to ?: key];
        NSString *access = [NSString stringWithFormat:@"%@ → %@",caption(key),caption(to ?: key)];
        if (idx != NSNotFound) {
            NSString *fn = [NSString stringWithFormat:@"F%lu", (unsigned long)idx+1];
            text = [text stringByAppendingFormat:to ? @" · %@" : @"\n%@",fn];
            access = [access stringByAppendingFormat:@", Fn과 함께 %@",fn];
        }
        b.title = text;
        b.mapped = to != nil;
        b.needsDisplay = YES;
        [b setAccessibilityLabel:access];
    }
    _boardDirty = NO;
    if (changed) {
        [self showChanges];
        _renderedRules = [rules copy];
    }
}

- (void)edit:(id)sender {
    NSString *src = _source.selectedItem.representedObject, *dst = _target.selectedItem.representedObject;
    if ([dst isEqual:@"hangul"] || [dst isEqual:@"fn"]) [self.draft removeObjectsForKeys:[self.draft allKeysForObject:dst]];
    if ([src isEqual:dst]) [self.draft removeObjectForKey:src];
    else self.draft[src] = dst;
    if (sender == _swap) self.draft[dst] = src;
    [self render];
}
- (void)remove:(NSButton *)sender {
    [self.draft removeObjectForKey:sender.identifier];
    [self select:sender.identifier];
}
- (void)preset:(id)sender {
    [self.draft addEntriesFromDictionary:@{@"left-alt":@"left-win",@"left-win":@"left-alt"}];
    [self.draft removeObjectsForKeys:[self.draft allKeysForObject:@"hangul"]];
    self.draft[@"right-alt"] = @"hangul";
    self.draft[@"right-win"] = @"right-alt";
    [self changeSource:nil];
}
- (void)reset:(id)sender {
    _drafts[_scope] = [self.defaults mutableCopy];
    [self changeSource:nil];
}
- (void)cancel:(id)sender {
    _drafts[_scope] = [_saved[_scope] mutableCopy];
    [self changeSource:nil];
}
- (void)revert:(id)sender {
    _drafts[_scope] = [_previous[_scope] mutableCopy];
    [self changeSource:nil];
    [self apply:nil];
}
// 비동기 저장 중에는 대상 모델과 초안을 고정한다. 창을 닫거나 이동하는 것은 허용한다.
- (void)setSaving:(BOOL)saving {
    _saving = saving;
    for (NSControl *control in @[_model,_layout,_preset,_source,_target,_assign,_swap,
                                  _reset,_cancel,_apply,_revert]) control.enabled = !saving;
    for (NSControl *key in _board.subviews) key.enabled = !saving;
    for (NSControl *row in _changes.documentView.subviews) row.enabled = !saving;
    if (saving) _status.stringValue = @"키보드 설정을 적용하고 저장하는 중입니다…";
}

- (void)apply:(id)sender {
    if (_saving || !_apply.enabled) return;
    NSMutableString *text = [_scope mutableCopy];
    for (NSString *key in _catalog) {
        NSString *dst = self.draft[key];
        if (dst) [text appendFormat:@",%@=%@",key,dst];
    }
    [self setSaving:YES];
    _submit(text.UTF8String);
}
- (void)feedback:(BOOL)ok text:(NSString *)text {
    if (!_saving) return;
    [self setSaving:NO];
    if (ok) {
        _previous[_scope] = _saved[_scope];
        _saved[_scope] = [self.draft copy];
    }
    [self render];
    _status.stringValue = text ?: (ok ? @"저장했습니다." : @"설정을 저장하지 못했습니다.");
}
@end

static HYSettings *editor;
void hy_settings_open(NSString *names, NSString *models, NSString *defaultKey, HYSubmit submit, bool front) {
    if (!editor) editor = [[HYSettings alloc] initWithKeys:names defaultKey:defaultKey submit:submit];
    [editor update:models front:front];
}
bool hy_settings_visible(void) { return editor.visible; }
void hy_settings_result(bool ok, NSString *message) { [editor feedback:ok text:message]; }
void hy_settings_close(void) { [editor close]; editor = nil; }
