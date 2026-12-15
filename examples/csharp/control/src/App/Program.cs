using System;
using System.Collections.Generic;
using System.IO;
using System.Threading.Tasks;
using Lib;

namespace App
{
    public class Program
    {
        static int x;

        public static void Main(string[] args)
        {
            Probe.Seen("A1");
            x = int.Parse(args[0]);
            Branches(x);
            try
            {
                CallsFail(x);
            }
            catch (InvalidOperationException)
            {
                Probe.Seen("M1");
            }
            Tries(x);
            Usings(x);
            Switches(x);
            Patterns(x, x > 1 ? "s" : null);
            Loops(x);
            Lambdas(x);
            foreach (var n in Numbers(x))
            {
                Probe.Seen("M2");
            }
            Numbers(x);
            Probe.Seen("A2");
            var t = FailsLater(x);
            Probe.Seen("A3");
            Awaits(x).Wait();
            new Box(x).Run();
            Util.PublicApi(x);
            Util.Built(x);
            var bag = new Bag.Builder();
            bag.Add(x);
            try
            {
                new Bag().Add(x);
            }
            catch (NotSupportedException)
            {
                Probe.Seen("A4");
            }
            try
            {
                Uncaught();
            }
            catch (IOException)
            {
                Probe.Seen("A5");
            }
            try
            {
                AlwaysThrows(x);
            }
            catch (Exception)
            {
                Probe.Seen("A6");
            }
            lock (typeof(Program))
            {
                Probe.Seen("A7");
            }
            Exits(x);
            Probe.Seen("N1");
        }

        // if/else, &&, ||, ?:, ??, ?., loops, a do-while's body runs once, if (false)
        static void Branches(int x)
        {
            Probe.Seen("A8");
            if (x > 1)
            {
                Probe.Seen("M3");
            }
            else
            {
                Probe.Seen("M4");
            }
            bool b = x > 0 && Probe.Seen("M5");
            bool c = x > 2 || Probe.Seen("M6");
            bool d = x > 2 ? Probe.Seen("M7") : Probe.Seen("M8");
            string s = x > 1 ? "s" : null;
            string e = s ?? Probe.Seen("M9").ToString();
            int? len = s?.Insert(0, Probe.Seen("M10").ToString()).Length;
            for (int i = 0; i < x; i++)
            {
                Probe.Seen("M11");
            }
            foreach (var v in new int[x])
            {
                Probe.Seen("M12");
            }
            while (x > 5)
            {
                Probe.Seen("M13");
                break;
            }
            do
            {
                Probe.Seen("A9");
            } while (false);
            if (false)
            {
                Probe.Seen("N2");
            }
            Probe.Seen("A10");
        }

        // a call of a method that always throws, under a guard: the rest of the arm never runs, the step after the if may not
        static void CallsFail(int x)
        {
            Probe.Seen("A11");
            if (x == 6)
            {
                Util.Fail("six");
                Probe.Seen("N3");
            }
            Probe.Seen("M14");
        }

        // try: a handler may not run, finally always; a throw caught for sure; a filter; a handler the body cannot reach
        static int Tries(int x)
        {
            try
            {
                Probe.Seen("A12");
                if (x == 1)
                {
                    throw new ArgumentException("one");
                }
                Probe.Seen("M15");
            }
            catch (ArgumentException)
            {
                Probe.Seen("M16");
            }
            finally
            {
                Probe.Seen("A13");
            }
            try
            {
                throw new ArgumentNullException("nan");
            }
            catch (ArgumentException)
            {
                Probe.Seen("A14");
            }
            Probe.Seen("A15");
            try
            {
                int quiet = 1;
            }
            catch (Exception)
            {
                Probe.Seen("N4");
            }
            try
            {
                Util.Fail("caught");
                Probe.Seen("N5");
            }
            catch (InvalidOperationException e) when (e.Message.Length > 100)
            {
                Probe.Seen("M33");
            }
            catch
            {
                Probe.Seen("M34");
            }
            try
            {
                Util.FailIo("io");
            }
            catch (Exception)
            {
                Probe.Seen("A17");
            }
            try
            {
                try
                {
                    throw new InvalidOperationException("again");
                }
                catch (InvalidOperationException)
                {
                    Probe.Seen("A18");
                    throw;
                }
                Probe.Seen("N7");
            }
            catch (InvalidOperationException)
            {
                Probe.Seen("A19");
            }
            return x;
        }

        // using: the body runs and the resource is disposed, a block's and a declaration's
        static void Usings(int x)
        {
            using (var r = new Res(x))
            {
                Probe.Seen("A20");
                r.Use();
            }
            Probe.Seen("A41");
            using var d = new Dis();
            Probe.Seen("A21");
        }

