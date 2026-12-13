<?php

if (!function_exists('demo_upper')) {
    function demo_upper(string $s): string
    {
        return mb_strtoupper($s);
    }
}

function demo_log(string $s): void
{
    error_log($s);
}
