<?php
namespace App;

// Every public static method tainted* or clean* is a case; trace.py runs each in a php process of its own.
final class Cases
{
    public static function taintedEnvExec(): void
    {
        exec('ls ' . getenv('NAME'));
    }

    public static function taintedQuerySystem(): void
    {
        $q = $_GET['q'];
        system("true $q");
    }

    public static function taintedCookieBacktick(): void
    {
        $out = `ls {$_COOKIE['sid']}`;
    }

    public static function taintedHeaderExecHelper(): void
    {
        Helpers::run('ls ' . $_SERVER['HTTP_X_ID']);
    }

    public static function taintedProcOpen(): void
    {
        $p = proc_open('ls ' . $_POST['dir'], [], $pipes);
        if ($p) proc_close($p);
    }

    public static function taintedEval(): void
    {
        eval('return ' . $_POST['expr'] . ';');
    }

    public static function taintedInclude(): void
    {
        include $_GET['page'] . '.php';
    }

    public static function taintedFileSql(): void
    {
        $id = trim(file_get_contents('data.txt'));
        $db = new \PDO('sqlite::memory:');
        $db->query('SELECT 1 WHERE 1 = ' . $id);
    }

    public static function taintedEnvSqlite(): void
    {
        $db = new \SQLite3(':memory:');
        $db->enableExceptions(true);
        $db->exec(sprintf('SELECT 1 WHERE 1 = %s', getenv('NAME')));
    }

    public static function taintedUnserialize(): void
    {
        unserialize($_COOKIE['cart']);
    }

    public static function taintedHeader(): void
    {
        header('Location: ' . $_GET['next']);
    }

    public static function taintedEcho(): void
    {
        echo '<p>', $_GET['name'], '</p>';
    }

    public static function taintedPrintf(): void
    {
        printf('<b>%s</b>', $_REQUEST['title']);
    }

    public static function taintedHeredoc(): void
    {
        $who = $_GET['who'];
        print <<<HTML
        <div>{$who}</div>
        HTML;
    }

    public static function taintedEnvWrite(): void
    {
        file_put_contents('out-' . getenv('NAME'), 'x');
    }

    public static function taintedUnlink(): void
    {
        @unlink($_GET['file']);
    }

    public static function taintedByRef(): void
    {
        Helpers::fill($cmd);
        exec($cmd);
    }

    public static function taintedClosure(): void
    {
        $q = $_GET['q'];
        $f = function () use ($q) {
            exec('ls ' . $q);
        };
        $f();
    }

    public static function taintedArrow(): void
    {
        $q = getenv('NAME');
        $g = fn() => 'ls ' . $q;
        exec($g());
    }

    public static function taintedField(): void
    {
        $job = new Job($_GET['q']);
        $job->start();
    }

    public static function taintedStatic(): void
    {
        Holder::$last = getenv('NAME');
        exec('ls ' . Holder::read());
    }

    public static function taintedArray(): void
    {
        $parts = ['ls', $_GET['q']];
        exec(implode(' ', $parts));
    }

    public static function taintedStdin(): void
    {
        $line = fgets(STDIN);
        exec('ls ' . trim($line));
    }

    public static function taintedCurl(): void
    {
        curl_init('http://' . getenv('NAME') . '/');
    }

    public static function taintedSinkHelper(): void
    {
        Helpers::show($_GET['msg']);
    }

    public static function taintedHtmlThenExec(): void
    {
        exec('ls ' . htmlspecialchars($_GET['q']));
    }

    public static function taintedCallable(): void
    {
        call_user_func('App\\sh', $_GET['q']);
    }

    public static function taintedReturnHelper(): void
    {
        exec(Helpers::wrap($_GET['q']));
    }

    public static function taintedRefHelper(): void
    {
        Helpers::into(getenv('NAME'), $cmd);
        exec($cmd);
    }

    public static function cleanConst(): void
    {
        exec('ls /');
    }

    public static function cleanIntval(): void
    {
        exec('ls ' . intval($_GET['n']));
    }

    public static function cleanCast(): void
    {
        exec('ls ' . (int) getenv('NAME'));
    }

    public static function cleanStrlen(): void
    {
        exec('ls ' . strlen($_GET['q']));
    }

    public static function cleanEscapeshellarg(): void
    {
        exec('ls ' . escapeshellarg($_GET['q']));
    }

    public static function cleanHtml(): void
    {
        echo htmlspecialchars($_GET['name']);
    }

    public static function cleanPrepared(): void
    {
        $db = new \PDO('sqlite::memory:');
        $st = $db->prepare('SELECT ? AS v');
        $st->execute([getenv('NAME')]);
    }

    public static function cleanHelperDrop(): void
    {
        exec(Helpers::drop($_GET['q']));
    }

    public static function cleanOtherField(): void
    {
        $job = new Job($_GET['q']);
        $job->list();
    }

    public static function cleanReturnHelper(): void
    {
        $q = $_GET['q'];
        exec(Helpers::wrap('/'));
    }

    public static function cleanParameter(): void
    {
        Helpers::run('ls /');
    }
}
