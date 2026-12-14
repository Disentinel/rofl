<?php
// File, process, clock and network chores in the manner of Composer's and Symfony's utilities: each reaches outside.
namespace App\Support;

class SysUtil
{
    public static function readConfig(string $path): string
    {
        return file_get_contents($path);
    }

    public static function writeLines(string $path, array $lines): void
    {
        file_put_contents($path, implode("\n", $lines));
    }

    public static function homeCache(): string
    {
        $xdg = getenv('XDG_CACHE_HOME');
        return $xdg !== false ? $xdg : getenv('HOME') . '/.cache';
    }

    public static function gitHead(): string
    {
        return trim(shell_exec('git rev-parse HEAD'));
    }

    public static function elapsed(): int
    {
        return hrtime(true);
    }

    public static function stamp(): float
    {
        return microtime(true);
    }

    public static function today(): string
    {
        return date('Y-m-d');
    }

    public static function now(): string
    {
        return (new \DateTimeImmutable())->format(DATE_ATOM);
    }

    public static function warn(string $msg): void
    {
        fwrite(STDERR, $msg . "\n");
    }

    public static function banner(string $name): void
    {
        printf("== %s ==\n", $name);
    }

    public static function resolve(string $host): string
    {
        return gethostbyname($host);
    }

    public static function fetch(string $url): string
    {
        $ch = curl_init($url);
        curl_setopt($ch, CURLOPT_RETURNTRANSFER, true);
        $body = curl_exec($ch);
        curl_close($ch);
        return $body;
    }

    public static function token(): string
    {
        return bin2hex(random_bytes(16));
    }

    public static function dice(): int
    {
        return mt_rand(1, 6);
    }

    public static function shuffled(array $xs): array
    {
        shuffle($xs);
        return $xs;
    }

    public static function uid(): string
    {
        return uniqid();
    }

    public static function hostName(): string
    {
        return gethostname();
    }

    public static function pid(): int
    {
        return getmypid();
    }

    public static function quitWith(int $code): void
    {
        exit($code);
    }

    public static function removeTemp(string $path): void
    {
        unlink($path);
    }

    public static function exists(string $path): bool
    {
        return file_exists($path);
    }

    public static function pause(): void
    {
        usleep(1000);
    }

    public static function listDir(string $dir): array
    {
        return scandir($dir);
    }
}
