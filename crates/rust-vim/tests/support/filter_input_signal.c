/* Reuse the existing input-fd identification and syscall trace unchanged. */
#define write signal_base_write
#include "filter_input_failure.c"
#undef write
#include <stdatomic.h>
static _Atomic int held;
ssize_t write(int fd, const void *data, size_t length) {
    char path[4096];
    const char *blocked = getenv("RV_TEST_FILTER_SIGNAL_BLOCK");
    const char *release = getenv("RV_TEST_FILTER_SIGNAL_RELEASE");
    if (length && blocked && release && input_path(fd, path, sizeof(path))
            && atomic_exchange(&held, 1) == 0) {
        int marker = syscall(SYS_openat, AT_FDCWD, blocked, O_WRONLY | O_CREAT, 0600);
        if (marker >= 0) syscall(SYS_close, marker);
        while (access(release, F_OK)) usleep(1000);
    }
    return signal_base_write(fd, data, length);
}
