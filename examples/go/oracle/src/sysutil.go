// sysutil.go: each function reaches the disk, the environment, a process, the clock, the network, a stream or the host.
package oracle

import (
	"bufio"
	crand "crypto/rand"
	"fmt"
	"hash/maphash"
	"io"
	"math/rand/v2"
	"mime"
	"net"
	"net/http"
	"os"
	"os/exec"
	"os/user"
	"path/filepath"
	"strings"
	"time"
)

func ReadConfig(p string) ([]byte, error) {
	return os.ReadFile(p)
}

func WriteLines(p string, lines []string) error {
	f, err := os.Create(p)
	if err != nil {
		return err
	}
	defer f.Close()
	_, err = f.WriteString(strings.Join(lines, "\n"))
	return err
}

func HomeCache() string {
	return filepath.Join(os.Getenv("HOME"), ".cache")
}

func GitHead() (string, error) {
	out, err := exec.Command("git", "rev-parse", "HEAD").Output()
	return strings.TrimSpace(string(out)), err
}

func Elapsed(start time.Time) time.Duration {
	return time.Since(start)
}

func Stamp() int64 {
	return time.Now().Unix()
}

func Today() string {
	return time.Now().Format("2006-01-02")
}

func ThisYear() int {
	return time.Now().Year()
}

func Banner() {
	fmt.Println("oracle")
}

func Warn(msg string) {
	fmt.Fprintln(os.Stderr, msg)
}

func Resolve(host string) ([]string, error) {
	return net.LookupHost(host)
}

func Fetch(u string) (int, error) {
	resp, err := http.Get(u)
	if err != nil {
		return 0, err
	}
	defer resp.Body.Close()
	return resp.StatusCode, nil
}

func Post(u string, body io.Reader) error {
	req, err := http.NewRequest("POST", u, body)
	if err != nil {
		return err
	}
	client := &http.Client{Timeout: 5 * time.Second}
	resp, err := client.Do(req)
	if err != nil {
		return err
	}
	return resp.Body.Close()
}

func Token() ([]byte, error) {
	b := make([]byte, 16)
	_, err := crand.Read(b)
	return b, err
}

func Dice() int {
	return rand.IntN(6) + 1
}

func Shuffled(xs []int) []int {
	rand.Shuffle(len(xs), func(i, j int) { xs[i], xs[j] = xs[j], xs[i] })
	return xs
}

func HashSeed() uint64 {
	return maphash.String(maphash.MakeSeed(), "oracle")
}

func HostName() (string, error) {
	return os.Hostname()
}

func Pid() int {
	return os.Getpid()
}

func QuitWith(code int) {
	os.Exit(code)
}

func RemoveTemp(p string) error {
	return os.Remove(p)
}

func Exists(p string) bool {
	_, err := os.Stat(p)
	return err == nil
}

func Pause() {
	time.Sleep(10 * time.Millisecond)
}

func ListDir(d string) ([]string, error) {
	es, err := os.ReadDir(d)
	var names []string
	for _, e := range es {
		names = append(names, e.Name())
	}
	return names, err
}

func Absolute(p string) (string, error) {
	return filepath.Abs(p)
}

func ReadLine() (string, error) {
	return bufio.NewReader(os.Stdin).ReadString('\n')
}

func MimeOf(name string) string {
	return mime.TypeByExtension(filepath.Ext(name))
}

func WhoAmI() (string, error) {
	u, err := user.Current()
	if err != nil {
		return "", err
	}
	return u.Username, nil
}

func Groups() ([]int, error) {
	return os.Getgroups()
}

func Workdir() (string, error) {
	return os.Getwd()
}
