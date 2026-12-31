# How to check this study

[Current results](checks.json) · [Reading guide](README.md) · [What is still unproven](plan/device-lab.md)

## Evidence levels

| Level | What ran | What the result supports |
| --- | --- | --- |
| Local experiments | [Five Windows workers](research/lab/sources.md), [two browser channels](research/lab/browser.md), [40 inert form examples](research/lab/forms.md) and [six in-memory protection round trips](research/lab/owner.md) | Only the stated synthetic task, device and versions. No shipped resource or security guarantee. |
| Model | [Named and generated policy checks](plan/replay.md) | Recorded decisions follow the finite examples. The model cannot validate signals, a driver, concurrency or a campus session. |
| Interaction | [Standalone rehearsal checks](product/rehearsal.md) | Fictional controls, selected layout sizes, no additional page requests observed. No hardware or browser integration in a product. |
| Consistency | The offline checker below | Structured files parse. Links and source index agree. Task estimates, lab references, selected arithmetic and recorded experiment summaries reconcile. |
| Still planned | [Qualification campaigns](plan/device-lab.json), [owner study](product/discovery.md) and field pilots | No results. Do not convert acceptance criteria, sample scenes, hypotheses or thresholds into findings. |

A separate public documentation check received HTTP 200 for 494 distinct URL keys from the [catalog](research/sources.json). The [Apple guide issue](research/portals.md) returned HTTP 500 when rechecked. Remaining entries were not part of that HTTP pass. Responses can change or redirect. Status codes do not validate a claim. No authenticated or private URL is needed for the offline checker.

## Reproduction

From a checkout, save the fenced Python source below outside the repository, use Python 3.14.7 with `markdown-it-py` 4.2.0, and run it from the repository root. It does not install packages, use the network or execute the embedded studies. The output is JSON. Compare that object with [checks.json](checks.json). File and link counts describe a clean checkout of this revision. Changing the documents may legitimately change them.

To reproduce decisions, run the self-contained source in [replay.md](plan/replay.md) and compare the parsed output. For the UI, run the separate source in [rehearsal.md](product/rehearsal.md) with its stated browser prerequisites. For measurements, compare the protocol and raw distributions. Binary sizes, resource readings, process counts and timing depend on the environment.

## Offline checker

~~~python
"""Offline consistency check for the research package. Run at the repository root."""
from collections import Counter
from pathlib import Path
from urllib.parse import urlsplit,urldefrag,unquote
from markdown_it import MarkdownIt
from importlib.metadata import version
from statistics import median
from math import isclose
import json, re, os, ast

D=Path('docs').resolve()
P=D/'plan'
R=D/'research'
U=D/'product'
def check(ok, why):
    if not ok:
        raise ValueError(str(why))
def same(got,want,name):
    check(got==want,(name,got,want))
def unique(values,why):
    values=list(values)
    same(len(values),len(set(values)),why)
def no_duplicate(pairs):
    unique((k for k,v in pairs),'duplicate JSON key')
    return dict(pairs)
def reject_constant(k):
    raise ValueError('non-finite number '+k)
def load(p):
    return json.loads(p.read_text(encoding='utf8'),object_pairs_hook=no_duplicate,
                      parse_constant=reject_constant)
def keys(items):
    a=[it['id'] for it in items]
    unique(a,'IDs')
    return set(a)
def doc(name):
    return load(D/(name+'.json'))
def local_target(p,link):
    m=urlsplit(link)
    check(not m.scheme and not m.netloc,(p,link))
    # Normalize relative components without letting Windows correct the letter case.
    requested=Path(os.path.abspath(p.parent/unquote(m.path))) if m.path else p
    path=requested.resolve()
    check(path.is_file() and D in path.parents,(p,link,'missing or external'))
    # Case-insensitive filesystems should not conceal a broken GitHub link.
    check(requested.relative_to(D).as_posix() in file_names,(p,link,'case'))
    return path,unquote(m.fragment)

