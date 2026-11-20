"""Spike S-12: do mo hinh ngon ngu cuc bo hieu cau mo ta chu de (ma nem di, chi thu bang python stdlib).

Chay: py -3 run_s12.py --server <llama-server.exe> --model <model.gguf> --label <ten> --ngl <so lop len GPU, 0 = CPU>
      [--limit N] [--repeat 1|2] [--port 18200] [--ctx 4096] [--threads N]
Ra: thu muc results, tep ten theo nhan (tung cau) va in tom tat.
"""
import argparse, json, os, statistics, subprocess, sys, time, urllib.request, urllib.error

HERE = os.path.dirname(os.path.abspath(__file__))


def load(name):
    with open(os.path.join(HERE, name), encoding="utf-8") as f:
        return f.read()


SCHEMA = json.loads(load("schema.json"))
PROMPT = load("prompt.txt")
CASES = json.loads(load("cases.json"))["cases"]
NOCACHE = False
NUM_FIELDS = ["exposure", "contrast", "highlights", "shadows", "fade", "warmth", "tint", "saturation", "vibrance", "clarity"]


def validate(out):
    """Kiem tra thu cong theo schema (chi cac kieu dung trong schema.json). Tra ve danh sach loi."""
    errs = []

    def chk(v, sch, path):
        t = sch.get("type")
        if t == "object":
            if not isinstance(v, dict):
                errs.append(path + ": not object"); return
            for k in sch.get("required", []):
                if k not in v:
                    errs.append(path + "." + k + ": missing")
            for k, x in v.items():
                if k not in sch["properties"]:
                    errs.append(path + "." + k + ": extra")
                else:
                    chk(x, sch["properties"][k], path + "." + k)
        elif t == "array":
            if not isinstance(v, list):
                errs.append(path + ": not array"); return
            if len(v) > sch.get("maxItems", 1 << 30):
                errs.append(path + ": too many")
            for i, x in enumerate(v):
                chk(x, sch["items"], f"{path}[{i}]")
        elif t == "integer":
            if isinstance(v, bool) or not isinstance(v, int):
                errs.append(path + ": not int")
            elif v < sch["minimum"] or v > sch["maximum"]:
                errs.append(path + ": out of range")
        elif t == "boolean":
            if not isinstance(v, bool):
                errs.append(path + ": not bool")
        elif t == "string":
            if not isinstance(v, str):
                errs.append(path + ": not string")
            elif len(v) > sch.get("maxLength", 1 << 30):
                errs.append(path + ": too long")
            elif "enum" in sch and v not in sch["enum"]:
                errs.append(path + ": bad enum")

    chk(out, SCHEMA, "$")
    return errs


def cond(out, c):
    if isinstance(c, dict):
        if "any" in c:
            return any(cond(out, x) for x in c["any"])
        if "not_all" in c:
            return not all(cond(out, x) for x in c["not_all"])
        if c.get("all_zero"):
            return (all(out[k] == 0 for k in NUM_FIELDS) and out["monochrome"] is False
                    and out["split_shadows_strength"] == 0 and out["split_highlights_strength"] == 0
                    and out["split_shadows_color"] == "none" and out["split_highlights_color"] == "none"
                    and len(out["hsl"]) == 0)
        if c.get("unsupported_nonempty"):
            return len(out["unsupported"]) > 0
        raise ValueError(c)
    f, op, val = c
    x = out[f]
    return {">=": lambda: x >= val, "<=": lambda: x <= val, ">": lambda: x > val, "<": lambda: x < val,
            "==": lambda: x == val, "in": lambda: x in val}[op]()


def mem_mb(pid):
    try:
        r = subprocess.run(["tasklist", "/FI", f"PID eq {pid}", "/FO", "CSV", "/NH"], capture_output=True, text=True, timeout=20)
        cell = r.stdout.strip().split('","')[-1].strip('"')
        return int("".join(ch for ch in cell if ch.isdigit())) // 1024
    except Exception:
        return None


def gpu_mb():
    try:
        r = subprocess.run(["nvidia-smi", "--query-gpu=memory.used", "--format=csv,noheader,nounits"], capture_output=True, text=True, timeout=20)
        return int(r.stdout.strip().splitlines()[0])
    except Exception:
        return None


