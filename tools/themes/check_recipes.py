"""Kiểm độc lập các Recipe do `theme_review` sinh ra (spec GĐ2b mục 3.9 điểm 4).
Dùng: py -3 -X utf8 tools/themes/check_recipes.py <thư mục đầu ra của theme_review> <docs/specs/recipe.schema.json> <thư mục themes>
Với mỗi `<ảnh>/<chủ đề>.recipe.json`:
  - hợp lệ theo JSON Schema (`jsonschema`, Draft 2020-12; `recipe.schema.json` có additionalProperties false nên trường lạ bị từ chối);
  - có `theme` {id, version} khớp `themes/<id>/theme.json`;
  - `base.exposure` = `exposure_ev` của báo cáo + `normalize.exposure_offset` của chủ đề (kẹp [-5, 5]);
  - `base.wb` (GĐ2c): nếu chủ đề đặt `normalize.wb` là `auto` và `analysis.wb.applied` của báo cáo là đúng thì `mode` là `auto` với `kelvin` và `tint` bằng `analysis.wb`; ngược lại `mode` là `as_shot`;
  - luật dùng `skin_fraction` (GĐ2d): nếu `analysis.skin_fraction` vắng thì trạng thái là `skipped`; nếu có thì `applied` khi điều kiện đúng, `not_matched` khi sai (tính lại độc lập từ `theme.json`); khi luật `clamp` đã áp và không luật sau nào đổi cùng đường dẫn, giá trị cuối của Recipe nằm trong biên của luật;
  - mọi giá trị số nằm trong khoảng schema (đã được schema kiểm).
Rồi thống kê từ `report.json`: trường bị kẹp theo chủ đề (cảnh báo nếu quá 20% số ảnh), quy tắc đã áp, không khớp, bị bỏ qua theo chủ đề.
Chỉ in số, không đọc ảnh. Thoát 0 nếu không có kiểm tra hỏng."""
import json
import sys
from collections import defaultdict
from pathlib import Path

from jsonschema import Draft202012Validator

FAILS = []
OPS = {">": lambda a, b: a > b, ">=": lambda a, b: a >= b, "<": lambda a, b: a < b, "<=": lambda a, b: a <= b, "==": lambda a, b: a == b}


def get_path(obj, path):
    for k in path.split("."):
        obj = obj.get(k, {}) if isinstance(obj, dict) else {}
    return obj if isinstance(obj, (int, float)) else 0.0


def check(name, ok, detail=""):
    print(("PASS " if ok else "FAIL ") + name + (f"  [{detail}]" if detail else ""))
    if not ok:
        FAILS.append(name)


