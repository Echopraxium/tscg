#!/usr/bin/env python3
"""build_compendium.py - READ-ONLY build of the TSCG Compendium static site.

Reads classification from HEAD via annotate_compendium's convention RULES (the
single source: in-file @tscg blocks are NOT read by this build - see the design
note, "Implementation status") plus the m3:Audience facet on instances; derives
subjects + run-modes + titles; copies PLAYABLE sims into dist/ (junk excluded) and
repoints their "Play" link to the Pages-served path; injects the data into the
HTML template; writes dist/index.html.

It NEVER writes to source files - only to the output dir. This is the script the
GitHub Action runs. Companion (same folder): annotate_compendium.py, which owns
the classification rules (single source of truth).

Usage:  python build_compendium.py <repo_root> --template compendium_template.html --out dist
"""
import os, re, json, glob, shutil, argparse
import annotate_compendium as ann

CAT = {"poclets":"Poclet","tscg-tools":"TSCG Tool",
       "systemic-frameworks":"Systemic Framework","symbolic-system-grammars":"Symbolic System Grammar",
       "case-studies":"Case Study"}
DEF = {"poclets":["KitUser"],"tscg-tools":["KitCrafter","KitArchitect"],
       "systemic-frameworks":["KitCrafter","KitArchitect"],"symbolic-system-grammars":["KitCrafter","KitArchitect"],
       "case-studies":["KitUser"]}   # 2026-11-29: m3:CaseStudy (WellsFargo); audience as for poclets

# dirs never copied into dist, and never a source of the canonical sim
COPY_IGNORE = shutil.ignore_patterns("node_modules","_archives","_proto*","previous",".git","*.zip")
SIM_EXCLUDE = ("/_archives/","/_proto","/node_modules/","/previous/","/ok/","/src/","/test/","_previous","_bak")

def read(p):
    try: return open(p,encoding="utf-8",errors="ignore").read()
    except Exception: return ""

def label_val(v):
    if isinstance(v,str): return v
    if isinstance(v,dict): return v.get("@value")
    if isinstance(v,list) and v: return label_val(v[0])
    return None

def inst_title(p):
    txt=read(p)
    m=re.search(r'"(?:m1|m1core):simulationTitle"\s*:\s*"([^"]+)"',txt)
    if m: return m.group(1)
    name=re.sub(r'^M0_|\.jsonld$','',os.path.basename(p)).lower()
    try: j=json.loads(txt)
    except Exception: j=None
    if j is not None:
        nodes=j.get("@graph",[j]) if isinstance(j,dict) else (j if isinstance(j,list) else [])
        for n in nodes:
            if isinstance(n,dict):
                nid=str(n.get("@id","")).split("#")[-1].split("/")[-1].lower()
                if (nid==name or nid.endswith(name)) and "rdfs:label" in n:
                    lv=label_val(n["rdfs:label"])
                    if lv: return lv
    m=re.search(r'"m0:name"\s*:\s*"([^"]+)"',txt)
    return m.group(1) if m else None

def md_h1(p):
    for i,l in enumerate(open(p,encoding="utf-8",errors="ignore")):
        if i>50: break
        m=re.match(r'#\s+(.+?)\s*#*\s*$',l.strip())
        if m: return m.group(1).strip()
    return None

def fname(p):
    b=re.sub(r'\.(md|py|js|html|yaml|yml|jsonld)$','',os.path.basename(p))
    return re.sub(r'^M0_','',b).replace('_',' ')

def section(kind, path):
    if kind in ("worksite","handover"): return "Project management"
    if kind=="epistemology": return "Epistemology"
    if kind in ("gate","tool","skill"): return "Gate tools & tooling"
    if kind=="layer" or (kind=="doc" and path.startswith("ontology/")): return "The M3–M0 layers"
    if kind in ("instance","poclet-asset","tool-asset","framework-asset","ssg-asset","simulation","simulation-src"): return None
    return "Guides & templates"

def find_sim(folder, name):
    """Pick the canonical standalone .html of an instance folder."""
    cands=[p.replace(os.sep,"/") for p in glob.glob(folder+"/**/*.html",recursive=True)]
    cands=[p for p in cands if not any(x in p.lower() for x in SIM_EXCLUDE)]
    if not cands: return None
    nl=name.lower()
    def score(p):
        pl=p.lower(); b=os.path.basename(pl)
        s=0
        if "/static/"+b==pl[pl.rfind("/static/"):] or "/_static/"+b==pl[pl.rfind("/_static/"):]: s+=4
        if "/static/" in pl or "/_static/" in pl: s+=2
        if b.startswith("m0_") and nl in b: s+=3
        elif nl in b: s+=1
        s-=pl.count("/")  # prefer shallower
        return s
    return sorted(cands,key=score,reverse=True)[0]

