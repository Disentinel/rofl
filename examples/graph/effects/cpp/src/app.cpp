#include <cstdio>
#include <cstdlib>
#include <chrono>
#include <thread>
#include <fstream>
#include <iostream>
#include <filesystem>
#include <random>
#include <vector>
#include <algorithm>
#include <fcntl.h>
#include <unistd.h>
#include <sys/mman.h>
#include <dirent.h>

void save(const char* path, const char* data) {
    FILE* f = std::fopen(path, "w");
    std::fwrite(data, 1, 3, f);
    std::fclose(f);
}

void posix_write(const char* path) {
    int fd = ::open(path, O_WRONLY | O_CREAT, 0644);
    ::write(fd, "x", 1);
    ::fsync(fd);
    ::close(fd);
}

void posix_read(const char* path, char* buf) {
    int fd = ::open(path, O_RDONLY);
    ::pread(fd, buf, 4, 0);
    ::mmap(nullptr, 4, PROT_READ, MAP_SHARED, fd, 0);
    ::close(fd);
}

void posix_meta(const char* path) {
    ::unlink(path);
    std::rename(path, "x");
    ::flock(3, 0);
    ::opendir(path);
}

void rm(const char* path) {
    std::filesystem::remove(path);
}

void nap() {
    std::this_thread::sleep_for(std::chrono::microseconds(5));
}

long clock_now() {
    return std::chrono::system_clock::now().time_since_epoch().count();
}

int dice() {
    std::random_device rd;
    return rd() + std::rand();
}

void say(const char* m) {
    std::cout << m << std::endl;
    std::printf("%s", m);
    std::puts(m);
}

void complain(const char* m) {
    std::fprintf(stderr, "%s", m);
}

void tofile(FILE* f, const char* m) {
    std::fprintf(f, "%s", m);
}

void bye() {
    std::exit(1);
}

const char* home() {
    return std::getenv("HOME");
}

void stream(const char* path) {
    std::ifstream in(path);
    std::ofstream out(path);
    out << "x";
}

int pure(int a, int b) {
    return std::max(a, b);
}

void temp_stream(const char* path) {
    std::ofstream(path) << "x";
    std::ifstream* in = new std::ifstream(path);
    char c[4];
    in->read(c, 4);
}

void spawn_thread() {
    std::thread t(nap);
    t.join();
    std::thread(nap).detach();
}

int local_dice() {
    std::mt19937 gen(std::random_device{}());
    return gen();
}

namespace fs = std::filesystem;

void alias_fs(const char* path) {
    fs::create_directories(path);
    if (fs::exists(path)) {
        fs::remove_all(path);
    }
}

int shell() {
    return std::system("ls");
}

void clock_wait() {
    std::this_thread::sleep_until(std::chrono::steady_clock::now());
}

void declared_streams(const char* path, char* buf) {
    std::ifstream in2;
    in2.open(path);
    in2.read(buf, 4);
    std::ofstream out2;
    out2.write(buf, 4);
}

class Store {
    std::FILE* log_;
    std::random_device rd_;
 public:
    void load(const char* p) {
        std::ifstream in(p);
        std::thread t(nap);
        std::fprintf(stderr, "%s", p);
    }
};

void prune(std::vector<int>& v, const char* p) {
    v.erase(std::remove(v.begin(), v.end(), 0), v.end());
    std::remove(p);
}
