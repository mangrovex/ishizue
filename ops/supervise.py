#!/usr/bin/env python3
"""Bounded restart supervisor for local arum-integration only; no shell evaluation."""
import argparse, random, signal, subprocess, time, sys
from pathlib import Path
def delay(attempt):return min(60,2**min(attempt,6))
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("--max-restarts",type=int,default=5,choices=range(0,11))
    a=p.parse_args();root=Path(__file__).resolve().parents[1]; binary=root/"target/debug/arum-integration"
    if not binary.is_file():sys.exit("Build arum-integration first")
    stopped=False; child=None
    def stop(*_):
        nonlocal stopped
        stopped=True
        if child and child.poll() is None:child.send_signal(signal.SIGINT)
    signal.signal(signal.SIGTERM,stop);signal.signal(signal.SIGINT,stop)
    for attempt in range(a.max_restarts+1):
        if stopped:return 0
        child=subprocess.Popen([str(binary)],cwd=root,start_new_session=True)
        deadline=None
        while child.poll() is None:
            if stopped:
                deadline=deadline or time.monotonic()+15
                if time.monotonic()>=deadline:child.kill();child.wait();return 0
            time.sleep(.2)
        if stopped or child.returncode==0:return 0
        if attempt==a.max_restarts:break
        until=time.monotonic()+delay(attempt+1)*random.uniform(.8,1.0)
        print("Worker failed; bounded restart scheduled",flush=True)
        while not stopped and time.monotonic()<until:time.sleep(.2)
    print("Restart budget exhausted; operator investigation required",file=sys.stderr)
    return 1
if __name__=="__main__":sys.exit(main())
