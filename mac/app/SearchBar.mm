#import "SearchBar.h"

#import "MDQPageView.h"

static const CGFloat kBarHeight = 36;

API_AVAILABLE(macos(11))
static NSButton *symbolButton(NSString *symbol, NSString *label, id target, SEL action) {
    NSButton *button = [NSButton buttonWithImage:[NSImage imageWithSystemSymbolName:symbol accessibilityDescription:label] target:target action:action];
    button.bezelStyle = NSBezelStyleTexturedRounded;
    button.showsBorderOnlyWhileMouseInside = YES;
    button.toolTip = label;
    button.accessibilityLabel = label;
    return button;
}

// The bar below the title bar.
API_AVAILABLE(macos(11))
@interface MDQSearchBar : NSTitlebarAccessoryViewController <NSSearchFieldDelegate>
- (instancetype)initWithPage:(MDQPageView *)page;
- (void)toggle:(id)sender;
@end

@implementation MDQSearchBar {
    __weak MDQPageView *_page;  // its web view changes, so it is asked each time
    NSSearchField *_field;
    NSButton *_previous;
    NSButton *_next;
    NSTextField *_notFound;
    NSString *_text;     // what was searched for last
    NSUInteger _search;  // the number of the newest search
}

- (instancetype)initWithPage:(MDQPageView *)page {
    if (!(self = [super initWithNibName:nil bundle:nil])) return nil;
    _page = page;
    _text = @"";
    self.layoutAttribute = NSLayoutAttributeBottom;
    self.fullScreenMinHeight = kBarHeight;  // otherwise full screen hides the bar
    return self;
}

- (void)loadView {
    _field = [[NSSearchField alloc] init];
    _field.placeholderString = @"Search";
    _field.accessibilityLabel = @"Search text";
    _field.delegate = self;
    // The button in the field that clears the text.
    _field.target = self;
    _field.action = @selector(textChanged);
    [_field setContentHuggingPriority:1 forOrientation:NSLayoutConstraintOrientationHorizontal];
    [_field setContentCompressionResistancePriority:1 forOrientation:NSLayoutConstraintOrientationHorizontal];
    _notFound = [NSTextField labelWithString:@"Not found"];
    _notFound.font = [NSFont systemFontOfSize:NSFont.smallSystemFontSize];
    _notFound.textColor = NSColor.secondaryLabelColor;
    _notFound.hidden = YES;
    _previous = symbolButton(@"chevron.up", @"Previous match", self, @selector(findPrevious:));
    _next = symbolButton(@"chevron.down", @"Next match", self, @selector(findNext:));
    _previous.enabled = _next.enabled = NO;
    NSButton *close = symbolButton(@"xmark", @"Close search", self, @selector(close:));

    NSStackView *stack = [NSStackView stackViewWithViews:@[ _field, _notFound, _previous, _next, close ]];
    stack.spacing = 6;
    stack.edgeInsets = NSEdgeInsetsMake(0, 10, 0, 10);
    stack.frame = NSMakeRect(0, 0, 320, kBarHeight);
    stack.autoresizingMask = NSViewWidthSizable;
    stack.translatesAutoresizingMaskIntoConstraints = YES;
    self.view = stack;
}

#pragma mark Open and close

- (void)toggle:(id)sender {
    if (!self.hidden) return [self close:sender];
    self.hidden = NO;
    [_field.window makeFirstResponder:_field];  // also selects the text
}

- (void)close:(id)sender {
    _search++;
    self.hidden = YES;
    [_page.window makeFirstResponder:_page.webView];
}

#pragma mark Search

- (void)findNext:(id)sender { [self findBackwards:NO]; }
- (void)findPrevious:(id)sender { [self findBackwards:YES]; }

- (void)textChanged {
    NSString *text = _field.stringValue;
    if ([text isEqualToString:_text]) return;
    _text = [text copy];
    _previous.enabled = _next.enabled = text.length > 0;
    // WebKit goes on from the selection. Without one, it starts at the top.
    // This is a script of the app. Those of the page stay off.
    [_page.webView evaluateJavaScript:@"getSelection().removeAllRanges()" inFrame:nil inContentWorld:WKContentWorld.defaultClientWorld completionHandler:nil];
    [self findBackwards:NO];
}

- (void)findBackwards:(BOOL)backwards {
    NSUInteger search = ++_search;
    if (_text.length == 0) {
        _notFound.hidden = YES;
        return;
    }
    WKFindConfiguration *configuration = [[WKFindConfiguration alloc] init];
    configuration.backwards = backwards;
    configuration.wraps = YES;
    configuration.caseSensitive = NO;
    __weak MDQSearchBar *weakSelf = self;
    [_page.webView findString:_text
            withConfiguration:configuration
            completionHandler:^(WKFindResult *result) {
                MDQSearchBar *bar = weakSelf;
                if (!bar || bar->_search != search) return;  // a newer search, or the bar is closed
                bar->_notFound.hidden = result.matchFound;
            }];
}

#pragma mark Keys in the field

- (void)controlTextDidChange:(NSNotification *)notification { [self textChanged]; }

- (BOOL)control:(NSControl *)control textView:(NSTextView *)editor doCommandBySelector:(SEL)command {
    if (command == @selector(insertNewline:)) [self findNext:nil];
    else if (command == @selector(cancelOperation:)) [self close:nil];
    else return NO;
    return YES;
}

@end

void MDQAddSearch(NSWindow *window, MDQPageView *page) {
    if (@available(macOS 11, *)) {
        MDQSearchBar *bar = [[MDQSearchBar alloc] initWithPage:page];
        NSButton *button = symbolButton(@"magnifyingglass", @"Search", bar, @selector(toggle:));
        NSStackView *corner = [NSStackView stackViewWithViews:@[ button ]];
        corner.edgeInsets = NSEdgeInsetsMake(0, 0, 0, 8);
        corner.frame = NSMakeRect(0, 0, corner.fittingSize.width, 28);
        corner.translatesAutoresizingMaskIntoConstraints = YES;
        NSTitlebarAccessoryViewController *right = [[NSTitlebarAccessoryViewController alloc] init];
        right.view = corner;
        right.layoutAttribute = NSLayoutAttributeTrailing;
        [window addTitlebarAccessoryViewController:right];
        [window addTitlebarAccessoryViewController:bar];
        bar.hidden = YES;
    }
}
