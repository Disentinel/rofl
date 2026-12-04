package app

import (
	"fmt"
	"math/rand"
	"net"
	"net/http"
	"os"
	"os/exec"
	"strings"
	"time"
)

func Fetch(url string) (*http.Response, error) {
	return http.Get(url)
}

func Save(path string, data []byte) error {
	return os.WriteFile(path, data, 0o644)
}

func Load(path string) ([]byte, error) {
	return os.ReadFile(path)
}

func Clean(path string) error {
	return os.Remove(path)
}

func Run() error {
	return exec.Command("ls").Run()
}

func Serve() error {
	return http.ListenAndServe(":8080", nil)
}

func Dial() (net.Conn, error) {
	return net.Dial("tcp", "example.com:80")
}

func Home() string {
	return os.Getenv("HOME")
}

func Stamp() time.Time {
	return time.Now()
}

func Pause() {
	time.Sleep(time.Second)
}

func Roll() int {
	return rand.Intn(6)
}

func Hello() {
	fmt.Println("hello")
}

func Pure(s string) string {
	return strings.ToUpper(s)
}

func Main() {
	Hello()
	_ = Save("a", nil)
	_, _ = Fetch("http://y")
	_ = Clean("a")
}

func Complain(m string) {
	fmt.Fprintln(os.Stderr, m)
	os.Stderr.WriteString(m)
}