def rebundle_kit_page(root, src_dir, dst_dir, name):
    """A poclet whose simulation is a TSCG Kit workshop keeps its sources in static/src/
    (index.src.html + workshop.js, shared libraries in kit/lib/ and lib/simulation/). Re-bundle the published
    single file static/M0_<Name>.html from them, so it is never stale (added 2026-11-07)."""
    import subprocess
    page=os.path.join(src_dir,"static","src","index.src.html")
    node=shutil.which("node"); bundler=os.path.join(root,KIT_DIR,"tools","bundle.js")
    if not (node and os.path.isfile(page) and os.path.isfile(bundler)): return
    r=subprocess.run([node,bundler,page,os.path.join(dst_dir,"static",f"M0_{name}.html")],capture_output=True,text=True)
    if r.returncode: print(f"  warning: kit bundle failed for poclet {name}: {r.stderr.strip()}")

def build_subjects(root, outdir):
    subs=[]
    for cat in DEF:
        for d in sorted(glob.glob(os.path.join(root,"instances",cat,"*"))):
            if not os.path.isdir(d): continue
            models=sorted(set(glob.glob(d+"/**/M0_*.jsonld",recursive=True)+glob.glob(d+"/M0_*.jsonld")))
            if not models: continue
            name=os.path.basename(d)
            allf=[os.path.join(r,f) for r,_,fs in os.walk(d) for f in fs]
            htmls=[f for f in allf if f.lower().endswith(".html")]
            aud=sorted(set(re.findall(r"audience\.(Kit\w+)",read(models[0])))) or DEF[cat]
            has_local=(any(f.lower().endswith((".py",".bat")) for f in allf)
                       or (any(f.endswith("package.json") for f in allf) and any(f.endswith("main.js") for f in allf))
                       or any(f.endswith("requirements.txt") for f in allf))
            if htmls: mode="playable"            # browser-runnable; audience gates visibility, not deployment
            elif has_local: mode="local"         # needs install (script / Electron / build)
            else: mode="under-construction"
            rel=lambda x:os.path.relpath(x,root).replace(os.sep,"/")
            readme=next((f for f in allf if f.lower().endswith("_readme.md")),None)
            s={"name":name,"category":CAT[cat],"audience":aud,"mode":mode,
               "title":inst_title(models[0]) or fname(models[0]),
               "model":rel(models[0]),"sim":rel(htmls[0]) if htmls else None,
               "readme":rel(readme) if readme else None,"folder":rel(d),"files":len(allf)}
            if mode=="playable":
                canon=find_sim(d,name)
                if canon:
                    reldir=os.path.relpath(d,root).replace(os.sep,"/")   # instances/<cat>/<Name>
                    dst=os.path.join(outdir,reldir)
                    if os.path.exists(dst): shutil.rmtree(dst)
                    shutil.copytree(d,dst,ignore=COPY_IGNORE)
                    rebundle_kit_page(root,d,dst,name)
                    play=reldir+"/"+os.path.relpath(canon,d).replace(os.sep,"/")
                    if os.path.exists(os.path.join(outdir,play)):
                        s["play"]=play
            subs.append(s)
    return subs

FOLDERS_FILE = "compendium_folders.yaml"   # next to the template; logical folders per tab

def load_folder_rules(path):
    """Logical folders of the document tabs (compendium_folders.yaml, added 2026-10-22).
    A missing file leaves every tab flat; a bad regex stops the build with the rule named."""
    if not os.path.isfile(path):
        print(f"  warning: {path} not found - document tabs stay flat"); return {}
    try:
        import yaml
    except ImportError:
        raise SystemExit("PyYAML missing: python -m pip install -r ontology/toolchain/requirements.txt")
    rules=yaml.safe_load(open(path,encoding="utf-8")) or {}
    for tab,spec in rules.items():
        for r in (spec or {}).get("rules",[]):
            try: r["_re"]=re.compile(r["match"])
            except (re.error,KeyError) as e:
                raise SystemExit(f"{path}: tab '{tab}', folder '{r.get('folder')}': bad match ({e})")
    return rules

