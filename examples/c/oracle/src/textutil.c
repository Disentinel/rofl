/* textutil.c: text, numbers, dates given, memory, searching and encodings: nothing outside the program. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <ctype.h>
#include <time.h>
#include <math.h>
#include <regex.h>
#include <wchar.h>
#include <arpa/inet.h>

static int cmp_int(const void *a, const void *b)
{
	int x = *(const int *)a, y = *(const int *)b;
	return (x > y) - (x < y);
}

void slugify(char *s)
{
	for (; *s; s++)
		*s = isalnum((unsigned char)*s) ? tolower((unsigned char)*s) : '-';
}

void sort_ints(int *v, size_t n)
{
	qsort(v, n, sizeof *v, cmp_int);
}

int find_int(const int *v, size_t n, int key)
{
	const int *p = bsearch(&key, v, n, sizeof *v, cmp_int);
	return p ? (int)(p - v) : -1;
}

long parse_port(const char *s)
{
	char *end;
	long p = strtol(s, &end, 10);
	return *end || p < 1 || p > 65535 ? -1 : p;
}

double average(const double *v, size_t n)
{
	double t = 0;
	for (size_t i = 0; i < n; i++) t += v[i];
	return n ? t / n : 0;
}

double hypotenuse(double a, double b)
{
	return sqrt(a * a + b * b);
}

double parse_amount(const char *s)
{
	return strtod(s, NULL);
}

char *join_words(const char *a, const char *b)
{
	size_t n = strlen(a) + strlen(b) + 2;
	char *r = malloc(n);
	if (r) snprintf(r, n, "%s %s", a, b);
	return r;
}

char *copy_upper(const char *s)
{
	char *r = strdup(s);
	for (char *p = r; p && *p; p++) *p = toupper((unsigned char)*p);
	return r;
}

int count_words(char *s)
{
	char *save, *w;
	int n = 0;
	for (w = strtok_r(s, " \t", &save); w; w = strtok_r(NULL, " \t", &save)) n++;
	return n;
}

int same_word(const char *a, const char *b)
{
	return strcasecmp(a, b) == 0;
}

void format_money(char *out, size_t n, long cents)
{
	sprintf(out, "%ld.%02ld", cents / 100, labs(cents % 100));
	(void)n;
}

int parse_pair(const char *s, int *a, int *b)
{
	return sscanf(s, "%d,%d", a, b) == 2;
}

int is_email(const char *s)
{
	regex_t re;
	int ok;
	if (regcomp(&re, "^[^@ ]+@[^@ ]+$", REG_EXTENDED | REG_NOSUB)) return 0;
	ok = regexec(&re, s, 0, NULL, 0) == 0;
	regfree(&re);
	return ok;
}

void iso_day(char *out, size_t n, time_t t)
{
	struct tm tm;
	gmtime_r(&t, &tm);
	strftime(out, n, "%Y-%m-%d", &tm);
}

time_t utc_seconds(int y, int m, int d)
{
	struct tm tm = { .tm_year = y - 1900, .tm_mon = m - 1, .tm_mday = d };
	return timegm(&tm);
}

double days_between(time_t a, time_t b)
{
	return difftime(b, a) / 86400.0;
}

size_t wide_length(const char *s)
{
	wchar_t buf[256];
	size_t n = mbstowcs(buf, s, 256);
	return n == (size_t)-1 ? 0 : wcslen(buf);
}

int parse_ip(const char *s, struct in_addr *a)
{
	return inet_pton(AF_INET, s, a) == 1;
}

unsigned short net_port(unsigned short p)
{
	return htons(p);
}

const char *describe_error(int e)
{
	return strerror(e);
}

int *grow(int *v, size_t n)
{
	int *w = realloc(v, n * sizeof *v);
	if (!w) return v;
	memset(w, 0, n * sizeof *v);
	return w;
}

int print_to_memory(char *buf, size_t n, int x)
{
	FILE *f = fmemopen(buf, n, "w");
	if (!f) return -1;
	fprintf(f, "x=%d", x);
	return fclose(f);
}
