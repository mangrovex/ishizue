#!/usr/bin/env python3
"""Phase 2A evidence runner. No deploy, no automatic tool installs or approval."""
import argparse,datetime,hashlib,json,os,platform,shutil,signal,socket,subprocess,sys,tempfile,time
from pathlib import Path
try:
    from .supply_chain import ROOT,fingerprint,load_images,candidate_artifacts
    from .release_images import verified_images,write_private
except ImportError:
    from supply_chain import ROOT,fingerprint,load_images,candidate_artifacts
    from release_images import verified_images,write_private
ALL=["static","python-tests","npm-sbom","web-install","web-build","web-playwright","rust-check","rust-tests","rust-clippy","lab-preflight","lab-bootstrap","integration","fault-recovery","observability","backup-restore","rust-sbom","cargo-audit","npm-audit","source-security","image-security","release-build"]
def now():return datetime.datetime.now(datetime.timezone.utc).isoformat()
def technical_candidate(profile,stages,unchanged,locked,reviewed):
    return profile=="release" and unchanged and locked and reviewed and all(stages[k]["status"]=="PASS" for k in ALL)
class Runner:
    def __init__(self,profile):
        self.profile=profile
        root=ROOT/".readiness";root.mkdir(mode=0o700,exist_ok=True)
        if root.is_symlink() or root.stat().st_mode&0o077:raise ValueError("private .readiness required")
        self.path=Path(tempfile.mkdtemp(prefix="run-",dir=root));self.report_dir=self.path/"reports";self.report_dir.mkdir(mode=0o700)
        self.start=now();self.initial=fingerprint()
        self.stages={k:{"status":"NOT_RUN"} for k in ALL}
        # do not inherit application secrets, registry scanner ignores, remote docker env
        self.env={k:v for k,v in os.environ.items() if not k.startswith(("ARUM_","ISHIZUE_","COMPOSE_","DOCKER_HOST","DOCKER_CONTEXT","TRIVY_","GITLEAKS_","SYFT_","CARGO_AUDIT_","NPM_CONFIG_","npm_config_"))}
        if profile=="release":
            self.env["ISHIZUE_RELEASE_LAB"]="1"
            if platform.system()=="Darwin":self.env["DOCKER_CONTEXT"]="orbstack"
        self.env["PYTHONUNBUFFERED"]="1";self.env["CARGO_TERM_COLOR"]="never"
        self.locked=(ROOT/"Cargo.lock").is_file()
        self.reviewed=False
        self.versions={}
        for tool in ("rustc","cargo","node","npm","docker","cosign","syft","trivy","gitleaks","cargo-audit"):
            if shutil.which(tool,path=self.env.get("PATH")):
                try:
                    v=subprocess.run([tool,"--version"],env=self.env,capture_output=True,text=True,timeout=10,check=True)
                    self.versions[tool]=v.stdout.strip()[:500]
                except (OSError,subprocess.SubprocessError):self.versions[tool]="version unavailable"
        self.write()
    def write(self):
        unchanged=fingerprint()==self.initial
        result={"schema":1,"phase":"2A","version":"0.12.0","profile":self.profile,"started":self.start,"updated":now(),"source_sha256":self.initial,"source_unchanged":unchanged,"cargo_lock_present":self.locked,"image_digest_lock_valid":self.reviewed,"technical_candidate_verified":technical_candidate(self.profile,self.stages,unchanged,self.locked,self.reviewed),"release_approved":False,"platform":platform.platform(),"tool_versions":self.versions,"stages":self.stages}
        if result["technical_candidate_verified"]:
            try:result["artifact_sha256"]=candidate_artifacts(self.report_dir)
            except (OSError,ValueError,KeyError) as e:
                result["technical_candidate_verified"]=False;result["artifact_error"]=str(e)
        p=self.path/"summary.json";tmp=p.with_suffix(".tmp");tmp.write_text(json.dumps(result,indent=2)+"\n");tmp.chmod(0o600);tmp.replace(p)
        return result
    def block(self,k,reason):
        self.stages[k]={"status":"BLOCKED","reason":reason};print(f"{k}: BLOCKED ({reason})",flush=True);self.write()
    def step(self,k,cmd,cwd=ROOT,timeout=1800,needs=(),tools=()):
        if any(self.stages[n]["status"]!="PASS" for n in needs):self.block(k,"prerequisite not passed");return False
        if any(shutil.which(t,path=self.env.get("PATH")) is None for t in tools):self.block(k,"required tool missing");return False
        log=self.path/(k+".log");start=time.monotonic();self.stages[k]={"status":"RUNNING","started":now()};self.write()
        print(f"{k}: RUNNING",flush=True)
        rc=None;error=None
        with log.open("w") as f:
            log.chmod(0o600)
            try:
                p=subprocess.Popen(cmd,cwd=cwd,env=self.env,stdout=f,stderr=subprocess.STDOUT,start_new_session=True)
                try:rc=p.wait(timeout=timeout)
                except subprocess.TimeoutExpired:
                    os.killpg(p.pid,signal.SIGTERM)
                    try:p.wait(timeout=10)
                    except subprocess.TimeoutExpired:os.killpg(p.pid,signal.SIGKILL);p.wait()
                    error="timeout"
                except BaseException:
                    os.killpg(p.pid,signal.SIGTERM);p.wait(timeout=10);raise
            except OSError:error="process start failed"
        self.stages[k]={"status":"PASS" if rc==0 and error is None else "FAIL","exit_code":rc,"seconds":round(time.monotonic()-start,2),"log":log.name}
        if error:self.stages[k]["reason"]=error
        print(f"{k}: {self.stages[k]['status']}",flush=True);self.write();return self.stages[k]["status"]=="PASS"
