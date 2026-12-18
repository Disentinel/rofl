<?php
namespace Lib;

class Box
{
    public $val;
    private $item;

    public function __construct($val, $item = null)
    {
        $this->val = $val;
        $this->item = $item;
    }

    public function get()
    {
        return $this->val;
    }

    public function put($i)
    {
        $this->item = $i;
        return $this;
    }

    public function take()
    {
        return $this->item;
    }

    public function twice($v)
    {
        return $this->wrap($v);
    }

    public function wrap($w)
    {
        return $w;
    }

    public static function make($m)
    {
        return new Box($m);
    }
}

class Crate
{
    public function __construct(private $inner)
    {
    }

    public function inner()
    {
        return $this->inner;
    }
}

class Base
{
    public static function create($v)
    {
        return static::shape($v);
    }

    public static function shape($v)
    {
        return 'base';
    }
}

class Child extends Base
{
    public static function shape($v)
    {
        return $v;
    }
}

interface Namer
{
    public function name($x);
}

class Plain implements Namer
{
    public function name($x)
    {
        return $x;
    }
}

function describe(Namer $n, $x)
{
    return $n->name($x);
}
