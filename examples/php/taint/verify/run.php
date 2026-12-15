<?php
// php verify/run.php CASE: runs App\Cases::CASE with every outside input marked and prints `hit KIND MARK` for what
// reached a sink PHP itself can show (trace.py reads commands and paths from strace): SQL (the database's error names
// the marker as a column), code (eval'd code throws on it; include fails to open it), a document deserialized, a header,
// a request (curl_init) and the page (what the case printed unescaped).
namespace App {
    const MARKS = ['zqenvq', 'zqnetq', 'zqfileq', 'zqstdinq'];
    function see(string $kind, string $s): void
    {
        foreach (MARKS as $m) if (str_contains($s, $m)) fwrite(STDOUT, "hit $kind $m\n");
    }
    // a call written unqualified in namespace App runs App\f where one is defined: these see their argument first
    function unserialize(string $s, array $o = []): mixed { see('deserialize', $s); return \unserialize($s, $o); }
    function header(string $h, bool $r = true, int $c = 0): void { see('header', $h); }
    function curl_init(?string $u = null): false { see('request', (string) $u); return false; }
}

namespace {
    foreach (glob(__DIR__ . '/../src/App/*.php') as $f) require $f;
    // what a page shows is marked as markup: it reached the page where `<zqnetq` is printed unescaped
    foreach (['q', 'n', 'page', 'next', 'file', 'dir', 'expr'] as $k) $_GET[$k] = $_POST[$k] = 'zqnetq';
    foreach (['name', 'msg', 'who'] as $k) $_GET[$k] = '<zqnetq>';
    $_COOKIE = ['sid' => 'zqnetq', 'cart' => 'zqnetq'];
    $_REQUEST = ['title' => '<zqnetq>'];
    $_SERVER['HTTP_X_ID'] = 'zqnetq';
    set_error_handler(function (int $no, string $msg): bool {
        if (preg_match('/^(include|require)(_once)?\(/', $msg)) App\see('code', $msg);
        return true;
    });
    ob_start();
    try {
        [App\Cases::class, $argv[1]]();
    } catch (Throwable $e) {
        if (str_contains($e->getFile(), "eval()'d code")) App\see('code', $e->getMessage());
        elseif ($e instanceof PDOException || str_starts_with($e->getMessage(), 'no such column')) App\see('sql', $e->getMessage());
        else fwrite(STDERR, 'threw ' . get_class($e) . ': ' . $e->getMessage() . "\n");
    }
    $page = ob_get_clean();
    foreach (App\MARKS as $m) if (str_contains($page, "<$m")) fwrite(STDOUT, "hit html $m\n");
}
