# Rehearse the policy without touching a network

[Named inputs](cases.json) · [Actual output](replay-results.json) · [Rules](policy.json) · [Windows trials still needed](device-lab.md)

**Result on 31 December 2026** · 1,206,241 comparisons and no mismatch with the declared expectations. This is a finite, deliberately small model built for review, not a NetBruh binary or a device reliability result. A good outcome here is a set of precise examples that future implementation tests can reuse.

## What a comparison means

| Count | What was compared | Important limit |
| ---: | --- | --- |
| 153 | Named choices, evidence, observation gaps, handoffs, stale UI decisions, discovery, future grants and monitoring against expected outputs | Synthetic categories. No credentials, OS calls, packets, worker or permission changes. |
| 7 | Earlier nominal timelines from [connectivity research](../research/connectivity.json) translated back to seconds | Counter examples only. Long runs with L stand for abstract evidence, not permission to issue a late driver retry. |
| 421,824 | All six orders of three rows, 13 statuses per row, 32 permission patterns. Compare an ordered scan to a separate eligibility bit table and minimum rank. | Neighbor grants vary deterministically. This is not the full product of every grant, identity and possible cost status. |
| 781,250 | All 390,625 length-eight strings over five evidence classes in each of two modes. Compare running counters to the first complete matching substring. | At most one backup per string. Eight positions cannot contain three misses, three stable observations and a second three-miss action. Longer behavior has separate cases. |
| 3,007 | Scheduled-driver time, failure to restore, deadlines, rolling budgets, scan delay, alias-independent same-profile refresh, revision order, check expiry and grace calculations | Arithmetic and discrete order checks, not thread interleavings, measurements or empirical probability. |

Some checks share inputs. The total is a count of assertions reaching the comparison function. Setup invariants are checked separately. It is not a count of independent outages, real machines or unique people.

### Examples worth keeping in implementation tests

- **A → B → C.** Two complete misses on A justify one trial of B. The first miss on B cannot inherit A's streak. Two fresh misses on B allow C. An uncertain result on B holds there. Another profile for the same failed network is not a distinct fallback.
- **Late owner click.** A suggested backup changes, a revision is saved or a known restriction appears. Recalculate the first choice and reject the old approval. Never use it on the new target. A single deliberate click cannot start an entire pass.
- **Scan gap.** Treat a pre-drop list as stale. A successful refresh can classify loss. At a four-second deadline without fresh evidence, hold. A deferred scan consumes the common budget. Explicit manual intent wins.
- **Wrong diagnosis.** A scheduled failure while a qualified backup exists permits a path trial. Use independent driver evidence, a qualified peer or an explicitly enrolled single-PC risk exception. A hidden common outage can produce identical observations in the last case and incur an unnecessary action. In v0.1 all such actions are disabled.
- **A real schedule in the model.** First terminal driver fault at second 8. In the recorded example the later starts are 120, 240, 360, 480, 600 and 720. At one second per result the action points are 361 and 721. The rejoin at 370 spends a join token and casts no vote. If restoration is unconfirmed, the schedule stops at the first action. The 15-minute reminder is at second 908.
- **Lease and clock edges.** Every integer first-slot offset from 1 through 120 seconds was tested with terminal join failures after 1, 10 and 19 seconds. At a 20-second join deadline the conservative branch is uncertainty. A 300-second path hold expiry cannot override a refusal or spent token.

### Interpreting the fixture language

`L` and `D` mean fresh eligible driver and corroborated dedicated-PC path faults. `P` is a path failure with a possible backup. `V` indicates verified access and `U` an unknown. The additional named `S` cases require explicit solo authorization. `N` never becomes `S` just because a peer disappeared. The hidden lab cause is deliberately excluded from the evaluator. Other named examples introduce a portal, veto or missing corroboration. Use the key in [cases.json](cases.json). The string sweep treats the evidence stream as supplied. Physically impossible combinations are useful as counter checks. They are not a simulation of a radio changing state. The timed driver check models dispatch, completion and the 15-minute budget separately. It assumes eligibility and immediate initial evidence. It cannot demonstrate Windows emits a particular fault or accepts a repair.

The small classifier for future sign-in takes **eligible** to mean the full verified conditions in [the portal contract](portal-builder.md) are already satisfied. Its result is intent to issue one reserved action only. The separate [form](../research/form-behavior.json), [vault](../research/local-vault.json), [Vellore](../research/vellore.json) and [product](../research/portal-ux.json) tests must still be run.

## Reproduce

From the repository root, save this block as a temporary Python file **outside the repository**, then run it with Python 3.10 or newer. The recorded run used Python 3.14.7 on Windows. The script reads only the three checked-in JSON inputs and prints a JSON result. Compare the parsed object with [replay-results.json](replay-results.json). A changed rule needs an explicit review of the expected behavior. Do not regenerate expectations from a failing implementation.

