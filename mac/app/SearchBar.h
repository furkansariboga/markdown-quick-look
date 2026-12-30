#import <Cocoa/Cocoa.h>

@class MDQPageView;

// Puts a search button into the title bar, which opens a bar to search the page.
// Does nothing before macOS 11: WebKit has no search for apps there.
void MDQAddSearch(NSWindow *window, MDQPageView *page);
