// Package oracle: functions whose effects outside the program are written beforehand in ../expected.rofl.
// textutil.go computes on memory alone: text, digests, numbers, dates given, collections, encodings.
package oracle

import (
	"bytes"
	"crypto/sha256"
	"encoding/base64"
	"encoding/hex"
	"encoding/json"
	"errors"
	"fmt"
	"maps"
	"math"
	"math/rand/v2"
	"net"
	"os"
	"net/url"
	"path/filepath"
	"regexp"
	"slices"
	"sort"
	"strconv"
	"strings"
	"time"
	"unicode"
)

var nonWord = regexp.MustCompile(`[^a-z0-9]+`)

func Slugify(s string) string {
	return strings.Trim(nonWord.ReplaceAllString(strings.ToLower(s), "-"), "-")
}

func WordCounts(s string) map[string]int {
	counts := map[string]int{}
	for _, w := range strings.Fields(s) {
		counts[strings.ToLower(w)]++
	}
	return counts
}

func Digest(s string) string {
	sum := sha256.Sum256([]byte(s))
	return hex.EncodeToString(sum[:])
}

func Average(xs []float64) float64 {
	if len(xs) == 0 {
		return math.NaN()
	}
	total := 0.0
	for _, x := range xs {
		total += x
	}
	return total / float64(len(xs))
}

func ParsePort(s string) (int, error) {
	n, err := strconv.Atoi(strings.TrimSpace(s))
	if err != nil || n < 1 || n > 65535 {
		return 0, errors.New("bad port " + strconv.Quote(s))
	}
	return n, nil
}

func SortedKeys(m map[string]int) []string {
	return slices.Sorted(maps.Keys(m))
}

func JoinUpper(xs []string) string {
	var b strings.Builder
	for i, x := range xs {
		if i > 0 {
			b.WriteString(", ")
		}
		b.WriteString(strings.ToUpper(x))
	}
	return b.String()
}

func Title(s string) string {
	rs := []rune(s)
	if len(rs) > 0 {
		rs[0] = unicode.ToUpper(rs[0])
	}
	return string(rs)
}

func PadLeft(s string, n int) string {
	return fmt.Sprintf("%*s", n, s)
}

func Money(x float64) string {
	return fmt.Sprintf("%.2f", x)
}

type Point struct {
	X, Y int
}

func RoundTrip(p Point) (Point, error) {
	var q Point
	data, err := json.Marshal(p)
	if err != nil {
		return q, err
	}
	err = json.Unmarshal(data, &q)
	return q, err
}

func Encode(b []byte) string {
	return base64.StdEncoding.EncodeToString(b)
}

func Lines(parts []string) string {
	var buf bytes.Buffer
	for _, p := range parts {
		buf.WriteString(p)
		buf.WriteByte('\n')
	}
	return buf.String()
}

func Wrap(err error) error {
	return fmt.Errorf("oracle: %w", err)
}

func HostOf(raw string) (string, error) {
	u, err := url.Parse(raw)
	if err != nil {
		return "", err
	}
	return u.Hostname(), nil
}

func SplitAddr(addr string) (string, string, error) {
	return net.SplitHostPort(addr)
}

func Within(base, p string) (string, error) {
	return filepath.Rel(filepath.Clean(base), filepath.Clean(p))
}

func Timeout(s string) (time.Duration, error) {
	return time.ParseDuration(s)
}

func IsoDay(sec int64) string {
	return time.Unix(sec, 0).UTC().Format("2006-01-02")
}

func SortedCopy(xs []string) []string {
	ys := append([]string(nil), xs...)
	sort.Strings(ys)
	return ys
}

func Seeded() int {
	r := rand.New(rand.NewPCG(1, 2))
	return r.IntN(6)
}


func Expand(s string, vars map[string]string) string {
	return os.Expand(s, func(k string) string { return vars[k] })
}
