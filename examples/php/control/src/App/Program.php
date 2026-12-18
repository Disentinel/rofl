<?php
namespace App;

use Lib\Failure;
use Lib\Other;
use Lib\Probe;
use Lib\Util;
use function Lib\abort_with;

final class Program
{
    public static function main(int $x): never
    {
        Probe::seen('A1');
        self::branches($x);
        self::loops($x);
        self::tries($x);
        self::switches($x);
        self::matches($x);
        self::closures($x);
        self::guards($x);
        try {
            Util::pick($x);
        } catch (Other $e) {
            Probe::seen('M36');
        }
        $h = new Holder($x);
        $h->run();
        Probe::seen('A2');
        exit(0);
        Probe::seen('N1');
    }

    private static function branches(int $x): void
    {
        Probe::seen('A3');
        if ($x > 0) {
            Probe::seen('M1');
        } elseif ($x < 0) {
            Probe::seen('M2');
        } else {
            Probe::seen('M3');
        }
        $a = $x > 1 && Probe::seen('M4');
        $b = $x > 1 || Probe::seen('M5');
        $c = $x ?: Probe::seen('M6');
        $d = $x > 2 ? Probe::seen('M7') : Probe::seen('M8');
        $e = self::maybe($x) ?? Probe::seen('M9');
        $f = self::maybe($x)?->go(Probe::seen('M10'));
        $g = $x > 1 and Probe::seen('M11');
        if (false) {
            Probe::seen('N2');
        }
        if (true) {
            Probe::seen('A4');
        }
        $h = null;
        $h ??= Probe::seen('M12');
        if ($x > 1) Probe::seen('M37');
        Probe::seen('A5');
    }

    private static function maybe(int $x): ?Holder
    {
        return $x > 1 ? new Holder($x) : null;
    }

    private static function loops(int $x): void
    {
        for ($i = 0; $i < $x; $i++) {
            Probe::seen('M13');
        }
        foreach ([1, 2] as $v) {
            Probe::seen('M14');
        }
        while ($x > 100) {
            Probe::seen('M15');
        }
        do {
            Probe::seen('A6');
        } while (false);
        $n = 0;
        while (true) {
            Probe::seen('A7');
            $n++;
            if ($n > 2) {
                break;
            }
            Probe::seen('M16');
        }
        Probe::seen('A8');
        for (;;) {
            Probe::seen('A9');
            break;
        }
        foreach (self::gen() as $v) {
            Probe::seen('M35');
            break;
        }
        Probe::seen('A10');
    }

    private static function gen(): \Generator
    {
        Probe::seen('A26');
        yield 1;
        Probe::seen('M34');
    }

    private static function tries(int $x): void
    {
        try {
            Probe::seen('A11');
            Util::check($x);
            Probe::seen('M17');
        } catch (Other $e) {
            Probe::seen('M18');
        } finally {
            Probe::seen('A12');
        }
        try {
            throw new Failure('f');
            Probe::seen('N3');
        } catch (Failure $e) {
            Probe::seen('A13');
        }
        try {
            $q = 1;
        } catch (\Exception $e) {
            Probe::seen('N4');
        }
        try {
            Util::fail('x');
            Probe::seen('N5');
        } catch (\RuntimeException $e) {
            Probe::seen('A15');
        }
        try {
            try {
                throw new Other('o');
            } catch (Other $e) {
                Probe::seen('A16');
                throw $e;
            }
            Probe::seen('N6');
        } catch (\LogicException $e) {
            Probe::seen('A17');
        }
        try {
            Util::fail('y');
        } catch (Other $e) {
            Probe::seen('N7');
        } catch (\Throwable $e) {
            Probe::seen('A14');
        }
        Probe::seen('A18');
    }

    private static function switches(int $x): void
    {
        switch ($x) {
            case 0:
                Probe::seen('M19');
                break;
            case 1:
                Probe::seen('M20');
            case 2:
                Probe::seen('M21');
                break;
            default:
                Probe::seen('M22');
        }
        foreach ([1] as $v) {
            switch ($x) {
                case 2:
                    continue 2;
                default:
                    Probe::seen('M38');
            }
            Probe::seen('M39');
        }
        switch ($x) {
            case 6:
                Probe::seen('M23');
                return;
            default:
                Probe::seen('M24');
        }
        Probe::seen('M25');
    }

    private static function matches(int $x): void
    {
        $r = match (true) {
            $x === 0 => Probe::seen('M26'),
            $x > 5 => Probe::seen('M27'),
            default => Probe::seen('M28'),
        };
        Probe::seen('A19');
    }

    private static function closures(int $x): void
    {
        $f = function () {
            Probe::seen('M29');
        };
        $g = fn() => Probe::seen('M30');
        if ($x > 1) {
            $f();
            $g();
        }
        array_map(function ($v) {
            Probe::seen('M31');
            return $v;
        }, [1]);
        Probe::seen('A20');
    }

    private static function guards(int $x): void
    {
        Probe::seen('A21');
        if ($x === 100) {
            Util::fail('never');
            Probe::seen('N8');
        }
        Probe::seen('M32');
        if ($x === 99) {
            exit(1);
            Probe::seen('N9');
        }
        if ($x === 98) {
            abort_with('stop');
            Probe::seen('N10');
        }
        if ($x === 97) {
            Util::hop();
            Probe::seen('N11');
        }
        if ($x === 96) {
            Util::stop(2);
            Probe::seen('N12');
        }
        if ($x === 95) {
            Util::spin();
            Probe::seen('N13');
        }
        Probe::seen('M40');
    }
}

class Holder
{
    public function __construct(private int $x)
    {
        Probe::seen('A22');
    }

    public function run(): void
    {
        Probe::seen('A23');
        $this->helper();
        $this->gone();
        $this->callIt();
    }

    public function go(mixed $v): static
    {
        return $this;
    }

    private function helper(): void
    {
        Probe::seen('A24');
    }

    protected function gone(): void
    {
        Probe::seen('A25');
    }

    public function callIt(): void
    {
        call_user_func([$this, 'byString']);
    }

    private function byString(): void
    {
        Probe::seen('A28');
    }

    private function ghost(): void
    {
        Probe::seen('N14');
    }

    public function boom(): never
    {
        throw new \LogicException('boom');
    }
}
