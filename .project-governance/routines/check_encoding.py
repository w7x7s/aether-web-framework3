import os, sys, json
root = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
text_ext = {".md",".txt",".js",".ts",".tsx",".html",".css",".json",".py",".yml",".yaml",".toml"}
skip_dirs = {".git","node_modules",".venv","venv","__pycache__"}
findings = []
for base, dirs, files in os.walk(root):
    dirs[:] = [d for d in dirs if d not in skip_dirs]
    for fn in files:
        p = os.path.join(base, fn)
        rel = os.path.relpath(p, root).replace("\\","/")
        if rel.startswith(".project-governance/agent-team/jobs/") or rel.startswith(".project-governance/agent-team/consults/"):
            continue
        if os.path.splitext(fn)[1].lower() not in text_ext: continue
        try:
            b = open(p, 'rb').read()
        except Exception as e:
            findings.append({"file": rel, "issue": f"read_error:{e}"}); continue
        try:
            text = b.decode('utf-8')
        except UnicodeDecodeError as e:
            findings.append({"file": rel, "issue": f"not_utf8:{e}"}); continue
        if "\uFFFD" in text and not rel.endswith("notes/skills-recurring.md"):
            findings.append({"file": rel, "issue": "replacement_char_(encoding_damage)"})
print(json.dumps({"ok": len(findings)==0, "findings": findings}, ensure_ascii=False, indent=2))
sys.exit(0 if not findings else 1)
