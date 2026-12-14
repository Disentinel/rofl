<?php
namespace App;

abstract class BaseServer { protected function log($m) {} }
interface Runner { public function run(): void; }
function helper() { return 1; }
