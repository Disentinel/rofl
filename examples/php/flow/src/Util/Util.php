<?php
namespace Util;

class Util
{
    public const NAME = 'T6';
    public static $last;

    public static function ident($x)
    {
        return $x;
    }

    public static function pick($a, $b = 'T7')
    {
        return $b;
    }

    public static function keep($y)
    {
        self::$last = $y;
    }

    public static function last()
    {
        return static::$last;
    }

    public static function set(&$out, $v)
    {
        $out = $v;
    }

    public static function first(...$xs)
    {
        return $xs[0];
    }
}

function apply(callable $f, $s)
{
    return $f($s);
}

function pair($u, $w)
{
    return [$u, $w];
}
