#import <AppKit/AppKit.h>

// The blocks at the start of a file; see mdq_outline in markdown_core.h.
NSString *MDQOutline(NSURL *url, NSError **error);
// Draws them as a small page. Always black on white, like other documents.
void MDQDrawThumbnail(CGContextRef context, NSRect bounds, NSString *outline);