def assign_folders(docs, rules):
    """Give each doc a logical folder: first matching rule of its tab wins.
    'frank' is the rule index, used to order folders as the YAML lists them."""
    for d in docs:
        spec=rules.get(d["section"]) or {}
        rs=spec.get("rules",[])
        d["folder"]=spec.get("default"); d["frank"]=len(rs)
        for i,r in enumerate(rs):
            m=r["_re"].search(d["path"])
            if m:
                d["folder"]=r["folder"].format(**{k:(v or "") for k,v in m.groupdict().items()})
                d["frank"]=i
                opts=[k for k in ("open","newest","versions") if r.get(k)]
                if opts: d["fopts"]=opts
                break
        if not d["folder"]: d.pop("folder")
    return docs

def build_docs(root, out=None):
    docs=[]
    # Skip our own output dir: build_subjects() has already copied the playable
    # simulation folders into it, and scanning it listed every copied .md a second
    # time as "dist/..." with dead GitHub links (73 phantom entries — fixed 2026-10-03).
    skip=None
    if out:
        o=os.path.relpath(os.path.abspath(out),os.path.abspath(root)).replace(os.sep,"/")
        if not o.startswith(".."): skip=o.rstrip("/")+"/"
    for full,rp in ann.rel_paths(root):
        if skip and rp.startswith(skip): continue
        kind,aud,status=ann.classify(rp)
        if kind in ("__OUT__","__UNCLASSIFIED__","instance"): continue
        sec=section(kind,rp)
        if not sec: continue
        title=(md_h1(full) if rp.endswith(".md") else None) or fname(rp)
        docs.append({"path":rp,"title":title,"kind":kind,
                     "audience":aud,"status":status,"section":sec})
    for p in glob.glob(os.path.join(root,"_02_housekeeping","**","*.md"),recursive=True):
        rp=os.path.relpath(p,root).replace(os.sep,"/")
        docs.append({"path":rp,"title":(md_h1(p) or fname(rp)),"kind":"housekeeping",
                     "audience":["KitArchitect"],"status":"draft","section":"Project management"})
    # Idea crates (_03_SerendipCrates/): one row per crate, pointing to its CRATE.md
    # label; the crate status (sealed/open/graduated/abandoned) is read from the
    # label's "| **Status** | `...` |" row. Folder README excluded (it is the rules).
    for p in sorted(glob.glob(os.path.join(root,"_03_SerendipCrates","*","CRATE.md"))):
        rp=os.path.relpath(p,root).replace(os.sep,"/")
        m=re.search(r"\*\*Status\*\*\s*\|\s*`([a-z]+)`",open(p,encoding="utf-8").read())
        docs.append({"path":rp,"title":(md_h1(p) or fname(rp)),"kind":"crate",
                     "audience":["KitArchitect"],"status":(m.group(1) if m else "unlabelled"),
                     "section":"Project management"})
    return docs

def run_gallery(root, outdir, script, site_url):
    import subprocess, shutil as sh
    if not os.path.exists(script):
        print(f"  [gallery] generator not found ({script}) - skipped"); return
    if sh.which("node") is None:
        print("  [gallery] node not available - skipped"); return
    out=os.path.join(outdir,"instances","simulation_gallery.html")
    os.makedirs(os.path.dirname(out),exist_ok=True)
    cmd=["node",script,"--root",root,"--output",out]+(["--site-url",site_url] if site_url else [])
    try:
        subprocess.run(cmd,check=True); print(f"  gallery: {out}")
    except Exception as e:
        print(f"  [gallery] failed: {e}")

HEALTH_SCRIPT = "ontology/toolchain/tscg_layercake_health_map.py"
HEALTH_FILE = "layercake_health_map.svg"

