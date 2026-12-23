// Draws a file as the preview shows it, without a window on the screen:
//
//   snapshot <file> <out.png> [light|dark] [width] [height, 0 for the whole page]
//   snapshot --thumbnail <file> <out.png> [height]
#import "MDQPageView.h"
#import "MDQThumbnail.h"

static int save(NSBitmapImageRep *bitmap, const char *path) {
    return [[bitmap representationUsingType:NSBitmapImageFileTypePNG properties:@{}] writeToFile:@(path) atomically:YES] ? 0 : 1;
}

static int thumbnail(const char *file, const char *out, CGFloat height) {
    NSString *outline = MDQOutline([NSURL fileURLWithPath:@(file)], nil);
    if (!outline) return 1;
    NSInteger width = (NSInteger)round(height * 0.77);
    NSBitmapImageRep *bitmap = [[NSBitmapImageRep alloc] initWithBitmapDataPlanes:nil pixelsWide:width pixelsHigh:(NSInteger)height bitsPerSample:8 samplesPerPixel:4
                                                                         hasAlpha:YES isPlanar:NO colorSpaceName:NSDeviceRGBColorSpace bytesPerRow:0 bitsPerPixel:0];
    MDQDrawThumbnail([NSGraphicsContext graphicsContextWithBitmapImageRep:bitmap].CGContext, NSMakeRect(0, 0, width, height), outline);
    return save(bitmap, out);
}

int main(int argc, char **argv) {
    @autoreleasepool {
        if (argc < 3) return 64;
        [NSApplication sharedApplication];
        if (!strcmp(argv[1], "--thumbnail")) return argc < 4 ? 64 : thumbnail(argv[2], argv[3], argc > 4 ? atof(argv[4]) : 512);
        BOOL dark = argc > 3 && !strcmp(argv[3], "dark");
        CGFloat width = argc > 4 ? atof(argv[4]) : 860, height = argc > 5 ? atof(argv[5]) : 900;
        NSApp.appearance = [NSAppearance appearanceNamed:dark ? NSAppearanceNameDarkAqua : NSAppearanceNameAqua];
        NSWindow *window = [[NSWindow alloc] initWithContentRect:NSMakeRect(0, 0, width, height ?: 900) styleMask:NSWindowStyleMaskBorderless backing:NSBackingStoreBuffered defer:NO];
        MDQPageView *view = [[MDQPageView alloc] initWithFrame:NSMakeRect(0, 0, width, height ?: 900)];
        window.contentView = view;
        __block int result = -1;
        void (^take)(void) = ^{
            [view.webView takeSnapshotWithConfiguration:nil completionHandler:^(NSImage *image, NSError *error) {
                if (error) NSLog(@"%@", error);
                result = image ? save([NSBitmapImageRep imageRepWithData:image.TIFFRepresentation], argv[2]) : 1;
            }];
        };
        NSDate *start = NSDate.date;
        [view loadURL:[NSURL fileURLWithPath:@(argv[1])] completion:^(NSError *error) {
            printf("shown after %.0f ms\n", -start.timeIntervalSinceNow * 1000);
            if (error) { NSLog(@"%@", error); result = 1; return; }
            [view.webView evaluateJavaScript:@"document.documentElement.scrollHeight" completionHandler:^(id value, NSError *) {
                if (height == 0) {
                    NSRect all = NSMakeRect(0, 0, width, MIN([value doubleValue], 8000));
                    [window setContentSize:all.size];
                    view.frame = all;
                }
                dispatch_after(dispatch_time(DISPATCH_TIME_NOW, NSEC_PER_SEC / 2), dispatch_get_main_queue(), take);
            }];
        }];
        NSDate *end = [NSDate dateWithTimeIntervalSinceNow:40];
        while (result < 0 && end.timeIntervalSinceNow > 0) [NSRunLoop.currentRunLoop runMode:NSDefaultRunLoopMode beforeDate:[NSDate dateWithTimeIntervalSinceNow:0.05]];
        return result < 0 ? 1 : result;
    }
}
