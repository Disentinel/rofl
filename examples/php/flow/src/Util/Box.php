<?php
namespace Util;

class Box
{
    public $val;
    private $tag;
    public $mode = 'T12';

    public function __construct($val, public $item = null)
    {
        $this->val = $val;
    }

    public function get()
    {
        return $this->val;
    }

    public function put($item)
    {
        $this->item = $item;
    }

    public function take()
    {
        return $this->item;
    }

    public function setTag($t)
    {
        $this->tag = $t;
    }

    public function show()
    {
        return $this->tag;
    }

    public function twice($v)
    {
        return $this->wrap($v);
    }

    private function wrap($w)
    {
        return $w;
    }
}
