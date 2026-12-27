import os, json, time
root = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
gov = os.path.join(root, ".project-governance")
def size(p):
    try: return os.path.getsize(p)
    except: return 0
big = []
baks = []
for base, dirs, files in os.walk(gov):
    dirs[:] = [d for d in dirs if d not in {"jobs","consults","__pycache__"}]
    for fn in files:
        p = os.path.join(base, fn); rel = os.path.relpath(p, root).replace("\\","/")
        s = size(p)
        if s > 50_000: big.append({"file": rel, "bytes": s})
        if ".bak-" in fn: baks.append({"file": rel, "bytes": s})
notes = []
nd = os.path.join(gov, "notes")
if os.path.isdir(nd):
    for fn in os.listdir(nd):
        p = os.path.join(nd, fn)
        if os.path.isfile(p) and fn.endswith('.md'):
            notes.append({"file":"notes/"+fn, "bytes":size(p), "age_days": round((time.time()-os.path.getmtime(p))/86400,1)})
wisdom = os.path.join(gov, "WISDOM.md")
wisdom_has_sources = False
if os.path.exists(wisdom):
    t = open(wisdom, encoding="utf-8", errors="replace").read().lower()
    wisdom_has_sources = ("## sources" in t) or ("evidence:" in t)
report = {"big_files_over_50kb": big, "backup_files": baks, "notes": notes,
          "wisdom_has_sources": wisdom_has_sources,
          "hint":"AI should compress: what decided/learned/must-not-recur; keep minimum high-value files. Remove old baks/logs after confirming."}
print(json.dumps(report, ensure_ascii=False, indent=2))
