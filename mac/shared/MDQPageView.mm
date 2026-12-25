#import "MDQPageView.h"

#import <pwd.h>

#import "markdown_core.h"

#ifdef MDQ_DIAGNOSTICS
#import <os/log.h>
#define DIAGNOSE(...) os_log(os_log_create("io.github.furkansariboga.MarkdownQuickLook", "preview"), __VA_ARGS__)
#else
#define DIAGNOSE(...)
#endif

const unsigned long long MDQMaxFileSize = 200000000;
static NSString *const kScheme = @"mdql";
static NSString *const kPageAddress = @"mdql://page/";
// Quick Look shows a spinner until the preview is ready. It must not wait forever.
static const NSTimeInterval kLongestWait = 12;
// The text is there soon after the page has started to appear. Pictures may follow.
static const NSTimeInterval kWaitForPictures = 0.7;
// A page that ends its web process again within this time is not loaded once more.
static const NSTimeInterval kBetweenRestarts = 10;

// Owns a page of the Rust core, and answers the web view's requests for it.
@interface MDQContent : NSObject <WKURLSchemeHandler>
@property MDQPage *page;
@property(copy) NSData *raw;
@end

@implementation MDQContent {
    NSMutableSet<id<WKURLSchemeTask>> *_active;  // only used on the main thread
}

- (void)dealloc { mdq_close(_page); }

- (void)webView:(WKWebView *)webView startURLSchemeTask:(id<WKURLSchemeTask>)task {
    if (!_active) _active = [NSMutableSet set];
    [_active addObject:task];
    NSURL *url = task.request.URL;
    NSArray<NSString *> *parts = url.pathComponents;
    if (parts.count == 3 && [parts[1] isEqualToString:@"image"]) {
        NSInteger index = parts[2].integerValue;
        // Reading may take long: on a slow disk, or while macOS asks whether the
        // app may read this folder.
        static NSOperationQueue *readers;
        if (!readers) {
            readers = [[NSOperationQueue alloc] init];
            readers.maxConcurrentOperationCount = 4;
            readers.qualityOfService = NSQualityOfServiceUserInitiated;
        }
        [readers addOperationWithBlock:^{
            size_t length = 0;
            char kind[32] = "";
            uint8_t *bytes = self.page && index >= 0 ? mdq_image(self.page, (size_t)index, &length, kind) : NULL;
            NSData *data = bytes ? [NSData dataWithBytes:bytes length:length] : nil;
            mdq_free(bytes, length);
            NSString *type = @(kind);
            dispatch_async(dispatch_get_main_queue(), ^{ [self answer:task data:data type:type]; });
        }];
        return;
    }
    NSData *data = nil;
    if ([url.absoluteString isEqualToString:kPageAddress]) {
        size_t length = 0;
        const uint8_t *bytes = _page ? mdq_html(_page, &length) : NULL;
        data = _raw ?: [NSData dataWithBytes:bytes length:length];
    }
    [self answer:task data:data type:@"text/html"];
}

- (void)webView:(WKWebView *)webView stopURLSchemeTask:(id<WKURLSchemeTask>)task { [_active removeObject:task]; }

- (void)answer:(id<WKURLSchemeTask>)task data:(NSData *)data type:(NSString *)type {
    if (![_active containsObject:task]) return;  // WebKit throws an exception for a stopped task
    [_active removeObject:task];
    if (!data) {
        [task didFailWithError:[NSError errorWithDomain:NSURLErrorDomain code:NSURLErrorFileDoesNotExist userInfo:nil]];
        return;
    }
    [task didReceiveResponse:[[NSURLResponse alloc] initWithURL:task.request.URL
                                                       MIMEType:type
                                          expectedContentLength:(NSInteger)data.length
                                               textEncodingName:[type isEqualToString:@"text/html"] ? @"utf-8" : nil]];
    [task didReceiveData:data];
    [task didFinish];
}

- (NSURL *)linkAtPath:(NSString *)path {
    size_t length = 0;
    const uint8_t *bytes = _page ? mdq_link(_page, (size_t)MAX(0, path.lastPathComponent.integerValue), &length) : NULL;
    NSString *text = bytes ? [[NSString alloc] initWithBytes:bytes length:length encoding:NSUTF8StringEncoding] : nil;
    if (!text) return nil;
    NSURL *url = [NSURL URLWithString:text];
    if (!url)  // before macOS 14, addresses with other letters were refused
        url = [NSURL URLWithString:[text stringByAddingPercentEncodingWithAllowedCharacters:NSCharacterSet.URLFragmentAllowedCharacterSet]];
    return url;
}
@end

@implementation MDQPageView {
    MDQContent *_content;
    void (^_completion)(NSError *);
    NSUInteger _request;  // the number of the newest one
    NSDate *_restarted;
}

