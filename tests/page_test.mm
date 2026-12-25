// Checks the web view: what it shows, that no script runs, that the page cannot
// be left, and that nothing asks for anything on the network. A server in this
// program counts the connections.
//
//   page-test <folder with samples>
#import <arpa/inet.h>
#import <netinet/in.h>
#import <sys/socket.h>

#import <atomic>
#import <thread>

#import "MDQPageView.h"

static int failures = 0;
static std::atomic<int> connections{0};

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

static int serve() {
    int listener = socket(AF_INET, SOCK_STREAM, 0);
    sockaddr_in address = {};
    address.sin_family = AF_INET;
    address.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    socklen_t length = sizeof address;
    if (bind(listener, (sockaddr *)&address, length) || listen(listener, 16)) return 0;
    getsockname(listener, (sockaddr *)&address, &length);
    std::thread([listener] {
        for (;;) {
            int client = accept(listener, nullptr, nullptr);
            if (client < 0) return;
            connections++;
            // A connection without a request is a preconnect.
            timeval limit = {1, 0};
            setsockopt(client, SOL_SOCKET, SO_RCVTIMEO, &limit, sizeof limit);
            char request[200] = "";
            ssize_t got = read(client, request, sizeof request - 1);
            request[got > 0 ? strcspn(request, "\r\n") : 0] = 0;
            printf("     connection: \"%s\"\n", request);
            const char reply[] = "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok";
            write(client, reply, sizeof reply - 1);
            close(client);
        }
    }).detach();
    return ntohs(address.sin_port);
}

static NSError *load(MDQPageView *view, NSURL *url, NSString *raw) {
    __block BOOL done = NO;
    __block int calls = 0;
    __block NSError *result = nil;
    void (^completion)(NSError *) = ^(NSError *error) { result = error; calls++; done = YES; };
    if (raw) [view loadRawHTML:raw completion:completion];
    else [view loadURL:url completion:completion];
    waitUntil(20, ^{ return done; });
    if (calls != 1) check(NO, [NSString stringWithFormat:@"the completion was called %d times", calls]);
    return result;
}