~~~python
"""Pure policy rehearsal. Python 3.10+, no WLAN, process, browser or network operations."""
import json, itertools
from collections import Counter
from pathlib import Path

ROOT = Path('docs')
PLAN = ROOT/'plan'
def read(p):
    return json.loads(p.read_text(encoding='utf8'))
P = read(PLAN/'policy.json')
F = read(PLAN/'cases.json')
R = read(ROOT/'research'/'connectivity.json')
W, H, T = P['watchdog'], P['heartbeat'], P['timers']
C = P['controls']
B = P['modes']['basic']
period = W['period_s']
counts = Counter()
def require(test, explanation):
    if not test:
        raise ValueError(explanation)
def eq(key, case, got, want):
    require(got == want, (key, case, got, want))
    counts[key] += 1

def can_use(status, mode, opens, grants):
    if status in ('ready','weak','strong'):
        return True
    if status in ('uncalibrated','expired'):
        return mode == 'link_only' and C['calibration']['link_only_can_use_uncalibrated']
    if status in ('open','owe','open_metered'):
        if not (opens and 'confirm_open' in grants):
            return False
        if status != 'open_metered':
            return True
        status = 'metered'
    if status in ('metered','unknown_cost'):
        return status in grants
    return False

def select(order, statuses, mode, opens, grants, choices, tried):
    for row in order:
        if choices.get(row,row) in tried:
            continue
        if can_use(statuses[row],mode,opens,grants.get(row,())):
            return row
    return None

def queue(change):
    defaults=F['queue_defaults']
    q={**defaults,**change}
    if q.get('stop'):
        return None
    rows={**defaults['rows'],**change.get('rows',{})}
    return select(q['order'],rows,q['mode'],'allow_open' in q['permits'],
                  q['grants'],q['choice_ids'],q['tried_choices'])

def evidence(signals):
    s=set(signals)
    if 'old_generation' in s: return 'discard'
    if 'portal' in s: return 'sign_in'
    if 'partial' in s: return 'partial'
    if 'ok' in s: return 'verified' if s <= {'ok','skip'} else 'partial'
    if s == {'timeout'} and len(signals)==C['primary_origins']: return 'path_miss'
    return 'unknown'

def portal(flags):
    f=set(flags)
    if 'basic' in f and not B['portal_login']: return 'disabled'
    if 'online' in f: return 'verify_only'
    if 'eligible' not in f or ('boot' in f and 'machine' not in f): return 'hold'
    if f-{'eligible','boot','machine'}: return 'hold'
    return 'submit_once'

def outside(flags):
    f=set(flags)
    if 'off' in f or not {'evaluated','egress'} <= f: return 'silent'
    if 'critical' in f:
        return 'failure' if 'can_fail' in f and 'spent' not in f else 'silent'
    return 'success'

def offer(change):
    rule=P['selection']['manual_named_offer']
    earlier={k:1 for k in rule['bound_to']}
    earlier.update(reason=change.get('reason','uncertain_current_path'),target='annex')
    now={**earlier,**change}
    if earlier['reason'] not in rule['holds_releasable']: return None
    if now.get('stop') or now.get('spent') or not now.get('eligible',True): return None
    if 'reason_now' in now: now['reason']=now['reason_now']
    if any(now[k]!=earlier[k] for k in rule['bound_to']): return None
    return now['target']

def discovery(flags):
    f=set(flags)
    if 'manual' in f: return 'hold'
    if 'permission_denied' in f: return 'unknown'
    if 'recovered' in f: return 'verify'
    if 'fresh_absent' in f: return 'queue'
    if 'fresh_present' in f:
        return 'grace_'+str(T['unexplained_grace_if_opted_s']) if 'opt_in' in f else 'hold'
    if 'scan_limit' in f: return 'defer'
    return 'unknown'

def handoff(chapters):
    choices=['A','B','C']
    joins=[]
    for i,seq in enumerate(chapters):
        require(i==len(joins),('invented association',chapters))
        n=0
        status='waiting'
        for event in seq:
            n=n+1 if event=='P' else 0
            if event=='V': status='verified'
            elif event in 'UT': status='hold'
            elif n==C['path_misses_for_switch']:
                if len(joins)+1 < len(choices):
                    joins.append(choices[len(joins)+1])
                    status='dispatched'
                else: status='none'
                break
            else: status='waiting'
    return dict(joins=joins,status=status)

