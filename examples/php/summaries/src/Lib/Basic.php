<?php
namespace Lib;

class Basic
{
    public static $last;

    public static function ident($x)
    {
        return $x;
    }

    public static function pick($a, $b)
    {
        $t = $b;
        return $t;
    }

    public static function via($y)
    {
        return self::ident($y);
    }

    public static function drop($z)
    {
        self::ident($z);
        return 'none';
    }

    public static function upper($s)
    {
        return strtoupper($s);
    }

    public static function opt($a, $b = 'd')
    {
        return $b;
    }

    public static function optVia($w)
    {
        return self::opt($w);
    }

    public static function named($first, $second)
    {
        return $first;
    }

    public static function swapped($u, $v)
    {
        return self::named(second: $u, first: $v);
    }

    public static function firstOf(...$xs)
    {
        return $xs[0];
    }

    public static function packVia($p, $q)
    {
        return self::firstOf($p, $q);
    }

    public static function set(&$out, $v)
    {
        $out = $v;
    }

    public static function setVia($r)
    {
        self::set($got, $r);
        return $got;
    }

    public static function store($y)
    {
        self::$last = $y;
    }

    public static function recall()
    {
        return static::$last;
    }

    public static function nullish($a, $b)
    {
        return $a ?? $b;
    }

    public static function last($n, $acc)
    {
        if ($n <= 0) {
            return $acc;
        }
        return self::last($n - 1, $acc);
    }

    public static function even($n, $v)
    {
        if ($n == 0) {
            return $v;
        }
        return self::odd($n - 1, $v);
    }

    public static function odd($n, $v)
    {
        if ($n == 0) {
            return 'odd';
        }
        return self::even($n - 1, $v);
    }

    public static function closure($c)
    {
        $f = function () use ($c) {
            return $c;
        };
        return $f();
    }

    public static function arrow($m)
    {
        $g = fn() => $m;
        return $g();
    }

    public static function lambdaArg($k)
    {
        $h = fn($q) => $q;
        return $h($k);
    }

    public static function byString($s)
    {
        $f = 'Lib\helper';
        return $f($s);
    }

    public static function byArray($s)
    {
        $f = [Basic::class, 'ident'];
        return $f($s);
    }

    public static function byUserFunc($s)
    {
        return call_user_func('Lib\helper', $s);
    }
}

function helper($h)
{
    return $h;
}

function remove($p)
{
    unlink($p);
}

function clean($q)
{
    remove($q);
    return true;
}

function save($path, $data)
{
    file_put_contents($path, $data);
}
