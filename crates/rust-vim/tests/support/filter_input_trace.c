#define _GNU_SOURCE
#include <dlfcn.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/syscall.h>
#include <unistd.h>

ssize_t write(int fd, const void *data, size_t length) {
    const char *trace = getenv("RV_TEST_FILTER_WRITE_TRACE");
    if (trace && (syscall(SYS_fcntl, fd, F_GETFL) & O_ACCMODE) != O_RDONLY) {
        char link[64], path[4096];
        snprintf(link, sizeof(link), "/proc/self/fd/%d", fd);
        ssize_t size = syscall(SYS_readlinkat, AT_FDCWD, link, path, sizeof(path) - 1);
        if (size > 0) {
            path[size] = 0;
            const char *native = getenv("RV_TEST_NATIVE_FILTER_DIR");
            const char *pid = getenv("RV_TEST_NATIVE_FILTER_PID");
            size_t prefix = native ? strlen(native) : 0;
            int match = (strstr(path, "/rust-vim-filter-") && size >= 6
                         && !strcmp(path + size - 6, "/input"))
                || (prefix && pid && atol(pid) == (long)getpid()
                    && (size_t)size > prefix && !strncmp(path, native, prefix)
                    && path[prefix] == '/');
            if (match) {
                int log = syscall(SYS_openat, AT_FDCWD, trace,
                                  O_WRONLY | O_CREAT | O_APPEND, 0600);
                if (log >= 0) {
                    char row[4300];
                    int count = snprintf(row, sizeof(row), "%zu\t%s\n", length, path);
                    syscall(SYS_write, log, row, count);
                    syscall(SYS_close, log);
                }
            }
        }
    }
    ssize_t (*real_write)(int, const void *, size_t) = dlsym(RTLD_NEXT, "write");
    return real_write(fd, data, length);
}
