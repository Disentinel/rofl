<?php
namespace App;

function sh(string $arg): void
{
    exec('ls ' . $arg);
}

final class Helpers
{
    public static function run(string $cmd): void
    {
        shell_exec($cmd);
    }

    public static function fill(&$out): void
    {
        $out = 'ls ' . getenv('NAME');
    }

    public static function wrap(string $s): string
    {
        return 'ls ' . $s;
    }

    public static function into(string $s, &$out): void
    {
        $out = 'ls ' . $s;
    }

    public static function drop(string $s): string
    {
        return 'ls /';
    }

    public static function show(string $s): void
    {
        echo "<h1>$s</h1>";
    }
}
