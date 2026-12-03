package util

func Check(n string) error { return nil }

type Box struct{}

func New() *Box { return &Box{} }

func (b *Box) Open() {}