- (void)dealloc { [self finish:[NSError errorWithDomain:NSCocoaErrorDomain code:NSUserCancelledError userInfo:nil]]; }

- (instancetype)initWithFrame:(NSRect)frame {
    if (!(self = [super initWithFrame:frame])) return nil;
    self.wantsLayer = YES;
    return self;
}

// A third barrier, after the sanitizer and the Content-Security-Policy: WebKit
// itself refuses every address but those of the page.
+ (void)withRules:(void (^)(WKContentRuleList *))use {
    static WKContentRuleList *rules;
    if (rules) return use(rules);
    NSString *source = @"[{\"trigger\":{\"url-filter\":\".*\"},\"action\":{\"type\":\"block\"}},"
                        "{\"trigger\":{\"url-filter\":\"^mdql:\"},\"action\":{\"type\":\"ignore-previous-rules\"}},"
                        "{\"trigger\":{\"url-filter\":\"^data:image/\"},\"action\":{\"type\":\"ignore-previous-rules\"}}]";
    [WKContentRuleListStore.defaultStore compileContentRuleListForIdentifier:@"only-the-page"
                                                      encodedContentRuleList:source
                                                           completionHandler:^(WKContentRuleList *list, NSError *error) {
                                                               DIAGNOSE("rules %{public}@ %{public}@", list, error);
                                                               rules = list;
                                                               use(list);
                                                           }];
}

- (void)makeWebViewWithRules:(WKContentRuleList *)rules {
    [_webView removeFromSuperview];
    WKWebViewConfiguration *configuration = [[WKWebViewConfiguration alloc] init];
    configuration.websiteDataStore = WKWebsiteDataStore.nonPersistentDataStore;
    configuration.suppressesIncrementalRendering = NO;
    configuration.mediaTypesRequiringUserActionForPlayback = WKAudiovisualMediaTypeAll;
    if (@available(macOS 11, *)) {
        configuration.defaultWebpagePreferences.allowsContentJavaScript = NO;
    } else {
#pragma clang diagnostic push
#pragma clang diagnostic ignored "-Wdeprecated-declarations"
        configuration.preferences.javaScriptEnabled = NO;
#pragma clang diagnostic pop
    }
    if (@available(macOS 10.15, *)) configuration.preferences.fraudulentWebsiteWarningEnabled = NO;  // it would look up addresses
    configuration.preferences.javaScriptCanOpenWindowsAutomatically = NO;
    if (rules) [configuration.userContentController addContentRuleList:rules];
    [configuration setURLSchemeHandler:_content forURLScheme:kScheme];
    _webView = [[WKWebView alloc] initWithFrame:self.bounds configuration:configuration];
    _webView.autoresizingMask = NSViewWidthSizable | NSViewHeightSizable;
    _webView.navigationDelegate = self;
    _webView.UIDelegate = self;
    _webView.allowsMagnification = YES;
    _webView.allowsLinkPreview = NO;
    if (@available(macOS 12, *)) _webView.underPageBackgroundColor = [NSColor colorWithName:nil dynamicProvider:^(NSAppearance *appearance) {
        BOOL dark = [[appearance bestMatchFromAppearancesWithNames:@[ NSAppearanceNameAqua, NSAppearanceNameDarkAqua ]] isEqualToString:NSAppearanceNameDarkAqua];
        return dark ? [NSColor colorWithSRGBRed:0x1e / 255. green:0x1e / 255. blue:0x1e / 255. alpha:1] : NSColor.whiteColor;
    }];
    [self addSubview:_webView];
}

- (void)loadURL:(NSURL *)url completion:(void (^)(NSError *))completion {
    __weak MDQPageView *weakSelf = self;
    NSUInteger request = ++_request;
    dispatch_async(dispatch_get_global_queue(QOS_CLASS_USER_INITIATED, 0), ^{
        NSError *error = nil;
        NSNumber *size = nil;
        [url getResourceValue:&size forKey:NSURLFileSizeKey error:nil];
        // The core only looks at the start of a large file.
        NSData *data = nil;
        if (size.unsignedLongLongValue > MDQMaxFileSize)
            error = [NSError errorWithDomain:NSCocoaErrorDomain code:NSFileReadTooLargeError userInfo:nil];
        else
            data = [NSData dataWithContentsOfURL:url options:NSDataReadingMappedIfSafe error:&error];
        MDQPage *page = NULL;
        if (data) {
            // In the sandbox, NSHomeDirectory is the container.
            struct passwd *user = getpwuid(getuid());
            page = mdq_render((const uint8_t *)data.bytes, data.length, url.fileSystemRepresentation, user ? user->pw_dir : NULL);
        }
        dispatch_async(dispatch_get_main_queue(), ^{
            MDQPageView *view = weakSelf;
            if (!page || !view) {
                mdq_close(page);
                if (completion) completion(error ?: [NSError errorWithDomain:NSCocoaErrorDomain code:NSFileReadUnknownError userInfo:nil]);
                return;
            }
            if (view->_request != request) {  // a newer file was asked for in the meantime
                mdq_close(page);
                if (completion) completion(nil);
                return;
            }
            MDQContent *content = [[MDQContent alloc] init];
            content.page = page;
            [view show:content completion:completion];
        });
    });
}