def preflight(reports=None):
    if (ROOT/".env").exists() or (ROOT/".secrets").exists():raise SystemExit("Use a fresh copy, not existing lab credentials")
    host=subprocess.check_output(["docker","context","inspect","--format","{{.Endpoints.docker.Host}}"],text=True).strip()
    if not host.startswith("unix://"):raise SystemExit("Only local Unix Docker context accepted")
    project="ishizue-release-lab" if reports is not None else "arumbral-phase2a-lab"
    label=f"label=com.docker.compose.project={project}"
    for cmd in [["docker","ps","-aq","--filter",label],["docker","volume","ls","-q","--filter",label],["docker","network","ls","-q","--filter",label]]:
        if subprocess.check_output(cmd,text=True).strip():raise SystemExit("Existing lab resources; refuse reuse or removal")
    if reports is not None:
        for port in (55445,5685,24318,36686,29090,29093,23000):
            with socket.socket() as check:
                try:check.bind(("127.0.0.1",port))
                except OSError as exc:raise SystemExit(f"Release lab loopback port unavailable: {port}") from exc
        images=load_images()
        if any(os.environ.get("ARUM_IMAGE_"+k.upper())!=ref for k,ref in images.items()):
            raise SystemExit("Release image references differ from the reviewed lock")
        tags=json.loads((ROOT/"release-policy/image-tags.json").read_text())
        try:
            _,evidence=verified_images(tags,ROOT/"release-policy/image-signers.json",locked=images)
            write_private(reports/"image-signatures.json",evidence)
        except (OSError,KeyError,TypeError,ValueError) as exc:
            raise SystemExit(f"Release image verification blocked: {exc}") from exc
    print("Fresh disposable Compose scope verified")
