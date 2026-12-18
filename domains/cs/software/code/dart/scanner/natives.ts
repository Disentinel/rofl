// natives.ts — WHAT THE DART VM'S NATIVES DO, read from its C++: the functions the Dart of the SDK names by
// `@pragma("vm:external-name", "File_Open")` (runtime/bin's `void FUNCTION_NAME(File_Open)(..)`, runtime/lib's
// `DEFINE_NATIVE_ENTRY(Random_initialSeed, ..)`) and the requests of the IO service (`_IOService.fileOpen`, which
// runtime/bin/io_service.cc hands to `File::OpenRequest`), followed down their C++ to the C library.
//
// The C++ is said plainly for a grammar that runs no preprocessor, as the VM is built for Linux on x64 (a JIT VM, not a
// product or debug build), read by ts_tree a few files at a time and asked through @cpp's own reader
// (cpp/scanner/libstdcxx.rofl); then one world, cpp/cpp-effects.rofl over those rows and @c (musl's own effects) with
// scanner/natives.rofl, says what each native and each request does. natives(sdk) gives the rows for dart_sdk.ts.
import { execFile } from 'node:child_process';
import * as os from 'node:os';
import * as fs from 'node:fs';
import * as path from 'node:path';

const here = path.dirname(new URL(import.meta.url).pathname);
const code = path.resolve(here, '../..');
const root = path.resolve(code, '../../../..');
const run = (bin: string, a: string[]) => new Promise<string>((ok, no) =>
  execFile(bin, a, { encoding: 'utf8', maxBuffer: 1 << 30 }, (e, o) => e ? no(e) : ok(o)));

// THE FILES: the embedder's IO (runtime/bin) and the core's natives (runtime/lib), and of the VM itself only the layer
// over the system they call (vm/os_linux.cc, the threads and their pool). Not another system's port, not a test, not the
// tools built beside the VM (gen_snapshot, the snapshot analyzer, dartdev)
const notLinux = /_(win|macos|fuchsia|android|absl|test)\.(cc|h)$|\.mm$/;
const notRuntime = /^(gen_snapshot|analyze_snapshot|builtin_gen_snapshot|main|main_impl|main_options|dartdev\w*|run_vm_tests|crashpad|snapshot_empty|elf_loader|macho_loader|test_utils|entrypoints_verification_test|ffi_test\w*|dart_api_win|create_process_test_helper|abstract_socket_test|hashmap_test|priority_heap_test|uri_test|io_service_no_ssl|secure_socket_unsupported|root_certificates_unsupported)\.(cc|h)$/;
const vmFiles = /^(os|os_linux|os_thread|os_thread_linux|thread_pool)\.(cc|h)$/;
const ls = (sdk: string, d: string, keep: (f: string) => boolean) => fs.readdirSync(path.join(sdk, d))
  .filter(f => /\.(cc|h)$/.test(f) && keep(f)).map(f => path.join(d, f));

// #if as the VM is built for Linux on x64: a name not set here is not defined (`!defined(DART_IO_SECURE_SOCKET_DISABLED)`
// holds), but one the file defines past its #define
const set: Record<string, number> = { DART_HOST_OS_LINUX: 1, DART_TARGET_OS_LINUX: 1, __linux__: 1, HOST_ARCH_X64: 1,
  TARGET_ARCH_X64: 1, ARCH_IS_64_BIT: 1, __x86_64__: 1, __GNUC__: 16, __cplusplus: 202002, SUPPORT_TIMELINE: 1 };