def run_health_map(root, outdir):
    """LayerCake Health Map (added 2026-10-06), regenerated at EVERY build from the
    checked-out HEAD and published as dist/layercake_health_map.svg — the Compendium
    stores no fact of its own. Written to a temp dir, never into the source tree.
    A failure never breaks the site and never yields an empty tab: the tab shows
    'map unavailable' with the reason (same rule as the gate: what did not run is
    never shown as fine)."""
    import subprocess, sys, tempfile
    script = os.path.abspath(os.path.join(root, HEALTH_SCRIPT))
    if not os.path.exists(script):
        return {"status": "unavailable", "reason": f"generator not found: {HEALTH_SCRIPT}"}
    with tempfile.TemporaryDirectory() as tmp:
        try:
            proc = subprocess.run([sys.executable, script, "--out", tmp, "--no-png"],
                                  cwd=os.path.dirname(script), capture_output=True,
                                  text=True, encoding="utf-8", errors="replace", timeout=900)
        except Exception as e:
            return {"status": "unavailable", "reason": f"generator did not run: {e}"}
        svgs = sorted(glob.glob(os.path.join(tmp, "*.svg")))
        if proc.returncode != 0 or not svgs:
            tail = (proc.stdout + proc.stderr).strip().splitlines()[-6:]
            return {"status": "unavailable",
                    "reason": f"generator exit {proc.returncode}: " + " | ".join(tail)}
        svg = svgs[-1]
        head = read(svg)[:400]
        m = re.search(r'width="(\d+)" height="(\d+)"', head)
        shutil.copyfile(svg, os.path.join(outdir, HEALTH_FILE))
        print(f"  health map: {os.path.join(outdir, HEALTH_FILE)}")
        return {"status": "ok", "svg": HEALTH_FILE, "snapshot": os.path.basename(svg),
                "width": int(m.group(1)) if m else 1600, "height": int(m.group(2)) if m else 1700}

SEMWEB_SRC = "docs/semweb/SemwebVocabularies_Atlas.html"
SEMWEB_FILE = "semweb_vocabularies.html"

def copy_semweb_atlas(root, outdir):
    """Semweb vocabularies overview (WS-15 SF-7, 2026-11-16): a self-contained page kept
    on HEAD at SEMWEB_SRC, copied as-is to dist/ and embedded in the KitArchitect tab
    "Semweb vocabularies: overview". A missing file never breaks the build: the tab says
    so and names the expected path."""
    src = os.path.join(root, SEMWEB_SRC)
    if not os.path.isfile(src):
        return {"status": "unavailable", "reason": f"page not found: {SEMWEB_SRC}", "src": SEMWEB_SRC}
    shutil.copyfile(src, os.path.join(outdir, SEMWEB_FILE))
    return {"status": "ok", "file": SEMWEB_FILE, "src": SEMWEB_SRC}

WORKSITE_GRAPH_SCRIPT = "ontology/toolchain/worksite_graph.py"
WORKSITE_GRAPH_FILE = "worksites_dependency_graph.svg"

def run_worksite_graph(root, outdir):
    """Worksites dependency graph (added 2026-11-14, WS-14 session): regenerated at EVERY
    build from worksite.yaml (field depends_on) and published as
    dist/worksites_dependency_graph.svg. Same rule as the health map: a failure never
    breaks the site, the tab says 'unavailable' with the reason."""
    import subprocess, sys, tempfile
    script = os.path.abspath(os.path.join(root, WORKSITE_GRAPH_SCRIPT))
    if not os.path.exists(script):
        return {"status": "unavailable", "reason": f"generator not found: {WORKSITE_GRAPH_SCRIPT}"}
    with tempfile.TemporaryDirectory() as tmp:
        try:
            proc = subprocess.run([sys.executable, script, "--out", tmp], cwd=os.path.dirname(script),
                                  capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=120)
        except Exception as e:
            return {"status": "unavailable", "reason": f"generator did not run: {e}"}
        svg = os.path.join(tmp, WORKSITE_GRAPH_FILE)
        if proc.returncode != 0 or not os.path.isfile(svg):
            tail = (proc.stdout + proc.stderr).strip().splitlines()[-6:]
            return {"status": "unavailable", "reason": f"generator exit {proc.returncode}: " + " | ".join(tail)}
        m = re.search(r'width="(\d+)" height="(\d+)"', read(svg)[:400])
        shutil.copyfile(svg, os.path.join(outdir, WORKSITE_GRAPH_FILE))
        print(f"  worksites graph: {os.path.join(outdir, WORKSITE_GRAPH_FILE)}")
        return {"status": "ok", "svg": WORKSITE_GRAPH_FILE,
                "width": int(m.group(1)) if m else 940, "height": int(m.group(2)) if m else 900}

