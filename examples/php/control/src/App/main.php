<?php
declare(strict_types=1);

require_once __DIR__ . '/../Lib/Probe.php';
require_once __DIR__ . '/../Lib/Util.php';
require_once __DIR__ . '/Program.php';

use Lib\Probe;

Probe::seen('A0');
\App\Program::main((int) ($argv[1] ?? 0));
Probe::seen('N0');