- (void)loadRawHTML:(NSString *)html completion:(void (^)(NSError *))completion {
    _request++;
    MDQContent *content = [[MDQContent alloc] init];
    content.raw = [html dataUsingEncoding:NSUTF8StringEncoding];
    [self show:content completion:completion];
}

- (void)show:(MDQContent *)content completion:(void (^)(NSError *))completion {
    [self finish:nil];
    _content = content;
    _restarted = nil;
    _completion = [completion copy];
    __weak MDQPageView *weakSelf = self;
    [MDQPageView withRules:^(WKContentRuleList *rules) {
        MDQPageView *view = weakSelf;
        if (!view || view->_content != content) return;
        [view makeWebViewWithRules:rules];
        [view.webView loadRequest:[NSURLRequest requestWithURL:[NSURL URLWithString:kPageAddress]]];
    }];
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (int64_t)(kLongestWait * NSEC_PER_SEC)), dispatch_get_main_queue(), ^{
        MDQPageView *view = weakSelf;
        if (view && view->_content == content) [view finish:nil];
    });
}

- (void)finish:(NSError *)error {
    void (^completion)(NSError *) = _completion;
    _completion = nil;
    if (completion) completion(error);
}

#pragma mark Navigation

- (void)webView:(WKWebView *)webView didCommitNavigation:(WKNavigation *)navigation {
    __weak MDQPageView *weakSelf = self;
    MDQContent *content = _content;
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (int64_t)(kWaitForPictures * NSEC_PER_SEC)), dispatch_get_main_queue(), ^{
        MDQPageView *view = weakSelf;
        if (view && view->_content == content) [view finish:nil];
    });
}

- (void)webView:(WKWebView *)webView didFinishNavigation:(WKNavigation *)navigation {
    DIAGNOSE("finished");
#ifdef MDQ_DIAGNOSTICS
    [webView evaluateJavaScript:@"JSON.stringify({headings:document.querySelectorAll('h1,h2').length,images:[...document.images].map(i=>i.naturalWidth),height:document.body.scrollHeight,dark:matchMedia('(prefers-color-scheme: dark)').matches})"
              completionHandler:^(id result, NSError *error) { DIAGNOSE("state %{public}@ %{public}@", result, error); }];
#endif
    [self finish:nil];
}
- (void)webView:(WKWebView *)webView didFailNavigation:(WKNavigation *)navigation withError:(NSError *)error { [self finish:error]; }
- (void)webView:(WKWebView *)webView didFailProvisionalNavigation:(WKNavigation *)navigation withError:(NSError *)error {
    DIAGNOSE("failed %{public}@", error);
    [self finish:error];
}
- (void)webViewWebContentProcessDidTerminate:(WKWebView *)webView {
    DIAGNOSE("the web process ended");
    // macOS may end it to get memory back. Without this, a page that was shown is blank.
    if (!_completion && (!_restarted || -_restarted.timeIntervalSinceNow > kBetweenRestarts)) {
        _restarted = NSDate.date;
        [webView loadRequest:[NSURLRequest requestWithURL:[NSURL URLWithString:kPageAddress]]];
        return;
    }
    [self finish:[NSError errorWithDomain:NSCocoaErrorDomain code:NSFileReadUnknownError userInfo:nil]];
}

- (void)webView:(WKWebView *)webView
    decidePolicyForNavigationAction:(WKNavigationAction *)action
                    decisionHandler:(void (^)(WKNavigationActionPolicy))decide {
    NSURL *url = action.request.URL;
    NSString *address = url.absoluteString;
    BOOL page = [address isEqualToString:kPageAddress] || [address hasPrefix:[kPageAddress stringByAppendingString:@"#"]];
    decide(page && action.targetFrame.isMainFrame ? WKNavigationActionPolicyAllow : WKNavigationActionPolicyCancel);
    if (action.navigationType == WKNavigationTypeLinkActivated && self.openLink && [address hasPrefix:@"mdql://page/link/"]) {
        NSURL *link = [_content linkAtPath:url.path];
        if (link) self.openLink(link);
    }
}

- (WKWebView *)webView:(WKWebView *)webView
    createWebViewWithConfiguration:(WKWebViewConfiguration *)configuration
               forNavigationAction:(WKNavigationAction *)action
                    windowFeatures:(WKWindowFeatures *)features {
    return nil;
}

@end
