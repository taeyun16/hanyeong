// Optional lab build only. At most 16 duration pairs per process, no text,
// physical key codes, raw timestamps or web addresses.
#include <fcntl.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>

static void HYRecordCost(id<IMKTextInput> client,uint64_t toggle,uint64_t first) {
    static unsigned samples;
    if (samples>=16) return;
    NSString *bundle=[client bundleIdentifier];
    const char *category = [bundle isEqual:@"com.superlogical.rex"] ? "Rex" :
        ([bundle isEqual:@"com.apple.Safari"] || [bundle hasPrefix:@"com.apple.WebKit."]) ? "Safari" : NULL;
    if (!category) return;
    samples++;
    dispatch_async(dispatch_get_global_queue(QOS_CLASS_UTILITY,0), ^{
        int fd=open(HY_LAB_METRICS,O_WRONLY|O_APPEND|O_NOFOLLOW|O_NONBLOCK);
        if (fd<0) return;
        struct stat st;
        if (!fstat(fd,&st) && S_ISREG(st.st_mode) && st.st_uid==getuid() &&
            !(st.st_mode & 077) && st.st_nlink==1 && time(NULL)-st.st_birthtime<1800)
            dprintf(fd,"%s %llu %llu\n",category,toggle,first);
        close(fd);
    });
}
