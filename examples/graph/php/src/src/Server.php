<?php
namespace App;

use App\Util\Checker;

class Server extends BaseServer implements Runner {
    private Checker $checker;
    public function run(): void {
        $this->start(1);
        $this->checker = new Checker();
        $this->checker->check("x");
        Checker::make()->check("y");
        helper();
        \count([1]);
        \App\helper();
        \legacy_fn();
    }
    public function count(): int { return 0; }
    private function start(int $n): void { $this->log($n); }
}
