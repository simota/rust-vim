#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

ssize_t read(int fd, void *buffer, size_t length)
{
    ssize_t (*original)(int, void *, size_t) = dlsym(RTLD_NEXT, "read");
    const char *target = getenv("RV_PAUSE_READ_PATH");
    const char *armed = getenv("RV_PAUSE_READ_ARMED");
    const char *waiting = getenv("RV_PAUSE_READ_WAITING");
    const char *release = getenv("RV_PAUSE_READ_RELEASE");
    if (target != NULL && armed != NULL && waiting != NULL && release != NULL
            && access(armed, F_OK) == 0) {
        char descriptor[64];
        char path[PATH_MAX];
        snprintf(descriptor, sizeof(descriptor), "/proc/self/fd/%d", fd);
        ssize_t size = readlink(descriptor, path, sizeof(path) - 1);
        if (size >= 0) {
            path[size] = '\0';
            if (strcmp(path, target) == 0) {
                int marker = open(waiting, O_WRONLY | O_CREAT | O_EXCL | O_CLOEXEC, 0600);
                if (marker >= 0) {
                    close(marker);
                    struct timespec delay = {0, 1000000};
                    for (int i = 0; i < 15000; i++) {
                        if (access(release, F_OK) == 0)
                            return original(fd, buffer, length);
                        nanosleep(&delay, NULL);
                    }
                    errno = ETIMEDOUT;
                    return -1;
                }
            }
        }
    }
    return original(fd, buffer, length);
}