def worksite_registries(root):
    """Items of a worksite that carry a `path` (a registry, e.g. WS-16 Sub-projects in
    progress, added 2026-11-15): shown under that worksite's folder in Project management,
    with a link to the folder and to each `start` file that exists. Read from worksite.yaml
    through worksite_report.load(); a failure only hides the registry."""
    import sys
    try:
        sys.path.insert(0, os.path.join(root, "ontology", "toolchain"))
        import worksite_report
        doc = worksite_report.load()
    except Exception as e:
        print(f"  worksite registries: unavailable ({e})")
        return {}
    out = {}
    for ws in doc.get("worksites", []):
        rows = []
        for it in ws.get("items") or []:
            path = (it.get("path") or "").strip().strip("/")
            if not path:
                continue
            start = []
            for tok in [t.strip() for t in str(it.get("start") or "").split(",") if t.strip()]:
                cand = [tok] if "/" in tok else []
                cand.append(path + "/" + tok)
                hit = next((c.rstrip("/") for c in cand if " " not in tok and os.path.exists(os.path.join(root, c))), None)
                start.append({"label": tok, "path": hit, "dir": bool(hit and os.path.isdir(os.path.join(root, hit)))})
            rows.append({"id": it.get("id"), "title": it.get("title", ""), "status": it.get("status", ""),
                         "path": path, "exists": os.path.isdir(os.path.join(root, path)), "start": start})
        if rows:
            out[ws["id"]] = rows
    print(f"  worksite registries: {', '.join(f'{k} ({len(v)})' for k, v in out.items()) or 'none'}")
    return out

