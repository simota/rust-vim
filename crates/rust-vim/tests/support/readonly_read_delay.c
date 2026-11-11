#define _GNU_SOURCE
#include <dlfcn.h>
#include <fcntl.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/syscall.h>
#include <time.h>
#include <unistd.h>
static atomic_int reads;
static void trace(const char *stage, const char *path) {
    const char *target = getenv("RV_TEST_READ_DELAY_TRACE");
    int fd = syscall(SYS_openat, AT_FDCWD, target, O_WRONLY|O_CREAT|O_APPEND|O_CLOEXEC, 0600);
    if (fd < 0) return;
    struct timespec now; clock_gettime(CLOCK_MONOTONIC, &now);
    char line[8192];
    int count = snprintf(line, sizeof(line), "%s %ld %ld.%09ld %s\n", stage, (long)getpid(), now.tv_sec, now.tv_nsec, path);
    if (count > 0 && count < (int)sizeof(line)) syscall(SYS_write, fd, line, (size_t)count);
    syscall(SYS_close, fd);
}
ssize_t read(int fd, void *data, size_t count) {
    typedef ssize_t (*read_function)(int, void *, size_t);
    static _Atomic(read_function) resolved_read;
    read_function real_read = atomic_load(&resolved_read);
    if (!real_read) { real_read = dlsym(RTLD_NEXT, "read"); atomic_store(&resolved_read, real_read); }
    if (getenv("RV_TEST_READ_DELAY_TRACE")) {
        char link[64], path[4096]; snprintf(link, sizeof(link), "/proc/self/fd/%d", fd);
        ssize_t n = readlink(link, path, sizeof(path)-1);
        if (n >= 7) {
            path[n] = 0;
            if (strstr(path, "/rv-w10-sub-pty-") && strcmp(path+n-7, "/source") == 0
                    && lseek(fd, 0, SEEK_CUR) == 0 && atomic_fetch_add(&reads, 1) == 1) {
                trace("begin", path); usleep(700000); trace("end", path);
            }
        }
    }
    return real_read(fd, data, count);
}
