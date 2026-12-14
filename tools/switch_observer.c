// Short-lived independent TIS observer for switch_lab. No event tap or key input.
#include <Carbon/Carbon.h>
#include <stdio.h>
#include <time.h>
#include <unistd.h>
static int read_language(void) {
    TISInputSourceRef source=TISCopyCurrentKeyboardInputSource();
    if (!source) return -1;
    CFStringRef key=TISGetInputSourceProperty(source,kTISPropertyInputSourceID);
    int result=-1;
    if (key && CFEqual(key,CFSTR("com.apple.keylayout.ABC"))) result=0;
    if (key && CFEqual(key,CFSTR("com.apple.inputmethod.Korean.2SetKorean"))) result=1;
    CFRelease(source);
    return result;
}
int main(void) {
    setbuf(stdout,NULL);
    uint64_t last=clock_gettime_nsec_np(CLOCK_UPTIME_RAW), end=last+45000000000ULL;
    int previous=-1;
    pid_t parent=getppid();
    while (last<end && getppid()==parent) {
        int current=read_language();
        uint64_t t=clock_gettime_nsec_np(CLOCK_UPTIME_RAW);
        if (current!=previous) printf("SOURCE,%d,%llu,%llu\n",current,(unsigned long long)last,(unsigned long long)t);
        previous=current;
        last=t;
        CFRunLoopRunInMode(kCFRunLoopDefaultMode,0.001,false);
    }
    return 0;
}
