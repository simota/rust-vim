#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/syscall.h>
#include <unistd.h>
static unsigned int writes;
static int input_path(int fd, char *path, size_t capacity) {
    if (!getenv("RV_TEST_FILTER_INPUT_FAULT")) return 0;
    if ((syscall(SYS_fcntl, fd, F_GETFL) & O_ACCMODE) == O_RDONLY) return 0;
    char link[64];
    snprintf(link, sizeof(link), "/proc/self/fd/%d", fd);
    ssize_t size = syscall(SYS_readlinkat, AT_FDCWD, link, path, capacity - 1);
    if (size <= 0) return 0;
    path[size] = 0;
    const char *native = getenv("RV_TEST_NATIVE_FILTER_DIR");
    size_t prefix = native ? strlen(native) : 0;
    return (strstr(path, "/rust-vim-filter-") && size >= 6 && !strcmp(path + size - 6, "/input"))
        || (prefix && (size_t)size > prefix && !strncmp(path, native, prefix) && path[prefix] == '/');
}
static void record(const char *stage, const char *action, size_t count, const char *path) {
    const char *trace = getenv("RV_TEST_FILTER_INPUT_TRACE");
    if (!trace) return;
    int log = syscall(SYS_openat, AT_FDCWD, trace, O_WRONLY | O_CREAT | O_APPEND, 0600);
    if (log >= 0) {
        char row[4400];
        int size = snprintf(row, sizeof(row), "%s\t%s\t%ld\t%zu\t%s\n", stage, action, (long)getpid(), count, path);
        syscall(SYS_write, log, row, size);
        syscall(SYS_close, log);
    }
}
ssize_t write(int fd, const void *data, size_t length) {
    char path[4096];
    if (length && input_path(fd, path, sizeof(path))) {
        const char *mode = getenv("RV_TEST_FILTER_INPUT_FAULT");
        if (strstr(mode, "partial") && writes++ == 0 && length > 1) {
            size_t amount = length > 7 ? 7 : length - 1;
            record("write", "partial", amount, path);
            return syscall(SYS_write, fd, data, amount);
        }
        if (strstr(mode, "write") || strstr(mode, "partial")) {
            record("write", "fail", length, path);
            const char *delay = getenv("RV_TEST_FILTER_INPUT_DELAY_US");
            if (delay && atoi(delay) > 0) usleep((useconds_t)atoi(delay));
            errno = ENOSPC;
            return -1;
        }
        record("write", "pass", length, path);
    }
    ssize_t (*real)(int, const void *, size_t) = dlsym(RTLD_NEXT, "write");
    return real(fd, data, length);
}
int fsync(int fd) {
    char path[4096];
    if (input_path(fd, path, sizeof(path))) {
        if (strstr(getenv("RV_TEST_FILTER_INPUT_FAULT"), "fsync")) {
            record("fsync", "fail", 0, path);
            errno = EIO;
            return -1;
        }
        record("fsync", "pass", 0, path);
    }
    int (*real)(int) = dlsym(RTLD_NEXT, "fsync");
    return real(fd);
}
int close(int fd) {
    char path[4096];
    if (input_path(fd, path, sizeof(path))) {
        if (strstr(getenv("RV_TEST_FILTER_INPUT_FAULT"), "close")) {
            record("close", "fail", 0, path);
            syscall(SYS_close, fd);
            errno = EIO;
            return -1;
        }
        record("close", "pass", 0, path);
    }
    int (*real)(int) = dlsym(RTLD_NEXT, "close");
    return real(fd);
}
