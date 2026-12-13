// TextUtil: text, numbers, dates, containers and algorithms, memory only
#include <algorithm>
#include <atomic>
#include <cctype>
#include <chrono>
#include <filesystem>
#include <format>
#include <map>
#include <mutex>
#include <numeric>
#include <optional>
#include <random>
#include <regex>
#include <sstream>
#include <string>
#include <unordered_map>
#include <vector>

class TextUtil {
public:
    static std::string slugify(const std::string& s) {
        std::string out;
        for (unsigned char c : s) out.push_back(std::isalnum(c) ? static_cast<char>(c | 0x20) : '-');
        return out;
    }

    static std::map<std::string, int> wordCounts(const std::string& text) {
        std::map<std::string, int> counts;
        std::istringstream in(text);
        std::string word;
        while (in >> word) counts[word] += 1;
        return counts;
    }

    static double average(const std::vector<double>& xs) {
        if (xs.empty()) return 0.0;
        return std::accumulate(xs.begin(), xs.end(), 0.0) / static_cast<double>(xs.size());
    }

    static std::string isoDay(int y, unsigned m, unsigned d) {
        std::chrono::year_month_day ymd{std::chrono::year{y}, std::chrono::month{m}, std::chrono::day{d}};
        return std::format("{:%F}", ymd);
    }

    static std::vector<std::string> sortedKeys(const std::unordered_map<std::string, int>& m) {
        std::vector<std::string> keys;
        keys.reserve(m.size());
        for (const auto& kv : m) keys.push_back(kv.first);
        std::sort(keys.begin(), keys.end());
        return keys;
    }

    static std::string joinUpper(const std::vector<std::string>& parts) {
        std::string out;
        for (const std::string& p : parts) {
            if (!out.empty()) out.append(",");
            out.append(p);
        }
        std::transform(out.begin(), out.end(), out.begin(), [](unsigned char c) { return static_cast<char>(c & ~0x20); });
        return out;
    }

    static int parsePort(const std::string& s) {
        int port = std::stoi(s);
        return port > 0 && port < 65536 ? port : -1;
    }

    static std::string padLeft(const std::string& s, std::size_t n) {
        if (s.size() >= n) return s;
        return std::string(n - s.size(), ' ') + s;
    }

    static double roundTrip(double x) {
        std::string t = std::to_string(x);
        return std::stod(t);
    }

    static std::string title(const std::string& s) {
        std::string head = s.substr(0, 1);
        std::string rest = s.substr(1);
        return head + rest;
    }

    static std::vector<int> shuffledSeeded(std::vector<int> v) {
        std::mt19937 gen(42);
        std::shuffle(v.begin(), v.end(), gen);
        return v;
    }

    static bool isWord(const std::string& s) {
        std::regex re("[a-z]+");
        return std::regex_match(s, re);
    }

    static std::string joinPath(const std::string& a, const std::string& b) {
        std::filesystem::path p(a);
        p /= b;
        return p.string();
    }

    static long long daysBetween(std::chrono::sys_days a, std::chrono::sys_days b) {
        return std::chrono::duration_cast<std::chrono::days>(b - a).count();
    }

    static std::vector<int> withoutValue(std::vector<int> v, int x) {
        v.erase(std::remove(v.begin(), v.end(), x), v.end());
        return v;
    }

    static std::string described(int n) {
        std::ostringstream os;
        os << "n=" << n;
        return os.str();
    }

    static int counted(std::atomic<int>& a, std::mutex& m) {
        std::lock_guard<std::mutex> guard(m);
        return a.fetch_add(1);
    }

    static int orZero(std::optional<int> o) {
        return o.value_or(0);
    }
};