let defs = new Map<string, number>();
const value = (id: string) => defs.get(id) ?? set[id] ?? 0;
const reckon = (c: string): boolean => {
  const e = c.replace(/\/\/.*$|\/\*.*?(\*\/|$)/g, '')
    .replace(/\bdefined\s*\(\s*(\w+)\s*\)|\bdefined\s+(\w+)/g, (_, a: string, b: string) => String(value(a ?? b) ? 1 : 0))
    .replace(/__has_(include|builtin|attribute|cpp_attribute|feature)\s*\((?:[^()]|\([^()]*\))*\)/g, '1')
    .replace(/\b(\d+)[uUlL]*\b/g, '$1')
    .replace(/\b[A-Za-z_]\w*\b/g, id => String(value(id)));
  if (!/^[\d\s()!<>=&|+\-*\/%?:~^]*$/.test(e)) return false;
  try { return Boolean(Function(`return (${e});`)()); } catch { return false; }
};
const holds = (d: string, c: string) => {
  if (d === 'if' || d === 'elif') return reckon(c);
  const on = value(/\w+/.exec(c)?.[0] ?? '') !== 0;
  return d.endsWith('ndef') ? !on : on;
};
// of each #if .. #elif .. #else .. #endif the group that holds stays; the directives go, every line where it was
const linux = (t: string) => {
  defs = new Map();
  const stack: { keep: boolean; taken: boolean }[] = [];
  const keeping = () => stack.every(f => f.keep);
  const lines = t.split('\n');
  // the lines a conditional directive is continued on are part of it
  const cont = new Set<number>();
  lines.forEach((l, i) => {
    if (/^[ \t]*#[ \t]*(if|ifdef|ifndef|elif)\b/.test(l)) for (let j = i; lines[j]?.endsWith('\\'); j++) cont.add(j + 1);
  });
  return lines.map((line, i) => {
    if (cont.has(i)) return '';
    const d = /^[ \t]*#[ \t]*(if|ifdef|ifndef|elif|else|endif)\b(.*)/.exec(line);
    if (!d) {
      if (!keeping()) return '';
      const m = /^[ \t]*#[ \t]*(define|undef)[ \t]+(\w+)/.exec(line);
      if (m) defs.set(m[2], m[1] === 'define' ? 1 : 0);
      return line;
    }
    // a directive continued on the lines after it is one directive
    let c = d[2];
    for (let j = i; lines[j].endsWith('\\'); j++) c = c.replace(/\\$/, ' ') + lines[j + 1];
    if (d[1].startsWith('if')) {
      const keep = keeping() && holds(d[1], c);
      stack.push({ keep, taken: keep });
    } else if (d[1] === 'endif') stack.pop();
    else if (stack.length) {
      const f = stack[stack.length - 1];
      f.keep = !f.taken && (d[1] === 'else' || holds(d[1], c));
      f.taken ||= f.keep;
    }
    return '';
  }).join('\n');
};
const notCall = /^(if|while|for|switch|return|sizeof|do|defined|decltype|alignof|static_cast|reinterpret_cast|const_cast|__attribute__)$/;
// C++ said plainly: a native's own name (`void FUNCTION_NAME(File_Open)(..)` is `void File_Open(..)`, `DEFINE_NATIVE_ENTRY(N,
// T, A) {` is `void N(NativeArguments* arguments) {`); a function-like macro a function that calls what its text calls; any
// other #define a blank line
export const plain = (t: string) => linux(t)
  .replace(/^[ \t]*#[ \t]*define[ \t]+(\w+)(\(([^)]*)\))?((?:[^\n]*\\\r?\n)*[^\n]*)/gm, (_, name: string, _p, params: string | undefined, body: string) => {
    const nl = '\n'.repeat(body.split('\n').length - 1);
    if (params === undefined || name === 'FUNCTION_NAME' || name === 'DEFINE_NATIVE_ENTRY') return nl;
    const calls = [...new Set([...body.matchAll(/\b([A-Za-z_]\w*)\s*\(/g)].map(m => m[1]))].filter(c => !notCall.test(c));
    return `static void ${name}() { ${calls.map(c => `${c}();`).join(' ')} }` + nl;
  })
  .replace(/\bFUNCTION_NAME\s*\(\s*(\w+)\s*\)/g, '$1')
  .replace(/\bDEFINE_NATIVE_ENTRY\s*\(\s*(\w+)\s*,[^,)]*,[^)]*\)/g, 'void $1(NativeArguments* arguments)')
  .replace(/\b(DART_EXPORT|DART_WARN_UNUSED_RESULT|DART_FORCE_INLINE|DART_NOINLINE|DART_NORETURN|NO_SANITIZE_\w+)\b/g, '')
  // the macros that stand for attributes or for members the class does not have (`PRINTF_ATTRIBUTE(2, 3)`,
  // `DISALLOW_COPY_AND_ASSIGN(File);`)
  // the process's environment read or set where the code names it (`environ`), a call here so that @cpp's derivation meets it
  .replace(/(^|[^\w*])environ\b(?!\s*;)/gm, '$1__environ_read()')
  // a task run on the isolate group's pool (`isolate_group->thread_pool()->Run<SpawnIsolateTask>(..)`): the pool's Run, which
  // the grammar cannot place through the chain
  .replace(/\w+->thread_pool\(\)->Run<\w+>\(/g, 'ThreadPool::Run(')
  // the system's generator opened by its device (`open("/dev/urandom", ..)`), a call of its own
  .replace(/\b\w+\(\s*"\/dev\/u?random"/g, '__dev_random(')
  .replace(/\bPRINTF_ATTRIBUTE\s*\([^)]*\)/g, '')
  .replace(/^[ \t]*(DISALLOW_\w+|DECLARE_\w+|DEFINE_\w+_MEMBERS?)\s*\([^;\n]*\)\s*;?[ \t]*$/gm, '');

// THE REQUESTS OF THE IO SERVICE: `V(File, Open, 5)` of io_service.h is the id `_IOService.fileOpen = 5` of io_service.dart
const requests = (sdk: string) => {
  const ids = new Map([...fs.readFileSync(path.join(sdk, 'runtime/bin/io_service.h'), 'utf8').matchAll(/V\((\w+),\s*(\w+),\s*(\d+)\)/g)]
    .map(m => [m[3], [m[1], m[2]]]));
  return [...fs.readFileSync(path.join(sdk, 'sdk/lib/io/io_service.dart'), 'utf8').matchAll(/static const int (\w+) = (\d+);/g)]
    .filter(m => ids.has(m[2])).map(m => `dt_io_req("${m[1]}", "${ids.get(m[2])![0]}", "${ids.get(m[2])![1]}Request").`);
};

export const natives = async (sdk: string, tsTree: string, rofl: string, tmp: string) => {
  const files = [...ls(sdk, 'runtime/bin', f => !notLinux.test(f) && !notRuntime.test(f)), ...ls(sdk, 'runtime/lib', f => !notLinux.test(f)),
    ...ls(sdk, 'runtime/vm', f => vmFiles.test(f))].sort();
  const units: string[][] = [];
  for (const f of files) {
    let u = units[units.length - 1];
    const size = u ? u.reduce((s, g) => s + fs.statSync(path.join(sdk, g)).size, 0) : 0;
    if (!u || path.dirname(u[0]) !== path.dirname(f) || size > 300_000) units.push(u = []);
    u.push(f);
  }
  const rel = ['src_def(F, L, O, N, Lo, Hi)', 'src_decl(O, N, Lo, Hi, S, P)', 'src_class(C, P)', 'src_base(C, B)',
    'src_alias(O, A, T)', 'src_nsalias(A, N)', 'src_field(C, F, T)', 'src_var(F, L, V, T)', 'src_ret(O, N, T)',
    'src_call(F, L, K, S, N, A, CL)', 'src_using(N, S)', 'src_ns(F, L, N, W)', 'src_arg(F, L, CL, S, I, V)',
    'src_param(F, L, I, T)', 'src_place(F, L, CL, V)', 'src_fptr(F, L, V, G)'];
  const rows: string[] = [];
  let next = 0;
  await Promise.all(Array.from({ length: Math.max(1, os.cpus().length - 1) }, async () => {
    while (next < units.length) {
      const i = next++;
      const d = path.join(tmp, 'n', String(i));
      fs.mkdirSync(d, { recursive: true });
      // a header is C++ to ts_tree by its extension
      const back = new Map<string, string>();
      for (const f of units[i]) {
        const as = path.basename(f) + (f.endsWith('.h') ? '.hpp' : '');
        back.set(as, f);
        fs.writeFileSync(path.join(d, as), plain(fs.readFileSync(path.join(sdk, f), 'latin1')), 'latin1');
      }
      const tree = path.join(tmp, `ntree${i}.rofl`);
      await run(tsTree, [d, '--out', tree]);
      const json = await run(rofl, ['load', '--json', ...rel.flatMap(r => ['--ask', r]), path.join(root, 'boot.rofl'),
        path.join(code, 'cpp/scanner/libstdcxx.rofl'), tree]);
      for (const line of json.split('\n')) {
        if (!line.trim()) continue;
        for (const k of JSON.parse(line).keys as string[])
          rows.push(k.replace(/^src_(def|var|call|ns|arg|param|place|fptr)\[main\]\("([^"]+)"/, (_, r: string, as: string) => `cxx_${r}("${back.get(as) ?? as}"`)
            .replace(/^src_(\w+)\[main\]\(/, 'cxx_$1(') + '.');
      }
      fs.rmSync(tree);
    }
  }));
  const raw = path.join(tmp, 'natives-raw.rofl');
  fs.writeFileSync(raw, [...rel.map(r => `edb(cxx_${r.slice(4, r.indexOf('('))}).`), 'edb(dt_io_req).', ...requests(sdk),
    ...new Set(rows)].join('\n') + '\n');
  // THE LINK: each native and each request over @c
  const g = path.join(code, 'graph'), c = path.join(code, 'c');
  const out = ['dt_native(N, E)', 'dt_native_def(N)', 'dt_io(K, E)', 'dt_io_def(K)', 'dt_libc_unsaid(N)'];
  const json = await run(rofl, ['load', '--json', ...out.flatMap(r => ['--ask', r]), path.join(root, 'boot.rofl'),
    path.join(g, 'effects/vocabulary.rofl'), path.join(g, 'effects/cpp.rofl'), path.join(g, 'effects/c.rofl'),
    path.join(c, 'facts/musl-surface.rofl'), path.join(c, 'c-effects.rofl'), path.join(code, 'cpp/cpp-effects.rofl'),
    path.join(here, 'natives.rofl'), raw]);
  const res: string[] = [];
  for (const line of json.split('\n')) {
    if (!line.trim()) continue;
    for (const k of JSON.parse(line).keys as string[]) res.push(k.replace(/^(\w+)\[main\]\(/, '$1(') + '.');
  }
  console.error(`natives.ts: ${files.length} files in ${units.length} units, ${rows.length} rows, ${res.length} linked`);
  return [...new Set(res)].sort();
};
