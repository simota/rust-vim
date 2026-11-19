#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdatomic.h>
#include <stdlib.h>
#include <string.h>
#include <sys/syscall.h>
#include <time.h>
#include <unistd.h>

static atomic_int slowed;

static int pause_input(const char *release) {
    const struct timespec delay = {0, 10000000};
    for (int attempt = 0; attempt < 1000; ++attempt) {
        if (access(release, F_OK) == 0)
            return 0;
        if (errno != ENOENT)
            return -1;
        nanosleep(&delay, NULL);
    }
    errno = ETIMEDOUT;
    return -1;
}

ssize_t write(int fd, const void *data, size_t length) {
    const char *release = getenv("RV_TEST_INPUT_SLOW_RELEASE");
    if (release && length && !atomic_load(&slowed)) {
        char link[64], path[4096];
        snprintf(link, sizeof(link), "/proc/self/fd/%d", fd);
        ssize_t size = syscall(SYS_readlinkat, AT_FDCWD, link, path, sizeof(path) - 1);
        if (size > 0) {
            path[size] = 0;
            const char *native = getenv("RV_TEST_NATIVE_FILTER_DIR");
            const char *pid = getenv("RV_TEST_NATIVE_FILTER_PID");
            size_t prefix = native ? strlen(native) : 0;
            int root_input = strstr(path, "/rust-vim-filter-") && size >= 6
                && !strcmp(path + size - 6, "/input");
            int native_input = prefix && pid && atol(pid) == (long)getpid()
                && (size_t)size > prefix && !strncmp(path, native, prefix)
                && path[prefix] == '/';
            if ((root_input || native_input) && !atomic_exchange(&slowed, 1)) {
                const char *trace = getenv("RV_TEST_INPUT_SLOW_TRACE");
                if (trace) {
                    int log = syscall(SYS_openat, AT_FDCWD, trace,
                                      O_WRONLY | O_CREAT | O_APPEND, 0600);
                    if (log >= 0) {
                        char row[4300];
                        int count = snprintf(row, sizeof(row), "entered\t%s\n", path);
                        syscall(SYS_write, log, row, count);
                        syscall(SYS_close, log);
                    }
                }
                if (pause_input(release) != 0)
                    return -1;
            }
        }
    }
    ssize_t (*real_write)(int, const void *, size_t) = dlsym(RTLD_NEXT, "write");
    return real_write(fd, data, length);
}
