"""gh_runs.py — what GitHub Actions actually did: runs, their jobs and steps, and which run started which.

  python3 scanners/gh_runs.py OWNER/REPO ... [--since ISO] [--workflow FILE] [--runs N] > runs.rofl
  python3 scanners/gh_runs.py OWNER/REPO --day YYYY-MM-DD > day.rofl

--day reads every run created that UTC day (`created=` of the API, all pages), times in seconds after its midnight, and
the jobs of every attempt (`filter=all`), but only of the runs whose jobs say something about the day's waste: none of a
run that never started (startup_failure, skipped, action_required), none of a green run of a workflow other than the
merge train that ran once and whose commit no other event ran. It also reads the pull requests that landed on main that
day and the last `queue` label each got before it landed (scripts/merge_train.ts lands what carries it).

Reads the Actions API through `gh api`. A run says what started it in its name: the zoo's workflows set
`run-name` to the event and the cause (`repo/run_id` of the run that dispatched it, or the id of the run
a workflow_run follows), and the scanner turns that into run_cause. Times are seconds after the earliest
run read, so a cascade starts at 0.

  run(Run, Repo, Workflow, Event)           run_time(Run, Start, End)      run_end(Run, Conclusion)
  run_cause(Run, Cause)                     the run whose end or dispatch started this one
  run_head(Run, Sha, Branch)                the commit and branch the run checked
  job_run(Job, Run, Name)                   job_time(Job, Start, End)      job_end(Job, Conclusion)
  step_time(Job, Index, Name, Start, End)   step_end(Job, Index, Conclusion)
  run_attempt(Run, N)    job_attempt(Job, N)                 --day: the run's last attempt, and the attempt a job ran in
  job_no_runner(Job)                                         --day: a job no runner took (it waited, e.g. behind a concurrency group, and was cancelled or skipped); its time is a wait
  pr_landed(Pr, T)       pr_queued(Pr, T)                    --day: a request merged into main, and its last queue label before
"""

import concurrent.futures
import datetime
import json
import pathlib
import subprocess
import sys

from gh_actions import fact, facts


def api(path: str) -> dict:
    return json.loads(subprocess.run(["gh", "api", path], capture_output=True, text=True, check=True).stdout)


def pages(path: str, key: str | None = None) -> list:
    q = f".{key}[]" if key else ".[]"
    out = subprocess.run(["gh", "api", "--paginate", path, "-q", q], capture_output=True, text=True, check=True).stdout
    return [json.loads(l) for l in out.splitlines() if l.strip()]


TRAIN = "merge-train"


def needs_jobs(r: dict, twice: set) -> bool:
    c = r["conclusion"]
    if c in ("startup_failure", "skipped", "action_required"):
        return False
    if c == "success" and pathlib.Path(r["path"]).stem != TRAIN and r["run_attempt"] == 1 and (r["path"], r["head_sha"]) not in twice:
        return False
    return True