        // switch: sections, a case that returns, a guard `when`, a switch expression, after an early return
        static int Switches(int x)
        {
            switch (x)
            {
                case 0:
                    Probe.Seen("M18");
                    goto case 1;
                case 1:
                    Probe.Seen("M19");
                    break;
                case 6:
                    {
                        Probe.Seen("M20");
                        break;
                    }
                case int n when n > 100:
                    Probe.Seen("M21");
                    break;
                default:
                    Probe.Seen("M22");
                    break;
            }
            int r = x switch
            {
                2 => 20,
                _ => Probe.Seen("M23") ? 1 : 0,
            };
            Probe.Seen("A22");
            if (x == 2)
            {
                return r;
            }
            Probe.Seen("M24");
            return 0;
        }

        // patterns: is, a property pattern, a type pattern of a switch
        static void Patterns(int x, object o)
        {
            Probe.Seen("A23");
            if (o is string s && s.Length > 0)
            {
                Probe.Seen("M25");
            }
            if (o is not null)
            {
                Probe.Seen("M26");
            }
            var k = o switch
            {
                string { Length: 1 } => Probe.Seen("M27"),
                null => Probe.Seen("M28"),
                _ => false,
            };
            Probe.Seen("A24");
        }

        // while (true) and for (;;) with a break of their own: what follows runs
        static void Loops(int x)
        {
            int n = 0;
            while (true)
            {
                Probe.Seen("A25");
                if (n++ >= x)
                {
                    break;
                }
            }
            for (;;)
            {
                if (x >= 0)
                {
                    break;
                }
            }
            Probe.Seen("A26");
        }

        // a lambda's body runs when it is called; a local function when it is called
        static void Lambdas(int x)
        {
            Func<int> f = () =>
            {
                Probe.Seen("M29");
                return x;
            };
            if (x > 1)
            {
                f();
            }
            new List<int> { 1, 2 }.ForEach(v => Probe.Seen("M30"));
            Local();
            Probe.Seen("A27");

            void Local()
            {
                Probe.Seen("A28");
            }
        }

        // an iterator: its body runs only as it is enumerated; a step after a yield return may not run, after a yield break never
        static IEnumerable<int> Numbers(int x)
        {
            Probe.Seen("A29");
            yield return 1;
            Probe.Seen("M31");
            if (x > 1)
            {
                yield break;
            }
            yield return 2;
            yield break;
            Probe.Seen("N8");
        }

        // an async method that always throws returns a task: its caller goes on
        static async Task FailsLater(int x)
        {
            Probe.Seen("A45");
            await Task.Yield();
            throw new InvalidOperationException("later");
        }

        static async Task Awaits(int x)
        {
            Probe.Seen("A32");
            await Task.Delay(1);
            Probe.Seen("A33");
        }

        static void Uncaught()
        {
            Probe.Seen("A46");
            try
            {
                Util.IoFail();
            }
            catch (ArgumentException)
            {
                Probe.Seen("N9");
            }
            Probe.Seen("N10");
        }

        // every way out throws: a switch whose sections throw or call a method that does
        static void AlwaysThrows(int x)
        {
            Probe.Seen("A50");
            switch (x)
            {
                case 1:
                    Probe.Seen("M32");
                    Util.Fail("one");
                    break;
                case 2:
                    Util.Fail("two");
                    break;
                default:
                    throw new ArgumentException("other");
            }
        }

        static void Exits(int x)
        {
            Probe.Seen("A34");
            Util.Stop(0);
            Probe.Seen("N11");
        }

        private static void NeverCalled()
        {
            Probe.Seen("N12");
        }

        static void AlsoNeverCalled()
        {
            Probe.Seen("N13");
        }

        class Box
        {
            private readonly int v;

            public Box(int v)
            {
                Probe.Seen("A35");
                this.v = v;
            }

            public void Run()
            {
                Probe.Seen("A36");
                Helper();
            }

            private void Helper()
            {
                Probe.Seen("A37");
            }

            private void Unused()
            {
                Probe.Seen("N14");
            }
        }

        // a method that always throws, and a builder's method of the same name that returns
        class Bag
        {
            public void Add(int v)
            {
                Probe.Seen("A47");
                throw new NotSupportedException();
            }

            public class Builder
            {
                public void Add(int v)
                {
                    Probe.Seen("A38");
                }
            }
        }

        class Res : IDisposable
        {
            private readonly int v;

            public Res(int v)
            {
                Probe.Seen("A48");
                this.v = v;
            }

            public void Use()
            {
                Probe.Seen("A49");
                if (v == 7)
                {
                    throw new IOException("six");
                }
            }

            public void Dispose()
            {
                Probe.Seen("A39");
            }
        }

        class Dis : IDisposable
        {
            void IDisposable.Dispose()
            {
                Probe.Seen("A40");
            }
        }
    }
}