def post(port, text):
    body = {
        "model": "x",
        "messages": [{"role": "system", "content": PROMPT},
                     {"role": "user", "content": "<description>\n" + text + "\n</description>"}],
        "temperature": 0, "seed": 1, "max_tokens": 512, "cache_prompt": not NOCACHE,
        "chat_template_kwargs": {"enable_thinking": False},
        "response_format": {"type": "json_schema", "json_schema": {"name": "style", "strict": True, "schema": SCHEMA}},
    }
    req = urllib.request.Request(f"http://127.0.0.1:{port}/v1/chat/completions", data=json.dumps(body).encode("utf-8"),
                                 headers={"Content-Type": "application/json"})
    t0 = time.time()
    with urllib.request.urlopen(req, timeout=600) as r:
        j = json.loads(r.read().decode("utf-8"))
    return j, time.time() - t0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--server", required=True)
    ap.add_argument("--model", required=True)
    ap.add_argument("--label", required=True)
    ap.add_argument("--ngl", type=int, default=0)
    ap.add_argument("--port", type=int, default=18200)
    ap.add_argument("--ctx", type=int, default=4096)
    ap.add_argument("--threads", type=int, default=0)
    ap.add_argument("--limit", type=int, default=0)
    ap.add_argument("--repeat", type=int, default=1)
    ap.add_argument("--schema", default="schema.json")
    ap.add_argument("--prompt", default="prompt.txt")
    ap.add_argument("--cases", default="cases.json")
    ap.add_argument("--nocache", action="store_true")
    a = ap.parse_args()
    global SCHEMA, PROMPT, CASES, NOCACHE
    SCHEMA = json.loads(load(a.schema))
    PROMPT = load(a.prompt)
    CASES = json.loads(load(a.cases))["cases"]
    NOCACHE = a.nocache

    os.makedirs(os.path.join(HERE, "results"), exist_ok=True)
    log_path = os.path.join(HERE, "results", a.label + ".server.log")
    a.server = os.path.abspath(a.server)
    a.model = os.path.abspath(a.model)
    cmd = [a.server, "-m", a.model, "--host", "127.0.0.1", "--port", str(a.port), "-c", str(a.ctx), "-ngl", str(a.ngl)]
    if a.threads:
        cmd += ["-t", str(a.threads)]
    logf = open(log_path, "wb")
    t_start = time.time()
    proc = subprocess.Popen(cmd, cwd=os.path.dirname(os.path.abspath(a.server)), stdout=logf, stderr=subprocess.STDOUT)
    result = {"label": a.label, "cmd": cmd, "cases": []}
    try:
        ready = False
        for _ in range(600):
            if proc.poll() is not None:
                break
            try:
                with urllib.request.urlopen(f"http://127.0.0.1:{a.port}/health", timeout=3) as r:
                    if r.status == 200:
                        ready = True
                        break
            except Exception:
                pass
            time.sleep(1)
        result["load_seconds"] = round(time.time() - t_start, 1)
        if not ready:
            result["error"] = "server not ready (exit code %s)" % proc.poll()
            print("BLOCKED:", result["error"])
            return finish(a, result)
        result["gpu_mb_after_load"] = gpu_mb()
        result["rss_mb_after_load"] = mem_mb(proc.pid)
        cases = CASES[: a.limit] if a.limit else CASES
        peak_rss = 0
        for c in cases:
            runs = []
            for _ in range(a.repeat):
                try:
                    j, wall = post(a.port, c["text"])
                    content = j["choices"][0]["message"]["content"]
                    tm = j.get("timings", {})
                    runs.append({"wall_s": round(wall, 2), "content": content,
                                 "prompt_n": tm.get("prompt_n"), "prompt_ms": tm.get("prompt_ms"),
                                 "predicted_n": tm.get("predicted_n"), "predicted_ms": tm.get("predicted_ms"),
                                 "predicted_per_second": tm.get("predicted_per_second")})
                except (urllib.error.URLError, KeyError, TimeoutError) as e:
                    runs.append({"error": repr(e)})
            peak_rss = max(peak_rss, mem_mb(proc.pid) or 0)
            rec = {"id": c["id"], "group": c["group"], "text_len": len(c["text"]), "runs": runs}
            r0 = runs[0]
            if "content" in r0:
                try:
                    out = json.loads(r0["content"])
                    errs = validate(out)
                    rec["valid"] = not errs
                    rec["errors"] = errs
                    if not errs:
                        rec["checks"] = [bool(cond(out, m)) for m in c["must"]]
                        rec["pass"] = all(rec["checks"])
                        rec["out"] = out
                except json.JSONDecodeError as e:
                    rec["valid"] = False
                    rec["errors"] = ["json: " + str(e)]
            else:
                rec["valid"] = False
                rec["errors"] = [r0.get("error", "no content")]
            if a.repeat > 1:
                rec["identical"] = len({r.get("content") for r in runs}) == 1
            result["cases"].append(rec)
            print(c["id"], "valid" if rec.get("valid") else "INVALID", "pass" if rec.get("pass") else "fail", r0.get("wall_s"), flush=True)
        result["peak_rss_mb"] = peak_rss
        result["gpu_mb_after_run"] = gpu_mb()
    finally:
        proc.terminate()
        try:
            proc.wait(timeout=20)
        except subprocess.TimeoutExpired:
            subprocess.run(["taskkill", "/PID", str(proc.pid), "/T", "/F"], capture_output=True)
        logf.close()
    finish(a, result)


def finish(a, result):
    cs = result["cases"]
    summ = {"n": len(cs), "valid": sum(1 for c in cs if c.get("valid"))}
    for g in ["en", "vi_dau", "vi_khong_dau", "edge"]:
        gs = [c for c in cs if c["group"] == g]
        if gs:
            summ[g] = f"{sum(1 for c in gs if c.get('pass'))}/{len(gs)}"
    walls = [c["runs"][0]["wall_s"] for c in cs if "wall_s" in c["runs"][0]]
    if walls:
        summ["wall_median_s"] = round(statistics.median(walls), 2)
        summ["wall_max_s"] = max(walls)
    tps = [c["runs"][0]["predicted_per_second"] for c in cs if c["runs"][0].get("predicted_per_second")]
    if tps:
        summ["gen_tok_per_s_median"] = round(statistics.median(tps), 2)
    if a.repeat > 1:
        summ["identical"] = f"{sum(1 for c in cs if c.get('identical'))}/{len(cs)}"
    result["summary"] = summ
    with open(os.path.join(HERE, "results", a.label + ".json"), "w", encoding="utf-8") as f:
        json.dump(result, f, ensure_ascii=False, indent=1)
    print("SUMMARY", a.label, json.dumps(summ, ensure_ascii=False))


if __name__ == "__main__":
    main()