int main(int argc, char **argv) {
    @autoreleasepool {
        if (argc < 2) return 64;
        signal(SIGPIPE, SIG_IGN);
        [NSApplication sharedApplication];
        NSURL *samples = [NSURL fileURLWithPath:@(argv[1])];
        NSURL *work = [NSURL fileURLWithPath:[NSTemporaryDirectory() stringByAppendingPathComponent:NSUUID.UUID.UUIDString]];
        [NSFileManager.defaultManager createDirectoryAtURL:work withIntermediateDirectories:YES attributes:nil error:nil];
        NSURL * (^file)(NSString *, NSData *) = ^(NSString *name, NSData *content) {
            NSURL *url = [work URLByAppendingPathComponent:name];
            [content writeToURL:url atomically:YES];
            return url;
        };
        int port = serve();
        NSString *server = [NSString stringWithFormat:@"http://127.0.0.1:%d", port];
        MDQPageView *view = [[MDQPageView alloc] initWithFrame:NSMakeRect(0, 0, 800, 700)];

        // What is shown.
        check(!load(view, [samples URLByAppendingPathComponent:@"features.md"], nil), @"features.md loads");
        check([evaluate(view.webView, @"document.querySelectorAll('h1,h2').length") isEqual:@3], @"headings");
        waitUntil(5, ^{ return [evaluate(view.webView, @"document.images[0].naturalWidth") isEqual:@560]; });
        check([evaluate(view.webView, @"document.images[0].naturalWidth") isEqual:@560], @"a local picture is shown");
        check([evaluate(view.webView, @"document.querySelectorAll('math').length > 2") boolValue], @"math");
        check(!load(view, [samples URLByAppendingPathComponent:@"more.md"], nil), @"more.md loads");
        waitUntil(5, ^{ return (BOOL)([evaluate(view.webView, @"[...document.images].filter(i => i.naturalWidth > 0).length") intValue] == 4); });
        check([evaluate(view.webView, @"[...document.images].filter(i => i.naturalWidth > 0).length") isEqual:@4], @"diagrams, a drawing, and a sign for a missing picture");
        for (NSString *name in @[ NSAppearanceNameDarkAqua, NSAppearanceNameAqua ]) {
            view.appearance = [NSAppearance appearanceNamed:name];
            BOOL dark = name == NSAppearanceNameDarkAqua;
            NSString *want = dark ? @"rgb(30, 30, 30)" : @"rgb(255, 255, 255)";
            NSString *script = @"getComputedStyle(document.documentElement).backgroundColor";
            waitUntil(3, ^{ return [evaluate(view.webView, script) isEqual:want]; });
            check([evaluate(view.webView, script) isEqual:want], dark ? @"dark" : @"light, and it follows a change");
        }

        // Links.
        __block NSURL *opened = nil;
        evaluate(view.webView, @"[...document.links].find(a => a.textContent === 'heading').click()");
        waitUntil(1, ^{ return NO; });
        check([evaluate(view.webView, @"location.hash === '#centered-heading' && scrollY > 0") boolValue], @"a link to a heading scrolls there");
        NSString *click = @"[...document.links].find(a => a.textContent === 'web page').click()";
        evaluate(view.webView, click);
        waitUntil(1, ^{ return NO; });
        check([evaluate(view.webView, @"document.querySelectorAll('h1').length") isEqual:@1] && [view.webView.URL.absoluteString hasPrefix:@"mdql://page/"], @"a web link does not leave the page");
        view.openLink = ^(NSURL *url) { opened = url; };
        evaluate(view.webView, click);
        waitUntil(3, ^{ return (BOOL)(opened != nil); });
        check([opened.absoluteString isEqualToString:@"https://example.com/a?b=c&d=e"], @"the app gets the web link");
        view.openLink = nil;

        // The second line of defense: HTML that did not go through the sanitizer.
        // Neither the policy nor the rules cover <link rel=preconnect> in WebKit, so
        // that one is only in the Markdown file below: the sanitizer removes it.
        // WebKit also connects when a web link is clicked, before it asks whether it
        // may follow it. So our pages contain numbers instead of addresses.
        NSURL *page = file(@"x.md", [@"x" dataUsingEncoding:NSUTF8StringEncoding]);
        load(view, page, nil);
        NSString *head = evaluate(view.webView, @"document.head.innerHTML");
        NSString *attack = [NSString stringWithFormat:
            @"<!DOCTYPE html><html><head>%1$@<link rel=stylesheet href='%2$@/css'><link rel=preload as=image href='%2$@/pre'><link rel=dns-prefetch href='//dns.example'></head><body>"
             "<script>document.title='ran'</script><script src='%2$@/js'></script><img src='%2$@/img' onerror=\"document.title='ran'\"><img src='file:///etc/hosts'><img srcset='%2$@/set 1x'>"
             "<style>@import '%2$@/import'; @font-face{font-family:f;src:url(%2$@/font)} p{background:url(%2$@/bg);font-family:f}</style><p>text</p>"
             "<iframe src='%2$@/frame'></iframe><iframe src='file:///etc/hosts'></iframe><iframe srcdoc='<script>parent.document.title=1</script>'></iframe><object data='%2$@/object'></object><embed src='%2$@/embed'>"
             "<video src='%2$@/video' poster='%2$@/poster' autoplay></video><audio src='%2$@/audio' autoplay></audio><svg><image href='%2$@/svg'/><use href='%2$@/use#a'/></svg>"
             "<img src=\"data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' width='9' height='9'><image href='%2$@/inner'/><script>fetch('%2$@/f')</script></svg>\">"
             "<form action='%2$@/form' method=post><input name=a><button id=send>x</button></form><a id=out href='%2$@/link' ping='%2$@/ping'>x</a><a id=js href=\"javascript:document.title='ran'\">x</a><a id=file href='file:///etc/hosts'>x</a>"
             "<meta http-equiv=refresh content='0;url=%2$@/refresh'></body></html>", head, server];
        NSString *body = [attack substringFromIndex:[attack rangeOfString:@"<body>"].location];
        NSString *links = [NSString stringWithFormat:@"<link rel=preconnect href='%1$@'><link rel=stylesheet href='%1$@/css'>\n\n![x](%1$@/md.png) [x](%1$@/md) <%1$@/auto>\n\n", server];
        check(!load(view, file(@"attack.md", [[links stringByAppendingString:body] dataUsingEncoding:NSUTF8StringEncoding]), nil), @"a hostile Markdown file is shown");
        evaluate(view.webView, @"for (const a of document.links) a.click(); for (const b of document.querySelectorAll('button,summary')) b.click(); 1");
        waitUntil(3, ^{ return NO; });
        check(connections == 0, [NSString stringWithFormat:@"it makes no connection (%d)", connections.load()]);
        check([evaluate(view.webView, @"document.querySelectorAll('link,script,iframe,object,embed,form,video,audio').length") isEqual:@0], @"nothing of it is active");
        check([evaluate(view.webView, @"[...document.links].every(a => a.href.startsWith('mdql://page/'))") boolValue], @"no link has an address");
        load(view, nil, attack);
        for (NSString *name in @[ @"send", @"js", @"file" ]) {
            evaluate(view.webView, [NSString stringWithFormat:@"document.getElementById('%@').click()", name]);
            waitUntil(0.5, ^{ return NO; });
        }
        evaluate(view.webView, [NSString stringWithFormat:@"location.href='%@/location'; window.open('%@/open'); 1", server, server]);
        waitUntil(3, ^{ return NO; });
        check(connections == 0, [NSString stringWithFormat:@"HTML without the sanitizer makes no connection (%d)", connections.load()]);
        check([evaluate(view.webView, @"document.title") isEqual:@""], @"no script runs");
        check([view.webView.URL.absoluteString isEqualToString:@"mdql://page/"], @"the page stays");
        // The server would have noticed.
        WKWebView *open = [[WKWebView alloc] initWithFrame:NSMakeRect(0, 0, 100, 100)];
        [open loadHTMLString:[NSString stringWithFormat:@"<img src='%@/img'>", server] baseURL:nil];
        waitUntil(10, ^{ return (BOOL)(connections > 0); });
        check(connections > 0, @"an ordinary page does connect");

        // Files that cannot be shown.
        check(load(view, [work URLByAppendingPathComponent:@"missing.md"], nil) != nil, @"a missing file is an error");
        check(load(view, work, nil) != nil, @"a folder is an error");
        check(!load(view, file(@"empty.md", NSData.data), nil), @"an empty file is shown");

        // Time.
        NSMutableString *large = [NSMutableString string];
        for (int i = 0; large.length < 950000; i++)
            [large appendFormat:@"## Heading %d\n\nSome *text* with `code`, a [link](https://a.example) and more words.\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n```rust\nfn main() { println!(\"x\"); }\n```\n\n", i];
        NSString *row = @"| 1 | two | three | 4.0 | five |\n";
        NSString *table = [@"| a | b | c | d | e |\n|---|---|---|---|---|\n" stringByAppendingString:[@"" stringByPaddingToLength:row.length * 30000 withString:row startingAtIndex:0]];
        for (NSArray *item in @[ @[ @"a small file", @"# x" ], @[ @"950 KB of mixed text", large ], @[ @"a table with 30,000 rows", table ] ]) {
            NSURL *url = file(@"time.md", [item[1] dataUsingEncoding:NSUTF8StringEncoding]);
            NSDate *start = NSDate.date;
            NSError *error = load(view, url, nil);
            NSTimeInterval took = -start.timeIntervalSinceNow;
            check(!error && took < 6, [NSString stringWithFormat:@"%@ is shown after %.2f s", item[0], took]);
        }
        // Quick Look can ask for the next file while the page of the last one is
        // still made, and it can drop or hide the view at any time.
        NSURL *slow = file(@"slow.md", [large dataUsingEncoding:NSUTF8StringEncoding]);
        NSURL *quick = file(@"quick.md", [@"# Newest" dataUsingEncoding:NSUTF8StringEncoding]);
        NSString *title = @"document.querySelector('h1,h2').textContent.trim()";
        __block int first = 0, second = 0;
        [view loadURL:slow completion:^(NSError *) { first++; }];
        [view loadURL:quick completion:^(NSError *) { second++; }];
        waitUntil(20, ^{ return (BOOL)(first && second); });
        waitUntil(2, ^{ return NO; });
        check([evaluate(view.webView, title) isEqual:@"Newest"], @"the newest file is shown, not the slowest");
        check(first == 1 && second == 1, [NSString stringWithFormat:@"both completions are called once (%d, %d)", first, second]);

        first = second = 0;
        __block BOOL early = NO;
        MDQPageView *busy = [[MDQPageView alloc] initWithFrame:NSMakeRect(0, 0, 800, 700)];
        [busy loadURL:slow completion:^(NSError *) { first++; }];
        while (!busy.webView) [NSRunLoop.currentRunLoop runMode:NSDefaultRunLoopMode beforeDate:[NSDate dateWithTimeIntervalSinceNow:0.001]];
        [busy loadURL:quick completion:^(NSError *) { second++; early = !busy.webView.URL || busy.webView.estimatedProgress < 0.1; }];
        waitUntil(20, ^{ return (BOOL)(first && second); });
        check(!early && [evaluate(busy.webView, title) isEqual:@"Newest"], @"a file that is asked for while a page loads is shown");
        waitUntil(1, ^{ return NO; });
        check(first == 1 && second == 1, [NSString stringWithFormat:@"both completions are called once (%d, %d)", first, second]);

        __block int calls = 0;
        __weak MDQPageView *left = nil;
        @autoreleasepool {
            MDQPageView *dropped = [[MDQPageView alloc] initWithFrame:NSMakeRect(0, 0, 800, 700)];
            left = dropped;
            [dropped loadURL:slow completion:^(NSError *) { calls++; }];
            while (!left.webView) [NSRunLoop.currentRunLoop runMode:NSDefaultRunLoopMode beforeDate:[NSDate dateWithTimeIntervalSinceNow:0.001]];
            check(calls == 0, @"a view is dropped before its page is there");
        }
        waitUntil(14, ^{ return (BOOL)(calls > 0); });
        check(!left && calls == 1, [NSString stringWithFormat:@"its completion is called once (%d)", calls]);

        for (NSNumber *atOnce in @[ @YES, @NO ]) {
            NSWindow *window = [[NSWindow alloc] initWithContentRect:NSMakeRect(0, 0, 800, 700) styleMask:NSWindowStyleMaskBorderless backing:NSBackingStoreBuffered defer:NO];
            window.releasedWhenClosed = NO;
            MDQPageView *hidden = [[MDQPageView alloc] initWithFrame:NSMakeRect(0, 0, 800, 700)];
            [window.contentView addSubview:hidden];
            calls = 0;
            [hidden loadURL:slow completion:^(NSError *) { calls++; }];
            if (!atOnce.boolValue) waitUntil(10, ^{ return (BOOL)(hidden.webView != nil); });
            [hidden removeFromSuperview];
            waitUntil(3, ^{ return NO; });
            [window.contentView addSubview:hidden];
            waitUntil(14, ^{ return (BOOL)(calls > 0); });
            check(calls == 1 && [evaluate(hidden.webView, title) isEqual:@"Heading 0"], atOnce.boolValue ? @"a view that disappears at once has its page when it is back" : @"a view that disappears while it loads has its page when it is back");
        }

        load(view, quick, nil);
        pid_t process = [[view.webView valueForKey:@"_webProcessIdentifier"] intValue];
        check(process > 0 && !kill(process, SIGKILL), @"the web process of a shown page ends");
        waitUntil(1, ^{ return NO; });
        waitUntil(10, ^{ return [evaluate(view.webView, title) isEqual:@"Newest"]; });
        check([evaluate(view.webView, title) isEqual:@"Newest"], @"the page comes back");

        [NSFileManager.defaultManager removeItemAtURL:work error:nil];
        printf("%d failures\n", failures);
        return failures ? 1 : 0;
    }
}
