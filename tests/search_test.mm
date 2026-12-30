// Checks the search in the app window, with the controls that a user has.
//
//   search-test [--old | <folder for pictures of the window>]
//
// --old stands for a macOS before 11, where there must be no search. It says
// nothing on Apple silicon, where the oldest macOS is 11.
#import "MDQPageView.h"
#import "SearchBar.h"

static int failures = 0;
static BOOL old = NO;

#ifdef __x86_64__
// @available asks this function. Here, it stands in for the one of the compiler.
extern "C" int32_t __isPlatformVersionAtLeast(uint32_t, uint32_t major, uint32_t minor, uint32_t) {
    NSOperatingSystemVersion version = old ? NSOperatingSystemVersion{10, 15, 7} : NSProcessInfo.processInfo.operatingSystemVersion;
    return version.majorVersion > major || (version.majorVersion == major && version.minorVersion >= minor);
}
#endif

static void check(BOOL ok, NSString *what) {
    printf("%s %s\n", ok ? "ok  " : "FAIL", what.UTF8String);
    if (!ok) failures++;
}

static BOOL waitUntil(NSTimeInterval seconds, BOOL (^done)(void)) {
    NSDate *end = [NSDate dateWithTimeIntervalSinceNow:seconds];
    while (!done() && end.timeIntervalSinceNow > 0) [NSRunLoop.currentRunLoop runMode:NSDefaultRunLoopMode beforeDate:[NSDate dateWithTimeIntervalSinceNow:0.02]];
    return done();
}

static id evaluate(WKWebView *view, NSString *script) {
    __block id result = nil;
    __block BOOL done = NO;
    [view evaluateJavaScript:script completionHandler:^(id value, NSError *error) { result = value ?: error; done = YES; }];
    waitUntil(10, ^{ return done; });
    return result;
}

static NSView *find(NSView *root, BOOL (^test)(NSView *)) {
    if (test(root)) return root;
    for (NSView *view in root.subviews)
        if (NSView *found = find(view, test)) return found;
    return nil;
}

// A window as the app makes it, and what a user does with it.
@interface Reader : NSObject
@property NSWindow *window;
@property MDQPageView *page;
@end

