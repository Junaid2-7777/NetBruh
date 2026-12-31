# Offline form experiment

[Interpretation](../browser-runtime.md) · [Recorded results](browser-results.json)

This isolated measurement is a research fixture. It accepts no address, file of credentials, profile or login arguments. A new browser context displays an in-memory document containing only invented data. No actual account, website or Windows Wi-Fi API is involved. The fixture intercepts submission inside the document. Do not replace it with a live service.

On an isolated Windows test system with installed Chrome and Edge, Python 3.14.7, psutil 7.2.2 and Playwright Python 1.63.0, save the next block in a **new scratch folder** as `browser_lab.py`. Invoke `python browser_lab.py --smoke` for one unrecorded pair. Invoke `python browser_lab.py` to warm up and collect five pairs in `browser-results.json` beside the script. Use a clean directory each time. A missing browser, sandbox failure, incomplete measurement or changed page behavior is a failed trial. Do not loosen the sandbox. The script does not install anything.

The 500 ms wait before measuring memory sets a fixed sampling point. The fixture waits for the actual confirmation message separately. Each median is column-wise. Divide byte counts by 1,048,576 for MiB. Working set sums count shared pages more than once. Treat process enumeration as a snapshot. A process that starts and exits between samples can go unseen. The current Python process is excluded. Driver startup and shutdown lie outside the ready interval.

~~~python
"""Synthetic browser research only. No target site, profile, network or real credentials."""
import os, sys, time, json, statistics, platform
from datetime import datetime, timezone
from importlib.metadata import version
from pathlib import Path
import psutil
from playwright.sync_api import sync_playwright

DEST=Path(__file__).resolve().parent/'browser-results.json'
OWN=psutil.Process(os.getpid())
def now(): return datetime.now(timezone.utc).isoformat(timespec="seconds")
def children():
    return [c for c in OWN.children(recursive=True) if c.is_running()]
def sample():
    usage=[0,0,0]
    for c in children():
        try:
            m=c.memory_info()
            usage[0]+=m.private
            usage[1]+=m.rss
            usage[2]+=1
        except (psutil.NoSuchProcess,psutil.AccessDenied):
            raise RuntimeError('Incomplete process tree observation')
    return dict(private_bytes=usage[0],working_sum_bytes=usage[1],processes=usage[2])
def check(ok):
    if not ok: raise RuntimeError('Fixture expectation did not match')
def one_run(api,channel):
    start=time.perf_counter()
    browser=api.chromium.launch(channel=channel,headless=True,chromium_sandbox=True,
        args=['--disable-background-networking','--disable-sync','--no-default-browser-check'])
    seen=0
    def block(route):
        nonlocal seen
        seen+=1
        route.abort()
    try:
        ctx=browser.new_context(offline=True,service_workers='block',accept_downloads=False)
        ctx.route('**/*',block)
        page=ctx.new_page()
        page.set_default_timeout(3000)
        page.set_content("""<!doctype html><html lang=en>
        <meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'unsafe-inline'; form-action 'none'">
        <form id="demo">
          <label>Demo identifier<input type=text required></label>
          <label>Demo secret<input type=password required></label>
          <label for="cohort">Group</label><select id="cohort"><option>Test only</option></select>
          <button type=button>Help</button><button type=submit>Done</button>
          <output id="outcome" role=status>Pending</output>
        </form>
        <script>
        let submissions=0;
        document.querySelector('#demo').addEventListener('submit',e=>{
          e.preventDefault();
          submissions++;
          setTimeout(()=>document.querySelector('#outcome').textContent='Accepted '+submissions,80);
        });
        </script></html>""")
        ready=round((time.perf_counter()-start)*1000,2)
        at=time.perf_counter()
        button=page.get_by_role('button',name='Done',exact=True)
        check(button.count()==1)
        button.click()
        check(page.get_by_role('status').inner_text()=='Pending')
        page.get_by_label('Demo identifier',exact=True).fill('fiction-unit')
        page.get_by_label('Demo secret',exact=True).fill('synthetic-only')
        page.get_by_role('combobox',name='Group',exact=True).select_option(label='Test only')
        button.click()
        page.get_by_text('Accepted 1',exact=True).wait_for()
        action=round((time.perf_counter()-at)*1000,2)
        check(page.evaluate('submissions')==1)
        page.wait_for_timeout(500)
        active=sample()
        page.set_content("""<form><button type=submit>Done</button><button type=submit>Done</button></form>""")
        check(page.get_by_role('button',name='Done',exact=True).count()==2)
        check(seen==0)
        ver=browser.version
        ctx.close()
    finally:
        browser.close()
    time.sleep(.5)
    after=sample()
    return dict(channel=channel,version=ver,ready_ms=ready,exercise_ms=action,
                routed_requests=seen,**active,after_close=after)
def main():
    r=dict(start_utc=now(),os=platform.platform(),python=platform.python_version(),
           psutil=psutil.__version__,playwright=version('playwright'),observations=[])
    with sync_playwright() as api:
        r['driver_only']=sample()
        rounds=0 if '--smoke' in sys.argv else 5
        for i in range(rounds+1):
            for channel in (['chrome','msedge'] if i%2==0 else ['msedge','chrome']):
                v=one_run(api,channel)
                if i: r['observations'].append(v)
                print(i,channel, v['version'], v['private_bytes'], v['after_close']['processes'],flush=True)
    time.sleep(.7)
    r['after_driver_exit']=sample()
    if not rounds: return
    r['medians']={}
    for ch in ('chrome','msedge'):
        series=[s for s in r['observations'] if s['channel']==ch]
        r['medians'][ch]={k:statistics.median(s[k] for s in series)
            for k in ('ready_ms','exercise_ms','private_bytes','working_sum_bytes','processes')}
    r['end_utc']=now()
    DEST.write_text(json.dumps(r,indent=2)+'\n',encoding='utf8')
    print(r['medians'])
if __name__=='__main__': main()
~~~