def day(full: str, d: str) -> None:
    t0 = stamp(d + "T00:00:00Z")
    end = t0 + 86400
    rel = lambda t: round(stamp(t) - t0) if t else -1
    runs = pages(f"repos/{full}/actions/runs?created={d}&per_page=100", "workflow_runs")
    events: dict = {}
    for r in runs:
        events.setdefault((r["path"], r["head_sha"]), set()).add(r["event"])
    twice = {k for k, e in events.items() if "push" in e and "pull_request" in e}
    want = [r for r in runs if needs_jobs(r, twice)]
    with concurrent.futures.ThreadPoolExecutor(8) as pool:
        for r, jobs in zip(want, pool.map(lambda r: pages(f"repos/{full}/actions/runs/{r['id']}/jobs?filter=all&per_page=100", "jobs"), want)):
            r["jobs"] = jobs
    landed, page = [], 1
    while True:  # newest update first, a page at a time, until one updated before the day: merged that day means updated since
        got = api(f"repos/{full}/pulls?state=closed&base=main&sort=updated&direction=desc&per_page=100&page={page}")
        landed += [p for p in got if p["merged_at"] and t0 <= stamp(p["merged_at"]) < end]
        if len(got) < 100 or stamp(got[-1]["updated_at"]) < t0:
            break
        page += 1
    print(f"-- runs read by scanners/gh_runs.py from {full}, created {d} UTC: {len(runs)} runs, the jobs of {len(want)}; {len(landed)} requests landed")
    for r in sorted(runs, key=lambda r: r["run_started_at"]):
        run, repo = str(r["id"]), r["repository"]["name"]
        fact("run", run, repo, f"{repo}/{pathlib.Path(r['path']).stem}", r["event"])
        jobs = r.get("jobs", [])
        ends = [j["completed_at"] for j in jobs if j["completed_at"]]
        fact("run_time", run, rel(r["run_started_at"]), rel(max(ends)) if ends else -1)
        fact("run_end", run, r["conclusion"] or r["status"])
        fact("run_head", run, r["head_sha"][:12], r["head_branch"] or "")
        fact("run_attempt", run, r["run_attempt"])
        for j in jobs:
            job = str(j["id"])
            fact("job_run", job, run, j["name"])
            fact("job_attempt", job, j["run_attempt"])
            fact("job_time", job, rel(j["started_at"]), rel(j["completed_at"]))
            fact("job_end", job, j["conclusion"] or j["status"])
            if not j.get("runner_name"):
                fact("job_no_runner", job)
            for s in j.get("steps") or []:
                fact("step_time", job, s["number"], s["name"], rel(s["started_at"]), rel(s["completed_at"]))
                fact("step_end", job, s["number"], s["conclusion"] or s["status"])
    for p in landed:
        pr = f"pr_{p['number']}"
        fact("pr_landed", pr, rel(p["merged_at"]))
        queued = [e["created_at"] for e in pages(f"repos/{full}/issues/{p['number']}/events?per_page=100")
                  if e["event"] == "labeled" and e["label"]["name"] == "queue" and e["created_at"] <= p["merged_at"]]
        if queued:
            fact("pr_queued", pr, rel(max(queued)))
    print("\n".join(facts))


def stamp(t: str | None) -> float | None:
    return datetime.datetime.fromisoformat(t.replace("Z", "+00:00")).timestamp() if t else None


def main(args: list[str]) -> None:
    opt = {}
    for k in ("--since", "--workflow", "--runs", "--day"):
        if k in args:
            i = args.index(k)
            opt[k], args = args[i + 1], args[:i] + args[i + 2:]
    if "--day" in opt:
        return day(args[0], opt["--day"])
    since = stamp(opt["--since"]) if "--since" in opt else None
    where = f"workflows/{opt['--workflow']}/runs" if "--workflow" in opt else "runs"
    runs = []
    for full in args:
        for r in api(f"repos/{full}/actions/{where}?per_page={opt.get('--runs', 50)}")["workflow_runs"]:
            if since is None or stamp(r["created_at"]) >= since:
                r["jobs"] = api(f"repos/{full}/actions/runs/{r['id']}/jobs?per_page=100")["jobs"]
                runs.append(r)
    t0 = min((stamp(r["run_started_at"]) for r in runs), default=0)
    rel = lambda t: round(stamp(t) - t0) if t else -1
    by_id = {str(r["id"]): r for r in runs}
    print(f"-- runs read by scanners/gh_runs.py from {', '.join(args)}")
    for r in sorted(runs, key=lambda r: r["run_started_at"]):
        run, repo = str(r["id"]), r["repository"]["name"]
        fact("run", run, repo, f"{repo}/{pathlib.Path(r['path']).stem}", r["event"])
        ends = [j["completed_at"] for j in r["jobs"] if j["completed_at"]]
        fact("run_time", run, rel(r["run_started_at"]), rel(max(ends)) if ends else -1)
        fact("run_end", run, r["conclusion"] or r["status"])
        fact("run_head", run, r["head_sha"][:12], r["head_branch"] or "")
        cause = r["display_title"].split(" ")[-1].split("/")[-1]
        if cause in by_id and cause != run:
            fact("run_cause", run, cause)
        for j in r["jobs"]:
            job = str(j["id"])
            fact("job_run", job, run, j["name"])
            fact("job_time", job, rel(j["started_at"]), rel(j["completed_at"]))
            fact("job_end", job, j["conclusion"] or j["status"])
            for s in j.get("steps") or []:
                fact("step_time", job, s["number"], s["name"], rel(s["started_at"]), rel(s["completed_at"]))
                fact("step_end", job, s["number"], s["conclusion"] or s["status"])
    print("\n".join(facts))


if __name__ == "__main__":
    main(sys.argv[1:])
