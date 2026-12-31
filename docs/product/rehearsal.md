# An outage you can rehearse

[Open the local walkthrough](rehearsal.html) · [Recorded checks](rehearsal.json) · [Example choices](states.json) · [Proposed product](concept.md)

Open `rehearsal.html` from the checked-out folder in a browser. GitHub may show the source instead. The file contains the entire exercise. It needs no account, install, server or connection. All state is local to the open page. Reload to restore the samples. Nothing reads wireless information, controls a radio, changes settings, opens a site or requests any real value. The controls illustrate decisions. They are not a working application.

## Five minutes with the design

| Where | Try this | What should happen |
| --- | --- | --- |
| Recovery | Start with Cedar disappearing. Choose **Simulate a successful join**. | Annex is the first eligible alternative. An assumed successful response on Annex lets it stay. Previously open transfers may still need attention. |
| Recovery | Make the phone available. Move it up, then allow phone data. | The order changes before the candidate does. Only the metered grant makes that phone eligible. |
| Recovery | Turn off phone data, expire Annex and enable open networks. Then approve Guest. | No arbitrary nearby hotspot qualifies. The confirmed saved Guest can become the first available backup. |
| Recovery | Compare Wi-Fi loss, silent upstream failure, DNS uncertainty and a deliberate disconnect. | Immediate Windows grace, two votes, a named owner decision and a stop are different outcomes. All counts refer to the **starting** snapshot. Denied visibility is unknown. |
| Watchdog | Select a single PC with and without unknown-cause permission. Jump to minutes 5, 6, 12 and 17. | The outside silence alarm is independent. A separately enrolled PC can accept one bounded cycle and restart at some risk of needless interruption. Shared loss and uncertain restoration have different stops. |
| Portal setup | Move Residence above Password. Add or remove fields. Choose a trained Enter field, move it and then remove it. | Its identity follows it. Another control cannot silently inherit an action. Two indistinguishable buttons need review. The sample offers up to 50 rows. The proposed product is bounded by record size. |
| Portal setup | Choose entry-triggered completion, then a delayed, refused or ambiguous result. | One attempt is spent. No click follows automatic entry. Start a **new fictional incident** to try again. The real product must reconcile the old result first. |
| Portal setup | Preview remembering details. Then forget the sample. | The owner path and access limits are visible. The mapping disappears. Machine enrollment remains a distinct choice. No real file is written by the walkthrough. |

The three views are independent. The selected Wi-Fi order does not grant authority in a different example. For a real release, the [priority rules](../plan/recovery.md), [unattended ledger](../plan/watchdog.md) and [sign-in contract](../plan/portal-builder.md) take precedence over this illustration.

## Checks run

On 31 December 2026 the local file passed **2,673 checks in each of two browser channels**. The largest group combines all 24 orders, two failure types, three Annex states and 16 permission patterns. Other checks exercise keyboard focus, stale controls, outcome separation, manual holds, watch times 0–17, a forgotten example and the smallest and largest sample forms. For each channel, inspect three views at nine viewport widths in light and dark mode with touch emulation. The layout test detects overflow of the chosen elements. It cannot test every font, assistive technology, translation or real touchscreen. The trial used neither personal browser profiles nor an online page. The browser's independent platform traffic is outside the observation.

### Reproduce locally

Save the following Python 3 block to a scratch file. From the repository root run that file with Playwright Python 1.63.0 and installed Chrome and Edge builds. Each launch uses its own sandboxed profile and offline context. Nothing is installed by this block. Check the per-channel counts against the `runs` object in [the recorded result](rehearsal.json). New browser versions may report different version strings. The test accesses only the checked-out rehearsal. An extra document request, console error or unexpected state fails the check.