def timeline(slots, options=None):
    o=options or {}
    radio=o.get('radio_quota',W['max_per_rolling_24h']['radio'])
    device=o.get('device_quota',W['max_per_rolling_24h']['device'])
    votes=path=stable=0
    last=None
    spent=restored=terminal=False
    R3=[]; R6=[]; fall=[]
    for k,x in enumerate(slots,1):
        stable=stable+1 if x=='V' else 0
        if stable and (stable-1)*period >= W['stability_required_for_new_incident_s']:
            spent=restored=terminal=False
        path=path+1 if x=='P' else 0
        if path==C['path_misses_for_switch'] and not fall and not o.get('veto'):
            fall.append(k)
        solo=(x=='S' and o.get('solo',W['single_pc']['default_enabled']))
        live=((x in ('D','L') or solo) and not o.get('basic') and not o.get('veto') and
              k<o.get('withdraw_at',1000) and not terminal)
        votes=(votes+1 if x==last else 1) if live else 0
        last=x
        if votes==W['local_misses_for_radio'] and radio and not spent:
            R3.append(k)
            radio-=1
            spent=True
            restored=o.get('restore',True)
            terminal=not restored
        elif votes==W['local_misses_for_device_restart'] and restored and device:
            R6.append(k)
            device-=1
            terminal=True
    return dict(cycle=R3,restart=R6,fallback=fall)

def named():
    for key,fn,arg in [('queue',queue,'change'),('evidence',evidence,'signals'),
         ('outside',outside,'flags'),('portal',portal,'flags'),('handoffs',handoff,'by_association'),
         ('offers',offer,'at_click'),('discovery',discovery,'flags')]:
        for c in F[key]:
            eq(key,c['id'],fn(c[arg]),c['want'])
    for c in F['timelines']:
        eq('timelines',c['id'],timeline(c['slots'],c['options']),c['want'])
    for c in R['replay']['examples']:
        t=timeline(c['slots'])
        actual=[[s*period for s in t[k]] for k in ('cycle','restart','fallback')]
        eq('earlier_nominal_examples',c['id'],actual,
           [c[k] for k in ('radio_s','restart_s','fallback_s')])

def sweep_queues():
    labels=('a','b','c')
    orders=list(itertools.permutations(labels))
    statuses=('ready','weak','strong','open','owe','metered','unknown_cost',
              'open_metered','expired','uncalibrated','auth_denied','unsaved','disabled')
    # Independent table of eligibility bit requirements. Bits are global open,
    # exact entry confirmation, metered, unknown cost and link-only mode.
    needs=dict(ready=0,weak=0,strong=0,open=3,owe=3,metered=4,
               unknown_cost=8,open_metered=7,expired=16,uncalibrated=16)
    for flags in range(32):
        # Vary grants between adjacent candidates. Never transfer a row grant.
        masks={k:((flags&17) | ((flags+(i*6))&14)) for i,k in enumerate(labels)}
        grants={k:{v for bit,v in [(2,'confirm_open'),(4,'metered'),(8,'unknown_cost')]
                   if masks[k]&bit} for k in labels}
        mode='link_only' if flags&16 else 'verified'
        for combo in itertools.product(statuses,repeat=3):
            rows=dict(zip(labels,combo))
            allowed=[k for k in labels if rows[k] in needs and
                     masks[k]&needs[rows[k]]==needs[rows[k]]]
            for order in orders:
                actual=select(order,rows,mode,bool(flags&1),grants,{},{})
                oracle=min(allowed,key=order.index) if allowed else None
                eq('ordered_queue_grid',(flags,order,combo),actual,oracle)

def sweep_runs():
    # Eight slots are too short to fit 3 faults, 3 good observations, then 3 faults.
    # A first substring search is therefore a separate oracle for these fixtures.
    for seq in itertools.product('LDPUV',repeat=8):
        seq=''.join(seq)
        def ends(*patterns):
            pos=[seq.index(s)+len(s) for s in patterns if s in seq]
            return [min(pos)] if pos else []
        want=dict(cycle=ends('LLL','DDD'),restart=ends('LLLLLL','DDDDDD'),fallback=ends('PP'))
        eq('eight_slots',seq,timeline(seq),want)
        want.update(cycle=[],restart=[])
        eq('basic_eight_slots',seq,timeline(seq,{'basic':True}),want)

def driver(first_offset, op_seconds, interrupted=False):
    trigger=T['link_grace_s']
    expiry=trigger+T['attention_after_first_failure_s']
    issued=[trigger]  # First join and immediate terminal event at second 8. It does not vote.
    commands=[]; peak=1; events=[]
    def spend(t):
        nonlocal peak
        require(t<expiry,'late spend')
        used=sum(t-T['join_window_s']<q<=t for q in issued)
        require(used<T['join_max_rolling'],('join quota',t,issued))
        issued.append(t)
        peak=max(peak,used+1)
    for slot in range(6):
        start=trigger+first_offset+slot*period
        if start>=expiry: break
        spend(start)
        finish=start+op_seconds
        if op_seconds>=T['join_deadline_s'] or finish>=expiry: break
        events.append('L')
        t=timeline(''.join(events))
        if t['cycle']==[slot+1]:
            commands.append(('radio',finish))
            if interrupted: break
            # Restoration confirmed one second before deadline, then one non-voting rejoin.
            retry=finish+W['radio_pair_deadline_s']-1
            spend(retry)
            require(retry+op_seconds < start+period,'overlapping operation')
        if t['restart']==[slot+1]:
            commands.append(('restart',finish))
            break
    return dict(actions=commands,joins=issued,peak=peak,attention=expiry)

