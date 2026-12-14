// Check the registered resource as AppKit loads it, without enabling the IME.
#import <AppKit/AppKit.h>

int main(int argc, const char **argv) {
    @autoreleasepool {
        if (argc != 2) return 2;
        NSString *path = [NSString stringWithUTF8String:argv[1]];
        if (!path.isAbsolutePath)
            path = [NSFileManager.defaultManager.currentDirectoryPath stringByAppendingPathComponent:path];
        NSBundle *bundle = [NSBundle bundleWithPath:path];
        NSString *name = [bundle objectForInfoDictionaryKey:@"tsInputMethodIconFileKey"];
        if (![name hasSuffix:@"Template.png"] ||
            ![[bundle objectForInfoDictionaryKey:@"TISIconIsTemplate"] boolValue]) return 2;

        for (int scale = 1; scale <= 2; scale++) {
            NSString *file = scale == 1 ? name :
                [name.stringByDeletingPathExtension stringByAppendingString:@"@2x.png"];
            NSString *url = [bundle.resourcePath stringByAppendingPathComponent:file];
            NSImage *image = [[NSImage alloc] initWithContentsOfFile:url];
            NSImageRep *rep = image.representations.firstObject;
            printf("%s %.2fx%.2f pt, %ldx%ld px\n", file.UTF8String,
                   image.size.width, image.size.height, (long)rep.pixelsWide, (long)rep.pixelsHigh);
            // PNG stores pixels per meter, so the DPI conversion can round slightly.
            if (!rep || rep.pixelsWide != 16 * scale || rep.pixelsHigh != 16 * scale ||
                fabs(image.size.width - 16) > 0.01 || fabs(image.size.height - 16) > 0.01) return 1;
            NSBitmapImageRep *png=[[NSBitmapImageRep alloc] initWithData:[NSData dataWithContentsOfFile:url]];
            if (!png.hasAlpha || png.samplesPerPixel!=4 || png.bitsPerSample!=8) return 1;
            NSUInteger clear=0, ink=0;
            for (NSInteger y=0; y<png.pixelsHigh; ++y) {
                for (NSInteger x=0; x<png.pixelsWide; ++x) {
                    NSUInteger p[4]={0};
                    [png getPixel:p atX:x y:y];
                    if (p[3] && (p[0] || p[1] || p[2])) return 1;
                    if (!p[3]) ++clear;
                    if (p[3]==255) ++ink;
                }
            }
            if (!clear || !ink) return 1;
        }
        return 0;
    }
}