docs=sorted(p for p in D.rglob('*') if p.is_file())
file_names={p.relative_to(D).as_posix() for p in docs}
counts=Counter(p.suffix for p in docs)
md=MarkdownIt('commonmark').enable('table')
external={}
all_links=[]
chapters=Counter()
anchors={}
fences=Counter()
for p in docs:
    raw=p.read_text(encoding='utf8')
    check(not raw.startswith('\ufeff') and '\x00' not in raw and '\ufffd' not in raw,(p,'encoding'))
    check(not re.search(r'^(<<<<<<<|>>>>>>>|\|\|\|\|\|\|\|) ',raw,re.M),(p,'merge marker'))
    if p.suffix=='.json':
        load(p)
    elif p.suffix=='.md':
        tokens=md.parse(raw)
        anchors[p]=set()
        for n,t in enumerate(tokens):
            if t.type=='fence':
                lang=t.info.strip()
                fences[lang]+=1
                if lang=='python': ast.parse(t.content,filename=p.name)
            if t.type!='inline':continue
            if tokens[n-1].type=='heading_open':
                title=''.join(c.content for c in t.children if c.type in ('text','code_inline'))
                slug=re.sub(r'[^\w\- ]','',title.lower()).replace(' ','-')
                anchors[p].add(slug)
            for c in t.children or ():
                if c.type not in ('link_open','image'):continue
                u=c.attrGet('href') or c.attrGet('src')
                check(u,(p,'empty link'))
                if u.startswith('https://'):
                    parsed=urlsplit(u)
                    check(parsed.hostname and not parsed.username and not parsed.password,(p,u))
                    if R in p.parents and p.name!='README.md':
                        base,frag=urldefrag(u)
                        chapter=p.relative_to(R).as_posix()
                        item=external.setdefault(base,{'cited_in':set(),'fragments':set()})
                        item['cited_in'].add(chapter)
                        if frag:item['fragments'].add(frag)
                        chapters[chapter]+=1
                else:
                    all_links.append((p,u))
for p,u in all_links:
    target,fragment=local_target(p,u)
    if fragment:check(fragment in anchors.get(target,set()),(p,u,'anchor'))

sources=doc('research/sources')
same(set(external),{s['url'] for s in sources['entries']},'set of research links')
same(len(external),len(sources['entries']),'single row per URL key')
same(dict(chapters),sources['by_chapter'],'chapter mentions')
same(sum(chapters.values()),sources['total_mentions'],'mentions')
same(len(external),sources['unique_url_keys'],'URL count')
same(len({urlsplit(u).hostname for u in external}),sources['distinct_hosts'],'host count')
for entry in sources['entries']:
    for column in ['cited_in','fragments']:
        same(set(entry.get(column,[])),external[entry['url']][column],(entry['url'],column))

def walk(value):
    if isinstance(value,str):
        yield value
    if isinstance(value,list):
        for item in value:yield from walk(item)
    if isinstance(value,dict):
        for item in value.values():yield from walk(item)
repository=doc('state')['repository']
for file in D.rglob('*.json'):
    for value in walk(load(file)):
        if value.startswith('https://') and ' ' not in value:
            if value!=repository:
                check(urldefrag(value)[0] in external,(file.name,'unindexed URL'))
        if value.endswith(('.md','.html','.json')) and not value.startswith('https://') and ' ' not in value:
            check(any(t.is_file() for t in (file.parent/value,D/value,Path(value))), (file.name,value))

road=doc('plan/roadmap')
campaigns=doc('plan/device-lab')
campaign_ids=keys(campaigns['cases'])
linked={}
for name,m in campaigns['matrices'].items():
    table=load(local_target(P/'device-lab.json',m['file'])[0])[m['collection']]
    linked[name]=keys(table)
used={name:set() for name in linked}
for c in campaigns['cases']:
    same(c['status'],'not_run',c['id'])
    for k,refs in c['refs'].items():
        check(k in linked and set(refs)<=linked[k],(c['id'],k,refs))
        unique(refs,'per-campaign case refs')
        used[k].update(refs)
same(used,linked,'full lab mapping')
num_items=sum(len(a) for a in linked.values())
for it in doc('plan/risks')['entries']:
    check(it['campaign'] in campaign_ids,it['id'])
win=doc('research/windows-recovery')
caps=keys(win['capabilities'])
for x in win['validation']:check(set(x['capabilities'])<=caps,x['id'])
for x in win['capabilities']:check(set(x['sources'])<=win['sources'].keys(),x['id'])
all_tasks=keys(road['tasks'])
milestones=keys(road['milestones'])
done=set()
assigned=[]
for m in road['milestones']:
    check(set(m['depends'])<=done,('dependency order',m['id']))
    check(set(m.get('requires_tasks',[]))<=set(assigned),('task prerequisite',m['id']))
    check(set(m['campaigns'])<=campaign_ids,m['id'])
    assigned.extend(m['tasks']+m.get('parallel',[]))
    done.add(m['id'])
unique(assigned,'one owner for each task')
same(set(assigned),all_tasks,'task coverage')
same(set(road['milestones'][-1]['campaigns']),campaign_ids,'final integration')
def work(ids):
    values=[t['engineering_days_if_estimated'] for t in road['tasks'] if t['id'] in ids]
    same(len(values),len(ids),'effort IDs')
    return [sum(col) for col in zip(*values)]
e=road['estimate']
same(work(e['core_gate']),e['core_engineer_days'],'core effort')
same(work(e['core_gate']+['P4']),e['all_early_engineer_days'],'with service spike')

