#define _GNU_SOURCE
#include <dlfcn.h>
#include <time.h>

/* Keep undo ages deterministic; input and I/O deadlines use the real monotonic clock. */
time_t time(time_t *result)
{
    time_t value = 1000;
    if (result != NULL)
        *result = value;
    return value;
}

int clock_gettime(clockid_t clock, struct timespec *result)
{
    if (clock == CLOCK_REALTIME) {
        result->tv_sec = 1000;
        result->tv_nsec = 0;
        return 0;
    }
    int (*original)(clockid_t, struct timespec *) = dlsym(RTLD_NEXT, "clock_gettime");
    return original(clock, result);
}
