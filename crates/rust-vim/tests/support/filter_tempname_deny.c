#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <stdlib.h>
#include <string.h>
#include <sys/syscall.h>
#include <sys/types.h>
#include <unistd.h>
static void record(const char *kind, const char *path) {
    const char *trace=getenv("RV_TEST_TEMPDIR_TRACE");
    if (!trace) return;
    int fd=syscall(SYS_openat,AT_FDCWD,trace,O_WRONLY|O_CREAT|O_APPEND,0600);
    if (fd>=0) { syscall(SYS_write,fd,kind,strlen(kind));syscall(SYS_write,fd,path,strlen(path));syscall(SYS_write,fd,"\n",1);syscall(SYS_close,fd); }
}
char *mkdtemp(char *path) {
    if (getenv("RV_TEST_TEMPDIR_DENY")) {record("mkdtemp ",path);errno=EACCES;return NULL;}
    char *(*real)(char*)=dlsym(RTLD_NEXT,"mkdtemp");return real(path);
}
int mkdir(const char *path, mode_t mode) {
    if (getenv("RV_TEST_TEMPDIR_DENY") && strstr(path,"/rust-vim-filter-")) {record("mkdir ",path);errno=EACCES;return -1;}
    int (*real)(const char*,mode_t)=dlsym(RTLD_NEXT,"mkdir");return real(path,mode);
}
int mkdirat(int dir,const char *path, mode_t mode) {
    if (getenv("RV_TEST_TEMPDIR_DENY") && strstr(path,"rust-vim-filter-")) {record("mkdirat ",path);errno=EACCES;return -1;}
    int (*real)(int,const char*,mode_t)=dlsym(RTLD_NEXT,"mkdirat");return real(dir,path,mode);
}
