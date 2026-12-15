<?php
namespace Lib;

class Magic
{
    public function __call($name, $args)
    {
        return $args[0];
    }

    public function __get($key)
    {
        return $key;
    }
}

function viaCall(Magic $m, $x)
{
    return $m->anything($x);
}

function viaGet(Magic $m)
{
    return $m->whatever;
}
