<?php

namespace Demo\Store;

use Demo\Net\Client;

class FileStore
{
    private $handle;

    public function __construct(string $path)
    {
        $this->handle = fopen($path, 'a');
    }

    public function save(string $line): void
    {
        fwrite($this->handle, $this->format($line));
    }

    public function upper(string $s): string
    {
        return strtoupper($s);
    }

    public function sync(Client $c): string
    {
        return $c->fetch('https://example.org');
    }

    public static function memory(): self
    {
        return new self('php://memory');
    }

    private function format(string $line): string
    {
        return trim($line) . "\n";
    }

    protected function secret(): string
    {
        return getenv('SECRET');
    }
}
