#define _GNU_SOURCE
#include <dlfcn.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

static void make_path(char *destination, size_t size, const char *home, const char *suffix) {
    int length = snprintf(destination, size, "%s/%s", home, suffix);
    if (length < 0 || (size_t)length >= size)
        _exit(90);
}

static void swap_if_target(const char *path) {
    const char *home = getenv(WORKER_HOME_ENV);
    if (home == NULL)
        return;

    char target[PATH_MAX], moved[PATH_MAX], outside[PATH_MAX], marker[PATH_MAX];
    make_path(target, sizeof target, home, ".bat");
    make_path(moved, sizeof moved, home, "moved-bat");
    make_path(outside, sizeof outside, home, "outside");
    make_path(marker, sizeof marker, home, "swap-complete");
    if (strcmp(path, target) != 0)
        return;

    if (unsetenv(WORKER_HOME_ENV) != 0 || rename(target, moved) != 0 ||
        symlink(outside, target) != 0)
        _exit(91);
    FILE *file = fopen(marker, "wx");
    if (file == NULL || fputs("swapped", file) < 0 || fclose(file) != 0)
        _exit(92);
}

int chmod(const char *path, mode_t mode) {
    int (*next)(const char *, mode_t) = dlsym(RTLD_NEXT, "chmod");
    if (next == NULL)
        _exit(93);
    swap_if_target(path);
    return next(path, mode);
}

int fchmod(int fd, mode_t mode) {
    int (*next)(int, mode_t) = dlsym(RTLD_NEXT, "fchmod");
    if (next == NULL)
        _exit(93);
    if (getenv(WORKER_HOME_ENV) == NULL)
        return next(fd, mode);
    char link_path[64], target[PATH_MAX];
    int path_length = snprintf(link_path, sizeof link_path, "/proc/self/fd/%d", fd);
    if (path_length < 0 || (size_t)path_length >= sizeof link_path)
        _exit(94);
    ssize_t length = readlink(link_path, target, sizeof target - 1);
    if (length < 0 || (size_t)length >= sizeof target - 1)
        _exit(94);
    target[length] = '\0';
    swap_if_target(target);
    return next(fd, mode);
}