clock=doc('research/timing')
hosting=doc('research/probe-hosting')
for c in clock['cadence']:
    seconds=c['period_s']
    daily=clock['seconds_awake_per_day']/seconds
    same(c['rounds_day'],daily,'daily rounds')
    same(c['first_s_average'],seconds/2,'mean wait')
    for key,threshold in [('two',2),('three',3),('six',6)]:
        same(c[key+'_s_range'],[seconds*(threshold-1),seconds*threshold],(seconds,key))
    same(c['one_exchange_8_kib_for_30d_mib'],daily*30*8/1024,'traffic')
for s in clock['sensitivity']:
    q=s['round_miss_probability']
    conditional=s['miss_given_previous_miss']
    for k,observed in s['expected_overlapping_windows_for_k'].items():
        n=int(k)
        expected=(clock['rounds_in_default_window']-n+1)*q*conditional**(n-1)
        check(isclose(observed,expected,rel_tol=1e-9),(s['name'],n))
cf=hosting['prices']['cloudflare']
aws=hosting['prices']['aws']
transfer=aws['transfer_sensitivity']
def money(got,want):
    check(isclose(got,want,abs_tol=0.0000011),(got,want))
for s in hosting['scenarios']:
    daily=s['devices']*s['controls_per_slot']*86400/hosting['model']['seconds_per_slot']
    req=daily*30/2
    same(s['all_control_requests_day'],daily,'daily')
    same(s['each_control_requests_day'],daily/2,'per control')
    same(s['each_control_requests_30_days'],req,'per month')
    same(s['cf_free_within_daily_requests'],daily/2<=cf['free_plan_daily_requests'],'free plan')
    money(s['each_control_mean_rps'],daily/2/86400)
    cpu=req*cf['assumed_cpu_ms']
    service=cf['monthly_base']+max(req-cf['monthly_requests_included'],0)*cf['per_million_requests']/1e6
    service+=max(cpu-cf['monthly_cpu_ms_included'],0)*cf['per_million_cpu_ms']/1e6
    money(s['cf_standard_usd'],service)
    gb=req*aws['allocated_mb']/1024*aws['assumed_mean_billed_ms']/1000
    money(s['aws_compute_gb_s'],gb)
    def cost(free):
        return (max(0,req-free*aws['free_requests_month'])*aws['per_million_requests']/1e6+
                max(0,gb-free*aws['free_gb_s_month'])*aws['per_gb_s'])
    money(s['aws_requests_and_compute_usd'],cost(1))
    money(s['aws_requests_and_compute_no_free_usd'],cost(0))
    money(s['combined_standard_before_transfer_usd'],service+cost(1))
    for kib in transfer['assumed_kib_per_delivered_response']:
        sent=req*kib*1024/transfer['assumed_bytes_per_billing_gb']
        bill=max(0,sent-transfer['first_gb'])*transfer['usd_per_gb_after']
        money(s['aws_transfer_sensitivity_usd_at_'+str(kib)+'_kib'],bill)
        if kib==1:money(s['aws_outbound_gib_at_1_kib'],sent)

lab=doc('research/lab/results')
run=lab['run']
same(len(run['observations']),run['rounds'],'worker rounds')
for worker,summary in run['medians'].items():
    for measure,reported in summary.items():
        same(reported,median(o[worker][measure] for o in run['observations']),(worker,measure))
same(run['medians']['Rust']['private_bytes']-run['medians']['C']['private_bytes'],24*1024,'private delta')
replies=(len(run['medians'])*run['rounds']+len(run['long_check']))*run['mask_responses_per_worker_per_round']
same(replies,lab['method']['measured_replies_short_trials']+lab['method']['measured_replies_long_trial'],'replies')
browser=doc('research/lab/browser-results')
for channel,summary in browser['medians'].items():
    hits=[o for o in browser['observations'] if o['channel']==channel]
    same(len(hits),5,'channel trials')
    for k,v in summary.items():same(median(h[k] for h in hits),v,(channel,k))
    for h in hits:
        same(h['routed_requests'],0,'page requests')
        same(h['after_close']['processes'],1,'driver remains')
same(browser['after_driver_exit']['processes'],0,'descendants after teardown')
forms=doc('research/lab/forms')
form_examples=[row for channel in forms['original_trial']['channels'].values() for row in channel['observations']]
same(len(form_examples),forms['total_example_runs'],'page examples')
same(sum(q['matches'] for q in form_examples),forms['prior_expectation_matches'],'page predictions')
same([q['example'] for q in form_examples if not q['matches']],['label_not_textbox']*2,'retained discrepancies')
check(all(x['related'] in linked['forms'] for x in form_examples),'example design references')
for k,trial in forms['follow_up']['comparison'].items():
    a,b=trial['controls']
    same((a['actual_type'],b['actual_type']),('text','password'),'follow-up types')
    same(a['snapshot'],b['snapshot'],'role ambiguity')
    same((a['matches_by_role'],b['matches_by_role']),(1,1),'tool observation')
