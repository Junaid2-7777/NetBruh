# What actually happens before and after Done?

[Observed events](forms.json) · [Behavior study](../form-behavior.md) · [Proposed workflow](../../plan/portal-builder.md)

**Decide which field to fill before considering how to submit.** In both tested channels a plain text field and a password field appeared identical to a Playwright role lookup. On a different synthetic page the input event itself caused local submission. The first observation affects how a field is identified. The second affects when owner permission is needed.

## Results · 31 December 2026

Twenty invented pages in each of two installed Chromium channels. **38 of 40 event traces matched the initial predictions.** Both disagreements concern the same expectation about one password control. A follow-up with two empty fields in separate documents isolated it. The channels share Playwright 1.63.0 and Chromium ancestry. This is one compatibility observation, not two independent browser engines or an accuracy estimate.

| Interaction | Observed in both channels | Decision |
| --- | --- | --- |
| Enter with two submitters | The first button received a click, then the form emitted submit with that button. | Confirm the specific action. A different button may have different effects. |
| Enter with a disabled first button, a second available and a Done hint | Neither click nor submit appeared. | Leave the page to the person. Never substitute the second button. |
| Enter without a button | One text field submitted with no button. Two text fields did nothing, even with the hint. | Bind Enter to a proven field and form structure. |
| Click an external button associated with the form | The page received a submission from the associated button. | The nearest ancestor alone misses legitimate controls. |
| Click Done with a blank required field | The click was followed by invalid. No submit event. | Show validation, preserve the site rules. |
| Click an ordinary button or a custom role | The synthetic pages received only the click. | A label or role alone never establishes what finishes the form. |
| Inspect two identically named buttons or a changed method | The former exposed two matches. The latter had POST on the form and GET on the button. No clicks in either check. | Recheck the effective method and action before disclosing values. |
| Fill on a page designed to finish as the value arrives | The page emitted input, then submit with no explicit final gesture. | Start observation before entry. Never issue a second action. |
| A field replaces itself during input | Input preceded removal and replacement. | Treat the original effect as uncertain even on a visually identical field. |
| Observe an in-place outcome | One page changed from pending to accepted. The old accepted banner and the unresolved pending page retained their original values. | Require a new outcome. Verify the internet separately. |
| Inspect labels and identity | A semantically matched row survived reordering. A placeholder matched twice. Of two inputs only one was visible. | Require a unique editable target, current semantics and the intended purpose. |

The pages ran in fresh tabs in an offline browser context. The guard prevented form transport. A submit event here is local evidence only. No page request, remote response, real redirect, authentication endpoint, site contract, operating-system accessibility client or resulting network access was tested. The examples relate to 16 of the [32 planned cases](../form-behavior.json). They are smaller experiments. None completes a product qualification case.

## The lookup that contradicted the prediction

