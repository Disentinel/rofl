# Cases

What the checks found in other people's projects and we then saw fail. Kept so that none is lost and there is something
to tell of. The facts are in [../cases.rofl](../cases.rofl), the way of a case from a suspicion to a request in
[../reports.rofl](../reports.rofl):

    rofl ask 'next_step(B, Do)' models/process/reports/reports.rofl models/process/reports/cases.rofl
    rofl ask 'may_post(B, Story)' models/process/reports/reports.rofl models/process/reports/cases.rofl

Each file tells one case: what a person sees, the code, the question that names it, how to see it fail, what the authors
know, and a text for a post (in Russian).

**This tree is public.** A case that may be a hole and is not mended yet does not come here.

## To see them fail

[see/](see/) runs the project's own files; only the modules round them are stand-ins, and each script says which.

    mkdir -p ~/clones /tmp/see && cp models/process/reports/cases/see/* /tmp/see && cd /tmp/see
    npm i esbuild fs-extra                                  # and electron for insomnia.mjs
    git clone --depth 1 https://github.com/lerna/lerna ~/clones/lerna
    AT=~/clones node lerna.mjs

## To see them named

    rofl scan FOLDER --out f.rofl
    rofl ask 'check[check](What, At, With)' @js_checks f.rofl

`FOLDER` is the folder the file lies in, not a whole project of thousands of files (docs/cli.md, *Checks of code*).
