<?php
namespace App\Util;

class Checker {
    public function check(string $s): bool { return true; }
    public static function make(): Checker { return new Checker(); }
}
