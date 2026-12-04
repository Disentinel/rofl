<?php

namespace App;

use Redis;
use Psr\Clock\ClockInterface;

class App
{
    public function readFile(string $p): string
    {
        return file_get_contents($p);
    }

    public function writeFile(string $p, string $d): void
    {
        file_put_contents($p, $d);
    }

    public function removeFile(string $p): void
    {
        unlink($p);
    }

    public function statFile(string $p): bool
    {
        return file_exists($p);
    }

    public function openSocket(string $host): mixed
    {
        return fsockopen($host, 80);
    }

    public function fetch(string $url): mixed
    {
        $ch = curl_init($url);
        return curl_exec($ch);
    }

    public function lookup(string $host): string
    {
        return gethostbyname($host);
    }

    public function sendMail(string $to): void
    {
        mail($to, 'subject', 'body');
    }

    public function run(string $cmd): string
    {
        return shell_exec($cmd);
    }

    public function home(): mixed
    {
        return getenv('HOME');
    }

    public function host(): string
    {
        return gethostname();
    }

    public function now(): float
    {
        return microtime(true);
    }

    public function nap(): void
    {
        usleep(1000);
    }

    public function dice(): int
    {
        return random_int(1, 6);
    }

    public function log(string $m): void
    {
        error_log($m);
    }

    public function push(Redis $r, string $v): void
    {
        $r->rPush('k', $v);
    }

    public function tick(ClockInterface $c): mixed
    {
        return $c->now();
    }

    public function viaCall(string $p): string
    {
        return $this->readFile($p);
    }

    public function lockFile(string $p)
    {
        return fopen($p, 'c');
    }

    public function pure(array $a): int
    {
        return count($a) + strlen('x');
    }
}