@implementation Reader
- (instancetype)initWithFile:(NSURL *)url {
    self = [super init];
    _window = [[NSWindow alloc] initWithContentRect:NSMakeRect(0, 0, 860, 600)
                                          styleMask:NSWindowStyleMaskTitled | NSWindowStyleMaskClosable | NSWindowStyleMaskMiniaturizable | NSWindowStyleMaskResizable
                                            backing:NSBackingStoreBuffered
                                              defer:NO];
    _window.releasedWhenClosed = NO;
    _window.title = url.lastPathComponent;
    _window.minSize = NSMakeSize(320, 240);
    _page = [[MDQPageView alloc] initWithFrame:NSMakeRect(0, 0, 860, 600)];
    _window.contentView = _page;
    MDQAddSearch(_window, _page);
    [self load:url];
    return self;
}
- (void)load:(NSURL *)url {
    __block BOOL done = NO;
    [_page loadURL:url completion:^(NSError *error) { done = YES; check(!error, [url.lastPathComponent stringByAppendingString:@" loads"]); }];
    waitUntil(20, ^{ return done; });
}
- (NSView *)control:(NSString *)label {
    for (NSTitlebarAccessoryViewController *part in _window.titlebarAccessoryViewControllers)
        if (NSView *found = find(part.view, ^(NSView *view) { return [view.accessibilityLabel isEqualToString:label]; })) return found;
    return nil;
}
- (void)press:(NSString *)label { [(NSButton *)[self control:label] performClick:nil]; }
- (NSSearchField *)field { return (NSSearchField *)[self control:@"Search text"]; }
- (BOOL)open { return _window.titlebarAccessoryViewControllers.lastObject.hidden == NO; }
- (BOOL)fieldHasFocus { return self.field.currentEditor && _window.firstResponder == self.field.currentEditor; }
- (void)type:(NSString *)text {
    NSTextView *editor = (NSTextView *)self.field.currentEditor;
    [editor insertText:text replacementRange:NSMakeRange(0, editor.string.length)];
}
- (void)key:(SEL)command { [self.field.currentEditor doCommandBySelector:command]; }
- (BOOL)saysNotFound {
    for (NSView *view in self.field.superview.subviews)
        if ([view isKindOfClass:NSTextField.class] && [((NSTextField *)view).stringValue isEqualToString:@"Not found"]) return !view.hidden;
    return NO;
}
- (NSString *)marked { return evaluate(_page.webView, @"getSelection().toString()"); }
// The number of the marked place among all places of the text, or -1.
- (int)place {
    return [evaluate(_page.webView,
        @"(() => { const s = getSelection(); if (!s.rangeCount || s.isCollapsed) return -1; const r = document.createRange(); r.setStart(document.body, 0);"
         "r.setEnd(s.getRangeAt(0).startContainer, s.getRangeAt(0).startOffset); return r.toString().toLowerCase().split(s.toString().toLowerCase()).length - 1 })()") intValue];
}
- (BOOL)reaches:(int)place { return waitUntil(5, ^{ return (BOOL)([self place] == place); }); }
- (BOOL)marks:(NSString *)text { return waitUntil(5, ^{ return [[self marked] isEqualToString:text]; }); }
- (BOOL)inSight {
    return waitUntil(5, ^{ return [evaluate(self.page.webView, @"(() => { const r = getSelection().getRangeAt(0).getBoundingClientRect(); return r.height > 0 && r.top >= 0 && r.bottom <= innerHeight })()") boolValue]; });
}
// The whole window, title bar included, without the screen.
- (void)draw:(NSString *)path {
    waitUntil(0.6, ^{ return NO; });
    NSView *frame = _window.contentView.superview;
    NSBitmapImageRep *bitmap = [frame bitmapImageRepForCachingDisplayInRect:frame.bounds];
    [frame cacheDisplayInRect:frame.bounds toBitmapImageRep:bitmap];
    __block NSImage *web = nil;
    __block BOOL done = NO;
    [_page.webView takeSnapshotWithConfiguration:nil completionHandler:^(NSImage *image, NSError *) { web = image; done = YES; }];
    waitUntil(10, ^{ return done; });
    [NSGraphicsContext saveGraphicsState];
    NSGraphicsContext.currentContext = [NSGraphicsContext graphicsContextWithBitmapImageRep:bitmap];
    [web drawInRect:[_page convertRect:_page.bounds toView:frame]];
    [NSGraphicsContext restoreGraphicsState];
    [[bitmap representationUsingType:NSBitmapImageFileTypePNG properties:@{}] writeToFile:path atomically:YES];
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        old = argc > 1 && !strcmp(argv[1], "--old");
        [NSApplication sharedApplication];
        NSURL *work = [NSURL fileURLWithPath:[NSTemporaryDirectory() stringByAppendingPathComponent:NSUUID.UUID.UUIDString]];
        [NSFileManager.defaultManager createDirectoryAtURL:work withIntermediateDirectories:YES attributes:nil error:nil];
        NSURL * (^file)(NSString *, NSString *) = ^(NSString *name, NSString *text) {
            NSURL *url = [work URLByAppendingPathComponent:name];
            [text writeToURL:url atomically:YES encoding:NSUTF8StringEncoding error:nil];
            return url;
        };
        NSMutableString *filler = [NSMutableString string];
        for (int i = 0; i < 60; i++) [filler appendString:@"Some other text.\n\n"];
        NSURL *first = file(@"first.md", [NSString stringWithFormat:
            @"# Lantern\n\nA lantern and a **lan**tern.\n\n| a | b |\n|---|---|\n| x | tablecell |\n\n```c\nint in_the_code = 1;\n```\n\n"
             "Ağaç üşür, ıslak ördek çok güzel. İstanbul.\n\n%@The last lantern.\n", filler]);

        if (old) {
#ifdef __x86_64__
            Reader *reader = [[Reader alloc] initWithFile:first];
            check(reader.window.titlebarAccessoryViewControllers.count == 0, @"before macOS 11, there is no search");
#else
            printf("skip Apple silicon has no macOS before 11\n");
#endif
            [NSFileManager.defaultManager removeItemAtURL:work error:nil];
            return failures ? 1 : 0;
        }

        Reader *reader = [[Reader alloc] initWithFile:first];
        check([reader control:@"Search"] && !reader.open, @"there is a button, and the bar is closed");
        [reader press:@"Search"];
        check(reader.open && reader.fieldHasFocus, @"the button opens the bar, and the field has the focus");
        [reader key:@selector(insertNewline:)];
        waitUntil(0.3, ^{ return NO; });
        check([reader place] == -1 && !reader.saysNotFound, @"an empty text does nothing");

        [reader type:@"lan"];
        check([reader reaches:0] && [reader.marked isEqualToString:@"Lan"], @"finds while typing, whatever the case");
        [reader type:@"lantern"];
        check([reader reaches:0] && [reader marks:@"Lantern"], @"a longer text starts at the top again");
        check(reader.fieldHasFocus, @"the field keeps the focus");
        [reader press:@"Next match"];
        check([reader reaches:1], @"next");
        [reader key:@selector(insertNewline:)];
        check([reader reaches:2] && [reader marks:@"lantern"], @"Return finds the next one, across bold text");
        [reader press:@"Next match"];
        check([reader reaches:3] && reader.inSight, @"the page scrolls to the last one");
        [reader press:@"Next match"];
        check([reader reaches:0] && reader.inSight, @"goes on at the top");
        [reader press:@"Previous match"];
        check([reader reaches:3], @"and back to the end");
        [reader press:@"Previous match"];
        check([reader reaches:2], @"previous");

        [reader type:@"no such text"];
        check(waitUntil(5, ^{ return reader.saysNotFound; }), @"says that a text is not there");
        for (NSString *text in @[ @"tablecell", @"in_the_code", @"Ağaç üşür, ıslak ördek çok güzel. İstanbul", @"ğ", @"ü", @"ş", @"ı", @"ö", @"ç", @"İ" ]) {
            [reader type:text];
            check([reader marks:text] && waitUntil(2, ^{ return (BOOL)!reader.saysNotFound; }), [@"finds " stringByAppendingString:text]);
        }
        [reader type:@"no such text"];
        [reader type:@"lantern"];
        check([reader marks:@"Lantern"] && !waitUntil(0.5, ^{ return reader.saysNotFound; }), @"the answer to an older text does not count");
        [reader type:@"no such text"];
        waitUntil(5, ^{ return reader.saysNotFound; });
        [reader type:@""];
        check(!reader.saysNotFound && [reader marks:@""], @"no text, no message and no mark");

        [reader type:@"lantern"];
        [reader reaches:0];
        [reader key:@selector(cancelOperation:)];
        check(!reader.open && !reader.fieldHasFocus, @"Escape closes the bar");
        [reader press:@"Search"];
        check(reader.open && reader.fieldHasFocus && [reader.field.stringValue isEqualToString:@"lantern"], @"and the button opens it again");
        [reader press:@"Search"];
        check(!reader.open, @"a second click closes it");
        [reader press:@"Search"];
        [reader press:@"Close search"];
        check(!reader.open, @"so does the button in the bar");

        // Another page in the same view, which gets a new web view for it.
        [reader press:@"Search"];
        WKWebView *before = reader.page.webView;
        [reader load:file(@"second.md", @"one lantern\n\ntwo lantern\n")];
        check(reader.page.webView != before, @"the web view is a new one");
        [reader press:@"Next match"];
        check([reader reaches:0], @"finds in the new page");
        [reader press:@"Next match"];
        check([reader reaches:1], @"and the next one");

        // Two windows do not disturb each other.
        __weak Reader *gone;
        __weak MDQPageView *page;
        @autoreleasepool {
            Reader *other = [[Reader alloc] initWithFile:file(@"third.md", @"a harbor\n\na harbor\n")];
            gone = other;
            page = other.page;
            check(!other.open, @"the bar of another window is closed");
            [other press:@"Search"];
            [other type:@"harbor"];
            check([other reaches:0] && [reader place] == 1 && [reader.field.stringValue isEqualToString:@"lantern"], @"each window has its own search");

            // As narrow as the window gets.
            [other.window setFrame:NSMakeRect(0, 0, 320, 400) display:YES];
            [other type:@"no such text"];
            waitUntil(5, ^{ return other.saysNotFound; });
            [other.window layoutIfNeeded];
            NSView *bar = other.field.superview, *close = [other control:@"Close search"];
            check(NSWidth(other.window.frame) == 320 && NSMaxX(close.frame) <= NSMaxX(bar.bounds) && NSWidth(other.field.frame) >= 90, @"all of it fits in a narrow window");

            [other type:@"harbor"];
            [other.window close];
        }
        check(waitUntil(5, ^{ return (BOOL)(!gone && !page); }), @"a closed window is gone, also during a search");

        if (argc > 1) {
            for (NSString *name in @[ NSAppearanceNameAqua, NSAppearanceNameDarkAqua ]) {
                NSApp.appearance = [NSAppearance appearanceNamed:name];
                Reader *shown = [[Reader alloc] initWithFile:first];
                NSString * (^picture)(NSString *) = ^(NSString *what) { return [NSString stringWithFormat:@"%s/%@-%@.png", argv[1], name, what]; };
                [shown draw:picture(@"closed")];
                [shown press:@"Search"];
                [shown type:@"lantern"];
                [shown reaches:0];
                [shown draw:picture(@"open")];
                [shown.window setFrame:NSMakeRect(0, 0, 320, 400) display:YES];
                [shown type:@"no such text"];
                waitUntil(5, ^{ return shown.saysNotFound; });
                [shown draw:picture(@"narrow")];
            }
        }
        [NSFileManager.defaultManager removeItemAtURL:work error:nil];
        printf("%d failures\n", failures);
        return failures ? 1 : 0;
    }
}
