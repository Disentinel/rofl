<?php
namespace App;

use Util\Util;
use Util\Box;
use Util\Crate;
use function Util\apply;
use function Util\pair;

class Main
{
    public function run()
    {
        $t1 = 'T1';
        $a = $t1;
        $b = 'T2';
        $c = Util::ident($a);
        $box = new Box($c);
        $d = $box->get();

        $e = Util::pick($b);
        $e2 = Util::pick(b: 'T4', a: 'T3');

        $box->put('T5');
        $g = $box->take();
        $n = Util::NAME;
        $s = $box->twice('T8');
        $r = apply(function ($z) {
            return $z;
        }, 'T10');
        $box->setTag('T11');
        $h = $box->show();
        $i = $box->mode;
        $crate = new Crate('T13');
        $k = $crate->get();
        Util::keep('T14');
        $l = Util::last();
        $p = new Box('T17', 'T16');
        $m = $p->take();

        Util::set($out, 'T18');
        $o = $out;
        $f = Util::first('T19', 'T20');
        $args = ['T21'];
        $j = Util::ident(...$args);
        $arr = ['k' => 'T22'];
        $v = $arr['k'];
        $list = [];
        $list[] = 'T23';
        $w = $list[0];
        [$p1, $p2] = pair('T24', 'T25');

        $pre = 'T26';
        $fn = function () use ($pre) {
            return $pre;
        };
        $y = $fn();
        $af = fn($q) => $q;
        $y1 = $af('T27');
        $mm = 'T28';
        $g2 = fn() => $mm;
        $y2 = $g2();
        $hidden = 'T29';
        $nf = function () {
            return $hidden ?? null;
        };
        $y3 = $nf();
        if ($t1) {
            $inner = 'T30';
        }
        $after = $inner;
        return $d;
    }

    public function quiet($q)
    {
        $u = $q;
        return 'T15';
    }
}