def main(d, schema_path, themes_dir):
    d, themes_dir = Path(d), Path(themes_dir)
    schema = json.loads(Path(schema_path).read_text(encoding="utf-8"))
    Draft202012Validator.check_schema(schema)
    validator = Draft202012Validator(schema)
    report = json.loads((d / "report.json").read_text(encoding="utf-8"))
    themes = {p.parent.name: json.loads(p.read_text(encoding="utf-8")) for p in sorted(themes_dir.glob("*/theme.json"))}
    check(f"đọc được {len(themes)} chủ đề ở {themes_dir}", len(themes) == 5, ", ".join(themes))
    n_recipes = 0
    clamp_images = defaultdict(int)
    rules = defaultdict(lambda: defaultdict(int))
    for image, entry in report.items():
        for tid, th in entry["themes"].items():
            path = d / image / f"{tid}.recipe.json"
            recipe = json.loads(path.read_text(encoding="utf-8"))
            n_recipes += 1
            errs = sorted(validator.iter_errors(recipe), key=lambda e: list(e.path))
            check(f"{image}/{tid}: hợp lệ theo recipe.schema.json", not errs, "; ".join(f"{list(e.path)}: {e.message}" for e in errs[:3]))
            check(f"{image}/{tid}: theme.id và theme.version khớp theme.json", recipe.get("theme") == {"id": tid, "version": themes[tid]["version"]}, str(recipe.get("theme")))
            offset = themes[tid].get("normalize", {}).get("exposure_offset", 0.0)
            want = max(-5.0, min(5.0, th["analysis"]["exposure_ev"] + offset))
            got = recipe.get("base", {}).get("exposure", 0.0)
            check(f"{image}/{tid}: base.exposure = EV chuẩn hóa + exposure_offset", abs(got - want) < 1e-9, f"{got} so với {want}")
            wb_est = th["analysis"]["wb"]
            wb_got = recipe.get("base", {}).get("wb", {"mode": "as_shot"})
            if themes[tid].get("normalize", {}).get("wb", "auto") == "auto" and wb_est["applied"]:
                ok = wb_got.get("mode") == "auto" and abs(wb_got.get("kelvin", 0.0) - wb_est["kelvin"]) < 1e-9 and abs(wb_got.get("tint", 0.0) - wb_est["tint"]) < 1e-9
                check(f"{image}/{tid}: base.wb là auto và khớp analysis.wb", ok, f"{wb_got} so với kelvin {wb_est['kelvin']} tint {wb_est['tint']}")
            else:
                check(f"{image}/{tid}: base.wb.mode là as_shot (không áp cân bằng trắng tự động)", wb_got.get("mode", "as_shot") == "as_shot", f"{wb_got}")
            skin = th["analysis"].get("skin_fraction")
            rules_def = themes[tid].get("rules", [])
            by_id = {r["id"]: r["status"] for r in th["rules"]}
            for k, rd in enumerate(rules_def):
                w = rd["when"]
                if w.get("metric") != "skin_fraction":
                    continue
                st = by_id[rd["id"]]
                if skin is None:
                    check(f"{image}/{tid}/{rd['id']}: skin_fraction vắng thì quy tắc bị bỏ qua", isinstance(st, dict), str(st))
                    continue
                want = "applied" if OPS[w["op"]](skin, w["value"]) else "not_matched"
                check(f"{image}/{tid}/{rd['id']}: trạng thái khớp skin_fraction {skin:.4f} {w['op']} {w['value']}", st == want, f"{st} so với {want}")
                cl = rd["then"].get("clamp")
                if want == "applied" and cl:
                    later = any(any(isinstance(v, dict) and v.get("path") == cl["path"] for v in r2["then"].values()) for r2 in rules_def[k + 1:])
                    if not later:
                        v = get_path(recipe, cl["path"])
                        check(f"{image}/{tid}/{rd['id']}: {cl['path']} trong biên của luật", cl["min"] - 1e-9 <= v <= cl["max"] + 1e-9, f"{v} so với biên [{cl['min']}, {cl['max']}]")
            if th["clamped"]:
                clamp_images[tid] += 1
            for r in th["rules"]:
                st = r["status"]
                rules[tid][(r["id"], "skipped" if isinstance(st, dict) else st)] += 1
    check(f"{n_recipes} Recipe được kiểm (5 chủ đề × {len(report)} ảnh)", n_recipes == 5 * len(report))
    print("-" * 60)
    print("trường bị kẹp theo chủ đề (số ảnh có ít nhất một trường bị kẹp / số ảnh):")
    for tid in themes:
        frac = clamp_images[tid] / len(report)
        print(f"  {tid}: {clamp_images[tid]} / {len(report)}" + ("  CẢNH BÁO: quá 20%" if frac > 0.2 else ""))
        check(f"{tid}: tỷ lệ ảnh có trường bị kẹp không quá 20%", frac <= 0.2, f"{clamp_images[tid]} / {len(report)}")
    print("quy tắc theo chủ đề (số ảnh: áp / không khớp / bị bỏ qua):")
    for tid in themes:
        ids = sorted({k[0] for k in rules[tid]})
        for rid in ids:
            a, n, s = (rules[tid].get((rid, st), 0) for st in ("applied", "not_matched", "skipped"))
            print(f"  {tid}/{rid}: {a} / {n} / {s}")
    print("-" * 60)
    print(f"kết quả: {len(FAILS)} kiểm tra hỏng")
    return 1 if FAILS else 0


if __name__ == "__main__":
    if len(sys.argv) != 4:
        print(__doc__)
        sys.exit(64)
    sys.exit(main(*sys.argv[1:]))
