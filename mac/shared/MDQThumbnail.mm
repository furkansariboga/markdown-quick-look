#import "MDQThumbnail.h"

#import "markdown_core.h"

NSString *MDQOutline(NSURL *url, NSError **error) {
    NSFileHandle *file = [NSFileHandle fileHandleForReadingFromURL:url error:error];
    if (!file) return nil;
    NSData *data = nil;
    @try {
        data = [file readDataOfLength:32000];
    } @catch (NSException *) {  // a directory, or a disk that is gone
    }
    if (!data) {
        if (error) *error = [NSError errorWithDomain:NSCocoaErrorDomain code:NSFileReadUnknownError userInfo:nil];
        return nil;
    }
    size_t length = 0;
    uint8_t *bytes = mdq_outline((const uint8_t *)data.bytes, data.length, &length);
    NSString *text = [[NSString alloc] initWithBytes:bytes length:length encoding:NSUTF8StringEncoding];
    mdq_free(bytes, length);
    return text ?: @"";
}

static NSColor *gray(CGFloat white) { return [NSColor colorWithSRGBRed:white green:white blue:white * 1.01 alpha:1]; }

void MDQDrawThumbnail(CGContextRef context, NSRect bounds, NSString *outline) {
    [NSGraphicsContext saveGraphicsState];
    NSGraphicsContext.currentContext = [NSGraphicsContext graphicsContextWithCGContext:context flipped:YES];
    CGContextSetRGBFillColor(context, 1, 1, 1, 1);
    CGContextFillRect(context, bounds);
    // The page is laid out 420 wide, with the origin at the top. Small pictures
    // show less of it, so that something can be recognized.
    CGFloat width = bounds.size.width < 100 ? 210 : bounds.size.width < 260 ? 320 : 420;
    CGFloat scale = bounds.size.width / width, height = bounds.size.height / scale, margin = width * 0.08, y = margin;
    CGContextTranslateCTM(context, NSMinX(bounds), NSMaxY(bounds));
    CGContextScaleCTM(context, scale, -scale);

    NSFont *mono = [NSFont userFixedPitchFontOfSize:10.5] ?: [NSFont systemFontOfSize:10.5];
    unichar last = 0;
    for (NSString *line in [outline componentsSeparatedByString:@"\n"]) {
        if (line.length < 2 || y > height) continue;
        unichar kind = [line characterAtIndex:0];
        NSString *text = [line substringFromIndex:1];
        NSFont *font = [NSFont systemFontOfSize:12.5];
        NSColor *color = gray(0.16);
        CGFloat left = margin, gap = 7;
        if (kind >= '1' && kind <= '4') {
            CGFloat sizes[] = {25, 19, 15.5, 13.5};
            font = [NSFont systemFontOfSize:sizes[kind - '1'] weight:NSFontWeightBold];
            color = gray(0.08);
            if (last) y += 7;
        } else if (kind == 'l' || kind == 'x' || kind == 'o') {
            left += 17;
            gap = 4;
        } else if (kind == 'q') {
            left += 13;
            color = gray(0.42);
        } else if (kind == 'c') {
            font = mono;
            left += 9;
            gap = 0;
        } else if (kind == 't') {
            gap = 0;
            font = [NSFont systemFontOfSize:11 weight:last == 't' ? NSFontWeightRegular : NSFontWeightSemibold];
        }
        if ((last == 'c' || last == 't') && kind != last) y += 11;
        if (kind == 'c' && last != 'c') y += 5;

        NSMutableParagraphStyle *style = [[NSMutableParagraphStyle alloc] init];
        style.lineBreakMode = kind == 'c' || kind == 't' ? NSLineBreakByClipping : NSLineBreakByWordWrapping;
        NSDictionary *look = @{NSFontAttributeName : font, NSForegroundColorAttributeName : color, NSParagraphStyleAttributeName : style};
        NSStringDrawingOptions options = NSStringDrawingUsesLineFragmentOrigin;
        CGFloat available = width - margin - left;
        if (kind == 't') {
            NSArray<NSString *> *cells = [text componentsSeparatedByString:@"\x1f"];
            CGFloat cell = (width - 2 * margin) / MAX(1u, MIN(cells.count, 6u));
            for (NSUInteger i = 0; i < MIN(cells.count, 6u); i++) {
                NSRect box = NSMakeRect(margin + i * cell, y, cell, 19);
                if (last != 't') {
                    [gray(0.95) setFill];
                    NSRectFill(box);
                }
                [gray(0.82) setStroke];
                [NSBezierPath strokeRect:box];
                [cells[i] drawWithRect:NSInsetRect(box, 5, 2.5) options:options attributes:look context:nil];
            }
            y += 19;
        } else {
            CGFloat used = ceil([text boundingRectWithSize:NSMakeSize(available, 1000) options:options attributes:look context:nil].size.height);
            if (kind == 'c') {
                used = 14;
                [gray(0.955) setFill];
                // The first line also paints the edge above it.
                CGFloat above = last == 'c' ? -5 : 5;  // the line before has painted that part
                NSRectFill(NSMakeRect(margin, y - above, width - 2 * margin, used + above + 5));
            }
            if (kind == 'q') {
                [gray(0.8) setFill];
                NSRectFill(NSMakeRect(margin, y, 3, used));
            }
            if (kind == 'l') {
                [gray(0.35) setFill];
                [[NSBezierPath bezierPathWithOvalInRect:NSMakeRect(margin + 5, y + 6, 4.5, 4.5)] fill];
            }
            if (kind == 'x' || kind == 'o') {
                NSBezierPath *box = [NSBezierPath bezierPathWithRoundedRect:NSMakeRect(margin + 1, y + 2.5, 10.5, 10.5) xRadius:2.5 yRadius:2.5];
                [[NSColor colorWithSRGBRed:0 green:0.4 blue:0.85 alpha:1] set];
                if (kind == 'x') [box fill];
                [gray(kind == 'x' ? 0.4 : 0.6) setStroke];
                if (kind == 'o') [box stroke];
            }
            [text drawWithRect:NSMakeRect(left, y, available, used) options:options attributes:look context:nil];
            y += used;
        }
        y += gap;
        last = kind;
    }
    [NSGraphicsContext restoreGraphicsState];
}
