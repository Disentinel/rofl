#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <fcntl.h>
#include <time.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <netdb.h>

int fetch(const char *host, int port) {
    int s = socket(AF_INET, SOCK_STREAM, 0);
    connect(s, 0, 0);
    send(s, "x", 1, 0);
    return s;
}

int serve(int s) {
    bind(s, 0, 0);
    listen(s, 5);
    return accept(s, 0, 0);
}

int resolve(const char *host) {
    return getaddrinfo(host, 0, 0, 0);
}

int save(const char *path, const char *data) {
    FILE *f = fopen(path, "w");
    fwrite(data, 1, strlen(data), f);
    fclose(f);
    return 0;
}

int load(const char *path, char *buf, int n) {
    FILE *f = fopen(path, "r");
    int r = fread(buf, 1, n, f);
    fclose(f);
    return r;
}

int rawwrite(const char *path) {
    int fd = open(path, O_WRONLY | O_CREAT, 0644);
    write(fd, "x", 1);
    fsync(fd);
    close(fd);
    return 0;
}

int clean(const char *path) {
    unlink(path);
    rename(path, "other");
    mkdir("d", 0755);
    return 0;
}

long size(const char *path) {
    struct stat st;
    stat(path, &st);
    return st.st_size;
}

int run(void) {
    if (fork() == 0) {
        execvp("ls", 0);
    }
    return system("ls");
}

void quit(void) {
    exit(1);
}

const char *home(void) {
    setenv("A", "b", 1);
    return getenv("HOME");
}

long now(void) {
    struct timespec ts;
    clock_gettime(0, &ts);
    return time(0);
}

void nap(void) {
    sleep(1);
    usleep(100);
}

int dice(void) {
    srand(1);
    return rand() + random();
}

void say(const char *m) {
    printf("%s\n", m);
    puts(m);
    putchar('x');
}

void complain(const char *m) {
    fprintf(stderr, "%s\n", m);
}

void tofile(FILE *f, const char *m) {
    fprintf(f, "%s\n", m);
}

int pure(const char *a, const char *b) {
    char buf[10];
    memcpy(buf, a, 3);
    return strcmp(a, b) + strlen(a);
}

void modes(const char *p) {
    FILE *r = fopen(p, "rb");
    FILE *a = fopen(p, "a+");
    fprintf(stderr, "%s", p);
    fputs(p, stdout);
}
