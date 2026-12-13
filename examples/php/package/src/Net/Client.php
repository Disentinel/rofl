<?php

namespace Demo\Net;

class Client
{
    public function fetch(string $url): string
    {
        return file_get_contents($url);
    }

    public function report(string $s): void
    {
        demo_log($s);
    }

    public function handled(callable $f): mixed
    {
        return $f();
    }
}

class Failure extends \RuntimeException
{
}

function now(): int
{
    return time();
}

function clean(string $s): string
{
    return htmlspecialchars($s);
}
