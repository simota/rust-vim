#define _GNU_SOURCE
#include <dlfcn.h>
#include <fcntl.h>
#include <iconv.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <strings.h>
#include <sys/syscall.h>
#include <time.h>
#include <unistd.h>
static atomic_int slowed;
static _Thread_local iconv_t output_converter = (iconv_t)-1;
iconv_t iconv_open(const char *to, const char *from) {
    iconv_t (*real_open)(const char *, const char *) = dlsym(RTLD_NEXT, "iconv_open");
    iconv_t result = real_open(to, from);
    if (result != (iconv_t)-1 && !strcasecmp(to, "iso-2022-jp") && !strcasecmp(from, "utf-8"))
        output_converter = result;
    return result;
}
int iconv_close(iconv_t cd) {
    if (output_converter == cd) output_converter = (iconv_t)-1;
    int (*real_close)(iconv_t) = dlsym(RTLD_NEXT, "iconv_close");
    return real_close(cd);
}
size_t iconv(iconv_t cd, char **input, size_t *remaining, char **output, size_t *space) {
    const char *arm = getenv("RV_TEST_CONVERSION_ARM");
    if (cd == output_converter && arm && input && *input && remaining && *remaining && !atomic_load(&slowed)
            && syscall(SYS_faccessat, AT_FDCWD, arm, F_OK) == 0
            && !atomic_exchange(&slowed, 1)) {
        const char *trace = getenv("RV_TEST_INPUT_SLOW_TRACE");
        if (trace) {
            int fd = syscall(SYS_openat, AT_FDCWD, trace, O_WRONLY|O_CREAT|O_APPEND, 0600);
            if (fd >= 0) {
                const char row[] = "entered\tconversion\n";
                syscall(SYS_write, fd, row, sizeof(row)-1);
                syscall(SYS_close, fd);
            }
        }
        struct timespec delay = {1,200000000};
        nanosleep(&delay, NULL);
    }
    size_t (*real_iconv)(iconv_t,char **,size_t *,char **,size_t *) = dlsym(RTLD_NEXT,"iconv");
    return real_iconv(cd,input,remaining,output,space);
}
