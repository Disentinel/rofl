// SysUtil: each reaches the disk, the environment, a process, the clock, a stream, the host or the network
#include <chrono>
#include <cstdio>
#include <cstdlib>
#include <ctime>
#include <filesystem>
#include <fstream>
#include <future>
#include <iostream>
#include <locale>
#include <netdb.h>
#include <random>
#include <string>
#include <thread>
#include <unistd.h>
#include <vector>

class SysUtil {
public:
    static std::string readConfig(const std::string& path) {
        std::ifstream in(path);
        std::string line, all;
        while (std::getline(in, line)) all += line;
        return all;
    }

    static void writeLines(const std::string& path, const std::vector<std::string>& lines) {
        std::ofstream out(path);
        for (const std::string& l : lines) out.write(l.data(), static_cast<std::streamsize>(l.size()));
    }

    static std::string homeDir() {
        const char* h = std::getenv("HOME");
        return h ? std::string(h) : std::string();
    }

    static int gitHead() {
        return std::system("git rev-parse HEAD");
    }

    static long long nowMs() {
        auto t = std::chrono::system_clock::now();
        return std::chrono::duration_cast<std::chrono::milliseconds>(t.time_since_epoch()).count();
    }

    static long long steadyNs() {
        return std::chrono::steady_clock::now().time_since_epoch().count();
    }

    static long long today() {
        return static_cast<long long>(std::time(nullptr)) / 86400;
    }

    static long cpuTicks() {
        return static_cast<long>(std::clock());
    }

    static void warn(const std::string& msg) {
        std::fprintf(stderr, "warning: %s\n", msg.c_str());
    }

    static void banner(const std::string& name) {
        std::cout << "== " << name << " ==" << '\n';
    }

    static void complain(const std::string& msg) {
        std::cerr << msg << '\n';
    }

    static void shout(const std::string& msg) {
        std::puts(msg.c_str());
    }

    static int resolve(const std::string& host) {
        addrinfo* res = nullptr;
        int rc = getaddrinfo(host.c_str(), "80", nullptr, &res);
        if (res) freeaddrinfo(res);
        return rc;
    }

    static unsigned token() {
        std::random_device rd;
        return rd();
    }

    static int libcDice() {
        return std::rand() % 6 + 1;
    }

    static unsigned cores() {
        return std::thread::hardware_concurrency();
    }

    static int pid() {
        return static_cast<int>(getpid());
    }

    static void quitWith(int code) {
        std::exit(code);
    }

    static bool removeTemp(const std::string& p) {
        return std::filesystem::remove(p);
    }

    static bool exists(const std::string& p) {
        return std::filesystem::exists(p);
    }

    static std::uintmax_t sizeOf(const std::string& p) {
        return std::filesystem::file_size(p);
    }

    static void pause() {
        std::this_thread::sleep_for(std::chrono::milliseconds(10));
    }

    static int listDir(const std::string& p) {
        int n = 0;
        for (const auto& e : std::filesystem::directory_iterator(p)) n += e.is_regular_file() ? 1 : 0;
        return n;
    }

    static std::string tempDir() {
        return std::filesystem::temp_directory_path().string();
    }

    static std::string cwd() {
        return std::filesystem::current_path().string();
    }

    static void chdirTo(const std::string& p) {
        std::filesystem::current_path(p);
    }

    static std::string absoluteOf(const std::string& p) {
        return std::filesystem::absolute(p).string();
    }

    static void makeDirs(const std::string& p) {
        std::filesystem::create_directories(p);
    }

    static void copyTo(const std::string& a, const std::string& b) {
        std::filesystem::copy_file(a, b);
    }

    static void spawnWorker() {
        std::thread t([] {});
        t.join();
    }

    static int asyncAnswer() {
        auto f = std::async(std::launch::async, [] { return 42; });
        return f.get();
    }

    static std::string localeName() {
        std::locale loc("");
        return loc.name();
    }
};
