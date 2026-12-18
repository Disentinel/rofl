<?php
namespace Lib;

// what the run passed: each probe's tag, one a line, to the file PROBE_OUT names
final class Probe
{
    public static function seen(string $tag): void
    {
        $out = getenv('PROBE_OUT');
        if ($out) {
            file_put_contents($out, $tag . "\n", FILE_APPEND);
        }
    }
}
