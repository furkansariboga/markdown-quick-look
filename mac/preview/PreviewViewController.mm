#import <Cocoa/Cocoa.h>
#import <Quartz/Quartz.h>

#import "MDQPageView.h"

// Named in Info.plist.
@interface PreviewViewController : NSViewController <QLPreviewingController>
@end

@implementation PreviewViewController

- (void)loadView {
    self.view = [[MDQPageView alloc] initWithFrame:NSMakeRect(0, 0, 860, 900)];
    self.preferredContentSize = NSMakeSize(860, 900);
}

- (void)preparePreviewOfFileAtURL:(NSURL *)url completionHandler:(void (^)(NSError *))handler {
    [(MDQPageView *)self.view loadURL:url completion:handler];
}

@end
