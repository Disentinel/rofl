/* sysutil.c: each function reaches the disk, the environment, a process, the clock, the network, a stream or the host. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>
#include <fcntl.h>
#include <signal.h>
#include <dirent.h>
#include <locale.h>
#include <netdb.h>
#include <pwd.h>
#include <sys/stat.h>
#include <sys/socket.h>
#include <sys/random.h>
#include <netinet/in.h>

size_t read_config(const char *p, char *buf, size_t n)
{
	FILE *f = fopen(p, "r");
	size_t got;
	if (!f) return 0;
	got = fread(buf, 1, n, f);
	fclose(f);
	return got;
}

int write_lines(const char *p, const char **lines, int n)
{
	FILE *f = fopen(p, "w");
	if (!f) return -1;
	for (int i = 0; i < n; i++) {
		fputs(lines[i], f);
		fputc('\n', f);
	}
	return fclose(f);
}

const char *home_dir(void)
{
	const char *h = getenv("HOME");
	return h ? h : "/";
}

int set_debug(void)
{
	return setenv("DEBUG", "1", 1);
}

long now_secs(void)
{
	return (long)time(NULL);
}

double elapsed(const struct timespec *start)
{
	struct timespec t;
	clock_gettime(CLOCK_MONOTONIC, &t);
	return (t.tv_sec - start->tv_sec) + (t.tv_nsec - start->tv_nsec) / 1e9;
}

double cpu_used(void)
{
	return (double)clock() / CLOCKS_PER_SEC;
}

void today(char *out, size_t n)
{
	time_t t = time(NULL);
	strftime(out, n, "%Y-%m-%d", localtime(&t));
}

time_t local_midnight(int y, int m, int d)
{
	struct tm tm = { .tm_year = y - 1900, .tm_mon = m - 1, .tm_mday = d, .tm_isdst = -1 };
	return mktime(&tm);
}

void banner(const char *name)
{
	printf("== %s ==\n", name);
}

void say(const char *s)
{
	puts(s);
}

void warn(const char *s)
{
	fprintf(stderr, "warning: %s\n", s);
}

void die(const char *what)
{
	perror(what);
	exit(1);
}

int read_line(char *buf, int n)
{
	return fgets(buf, n, stdin) != NULL;
}

int next_char(void)
{
	return getchar();
}

int run_make(void)
{
	return system("make all");
}

int git_head(char *out, int n)
{
	FILE *p = popen("git rev-parse HEAD", "r");
	int ok;
	if (!p) return 0;
	ok = fgets(out, n, p) != NULL;
	pclose(p);
	return ok;
}

int resolve(const char *host)
{
	struct addrinfo *res;
	int r = getaddrinfo(host, "80", NULL, &res);
	if (r == 0) freeaddrinfo(res);
	return r;
}

int dial(const struct sockaddr_in *a)
{
	int s = socket(AF_INET, SOCK_STREAM, 0);
	if (s < 0) return -1;
	return connect(s, (const struct sockaddr *)a, sizeof *a);
}

int serve(const struct sockaddr_in *a)
{
	int s = socket(AF_INET, SOCK_STREAM, 0);
	if (bind(s, (const struct sockaddr *)a, sizeof *a) || listen(s, 16)) return -1;
	return accept(s, NULL, NULL);
}

long my_pid(void)
{
	return (long)getpid();
}

int host_name(char *out, size_t n)
{
	return gethostname(out, n);
}

long cpu_count(void)
{
	return sysconf(_SC_NPROCESSORS_ONLN);
}

const char *user_name(void)
{
	struct passwd *pw = getpwuid(getuid());
	return pw ? pw->pw_name : "?";
}

int root_home(char *out, size_t n)
{
	struct passwd *pw = getpwnam("root");
	if (!pw) return -1;
	snprintf(out, n, "%s", pw->pw_dir);
	return 0;
}

void nap(void)
{
	sleep(1);
}

int random_bytes(unsigned char *b, size_t n)
{
	return getrandom(b, n, 0) == (ssize_t)n;
}

int remove_file(const char *p)
{
	return unlink(p);
}

int make_dir(const char *p)
{
	return mkdir(p, 0755);
}

int exists(const char *p)
{
	struct stat st;
	return stat(p, &st) == 0;
}

int count_entries(const char *p)
{
	DIR *d = opendir(p);
	int n = 0;
	if (!d) return -1;
	while (readdir(d)) n++;
	closedir(d);
	return n;
}

int where_am_i(char *out, size_t n)
{
	return getcwd(out, n) != NULL;
}

int go_to(const char *p)
{
	return chdir(p);
}

int stop(pid_t pid)
{
	return kill(pid, SIGTERM);
}

void on_term(void (*h)(int))
{
	signal(SIGTERM, h);
}

FILE *scratch(void)
{
	return tmpfile();
}

void use_host_locale(void)
{
	setlocale(LC_ALL, "");
}

int renamed(const char *a, const char *b)
{
	return rename(a, b);
}
