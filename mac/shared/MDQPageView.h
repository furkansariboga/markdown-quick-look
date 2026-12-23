#import <WebKit/WebKit.h>

extern const unsigned long long MDQMaxFileSize;

// Shows a Markdown file. The web view runs no scripts, stays on its page, and
// gets everything from this process, so that nothing is loaded from elsewhere.
@interface MDQPageView : NSView <WKNavigationDelegate, WKUIDelegate>
// Called for a click on a http, https or mailto link. Without it, a click does nothing.
@property(copy) void (^openLink)(NSURL *url);
@property(readonly) WKWebView *webView;
// The completion is called once, on the main thread, when the page is there.
- (void)loadURL:(NSURL *)url completion:(void (^)(NSError *error))completion;
// Only for tests: shows HTML that did not go through the sanitizer.
- (void)loadRawHTML:(NSString *)html completion:(void (^)(NSError *error))completion;
@end