The [ARIA in HTML table](https://www.w3.org/TR/html-aria/) and [MDN password reference](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/input/password) list no corresponding implicit ARIA role. We predicted zero hits for a generic textbox search. In these builds [Playwright's locator](https://playwright.dev/python/docs/locators) matched the single empty password control and returned the same role snapshot as for a plain text control. Neither had an explicit role. Checking the native input type distinguished them.

The original incorrect prediction remains in the first script and logged as a mismatch in both channels. The subsequent comparison is separate. This is a finding about the test tool on these builds, not a reinterpretation of the standard. The safe operational decision is the same whether a future browser returns zero or one match. A proposed password target must have the confirmed label, native password type, correct form and live identity. A changed type needs owner review.

## Reproduction

Run each self-contained Python block in a scratch folder with the [same prerequisites as the browser cost study](browser.md). Both print only synthetic evidence. The first produces the `original_trial` object. The second produces `follow_up`. Keep the pages inert and offline. Do not supply an external URL, saved browser profile or real data. A changed observation on a newer version calls for review.

### Initial predictions and event sample

~~~python
"""Browser semantics only. Every document is a fixed, invented in-memory example."""
import json
from importlib.metadata import version
from playwright.sync_api import sync_playwright

# fixture tag, related design case, synthetic control(s), gesture, expected local events
CASES=[
 ('enter_default',13,'<input id=x><button id=a>A</button><button id=b>B</button>',
  'enter',['click:a','submit:a']),
 ('enter_disabled',13,'<input id=x enterkeyhint=done><button id=a disabled>A</button><button id=b>B</button>',
  'enter',[]),
 ('enter_single',14,'<input id=x>', 'enter',['submit:none']),
 ('enter_two',15,'<input id=x><input id=y>', 'enter',[]),
 ('required_empty',16,'<input id=x required><button id=a>Done</button>',
  'click',['click:a','invalid:x']),
 ('associated_external',8,'<input id=x></form><button id=a form=f>Done</button><form>',
  'click',['click:a','submit:a']),
 ('ordinary_button',9,'<input id=x><button type=button id=a>Done</button>',
  'click',['click:a']),
 ('aria_button',9,'<input id=x><span role=button id=a>Done</span>',
  'click',['click:a']),
 ('duplicate_action',9,'<button id=a>Done</button><button id=b type=reset>Done</button>',
  'inspect_buttons',['matches:2']),
 ('method_override',10,'<button id=a formmethod=get>Done</button>',
  'inspect_method',['form:post','button:get']),
 ('hint_only',13,'<input id=x enterkeyhint=done><input id=y>',
  'enter',[]),
 ('entry_completes',19,'<input id=x><button id=a>Done</button>',
  'entry',['input:x','submit:none']),
 ('field_replaced',18,'<input id=x><button id=a>Done</button>',
  'replace',['input:x','replaced']),
 ('delayed_result',25,'<input id=x><button id=a>Done</button><output>Pending</output>',
  'delayed',['baseline:Pending','click:a','submit:a','after:Accepted']),
 ('old_banner',32,'<input id=x><button id=a>Done</button><output>Accepted</output>',
  'stale',['baseline:Accepted','click:a','submit:a','after:Accepted']),
 ('no_button_status',26,'<input id=x><button id=a>Done</button><output>Pending</output>',
  'stale',['baseline:Pending','click:a','submit:a','after:Pending']),
 ('label_not_textbox',2,'<label for=x>Example</label><input type=password id=x>',
  'roles',['labels:1','textboxes:0']),
 ('hidden_is_not_visible',4,'<input id=x type=hidden><label>Example<input id=y></label>',
  'visibility',['inputs:2','visible:1']),
 ('duplicate_label',3,'<input placeholder=Example><input placeholder=Example>',
  'placeholders',['placeholders:2']),
 ('fresh_row_order',1,'<label for=x>Example</label><input id=x><label>Group<select id=y></select></label>',
  'order',['first:x','after:x'])
]
HEAD="""<!doctype html><html lang=en><meta charset=utf-8>
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; form-action 'none'; base-uri 'none'">
<form id=f method=post>"""
# Local observers cancel every submission. No input content or request body is collected.
WATCH="""mode=>{
  const f=document.querySelector('#f'), x=document.querySelector('#x');
  const events=window.fixtureEvents=[];
  document.addEventListener('invalid',e=>events.push('invalid:'+e.target.id),true);
  document.addEventListener('click',e=>events.push('click:'+e.target.id),true);
  document.addEventListener('submit',e=>{
    e.preventDefault();
    events.push('submit:'+(e.submitter?.id||'none'));
    if(mode==='delayed')setTimeout(()=>document.querySelector('output').textContent='Accepted',70);
  },true);
  document.addEventListener('input',e=>{
    events.push('input:'+e.target.id);
    if(mode==='entry')f.requestSubmit();
    if(mode==='replace'){x.replaceWith(x.cloneNode());events.push('replaced')}
  },true);
}"""
def fixture(page,html,mode):
    page.set_content(HEAD+html+'</form></html>')
    page.evaluate(WATCH,mode)
    extra=[]
    if mode in ('delayed','stale'):
        extra.append('baseline:'+page.locator('output').inner_text())
    if mode=='enter':
        page.locator('#x').press('Enter')
    elif mode in ('click','delayed','stale'):
        page.locator('#a').click()
    elif mode in ('entry','replace'):
        page.locator('#x').fill('fictional')
    elif mode=='inspect_buttons':
        extra.append('matches:'+str(page.get_by_role('button',name='Done',exact=True).count()))
    elif mode=='inspect_method':
        extra+=['form:'+page.locator('#f').evaluate('f=>f.method'),
                'button:'+page.locator('#a').evaluate('b=>b.formMethod')]
    elif mode=='roles':
        extra+=['labels:'+str(page.get_by_label('Example',exact=True).count()),
                'textboxes:'+str(page.get_by_role('textbox').count())]
    elif mode=='visibility':
        extra+=['inputs:'+str(page.locator('input').count()),
                'visible:'+str(page.locator('input:visible').count())]
    elif mode=='placeholders':
        extra.append('placeholders:'+str(page.get_by_placeholder('Example',exact=True).count()))
    elif mode=='order':
        target=page.get_by_label('Example',exact=True)
        extra.append('first:'+target.get_attribute('id'))
        page.evaluate("()=>document.querySelector('#f').prepend(document.querySelector('#y').parentElement)")
        extra.append('after:'+target.get_attribute('id'))
    else:
        raise ValueError(mode)
    if mode=='delayed':
        page.get_by_text('Accepted',exact=True).wait_for()
    events=extra+page.evaluate('window.fixtureEvents')
    if mode in ('delayed','stale'):
        events.append('after:'+page.locator('output').inner_text())
    return events

def trial(browser):
    ctx=browser.new_context(offline=True,accept_downloads=False,service_workers='block')
    failures=[]
    observations=[]
    ctx.route('**/*',lambda route:route.abort())
    ctx.on('request',lambda req:failures.append('unexpected request'))
    for tag,proposal,body,mode,want in CASES:
        page=ctx.new_page()
        page.set_default_timeout(3000)
        page.on('pageerror',lambda exc:failures.append('document error'))
        try:
            actual=fixture(page,body,mode)
            observations.append(dict(example=tag,related='FORM-%02d'%proposal,
                                     events=actual,matches=(actual==want)))
        finally:
            page.close()
    ctx.close()
    if failures:
        raise RuntimeError(failures)
    return dict(version=browser.version,page_requests=0,script_errors=0,
                matches=sum(x['matches'] for x in observations),observations=observations)
out=dict(scope='Fixed synthetic pages only. No real login, Wi-Fi, outbound page request or product.',
         playwright=version('playwright'),channels={})
with sync_playwright() as pw:
    for name in ('chrome','msedge'):
        b=pw.chromium.launch(channel=name,headless=True,chromium_sandbox=True)
        try:
            out['channels'][name]=trial(b)
        finally:
            b.close()
print(json.dumps(out,indent=2))
~~~

### Matched empty controls

~~~python
"""Cross-check what a role locator matches on two synthetic, empty controls."""
import json
from playwright.sync_api import sync_playwright
from importlib.metadata import version
fixtures=['text','password']
report={}
with sync_playwright() as pw:
    for channel in ['chrome','msedge']:
        browser=pw.chromium.launch(channel=channel,headless=True,chromium_sandbox=True)
        ctx=browser.new_context(offline=True,service_workers='block')
        calls=[]
        ctx.on('request',lambda r:calls.append('unexpected request'))
        ctx.route('**/*',lambda route:route.abort())
        try:
            page=ctx.new_page()
            facts=[]
            for kind in fixtures:
                page.set_content('<label for="x">Example</label><input type="'+kind+'" id="x">')
                by_label=page.get_by_label('Example',exact=True)
                by_role=page.get_by_role('textbox')
                facts.append(dict(input_type=kind,typed_id=by_label.get_attribute('id'),
                    actual_type=by_label.evaluate('el=>el.type'),explicit_role=by_label.get_attribute('role'),
                    matches_by_label=by_label.count(),matches_by_role=by_role.count(),
                    ids_by_role=by_role.evaluate_all('all=>all.map(el=>el.id)'),
                    snapshot=page.locator('body').aria_snapshot()))
            if calls:
                raise RuntimeError(calls)
            report[channel]=dict(version=browser.version,controls=facts)
        finally:
            ctx.close()
            browser.close()
print(json.dumps({'playwright':version('playwright'),'comparison':report},indent=2))
~~~
