<?php
namespace App;

final class Job
{
    private string $dir = '/';

    public function __construct(private string $arg)
    {
    }

    public function start(): void
    {
        exec('ls ' . $this->arg);
    }

    public function list(): void
    {
        exec('ls ' . $this->dir);
    }
}

final class Holder
{
    public static string $last = '';

    public static function read(): string
    {
        return self::$last;
    }
}
