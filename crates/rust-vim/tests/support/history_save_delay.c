/* 前置saveの完了前に観測を開始する競合を、400msの遅延で検証する。 */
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
static atomic_int delayed;
/* 履歴の経過秒数だけを固定する。警告待機と400ms遅延の単調時計は実時間を使う。 */
time_t time(time_t *result) {
    time_t fixed = 1800000000;
    if (result) *result = fixed;
    return fixed;
}
int clock_gettime(clockid_t clock, struct timespec *result) {
    if (clock == CLOCK_REALTIME) {
        result->tv_sec = 1800000000;
        result->tv_nsec = 0;
        return 0;
    }
    return syscall(SYS_clock_gettime, clock, result);
}
static void trace(const char *stage, const char *path) {
    const char *target = getenv("RV_TEST_HISTORY_SAVE_DELAY_TRACE");
    if (!target) return;
    int fd = syscall(SYS_openat, AT_FDCWD, target, O_WRONLY|O_CREAT|O_APPEND|O_CLOEXEC, 0600);
    if (fd < 0) return;
    struct timespec now; clock_gettime(CLOCK_MONOTONIC, &now);
    char line[8192];
    int count = snprintf(line, sizeof(line), "%s %ld %ld.%09ld %s\n", stage, (long)getpid(), now.tv_sec, now.tv_nsec, path);
    if (count > 0 && count < (int)sizeof(line)) syscall(SYS_write, fd, line, (size_t)count);
    syscall(SYS_close, fd);
}
ssize_t write(int fd, const void *data, size_t count) {
    typedef ssize_t (*write_function)(int, const void *, size_t);
    static _Atomic(write_function) resolved_write;
    write_function real_write = atomic_load(&resolved_write);
    if (!real_write) {
        real_write = dlsym(RTLD_NEXT, "write");
        atomic_store(&resolved_write, real_write);
    }
    if (!getenv("RV_TEST_HISTORY_SAVE_DIRECTORY_DELAY")
            && count == 9 && memcmp(data, "def\nnext\n", 9) == 0) {
        char link[64], path[4096]; snprintf(link, sizeof(link), "/proc/self/fd/%d", fd);
        ssize_t n = readlink(link, path, sizeof(path)-1);
        if (n >= 0) {
            path[n] = 0;
            if (strstr(path, "/rv-w10-sub-pty-") && !atomic_exchange(&delayed, 1)) {
                trace("begin", path); usleep(400000); trace("end", path);
            }
        }
    }
    return real_write(fd, data, count);
}
int fsync(int fd) {
    if (getenv("RV_TEST_HISTORY_SAVE_DIRECTORY_DELAY")) {
        char link[64], path[4096]; snprintf(link, sizeof(link), "/proc/self/fd/%d", fd);
        ssize_t n = readlink(link, path, sizeof(path)-1);
        if (n >= 0) {
            path[n] = 0;
            char *prefix = strstr(path, "/rv-w10-sub-pty-");
            if (prefix && !strchr(prefix + 1, '/') && !atomic_exchange(&delayed, 1)) {
                trace("begin", path); usleep(700000); trace("end", path);
            }
        }
    }
    return syscall(SYS_fsync, fd);
}