def build_stamp(root):
    """Commit + UTC date of this build, shown in the footer so a stale page is visible
    at a glance (added 2026-10-03). CI: GITHUB_SHA; local: git rev-parse HEAD."""
    import subprocess, datetime
    sha=os.environ.get("GITHUB_SHA","")
    if not sha:
        try: sha=subprocess.check_output(["git","-C",root,"rev-parse","HEAD"],text=True).strip()
        except Exception: sha=""
    return {"commit":sha,
            "date":datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d %H:%M UTC")}

# Static assets the template references by a relative path; they live next to the
# template (cli_tools/compendium/) and must ship in dist/ beside index.html.
STATIC_ASSETS = ("TSCG_Logo.png",)

def copy_static_assets(template, outdir):
    src_dir=os.path.dirname(os.path.abspath(template))
    for name in STATIC_ASSETS:
        src=os.path.join(src_dir,name)
        if os.path.isfile(src):
            shutil.copyfile(src,os.path.join(outdir,name))
        else:
            print(f"  warning: static asset {name} not found next to the template ({src_dir})")

# The TSCG Kit (entry-level, guided workshops) lives in <root>/kit/. It holds no M0
# instance, so build_subjects() never sees it: it is copied as-is into dist/kit/,
# and served at <SITE_URL>/kit/<workshop>/ (e.g. kit/thermostat/).
KIT_DIR = "kit"

def copy_kit(root, outdir):
    src=os.path.join(root,KIT_DIR)
    if not os.path.isdir(src): return 0
    dst=os.path.join(outdir,KIT_DIR)
    if os.path.exists(dst): shutil.rmtree(dst)
    shutil.copytree(src,dst,ignore=COPY_IGNORE)
    # Re-bundle each workshop from its sources, so the published single file is never stale.
    import subprocess
    node=shutil.which("node"); bundler=os.path.join(root,KIT_DIR,"tools","bundle.js")
    for ws in sorted(os.listdir(dst)):
        # bundle from the repo sources: shared libraries also live outside kit/ (lib/simulation/)
        page=os.path.join(src,ws,"index.src.html")
        if node and os.path.isfile(bundler) and os.path.isfile(page):
            r=subprocess.run([node,bundler,page,os.path.join(dst,ws,"index.html")],capture_output=True,text=True)
            if r.returncode: print(f"  warning: kit bundle failed for {ws}: {r.stderr.strip()}")
    return sum(1 for d in os.listdir(dst) if os.path.isfile(os.path.join(dst,d,"index.html")))

M2_DIAGRAM_SCRIPT = "ontology/toolchain/m2_concepts_diagram.py"
M2_DIAGRAM_FILE = "TSCG_M2_GenericConcepts.svg"

def run_m2_diagram(root, outdir):
    """Diagram of the M2 GenericConcepts (added 2026-12-31): regenerated at EVERY build from
    the checked-out HEAD and published as dist/TSCG_M2_GenericConcepts.svg, for the
    KitArchitect tab "M2 Concepts". Same rule as the health map: a failure never breaks the
    site, the tab says 'unavailable' with the reason (e.g. a new concept without a slot)."""
    import subprocess, sys, tempfile
    script = os.path.abspath(os.path.join(root, M2_DIAGRAM_SCRIPT))
    if not os.path.exists(script):
        return {"status": "unavailable", "reason": f"generator not found: {M2_DIAGRAM_SCRIPT}"}
    with tempfile.TemporaryDirectory() as tmp:
        try:
            proc = subprocess.run([sys.executable, script, "--out", tmp], cwd=os.path.dirname(script),
                                  capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=120)
        except Exception as e:
            return {"status": "unavailable", "reason": f"generator did not run: {e}"}
        svg = os.path.join(tmp, M2_DIAGRAM_FILE)
        if proc.returncode != 0 or not os.path.isfile(svg):
            tail = (proc.stdout + proc.stderr).strip().splitlines()[-6:]
            return {"status": "unavailable", "reason": f"generator exit {proc.returncode}: " + " | ".join(tail)}
        m = re.search(r'viewBox="0 0 (\d+) (\d+)"', read(svg)[:400])
        shutil.copyfile(svg, os.path.join(outdir, M2_DIAGRAM_FILE))
        print(f"  M2 diagram: {os.path.join(outdir, M2_DIAGRAM_FILE)}")
        return {"status": "ok", "svg": M2_DIAGRAM_FILE,
                "width": int(m.group(1)) if m else 1830, "height": int(m.group(2)) if m else 1555}

def main():
    ap=argparse.ArgumentParser()
    ap.add_argument("root")
    ap.add_argument("--template",default="compendium_template.html")
    ap.add_argument("--out",default="dist")
    ap.add_argument("--gallery-script",default="cli_tools/regenerate_simulation_gallery/generate_index.js")
    ap.add_argument("--site-url",default="")
    a=ap.parse_args()
    os.makedirs(a.out,exist_ok=True)
    subjects=build_subjects(a.root,a.out)
    docs=build_docs(a.root,a.out)
    assign_folders(docs,load_folder_rules(os.path.join(os.path.dirname(os.path.abspath(a.template)),FOLDERS_FILE)))
    health=run_health_map(a.root,a.out)
    wsgraph=run_worksite_graph(a.root,a.out)
    m2diagram=run_m2_diagram(a.root,a.out)
    wsreg=worksite_registries(a.root)
    semweb=copy_semweb_atlas(a.root,a.out)
    data=json.dumps({"subjects":subjects,"docs":docs,"build":build_stamp(a.root),"health":health,"wsgraph":wsgraph,"wsreg":wsreg,
                     "semweb":semweb,"m2diagram":m2diagram},ensure_ascii=False)
    html=read(a.template)
    if '"@@DATA@@"' not in html:
        raise SystemExit("template missing the \"@@DATA@@\" placeholder")
    open(os.path.join(a.out,"index.html"),"w",encoding="utf-8").write(html.replace('"@@DATA@@"',data))
    open(os.path.join(a.out,".nojekyll"),"w").close()
    copy_static_assets(a.template,a.out)
    gscript=a.gallery_script if os.path.isabs(a.gallery_script) else os.path.join(a.root,a.gallery_script)
    run_gallery(a.root,a.out,gscript,a.site_url)
    kits=copy_kit(a.root,a.out)
    played=sum(1 for s in subjects if s.get("play"))
    print(f"built {a.out}/index.html")
    print(f"  subjects: {len(subjects)}  (playable copied & linked: {played})")
    print(f"  docs: {len(docs)}")
    print(f"  kit workshops copied: {kits}")
    print(f"  worksites graph: {wsgraph.get('status')}" + (f" ({wsgraph.get('reason')})" if wsgraph.get("reason") else ""))
    print(f"  M2 diagram: {m2diagram.get('status')}" + (f" ({m2diagram.get('reason')})" if m2diagram.get("reason") else ""))
    print(f"  semweb atlas: {semweb.get('status')}" + (f" ({semweb.get('reason')})" if semweb.get("reason") else ""))
    print(f"  health map: {health.get('status')}" + (f" ({health.get('reason')})" if health.get("reason") else ""))

if __name__=="__main__": main()