~~~python
"""Check the local documentation file with no external page or real credentials."""
from pathlib import Path
from collections import Counter
from importlib.metadata import version
import itertools,json
from playwright.sync_api import sync_playwright
root=Path('docs/product')
uri=(root/'rehearsal.html').resolve().as_uri()
sample=json.loads((root/'states.json').read_text(encoding='utf8'))['snapshot']
issues=[]
def run(browser):
    totals=Counter()
    def checked(name,actual,expected):
        if actual!=expected:
            raise ValueError((name,actual,expected))
        totals[name]+=1
    def context(**options):
        c=browser.new_context(offline=True,accept_downloads=False,service_workers='block',**options)
        page=c.new_page()
        page.set_default_timeout(3500)
        page.on('pageerror',lambda error:issues.append(str(error)))
        page.on('console',lambda item:issues.append(item.text) if item.type=='error' else None)
        page.on('request',lambda req:issues.append('unexpected request') if req.url!=uri else None)
        page.goto(uri)
        return c,page
    ctx,p=context()
    text=lambda name:p.locator('#'+name).inner_text()
    click=lambda name:p.locator('#'+name).click()
    pick=lambda name,value:p.locator('#'+name).select_option(value)
    page=lambda label:p.locator('[data-panel='+label+']').click()
    def current():
        return [int(text(k)) for k in ('nearby','saved','open','tryCount')]
    checked('initial',current(),[sample[k] for k in ('nearby','saved_nearby','open','can_try')])
    checked('initial',text('decision'),'Try Annex')
    checked('initial',p.locator('input:not([type=checkbox]):not([type=range]),textarea,form,[contenteditable],iframe').count(),0)
    click('attempt')
    checked('success',text('decision'),'Annex verified')
    click('attempt')
    click('pause')
    checked('pause',text('decision'),'Recovery paused')
    click('pause')
    click('inRange')
    checked('phone',current(),[8,4,2,4])
    click('metered')
    btn=p.get_by_role('button',name='Move My phone up',exact=True)
    btn.focus()
    p.keyboard.press('Enter')
    checked('keyboard',p.evaluate("document.activeElement.getAttribute('aria-label')"),'Move My phone up')
    checked('keyboard',text('decision'),'Try My phone')
    click('metered')
    checked('keyboard',text('decision'),'Try Annex')
    pick('calibration','expired')
    checked('expiry',text('decision'),'No approved backup')
    click('allowOpen')
    checked('open',text('decision'),'No approved backup')
    click('approveGuest')
    checked('open',text('decision'),'Try Guest')
    click('allowOpen')
    checked('open',p.locator('#approveGuest').is_checked(),False)
    pick('calibration','ready')
    for value,want in [('dns','Hold on Cedar'),('sign','Hold on Cedar'),('unknown','Nearby unknown'),
                       ('manual','Stay disconnected'),('outside','Observe only'),('one','Stay on Cedar'),
                       ('windows','Stay on Cedar'),('path','Try Annex')]:
        pick('fault',value)
        checked('fault',text('decision'),want)
        if value in ('dns','sign'):
            checked('named_offer','Try Annex now' in text('attempt'),True)
        if value=='unknown':
            checked('nearby_unknown',text('nearby'),'—')
    orders=list(itertools.permutations(['cedar','annex','phone','guest']))
    grid=p.evaluate("""(orders)=>{
      const el=id=>document.getElementById(id);
      const set=(id,val)=>{
        const field=el(id);
        if(field.type==='checkbox') field.checked=val; else field.value=val;
        field.dispatchEvent(new Event('change',{bubbles:true}));
      };
      const out=[];
      for(const rows of orders){
        for(let i=0;i<4;i++){
          let id=rows[i];
          for(let k=0;k<4;k++){
            const list=Array.from(el('order').children);
            const pos=list.findIndex(row=>row.dataset.net===id);
            if(pos===i)break;
            if(pos<i)throw Error('order lost');
            list[pos].querySelector('[data-act=up]').click();
          }
        }
        for(const kind of ['drop','path']){
          set('fault',kind);
          for(const a of ['ready','away','expired']){
            set('calibration',a);
            for(let flag=0;flag<16;flag++){
              for(const [bit,key] of [[1,'inRange'],[2,'metered'],[4,'allowOpen'],[8,'approveGuest']])
                set(key,Boolean(flag & bit));
              out.push(el('decision').textContent);
            }
          }
        }
      }
      return out;
    }""",orders)
    labels={'annex':'Annex','phone':'My phone','guest':'Guest'}
    i=0
    for order,kind,a,flag in itertools.product(orders,('drop','path'),('ready','away','expired'),range(16)):
        eligible={'annex':a=='ready','phone':flag&3==3,'guest':flag&12==12}
        expected=next(('Try '+labels[k] for k in order if eligible.get(k)),'No approved backup')
        checked('row_orders',grid[i],expected)
        i+=1
    checked('grid_size',len(grid),i)
    page('watchdog')
    for failure in ('local','solo','safe','shared','auth','uncertain','recovered'):
        pick('type',failure)
        for m in range(18):
            p.locator('#minute').fill(str(m))
            # input events can be skipped on unchanged range values
            p.locator('#minute').dispatch_event('input')
            got=[int(text(el)) for el in ('rounds','cycles','restarts')]
            want=[m//2,int(m>=6 and failure in {'local','solo','uncertain','recovered'}),int(m>=12 and failure in ('local','solo'))]
            checked('watchdog',got,want)
            checked('receipt','ended the silence' in text('observer'),failure=='recovered' and m>=8)
    p.locator('[data-minute="17"]').click()
    checked('stable_watchdog',text('watchDecision'),'Internet verified')
    pick('type','uncertain')
    checked('restoration',text('watchDecision'),'Restoration uncertain')
    pick('type','local')
    checked('attention',text('watchDecision'),'Explain the outage')

    page('portal')
    checked('builder',text('fieldCount'),'3 fields')
    click('add')
    checked('builder',text('fieldCount'),'4 fields')
    p.get_by_role('button',name='Move field 4 up').click()
    checked('builder',p.locator('#fields select').nth(2).input_value(),'3')
    p.get_by_role('button',name='Remove field 3').click()
    p.locator('#fields select').nth(2).select_option('1')
    checked('duplicate',p.locator('#test').is_disabled(),True)
    p.locator('#fields select').nth(2).select_option('2')
    pick('finish','two')
    checked('two_buttons',p.locator('#test').is_disabled(),True)
    pick('finish','entry')
    click('test')
    checked('entry','No extra click' in text('portalSteps'),True)
    checked('held_after_attempt',p.locator('#finish').is_disabled(),True)
    click('test')
    for result,title in [('success','Internet verified'),('dynamic','Internet verified'),
                         ('limited','Access unverified'),('access','Sign-in outcome unknown'),('timeout','Outcome unknown'),
                         ('denied','Sign-in rejected')]:
        pick('outcome',result)
        click('test')
        checked('result',text('portalDecision'),title)
        checked('stop','Start a new fictional' in text('test'),True)
        click('test')
    pick('finish','enter')
    checked('uncertain_enter',p.locator('#test').is_disabled(),True)
    pick('enterTarget','1')
    checked('enter_identity',p.locator('#enterTarget').input_value(),'1')
    p.get_by_role('button',name='Move field 2 down').click()
    checked('enter_identity',p.locator('#enterTarget').input_value(),'1')
    p.get_by_role('button',name='Remove field 3').click()
    checked('enter_removed',p.locator('#test').is_disabled(),True)
    checked('no_select_enter',p.locator('#enterTarget option[value="2"]').count(),0)
    pick('enterTarget','0')
    pick('outcome','challenge')
    checked('challenge',p.locator('#test').is_disabled(),True)
    pick('outcome','success')
    click('remember')
    checked('storage',p.locator('#storage').evaluate('(d)=>d.open'),True)
    checked('storage','%LOCALAPPDATA%' in text('storage'),True)
    click('test')
    checked('enter','Pressed Enter once' in text('portalSteps'),True)
    click('forget')
    checked('forget',text('fieldCount'),'0 fields')
    checked('forget',p.locator('#add').is_disabled(),True)
    click('test')
    checked('fresh',text('fieldCount'),'3 fields')
    p.get_by_role('button',name='Remove field 3').click()
    p.get_by_role('button',name='Remove field 2').click()
    checked('one_field',p.get_by_role('button',name='Remove field 1').is_disabled(),True)
    p.evaluate("()=>{for(let k=1;k<50;k++)document.getElementById('add').click()}")
    checked('maximum_demo',text('fieldCount'),'50 fields')
    checked('maximum_demo',p.locator('#add').is_disabled(),True)
    ctx.close()
    for theme in ['light','dark']:
        c,q=context(color_scheme=theme,has_touch=True)
        for w in (320,360,375,412,530,736,812,980,1280):
            q.set_viewport_size({'width':w,'height':880})
            for tab in ('recovery','watchdog','portal'):
                q.locator('[data-panel='+tab+']').click()
                overflow=q.evaluate("""()=>{
                    const extent=document.documentElement.scrollWidth>innerWidth+1;
                    const elements=Array.from(document.querySelectorAll('button,select,p,section,aside,header,label,code,li,main,dd'));
                    const out=elements.filter(e=>{
                       const box=e.getBoundingClientRect();
                       return box.width>0 && (box.left < -1 || box.right>innerWidth+1 || e.clientWidth>0 && e.scrollWidth>e.clientWidth+2);
                    });
                    return [extent,out.map(e=>e.id||e.tagName)];
                }""")
                checked('layout_'+theme,(overflow,w,tab),([False,[]],w,tab))
        c.close()
    checked('page_errors_and_extra_requests',issues,[])
    return dict(checks=sum(totals.values()),groups=dict(totals),browser=browser.version)

with sync_playwright() as pw:
    runs={}
    for channel in ('chrome','msedge'):
        b=pw.chromium.launch(channel=channel,headless=True,chromium_sandbox=True)
        try:
            runs[channel]=run(b)
        finally:
            b.close()
    print(json.dumps(dict(scope='Synthetic local rehearsal only. No Windows operation or real sign-in.',
                   playwright=version('playwright'),runs=runs),indent=2))
~~~