def timed():
    for phase in range(1,121):
        for duration in (1,10,19):
            x=driver(phase,duration)
            predicted=[('radio',8+phase+240+duration),('restart',8+phase+600+duration)]
            eq('driver_phases',(phase,duration),x['actions'],predicted)
            eq('driver_spend_shape',(phase,duration),
               (len(x['joins']),x['peak']<=3,x['attention']), (8,True,908))
            z=driver(phase,duration,True)
            eq('restore_uncertain',(phase,duration),z['actions'],predicted[:1])
        eq('late_result',phase,driver(phase,20)['actions'],[])
    # Separate, explicitly timed checks for limits and never-automatic downgrades.
    for second in range(0,301):
        measurements=[0,2,3]
        used=sum(second-T['join_window_s']<a<=second for a in measurements)
        eq('rolling_budget_after_3',second,used<T['join_max_rolling'],second<3 or second>=120)
    for day in range(34):
        left=min(0,2)+C['calibration']['max_age_days']-day
        phase='expired' if left<=0 else 'warn' if left<=C['calibration']['warn_before_last_standby_expiry_days'] else 'ready'
        eq('standby_days',day,phase,'ready' if day<23 else 'warn' if day<30 else 'expired')
    eq('nominal_alert','receiver grace',H['period_s']+H['example_grace_s'],300)


def one_refresh(age, approved, alone, two_fresh, spent, outstanding, allowance):
    rule=P['selection']['same_profile_refresh']
    return bool(approved and alone and two_fresh and not outstanding and allowance and
                age>=T['failed_active_path_cooldown_s'] and spent<rule['max_per_incident'])

def more():
    # Exercise dispatch edges. These model events, not callback thread interleavings.
    for s in (0,1,8,60,120,240,299,300,301,600):
        for mask in range(64):
            bits=[(mask>>k)&1 for k in range(6)]
            eq('same_current_guard',(s,mask),one_refresh(s,*bits),s>=300 and mask==39)
    for remaining in range(61):
        for delay in range(7):
            stale=True
            scan_at=remaining if stale else None
            fresh=delay<T['scan_deadline_s']
            ready=max(T['link_grace_s'],scan_at+delay) if fresh else None
            eq('scan_cooldown',(remaining,delay),ready,
               max(8,remaining+delay) if delay<4 else None)
    # Simulate a proposal in a mutable queue, then one dispatch and one owner stop.
    # The cancellation event is explicit. Late OS outcomes are reconciled separately.
    for events in itertools.permutations(('move','dispatch','pause','remove')):
        order=['B','C']
        paused=False
        issued=[]
        for e in events:
            if e=='move':
                order.sort(reverse=True)
            if e=='remove' and 'B' in order:
                order.remove('B')
            if e=='pause':
                paused=True
            if e=='dispatch' and not paused and order:
                issued.append(order[0])
        pos=events.index('dispatch')
        expected=[] if events.index('pause')<pos else (
            ['C'] if min(events.index('move'),events.index('remove'))<pos else ['B'])
        eq('revision_order',events,issued,expected)
    # Offset zero means an outage just before a due round. No early negative vote.
    for phase in range(period):
        for last_elapsed in (1,6,12):
            due=phase+(C['path_misses_for_switch']-1)*period+last_elapsed
            eq('two_vote_deadline',(phase,last_elapsed),due,phase+120+last_elapsed)
    # Shared rolling action ledger. Count only reservations strictly inside the window.
    for now in (0,1,3599,3600,3601):
        for count in range(4):
            charged=sum(now-3600<t<=now for t in [0]*count)
            eq('portal_hour',(now,count),charged<P['portal']['max_submissions_per_rolling_hour'],
               count<2 or now>=3600)

def main():
    require(not any(B[k] for k in ('radio_cycle','device_restart','pre_sign_in',
        'external_heartbeat','portal_browser','portal_login','router_control')),'v0.1 boundary')
    require(period==C['period_s']==H['period_s']==120,'period')
    named()
    sweep_queues()
    sweep_runs()
    timed()
    more()
    print(json.dumps(dict(scope="Offline finite decision checks. No application, OS or site tested.",
        comparisons=sum(counts.values()),by_group=dict(counts),mismatches=0,
        sample_driver_seconds=driver(112,1),interrupted_before_restore=driver(112,1,True)),indent=2))
if __name__=='__main__': main()
~~~
