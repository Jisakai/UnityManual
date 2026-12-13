"""Measure an uninstrumented release window's private working set, commit, total WS and idle CPU on Windows. Requires psutil."""
import ctypes as c,ctypes.wintypes as wt,subprocess as sp,sys,time,os,tempfile,statistics,json
from pathlib import Path
import psutil
U=c.windll.user32
U.IsWindowVisible.argtypes=[wt.HWND]
U.GetWindowTextW.argtypes=[wt.HWND,wt.LPWSTR,c.c_int]
U.GetWindowThreadProcessId.argtypes=[wt.HWND,c.POINTER(wt.DWORD)]
U.PostMessageW.argtypes=[wt.HWND,wt.UINT,wt.WPARAM,wt.LPARAM]
U.ShowWindowAsync.argtypes=[wt.HWND,c.c_int]
CB=c.WINFUNCTYPE(wt.BOOL,wt.HWND,wt.LPARAM)
def window(pid):
    found=[]
    @CB
    def check(hwnd,_):
        owner=wt.DWORD();U.GetWindowThreadProcessId(hwnd,c.byref(owner))
        if owner.value==pid and U.IsWindowVisible(hwnd):
            t=c.create_unicode_buffer(256);U.GetWindowTextW(hwnd,t,len(t))
            if t.value=='Unity 6.5  |  Manual':found.append(hwnd)
        return True
    U.EnumWindows(check,0)
    return found[0] if found else None

def measure(exe,page,folder):
    si=sp.STARTUPINFO();si.dwFlags=sp.STARTF_USESHOWWINDOW;si.wShowWindow=4
    start=time.perf_counter();proc=sp.Popen([exe,page],cwd=exe.parent,env=dict(os.environ,LOCALAPPDATA=folder),startupinfo=si)
    p=psutil.Process(proc.pid);win=None;peak=0;M=1048576
    try:
        while proc.poll() is None and time.perf_counter()-start<16:
            win=window(proc.pid)
            if win:break
            time.sleep(.05)
        if not win:raise RuntimeError(('no matching window',proc.poll()))
        startup=round(time.perf_counter()-start,2)
        for _ in range(20):
            peak=max(peak,p.memory_full_info().uss);time.sleep(.1)
        p.cpu_percent();samples=[]
        for _ in range(10):
            time.sleep(.16);m=p.memory_full_info();samples.append(m);peak=max(peak,m.uss)
        cpu=p.cpu_percent();idle=statistics.median(s.uss for s in samples)
        report=dict(page=page,window_s=startup,private_ram_MiB=round(idle/M,1),sampled_peak_private_ram_MiB=round(peak/M,1),total_working_set_MiB=round(m.rss/M,1),private_commit_MiB=round(m.private/M,1),peak_working_set_MiB=round(m.peak_wset/M,1),peak_commit_MiB=round(m.peak_pagefile/M,1),idle_cpu_pct_one_core=cpu,children=len(p.children()))
        U.ShowWindowAsync(win,6);time.sleep(.65);report['minimized_private_MiB']=round(p.memory_full_info().uss/M,1)
        U.PostMessageW(win,0x10,0,0);code=proc.wait(timeout=8);assert code==0,code
        return report
    finally:
        if proc.poll() is None:
            if win:U.PostMessageW(win,0x10,0,0)
            try:proc.wait(timeout=2)
            except sp.TimeoutExpired:proc.kill();proc.wait()
if __name__=='__main__':
    exe=Path(sys.argv[1]).resolve();out=Path(sys.argv[2]).resolve();out.parent.mkdir(exist_ok=True,parents=True);result=[]
    with tempfile.TemporaryDirectory(dir=os.environ.get('TMPDIR')) as tmp:
        for arg in sys.argv[3:] or ['Manual/UnityManual','Manual/class-Rigidbody','--search=Rigidbody']:
            entry=measure(exe,arg,tmp);result.append(entry);print(entry,flush=True);out.write_text(json.dumps(result,indent=2))
