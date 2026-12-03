package main

import (
	"fmt"
	u "example.com/app/util"
)

type Server struct{ name string }

func (s *Server) Start() error {
	s.log("start")
	return u.Check(s.name)
}

func (s *Server) log(m string) { fmt.Println(m) }

func main() {
	s := &Server{name: "x"}
	s.Start()
	helper()
	u.New().Open()
}
