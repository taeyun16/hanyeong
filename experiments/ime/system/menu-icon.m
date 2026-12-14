// A 16 pt keyboard silhouette. Clear keycaps reveal the menu bar underneath.
#import <AppKit/AppKit.h>

static void rounded(CGContextRef c, CGRect rect, CGFloat radius) {
    CGPathRef path=CGPathCreateWithRoundedRect(rect,radius,radius,NULL);
    CGContextAddPath(c,path);
    CGContextFillPath(c);
    CGPathRelease(path);
}

int main(int argc, const char **argv) {
    @autoreleasepool {
        if (argc!=2) return 2;
        NSString *dir=[NSString stringWithUTF8String:argv[1]];
        for (int scale=1; scale<=2; ++scale) {
            int n=16*scale;
            NSBitmapImageRep *bitmap=[[NSBitmapImageRep alloc] initWithBitmapDataPlanes:NULL
                pixelsWide:n pixelsHigh:n bitsPerSample:8 samplesPerPixel:4 hasAlpha:YES
                isPlanar:NO colorSpaceName:NSDeviceRGBColorSpace bytesPerRow:0 bitsPerPixel:0];
            if (!bitmap) return 1;
            bitmap.size=NSMakeSize(16,16);
            CGColorSpaceRef rgb=CGColorSpaceCreateDeviceRGB();
            CGContextRef c=CGBitmapContextCreate(bitmap.bitmapData,n,n,8,bitmap.bytesPerRow,
                                                   rgb,(CGBitmapInfo)kCGImageAlphaPremultipliedLast);
            CGColorSpaceRelease(rgb);
            if (!c) return 1;
            CGContextScaleCTM(c,scale,scale);
            CGContextClearRect(c,CGRectMake(0,0,16,16));
            CGContextSetRGBFillColor(c,0,0,0,1);
            rounded(c,CGRectMake(0,2,16,12),2.5);
            CGContextSetBlendMode(c,kCGBlendModeClear);
            for (int i=0; i<5; ++i) {
                CGFloat x=1+3*i;
                rounded(c,CGRectMake(x,10,2,2),0.45);
                rounded(c,CGRectMake(x,7,2,2),0.45);
            }
            rounded(c,CGRectMake(4,4,8,1.5),0.65);
            CGContextRelease(c);
            NSString *name=scale==1 ? @"LabKeyboardTemplate.png" : @"LabKeyboardTemplate@2x.png";
            NSData *data=[bitmap representationUsingType:NSBitmapImageFileTypePNG properties:@{}];
            if (![data writeToFile:[dir stringByAppendingPathComponent:name] atomically:YES]) return 1;
        }
    }
    return 0;
}