def main():
    p=argparse.ArgumentParser();p.add_argument("--profile",choices=["source","web","lab","release"],default="source")
    p.add_argument("--confirm-disposable-lab",action="store_true");p.add_argument("--reuse-web-deps",action="store_true")
    p.add_argument("--internal-preflight",action="store_true",help=argparse.SUPPRESS)
    p.add_argument("--signature-reports",type=Path,help=argparse.SUPPRESS)
    a=p.parse_args()
    if a.internal_preflight:preflight(a.signature_reports);return 0
    if a.profile in ("lab","release") and not a.confirm_disposable_lab:p.error("explicit disposable lab confirmation required")
    if a.profile!="web" and a.reuse_web_deps:p.error("cached dependencies only for diagnostic web profile")
    r=Runner(a.profile);py=sys.executable;sc=[py,"ops/supply_chain.py"];out=str(r.report_dir)
    r.step("static",[py,"scripts/validate-2a.py"],timeout=120)
    r.step("python-tests",[py,"-m","unittest","discover","-s","ops/tests","-v"],timeout=120)
    r.step("npm-sbom",sc+["npm",out],tools=("npm",),timeout=120)
    if a.profile in ("web","lab","release"):
        if a.reuse_web_deps:r.block("web-install","diagnostic existing dependency tree; not a clean install")
        else:r.step("web-install",["npm","ci","--ignore-scripts"],cwd=ROOT/"apps/arum-web",tools=("npm",),timeout=600)
        webneeds=() if a.reuse_web_deps else ("web-install",)
        r.step("web-build",["npm","run","build"],cwd=ROOT/"apps/arum-web",needs=webneeds,tools=("npm",),timeout=600)
        r.step("web-playwright",["npm","test"],cwd=ROOT/"apps/arum-web",tools=("npm",),needs=("web-build",),timeout=600)
    if a.profile in ("lab","release"):
        if not r.locked:
            for k in ["rust-check","rust-tests","rust-clippy"]:r.block(k,"reviewed Cargo.lock required")
        else:
            r.step("rust-check",["cargo","check","--workspace","--locked"],tools=("cargo",))
            r.step("rust-tests",["cargo","test","--workspace","--locked"],needs=("rust-check",),tools=("cargo",))
            r.step("rust-clippy",["cargo","clippy","--workspace","--all-targets","--locked","--","-D","warnings"],needs=("rust-check",),tools=("cargo",))
        if a.profile=="release":
            try:
                images=load_images();r.reviewed=True;r.env.update({"ARUM_IMAGE_"+k.upper():v for k,v in images.items()})
            except (OSError,ValueError,KeyError):r.block("lab-preflight","reviewed digest lock missing or invalid")
        if a.profile=="lab":
            r.step("lab-preflight",[py,"ops/readiness.py","--internal-preflight"],tools=("docker",),timeout=60)
        elif r.reviewed:
            r.step("lab-preflight",[py,"ops/readiness.py","--internal-preflight","--signature-reports",out],tools=("docker","cosign"),timeout=1600)
        # run lab only after locked compilation and explicit isolated preflight. No destructive cleanup.
        r.step("lab-bootstrap",["bash","scripts/bootstrap-1k.sh"],needs=("lab-preflight","rust-check"),tools=("docker","cargo"),timeout=900)
        r.step("integration",["bash","scripts/integration-1k.sh","--confirm-disposable-lab"],needs=("lab-bootstrap",),tools=("docker","cargo"),timeout=2400)
        r.step("fault-recovery",["bash","scripts/fault-rabbit-1i.sh","--confirm-disposable-lab"],needs=("integration",),tools=("docker","cargo"),timeout=900)
        r.step("observability",["bash","scripts/observability-verify-1k.sh"],needs=("lab-bootstrap",),tools=("docker","cargo"),timeout=900)
        r.step("backup-restore",["bash","scripts/backup-restore-1k.sh","--confirm-disposable-lab"],needs=("fault-recovery",),tools=("docker",),timeout=900)
    if a.profile=="release":
        if r.locked:
            r.step("rust-sbom",sc+["rust",out],tools=("syft",),timeout=600)
            r.step("cargo-audit",sc+["cargo-audit",out],tools=("cargo","cargo-audit"),timeout=600)
        else:
            r.block("rust-sbom","Cargo.lock missing");r.block("cargo-audit","Cargo.lock missing")
        r.step("npm-audit",["npm","audit","--audit-level=high","--json"],cwd=ROOT/"apps/arum-web",tools=("npm",),timeout=600)
        r.step("source-security",sc+["source-scan",out],tools=("gitleaks","trivy"),timeout=1200)
        if r.reviewed:r.step("image-security",sc+["images",out],tools=("docker","syft","trivy"),needs=("lab-preflight",),timeout=3600)
        else:r.block("image-security","reviewed digest lock missing")
        r.step("release-build",["cargo","build","--release","--locked","-p","arum-api","-p","arum-integration","-p","arum-persistence","-p","arum-governance","-p","arum-meta-cli"],tools=("cargo",),needs=tuple(k for k in ALL if k!="release-build"),timeout=2400)
    result=r.write();print(f"Evidence: {r.path.relative_to(ROOT)}/summary.json");print("Technical candidate verified:",result["technical_candidate_verified"])
    selected={"source":ALL[:3],"web":ALL[:6],"lab":ALL[:15],"release":ALL}[a.profile]
    if a.reuse_web_deps:selected=[k for k in selected if k!="web-install"]
    return 0 if (a.profile!="release" or result["technical_candidate_verified"]) and result["source_unchanged"] and all(r.stages[k]["status"]=="PASS" for k in selected) else 1
if __name__=="__main__":sys.exit(main())