owner=doc('research/lab/owner-results')['observations']
check(len(owner)==6 and all(x['equal_after_return'] for x in owner),'synthetic values')
same(owner[-1]['clear_bytes'],doc('plan/portal-builder')['limits']['max_serialized_plaintext_bytes'],'input boundary')
demo=doc('product/rehearsal')
for k,v in demo['runs'].items():same(v['checks'],sum(v['groups'].values()),k)
snapshot=doc('product/states')['snapshot']
visible=[q for q in snapshot['entries'] if q['visible']]
same(len(visible),snapshot['nearby'],'visible count')
same(sum(x['saved'] for x in visible),snapshot['saved_nearby'],'saved')
same(sum(x['open'] for x in visible),snapshot['open'],'open')
same(sum(x['connectable'] and (x['open'] or x['saved']) for x in visible),snapshot['can_try'],'manual')
policy=doc('plan/policy')
ref=doc('research/reference')
same(ref['cadence_seconds'],policy['watchdog']['period_s'],'reference period')
same(ref['external_heartbeat']['cadence_seconds'],policy['heartbeat']['period_s'],'heartbeat period')
same(ref['consecutive_failure_thresholds']['cycle_local_wifi'],policy['watchdog']['local_misses_for_radio'],'radio')
same(ref['consecutive_failure_thresholds']['restart_local_wifi_device'],policy['watchdog']['local_misses_for_device_restart'],'device')
same(policy['modes']['basic']['portal_login'],False,'first release')
same(policy['watchdog']['single_pc']['default_enabled'],False,'solo opt-in')
for k in ('automatic_attempts_per_incident','automatic_attempts_per_rolling_hour'):
    policy_key={'automatic_attempts_per_incident':'max_submissions_per_authorization_incident',
                'automatic_attempts_per_rolling_hour':'max_submissions_per_rolling_hour'}[k]
    same(doc('plan/portal-builder')['limits'][k],policy['portal'][policy_key],k)
rep=doc('plan/replay-results')
named=doc('plan/cases')
for group,rows in named.items():
    if isinstance(rows,list):
        keys(rows)
        same(rep['by_group'][group],len(rows),group)
same(sum(rep['by_group'].values()),rep['comparisons'],'replay counts')
same(rep['mismatches'],0,'replay failures')
same(sum(len(a) for a in named.values() if isinstance(a,list)),doc('state')['replay']['named_cases'],'named examples')
same(len([s for s in demo['runs'].values() if s['checks']==doc('state')['rehearsal']['comparisons_per_channel']]),2,'walkthrough checks')
state=doc('state')
same(state['replay']['comparisons'],rep['comparisons'],'state replay')
same(state['research']['references_grouped_by_url'],len(external),'state catalog')
same(state['research']['hosts'],sources['distinct_hosts'],'state hosts')
same(state['research']['mentions'],sources['total_mentions'],'state mentions')
same(state['planned_lab']['items'],num_items,'state lab references')
for f in state['read_first']:check(Path(f).is_file(),f)
product=doc('research/products')['entries']
videos=doc('research/videos')['entries']
ideas=doc('product/futures')['ideas']
for collection in (product,videos,ideas,doc('product/decisions')['decisions'],
                   doc('plan/risks')['entries']):keys(collection)
print(json.dumps(dict(result='pass',markdown_it_py=version('markdown-it-py'),
      files=dict(sorted(counts.items())),local_markdown_links=len(all_links),
      research_urls=len(external),mentions=sum(chapters.values()),hosts=sources['distinct_hosts'],
      product_and_platform_entries=len(product),reviewed_video_caption_tracks=len(videos),
      future_ideas=sum(x['disposition']!='reject' for x in ideas),
      rejected_directions=sum(x['disposition']=='reject' for x in ideas),
      planned_tasks=len(assigned),risks=len(doc('plan/risks')['entries']),campaigns=len(campaign_ids),
      mapped_collections=len(linked),mapped_items=num_items,device_campaigns_run=sum(c['status']!='not_run' for c in campaigns['cases']),
      native_and_managed_worker_replies=replies,browser_samples=len(browser['observations']),
      synthetic_dpapi_roundtrips=len(owner),hosting_scenarios=len(hosting['scenarios']),
      event_observations=len(form_examples),event_prediction_mismatches=sum(not q['matches'] for q in form_examples),
      offline_policy_comparisons=rep['comparisons'],walkthrough_checks=sum(x['checks'] for x in demo['runs'].values())),
      indent=2))
~~~
