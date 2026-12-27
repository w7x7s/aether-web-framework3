# Map/index helpers for project_governance_bootstrap.py
import os
import re
from pathlib import Path

EXCLUDED_DIRS = {".git",".hg",".svn",".idea",".venv","venv","env","node_modules","target","dist","build","out","__pycache__",".mypy_cache",".project-governance","bin","obj",".next",".turbo"}
EXCLUDED_NAMES = {".env",".env.local","credentials.json","secrets.json","id_rsa"}

EXECUTABLE_EXTS = {".rs",".py",".ts",".tsx",".js",".jsx",".go",".java",".kt",".cs",".cpp",".c",".h",".hpp",".swift",".php",".rb",".dart",".sh"}
EXECUTABLE_NAMES = {"cargo.toml","package.json","tauri.conf.json","pyproject.toml","go.mod","pom.xml","build.gradle","makefile"}

def walk_project(root, max_entries=500):
    files=[]
    for cur, dirs, fnames in os.walk(root, topdown=True):
        cp=Path(cur)
        dirs[:]=[d for d in dirs if d not in EXCLUDED_DIRS and not d.startswith(".") or d in {".vscode",".github",".clinerules"}]
        for fn in sorted(fnames):
            p=cp/fn
            if fn in EXCLUDED_NAMES: continue
            suf=p.suffix.lower()
            is_executable = suf in EXECUTABLE_EXTS or fn.lower() in EXECUTABLE_NAMES
            if not is_executable: continue
            if p.stat().st_size>800_000: continue
            try: rel=p.relative_to(root).as_posix()
            except: rel=p.as_posix()
            if rel.startswith(".project-governance/"): continue
            files.append(p)
            if len(files)>=max_entries: return files, True
    return files, False

def _extract_purpose(content, suffix):
    """Best-effort one-line purpose from docstring/comment/imports+defs (deterministic, no model)."""
    if not content:
        return ""
    # Python/module docstring or leading comment
    m = re.search(r'(?s)^[ \t]*(?:#![^\n]*\n)?(?:#[^\n]*\n)*[ \t]*(?:"""(.*?)"""|\'\'\'(.*?)\'\'\')', content)
    if m:
        doc = (m.group(1) or m.group(2) or "").strip()
        line = next((ln.strip() for ln in doc.splitlines() if ln.strip()), "")
        if line:
            return re.sub(r'\s+', ' ', line)[:160]
    # first meaningful comment line
    for ln in content.splitlines()[:30]:
        s = ln.strip()
        if not s or s.startswith("#!") or s.startswith("import ") or s.startswith("from "):
            continue
        if s.startswith("#"):
            c = s.lstrip("# ").strip()
            if c and not c.lower().startswith(("pylint", "type:", "coding", "noinspection")):
                return re.sub(r'\s+', ' ', c)[:160]
        if s.startswith("//") or s.startswith("/*") or s.startswith("*"):
            c = s.lstrip("/* ").strip()
            if c:
                return re.sub(r'\s+', ' ', c)[:160]
        break
    return ""

def smart_describe_file(path, root):
    name=path.name.lower()
    suf=path.suffix.lower()
    try: parent=path.parent.relative_to(root).as_posix()
    except: parent="root"

    content = ""
    try: content = path.read_text(encoding='utf-8', errors='ignore')[:4000]
    except: content = ""

    if name=="cargo.toml": return "Rust project config", "Defines package metadata, dependencies and build settings."
    if name=="package.json": return "Node project config", "Defines dependencies, scripts and package settings."
    if name=="main.rs": return "Rust entry point", "Bootstraps the application and starts runtime execution."
    if name=="pyproject.toml": return "Python project config", "Defines package/build/tooling configuration."

    py_defs = re.findall(r'^(?:def|class)\s+(\w+)', content, re.MULTILINE)
    rs_defs = re.findall(r'\bfn\s+(\w+)', content)
    js_func_defs = re.findall(r'(?:function|export\s+function)\s+(\w+)', content)
    js_other_defs = re.findall(r'(?:class|export\s+class|export\s+const|export\s+default)\s+(\w+)', content)
    js_const_defs = re.findall(r'(?:^|\n)\s*const\s+(\w+)\s*=', content)
    purpose = _extract_purpose(content, suf)

    if suf == ".py":
        defs = ", ".join(py_defs[:6]) if py_defs else ""
        role = purpose or "Python module/script (review its defs to confirm role)."
        detail = f"Defines: {defs}." if defs else "No top-level defs detected; read file for exact role."
        if purpose and defs:
            detail = f"{purpose} Defines: {defs}."
        return f"Python ({parent})", detail[:240]
    if suf in {".rs"}:
        defs = ", ".join(rs_defs[:6]) if rs_defs else ""
        role = purpose or "Rust source module."
        detail = f"{purpose} Defines: {defs}." if (purpose and defs) else (f"Defines: {defs}." if defs else (purpose or "Rust source file; read for exact role."))
        return f"Rust ({parent})", detail[:240]
    if suf in {".ts", ".tsx", ".js", ".jsx"}:
        # Prioritize functions/classes (behavior) over generic consts.
        primary = list(dict.fromkeys(js_func_defs + js_other_defs))
        secondary = [d for d in js_const_defs if d not in primary]
        defs = primary[:6] + secondary[:2]
        defs = list(dict.fromkeys(defs))[:7]
        defs_txt = ", ".join(defs) if defs else ""
        detail = f"{purpose} Defines: {defs_txt}." if (purpose and defs_txt) else (f"Defines: {defs_txt}." if defs_txt else (purpose or "JS/TS source file; review for exact role."))
        return f"JS/TS ({parent})", detail[:240]
    if suf in {".md"}:
        # first heading
        h = re.search(r'^#\s+(.+)$', content, re.MULTILINE)
        return f"Doc ({parent})", (h.group(1).strip()[:160] if h else (purpose or "Markdown document."))
    return f"File {suf or 'no-ext'} ({parent})", (purpose or "Source/config file; read for exact role.")[:220]

def detect_stack(root, files):
    names = {p.name.lower() for p in files}
    suffixes = {p.suffix.lower() for p in files}
    stack = []
    if "cargo.toml" in names or ".rs" in suffixes: stack.append("Rust")
    if "package.json" in names or suffixes & {".js", ".jsx", ".ts", ".tsx"}: stack.append("JavaScript/TypeScript")
    if "pyproject.toml" in names or "requirements.txt" in names or ".py" in suffixes: stack.append("Python")
    if "tauri.conf.json" in names: stack.append("Tauri")
    if "go.mod" in names or ".go" in suffixes: stack.append("Go")
    return list(dict.fromkeys(stack)) or ["Undefined Stack"]

