<?php
namespace Lib;

class Failure extends \RuntimeException {}
class Other extends \LogicException {}

final class Util
{
    public static function fail(string $m): never
    {
        throw new Failure($m);
    }

    public static function stop(int $code): void
    {
        exit($code);
    }

    public static function hop(): void
    {
        self::fail('hop');
    }

    public static function spin(): void
    {
        while (true) {
            usleep(1);
        }
    }

    public static function check(int $x): int
    {
        if ($x > 1) {
            throw new Other('big');
        }
        return $x;
    }

    public static function pick(int $x): int
    {
        Probe::seen('A29');
        switch ($x) {
            case 1:
                return 1;
            case 2:
            case 3:
                return 2;
            default:
                throw new Other('none');
        }
        Probe::seen('N20');
    }

    private static function unused(): void
    {
        Probe::seen('N21');
    }
}

function abort_with(string $m): never
{
    die($m);
}

Probe::seen('A27');
