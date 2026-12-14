<?php
// Text, digests, numbers, dates and arrays in the manner of Laravel's Str and Arr helpers: memory only.
namespace App\Support;

class TextUtil
{
    public static function slugify(string $title): string
    {
        $s = strtolower(trim($title));
        $s = preg_replace('/[^a-z0-9]+/', '-', $s);
        return trim($s, '-');
    }

    public static function wordCounts(string $text): array
    {
        $words = preg_split('/\s+/', strtolower($text), -1, PREG_SPLIT_NO_EMPTY);
        $counts = array_count_values($words);
        arsort($counts);
        return $counts;
    }

    public static function digest(string $data): string
    {
        return base64_encode(hash('sha256', $data, true)) . ':' . bin2hex(substr($data, 0, 4));
    }

    public static function average(array $xs): string
    {
        $n = count($xs);
        return $n === 0 ? '0' : number_format(round(array_sum($xs) / $n, 2), 2, '.', ',');
    }

    public static function isoDay(int $ts): string
    {
        return date('Y-m-d', $ts);
    }

    public static function sortedKeys(array $m): array
    {
        $keys = array_keys($m);
        sort($keys);
        return array_values(array_unique($keys));
    }

    public static function joinUpper(array $xs): string
    {
        return implode(', ', array_map('strtoupper', $xs));
    }

    public static function parsePort(string $url): ?int
    {
        $port = parse_url($url, PHP_URL_PORT);
        $v = filter_var($port, FILTER_VALIDATE_INT);
        return $v === false ? null : intval($v);
    }

    public static function padLeft(float $x): string
    {
        return str_pad(sprintf('%05.2f', $x), 10, ' ', STR_PAD_LEFT);
    }

    public static function roundTrip(array $data): array
    {
        return json_decode(json_encode($data, JSON_THROW_ON_ERROR), true, 512, JSON_THROW_ON_ERROR);
    }

    public static function title(string $s): string
    {
        return mb_convert_case(mb_substr($s, 0, 40, 'UTF-8'), MB_CASE_TITLE, 'UTF-8');
    }
}
