#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <stdarg.h>
#include <stdlib.h>
#include <string.h>
#include <sys/syscall.h>
#include <unistd.h>
static int deny(const char *path, int flags) {
    size_t n = path ? strlen(path) : 0;
    if (!getenv("RV_TEST_FILTER_DENY") || !path || !(flags & (O_WRONLY|O_RDWR|O_CREAT))) return 0;
    const char *native = getenv("RV_TEST_NATIVE_FILTER_DIR");
    size_t length = native ? strlen(native) : 0;
    int native_input = length && n > length && !strncmp(path, native, length) && path[length] == '/';
    int root_input = strstr(path, "/rust-vim-filter-") && n >= 6 && !strcmp(path+n-6, "/input");
    if (!native_input && !root_input) return 0;
    const char *trace = getenv("RV_TEST_FILTER_TRACE");
    if (trace) {
        int fd = syscall(SYS_openat, AT_FDCWD, trace, O_WRONLY|O_CREAT|O_APPEND, 0600);
        if (fd >= 0) { syscall(SYS_write,fd,path,n);syscall(SYS_write,fd,"\n",1);syscall(SYS_close,fd); }
    }
    errno = EACCES; return 1;
}
#define OPEN_WRAPPER(name) \
int name(const char *path, int flags, ...) { \
    mode_t mode=0; if ((flags&O_CREAT) || (flags&O_TMPFILE)==O_TMPFILE) { va_list a;va_start(a,flags);mode=va_arg(a,mode_t);va_end(a); } \
    if (deny(path, flags)) return -1; \
    int (*real)(const char*,int,...)=dlsym(RTLD_NEXT,#name);return real(path,flags,mode); \
}
#define OPENAT_WRAPPER(name) \
int name(int dir, const char *path, int flags, ...) { \
    mode_t mode=0; if ((flags&O_CREAT) || (flags&O_TMPFILE)==O_TMPFILE) { va_list a;va_start(a,flags);mode=va_arg(a,mode_t);va_end(a); } \
    if (deny(path, flags)) return -1; \
    int (*real)(int,const char*,int,...)=dlsym(RTLD_NEXT,#name);return real(dir,path,flags,mode); \
}
OPEN_WRAPPER(open)
OPEN_WRAPPER(open64)
OPENAT_WRAPPER(openat)
OPENAT_WRAPPER(openat64)
