#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

static void path(char *buffer, size_t size, const char *home, const char *suffix) {
    int length = snprintf(buffer, size, "%s/%s", home, suffix);
    if (length < 0 || (size_t)length >= size)
        _exit(90);
}

static void swap_before_rename(const char *source, const char *target) {
    const char *home = getenv(WORKER_HOME_ENV);
    const char *name = strrchr(source, '/');
    name = name == NULL ? source : name + 1;
    const char *target_name = strrchr(target, '/');
    target_name = target_name == NULL ? target : target_name + 1;
    if (home == NULL || strncmp(name, ".tmp-", 5) != 0 || strcmp(target_name, "subst") != 0)
        return;

    char directory[PATH_MAX], moved[PATH_MAX], outside[PATH_MAX], temp[PATH_MAX], marker[PATH_MAX];
    path(directory, sizeof directory, home, ".bat/run/linux-host/boot-boot-a");
    path(moved, sizeof moved, home, "moved-boot");
    path(outside, sizeof outside, home, "outside");
    path(temp, sizeof temp, outside, name);
    path(marker, sizeof marker, home, "swap-complete");
    if (unsetenv(WORKER_HOME_ENV) != 0 || rename(directory, moved) != 0 ||
        symlink(outside, directory) != 0)
        _exit(91);
    FILE *file = fopen(temp, "wx");
    if (file == NULL || fputs("unrelated", file) < 0 || fclose(file) != 0)
        _exit(92);
    file = fopen(marker, "wx");
    if (file == NULL || fputs("swapped", file) < 0 || fclose(file) != 0)
        _exit(93);
}

static int fail_if_requested(const char *source, const char *target) {
    const char *home = getenv(WORKER_HOME_ENV);
    const char *name = strrchr(source, '/');
    name = name == NULL ? source : name + 1;
    const char *target_name = strrchr(target, '/');
    target_name = target_name == NULL ? target : target_name + 1;
    if (home == NULL || strncmp(name, ".tmp-", 5) != 0 || strcmp(target_name, "subst") != 0)
        return 0;
    char marker[PATH_MAX];
    path(marker, sizeof marker, home, "fail-rename");
    if (access(marker, F_OK) != 0)
        return 0;
    errno = EIO;
    return 1;
}

int rename(const char *source, const char *target) {
    int (*next)(const char *, const char *) = dlsym(RTLD_NEXT, "rename");
    if (next == NULL)
        _exit(94);
    if (fail_if_requested(source, target))
        return -1;
    swap_before_rename(source, target);
    return next(source, target);
}

int renameat(int source_dir, const char *source, int target_dir, const char *target) {
    int (*next)(int, const char *, int, const char *) = dlsym(RTLD_NEXT, "renameat");
    if (next == NULL)
        _exit(94);
    if (fail_if_requested(source, target))
        return -1;
    swap_before_rename(source, target);
    return next(source_dir, source, target_dir, target);
}
