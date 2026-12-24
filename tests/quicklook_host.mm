// Shows files in the system's own Quick Look, which runs the installed
// extensions in their separate processes:
//
//   quicklook-host <file> [seconds] [light|dark]
//   quicklook-host --thumbnail <file> <out.png> [size]
//
// With an MDQ_DIAGNOSTICS build installed, the preview extension logs what it
// shows. Needs no permission for screen recording or accessibility.
#import <Cocoa/Cocoa.h>
#import <Quartz/Quartz.h>
#import <QuickLookThumbnailing/QuickLookThumbnailing.h>

static int thumbnail(const char *file, const char *out, CGFloat size) {
    QLThumbnailGenerationRequest *request = [[QLThumbnailGenerationRequest alloc] initWithFileAtURL:[NSURL fileURLWithPath:@(file)] size:NSMakeSize(size, size) scale:2
                                                                               representationTypes:QLThumbnailGenerationRequestRepresentationTypeThumbnail];
    __block int result = -1;
    [QLThumbnailGenerator.sharedGenerator generateBestRepresentationForRequest:request completionHandler:^(QLThumbnailRepresentation *found, NSError *error) {
        if (error) NSLog(@"%@", error);
        NSData *png = found ? [[[NSBitmapImageRep alloc] initWithCGImage:found.CGImage] representationUsingType:NSBitmapImageFileTypePNG properties:@{}] : nil;
        result = [png writeToFile:@(out) atomically:YES] ? 0 : 1;
    }];
    NSDate *end = [NSDate dateWithTimeIntervalSinceNow:30];
    while (result < 0 && end.timeIntervalSinceNow > 0) [NSRunLoop.currentRunLoop runUntilDate:[NSDate dateWithTimeIntervalSinceNow:0.05]];
    return result < 0 ? 1 : result;
}

int main(int argc, char **argv) {
    @autoreleasepool {
        if (argc < 2) return 64;
        [NSApplication sharedApplication];
        NSApp.activationPolicy = NSApplicationActivationPolicyAccessory;
        if (!strcmp(argv[1], "--thumbnail")) return argc < 4 ? 64 : thumbnail(argv[2], argv[3], argc > 4 ? atof(argv[4]) : 256);
        NSURL *url = [NSURL fileURLWithPath:@(argv[1])];
        NSString *type = nil;
        [url getResourceValue:&type forKey:NSURLTypeIdentifierKey error:nil];
        printf("type %s\n", type.UTF8String);
        if (argc > 3) NSApp.appearance = [NSAppearance appearanceNamed:!strcmp(argv[3], "dark") ? NSAppearanceNameDarkAqua : NSAppearanceNameAqua];
        NSWindow *window = [[NSWindow alloc] initWithContentRect:NSMakeRect(80, 80, 800, 700) styleMask:NSWindowStyleMaskTitled backing:NSBackingStoreBuffered defer:NO];
        window.ignoresMouseEvents = YES;
        QLPreviewView *preview = [[QLPreviewView alloc] initWithFrame:NSMakeRect(0, 0, 800, 700) style:QLPreviewViewStyleNormal];
        window.contentView = preview;
        [window orderFrontRegardless];
        preview.previewItem = url;
        NSDate *end = [NSDate dateWithTimeIntervalSinceNow:argc > 2 ? atof(argv[2]) : 8];
        while (end.timeIntervalSinceNow > 0) {
            NSEvent *e = [NSApp nextEventMatchingMask:NSEventMaskAny untilDate:end inMode:NSDefaultRunLoopMode dequeue:YES];
            if (e) [NSApp sendEvent:e];
        }
        [preview close];
    }
    return 0;
}
