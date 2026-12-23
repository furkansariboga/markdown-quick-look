#import <AppKit/AppKit.h>
#import <QuickLookThumbnailing/QuickLookThumbnailing.h>

#import "MDQThumbnail.h"

// Named in Info.plist.
@interface ThumbnailProvider : QLThumbnailProvider
@end

@implementation ThumbnailProvider

- (void)provideThumbnailForFileRequest:(QLFileThumbnailRequest *)request
                     completionHandler:(void (^)(QLThumbnailReply *, NSError *))handler {
    NSError *error = nil;
    NSString *outline = MDQOutline(request.fileURL, &error);
    if (!outline) {
        handler(nil, error);
        return;
    }
    // A sheet of paper that is as high as it may be.
    CGFloat height = MIN(request.maximumSize.height, request.maximumSize.width / 0.77);
    NSSize size = NSMakeSize(round(height * 0.77), height);
    handler([QLThumbnailReply replyWithContextSize:size
                                      drawingBlock:^BOOL(CGContextRef context) {
                                          // The context is in pixels, not in points, on some systems.
                                          MDQDrawThumbnail(context, CGContextGetClipBoundingBox(context), outline);
                                          return YES;
                                      }],
            nil);
}

@end
