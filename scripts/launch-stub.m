// A disposable app for scripts/qualify-launch.sh. It logs its launches beside the fixture folder,
// shows which copy it is, and quits by itself.
#import <Cocoa/Cocoa.h>

@interface Stub : NSObject <NSApplicationDelegate>
@property NSWindow *window;
@end

@implementation Stub

- (void)log:(NSString *)event {
    NSBundle *bundle = NSBundle.mainBundle;
    // Outside the bundle, so that logging cannot change the version Dwight observes.
    NSString *path = [bundle objectForInfoDictionaryKey:@"DwightStubLog"];
    NSString *line = [NSString stringWithFormat:@"%@\t%d\t%@\n", event, getpid(), bundle.bundlePath];
    FILE *file = fopen(path.fileSystemRepresentation, "a");
    if (file) {
        fputs(line.UTF8String, file);
        fclose(file);
    }
}

- (void)applicationDidFinishLaunching:(NSNotification *)notification {
    [self log:@"launched"];
    self.window = [[NSWindow alloc] initWithContentRect:NSMakeRect(0, 0, 640, 80)
                                              styleMask:NSWindowStyleMaskTitled
                                                backing:NSBackingStoreBuffered
                                                  defer:NO];
    self.window.title = @"Dwight launch test";
    self.window.restorable = NO;
    self.window.releasedWhenClosed = NO;
    NSTextField *label = [NSTextField wrappingLabelWithString:NSBundle.mainBundle.bundlePath];
    label.frame = NSMakeRect(20, 10, 600, 50);
    [self.window.contentView addSubview:label];
    [self.window center];
    [self.window makeKeyAndOrderFront:nil];
    // In case the script is killed before it can clean up.
    [NSApp performSelector:@selector(terminate:) withObject:nil afterDelay:300];
}

- (void)applicationDidBecomeActive:(NSNotification *)notification {
    [self log:@"active"];
}

- (BOOL)applicationShouldHandleReopen:(NSApplication *)app hasVisibleWindows:(BOOL)visible {
    [self log:@"reopened"];
    return YES;
}

@end

int main(void) {
    @autoreleasepool {
        // A slow start, to show that Dwight's submission does not wait for it.
        sleep([[NSBundle.mainBundle objectForInfoDictionaryKey:@"DwightStubDelay"] unsignedIntValue]);
        Stub *stub = [Stub new];
        NSApplication.sharedApplication.delegate = stub;
        [NSApp run];
    }
    return 0;
}
