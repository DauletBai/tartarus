"""Exercise the funded work offer through the local Rust service and a disposable database."""
import argparse
from concurrent.futures import ThreadPoolExecutor
from datetime import date, datetime, timedelta, timezone
import hashlib
import os
from html.parser import HTMLParser
from pathlib import Path
import secrets
import subprocess
from urllib.error import HTTPError
from urllib.parse import urlencode
from urllib.request import Request, urlopen

from exercise import ROOT, isolated_database, uid
from scenario_exercise import server_client

TREASURY = '00000000-0000-0000-0000-000000000002'


def form(client, path, **fields):
    request = Request(client.base + path, data=urlencode(fields).encode())
    try:
        with urlopen(request, timeout=10) as response:
            assert response.headers['Cache-Control'] == 'no-store'
            return response.status, response.read().decode()
    except HTTPError as error:
        return error.code, error.read().decode()


def grant(client, resident, scope, expires_on=None):
    key = 'qp_' + secrets.token_hex(32)
    fingerprint = hashlib.sha256(key.encode()).hexdigest()
    client.request('/v1/membership', dict(action='set_read_key', resident=resident, scope=scope,
                   expected_generation=0, fingerprint=fingerprint, expires_on=expires_on, authority_ref=uid()), role='registrar')
    return key


def cross_date_trial(client, offer, machine, statement, decision, interactive):
    call = client.request
    original = offer['period']
    target = (date.fromisoformat(original) + timedelta(days=1)).isoformat()
    work = offer['work_ref']
    path = f'/v1/work-offers/{work}/shift-changes'
    change = dict(action='propose', expected_generation=0, start_hour=8, equipment_ref=machine,
                  target_period=target, reason='Move inspection to the following day')
    treasury = call('/v1/accounts/' + TREASURY)
    assert treasury['reserved'] == '150'

    def view(day):
        status, html = form(client,'/resident/statement',period=day,key=statement)
        assert status == 200
        return html

    def decide(generation, choice):
        return form(client,'/resident/work-offers/decision',work_ref=work,key=decision,
                    generation=generation,decision=choice)[0]

    def calendar_view(start=original, role='operator', expected=200, page=1):
        token = client.tokens[role]
        status, html = form(client, '/operator/calendar', key=token, start=start, page=page)
        assert status == expected, (status, html[:300])
        assert token not in html
        return html

    def trial_booking(day, expected):
        probe = dict(offer,description='Calendar availability check',work_ref=uid(),period=day,schedule=dict(start_hour=8,equipment_ref=machine))
        call('/v1/work-offers',probe,expected=expected)
        if expected == 200:
            call(f"/v1/work-offers/{probe['work_ref']}/resolve",dict(action='withdraw'))

    for kind, resource in [('equipment',machine),('specialist',offer['resident'])]:
        if not interactive:
            call(path,change,expected=409)
        call('/v1/work-capacity-days',dict(kind=kind,resource_ref=resource,period=target,
             label='Inspection bench' if kind=='equipment' else 'Pump technician',start_hour=8,end_hour=20))
    if not interactive:
        call(path,dict(change,target_period='2026-02-30'),expected=400)
        call(path,dict(change,start_hour=21),expected=409)
        call(path,change)
        assert decide(1,'decline') == 200
        trial_booking(target,200)
        trial_booking(original,409)
        change['expected_generation'] = 1
    receipt = call(path,change,key='next-day-offer')
    generation = receipt['generation']
    assert call(path,change,key='next-day-offer') == receipt
    for day in (original,target):
        page = view(day)
        assert all(x in page for x in ('Proposed shift', original+' · 08:00', target+' · 08:00'))
        trial_booking(day,409)
    assert call('/v1/accounts/' + TREASURY) == treasury
    if not interactive:
        denied = calendar_view(role='observer', expected=403)
        assert 'Pump technician' not in denied
        calendar_view(start='2026-02-30', expected=400)
        assert 'No declared resource windows' in calendar_view(start='2000-01-01')
        calendar_html = calendar_view()
        assert calendar_html.count('<strong>Accepted</strong>') == 2
        assert calendar_html.count('<strong>Proposed</strong>') == 2
        assert 'Calendar availability check' not in calendar_html
        assert '14:00–20:00' in calendar_html
        # Exercise page boundaries with identical display labels on a separate week.
        future = (date.fromisoformat(target) + timedelta(days=14)).isoformat()
        resource_ids = sorted(uid() for _ in range(49))
        for resource in resource_ids:
            call('/v1/work-capacity-days', dict(kind='equipment',resource_ref=resource,
                 period=future,label='Storage bench',start_hour=0,end_hour=24))
        first = calendar_view(start=future)
        second = calendar_view(start=future,page=2)
        assert first.count('<h3>Storage bench</h3>') == 48 and resource_ids[-1] not in first
        assert resource_ids[-1] in second and second.count('<h3>Storage bench</h3>') == 1
        assert '00:00–24:00' in second and 'More resource windows follow' not in second
    if interactive:
        print(f'Operator calendar: {client.base}/operator/calendar\nOperator key: {client.tokens["operator"]}\n'
              f'Open {client.base}/resident/statement\nOriginal date (UTC): {original}\nProposed date (UTC): {target}'
              f'\nStatement key: {statement}\nPersonal work decision key: {decision}',flush=True)
        input('Compare the dated bookings, accept or keep your shift, then press Enter: ')
        if 'Proposed shift' in view(original):
            print('No decision recorded. Both calendar holds remain in this trial.')
            return
        chosen = target if offer['description'] in view(target) else original
    else:
        outage = '/v1/equipment-outages/' + uid()
        affected = call(outage,dict(action='report',equipment_ref=machine,period=target,
                        start_hour=8,end_hour=10,reason='Inspection overlap'))
        assert affected['affected_at_report'] == [work] and decide(generation,'accept') == 409
        assert view(original).count('Equipment unavailable') == 1
        second_outage = '/v1/equipment-outages/' + uid()
        call(second_outage,dict(action='report',equipment_ref=machine,period=target,
             start_hour=9,end_hour=16,reason='Calibration check'))
        html = calendar_view(start=target)
        assert html.count('<strong>Outage</strong>') == 2 and '16:00–20:00' in html
        call(second_outage,dict(action='restore',reason='Calibration complete'))
        call(outage,dict(action='restore',reason='Inspection finished'))
        assert decide(generation,'accept') == decide(generation,'accept') == 200
        chosen = target
        html = calendar_view(start=target)
        assert '<strong>Outage</strong>' not in html and '<strong>Proposed</strong>' not in html
        assert '14:00–20:00' in html and html.count('<strong>Accepted</strong>') == 2
        assert '07:00–22:00' in calendar_view()
        trial_booking(original,200)
        trial_booking(target,409)
        # Omitted target on the next proposal uses the newly accepted date.
        followup = dict(change,expected_generation=generation,start_hour=12)
        del followup['target_period']
        call(path,followup)
        assert target+' · 12:00' in view(target)
        call(path,dict(action='withdraw', generation=generation+1))
    other = original if chosen == target else target
    if chosen == target:
        assert 'Moved to another date' in view(original) and offer['description']+' · '+target in view(original)
    else:
        assert offer['description'] not in view(target)
    assert call('/v1/accounts/' + TREASURY) == treasury
    confirmation = dict(work_ref=work,resident=offer['resident'],units_per_hour='25',hours=6,
                        expected_revision=0,confirmation_ref=uid())
    call('/v1/work-accruals',dict(confirmation,period=other),expected=409)
    call('/v1/work-accruals',dict(confirmation,period=chosen))
    assert call('/v1/work-payments',dict(work_ref=work,revision=1))['paid'] == '150'
    call(f'/v1/work-offers/{work}/resolve',dict(action='close'))
    assert 'Earned 150 · Paid 150' in view(chosen) and 'Earned 150 · Paid 150' not in view(other)
    assert '<strong>100</strong> units' in view(original) and '<strong>100</strong> units' not in view(target)
    assert call('/v1/accounts/' + TREASURY)['reserved'] == '0'
    print(f'Work recorded on {chosen}: 150 paid once. Original daily provision: 100.',flush=True)
    if interactive:
        input('Reopen the chosen date to see the payment. Press Enter to stop: ')


class SlotForm(HTMLParser):
    def __init__(self, html):
        super().__init__()
        self.hidden = {}
        self.starts = []
        self.in_start_select = False
        self.feed(html)

    def handle_starttag(self, tag, attrs):
        fields = dict(attrs)
        if tag == 'input' and fields.get('type') == 'hidden':
            self.hidden[fields['name']] = fields['value']
        if tag == 'select':
            self.in_start_select = fields.get('name') == 'start'
        if tag == 'option' and self.in_start_select:
            self.starts.append(int(fields['value']))

    def handle_endtag(self, tag):
        if tag == 'select':
            self.in_start_select = False


def planner_trial(client, offer, machine, statement, decision, interactive):
    day = offer['period']
    target = (date.fromisoformat(day) + timedelta(days=1)).isoformat()
    call = client.request
    key = client.tokens['operator']
    alternate = uid()
    for kind, ref, label, opening, closing in (
        ('specialist', offer['resident'], 'Pump technician', 7, 22),
        ('equipment', machine, 'Mobile pump test bench', 8, 21),
        ('equipment', alternate, 'Reserve pump test bench', 10, 20),
    ):
        call('/v1/work-capacity-days',dict(kind=kind,resource_ref=ref,period=target,
             label=label,start_hour=opening,end_hour=closing))
    def outage(start, end):
        route = '/v1/equipment-outages/' + uid()
        call(route,dict(action='report',equipment_ref=machine,period=target,
                        start_hour=start,end_hour=end,reason='Scheduled inspection'))
        return route
    outage(8,15)
    if interactive:
        print(f'Operator calendar: {client.base}/operator/calendar\nOriginal date: {day}\n'
              f'Proposed date: {target}\nOperator key: {key}\n'
              f'Resident statement: {client.base}/resident/statement\nStatement key: {statement}\n'
              f'Personal decision key: {decision}', flush=True)
        input('Find a start from the accepted specialist shift and propose it. Review it as the resident. Press Enter to stop: ')
        return

    def calendar():
        status, html = form(client,'/operator/calendar',key=key,start=day,page=1)
        assert status == 200 and key not in html
        return html

    def search(selected_day=target, selected_machine='', credential=key, expected=200):
        status, html = form(client,'/operator/calendar/slots',key=credential,work_ref=offer['work_ref'],
                            day=selected_day,machine=selected_machine)
        assert status == expected and credential not in html
        return SlotForm(html)

    def submit(fields, credential=key, expected=200):
        status, html = form(client,'/operator/calendar/proposals',key=credential,**fields)
        assert status == expected and credential not in html
        return html

    def pending(credential=key, page=1, expected=200, **filters):
        status, html = form(client,'/operator/calendar/pending',key=credential,page=page,**filters)
        assert status == expected and credential not in html
        return html

    def withdraw(fields, credential=key):
        status, html = form(client,'/operator/calendar/withdraw',key=credential,**fields)
        assert credential not in html
        return status, html

    balance = call('/v1/accounts/' + TREASURY)
    assert 'Review pending shift changes' in calendar()
    assert 'No pending changes on this page' in pending()
    pending(page=0, expected=400)
    assert 'Plan a shift change' in calendar()
    search(credential=client.tokens['observer'],expected=403)
    search(selected_machine='invalid',expected=400)
    assert not search(selected_machine=uid()).starts
    assert not search(selected_day='2000-01-01').starts
    assert search(selected_day=day).starts == list(range(9,17))
    assert search(selected_machine=alternate).starts == list(range(10,15))
    # An unrelated specialist commitment leaves too little continuous time on the alternate machine.
    probe = dict(offer,work_ref=uid(),period=target,max_hours=2,schedule=dict(start_hour=14))
    call('/v1/work-offers',probe)
    assert not search(selected_machine=alternate).starts
    call('/v1/work-offers/'+probe['work_ref']+'/resolve',dict(action='withdraw'))
    options = search()
    assert options.starts == [15] and options.hidden['machine'] == machine
    proposal = dict(options.hidden,start=15,reason='Use the test bench after inspection')
    submit(proposal,credential=client.tokens['observer'],expected=403)
    stale = outage(16,17)
    assert 'Time no longer available' in submit(proposal,expected=409)
    assert not search().starts
    call(stale,dict(action='restore',reason='Inspection completed'))
    assert search().starts == [15]
    assert 'Proposal recorded' in submit(proposal)
    assert submit(proposal) == submit(proposal)
    assert 'Plan a shift change' not in calendar()
    search(expected=409)
    assert call('/v1/accounts/' + TREASURY) == balance
    status, html = form(client,'/resident/statement',key=statement,period=target)
    assert status == 200 and target+' · 15:00–21:00 UTC' in html and proposal['reason'] in html
    # The existing 08:00–15:00 outage touches the proposed start but does not overlap it.
    assert 'Equipment outage' not in pending()
    filtered = dict(outages_only='true')
    assert 'Confirm withdrawal' not in pending(**filtered)
    assert 'value="true" selected' in pending(**filtered)
    original_report = '/v1/equipment-outages/' + uid()
    call(original_report,dict(action='report',equipment_ref=machine,period=day,
                              start_hour=9,end_hour=10,reason='Original bench inspection'))
    assert offer['description'] in pending(**filtered)
    unrelated_report = '/v1/equipment-outages/' + uid()
    call(unrelated_report,dict(action='report',equipment_ref=alternate,period=target,
                               start_hour=16,end_hour=17,reason='Other bench inspection'))
    first_report = outage(15,17)
    second_report = outage(16,18)
    original_card, proposed_card = pending().split('<h3>Proposed shift</h3>')
    assert '09:00–10:00 UTC · Original bench inspection' in original_card
    assert 'Scheduled inspection' not in original_card and 'Original bench inspection' not in proposed_card
    assert all(span in proposed_card for span in ('15:00–17:00 UTC · Scheduled inspection',
                                                  '16:00–18:00 UTC · Scheduled inspection'))
    assert 'Other bench inspection' not in proposed_card
    call(first_report,dict(action='restore',reason='First inspection completed'))
    remaining = pending()
    assert '15:00–17:00 UTC · Scheduled inspection' not in remaining
    assert '16:00–18:00 UTC · Scheduled inspection' in remaining
    call(original_report,dict(action='restore',reason='Original inspection completed'))
    assert offer['description'] in pending(**filtered)
    for route in (second_report,unrelated_report):
        call(route,dict(action='restore',reason='Inspection completed'))
    assert 'No pending changes with equipment outages on this page' in pending(**filtered)
    assert offer['description'] not in pending(credential=client.tokens['observer'],expected=403,**filtered)
    listed = pending()
    assert 'Equipment outage' not in listed
    assert all(part in listed for part in (offer['description'],day+' · 08:00–14:00 UTC',
                                          target+' · 15:00–21:00 UTC',proposal['reason']))
    assert listed.count('Confirm withdrawal') == 1 and 'Confirm withdrawal' not in pending(page=2)
    assert proposal['reason'] not in pending(credential=client.tokens['observer'],expected=403)
    fields = SlotForm(listed).hidden
    assert fields == dict(work_ref=offer['work_ref'],generation='1')
    assert withdraw(fields,credential=client.tokens['observer'])[0] == 403
    assert withdraw(dict(fields,generation=0))[0] == 400
    receipt = withdraw(fields)
    assert receipt[0] == 200 and 'Proposal withdrawn' in receipt[1]
    assert withdraw(fields) == receipt
    assert 'No pending changes on this page' in pending() and search().starts == [15]
    assert call('/v1/accounts/' + TREASURY) == balance
    status, original = form(client,'/resident/statement',key=statement,period=day)
    assert status == 200 and 'Last shift change · withdrawn' in original
    assert form(client,'/resident/work-offers/decision',key=decision,work_ref=offer['work_ref'],
                generation=1,decision='accept')[0] == 409

    def propose_again():
        submit(dict(search().hidden,start=15,reason=proposal['reason']))
        return SlotForm(pending()).hidden

    newer = propose_again()
    assert newer['generation'] == '2' and withdraw(fields) == receipt
    assert SlotForm(pending()).hidden == newer
    # The operator and resident race on the same proposal. Either decision releases the alternative.
    with ThreadPoolExecutor(max_workers=2) as pool:
        operator = pool.submit(withdraw,newer)
        resident = pool.submit(form,client,'/resident/work-offers/decision',key=decision,**newer,decision='decline')
        assert sorted((operator.result()[0],resident.result()[0])) == [200,409]
    assert 'No pending changes on this page' in pending()
    final = propose_again()
    choice = dict(**final,decision='accept')
    assert form(client,'/resident/work-offers/decision',key=decision,**choice)[0] == 200
    assert withdraw(final)[0] == 409 and 'No pending changes on this page' in pending()
    submit(dict(proposal,request_id=uid()),expected=409)
    call('/v1/work-accruals',dict(work_ref=offer['work_ref'],resident=offer['resident'],
         period=target,hours=6,units_per_hour='25',expected_revision=0,confirmation_ref=uid()))
    assert call('/v1/work-payments',dict(work_ref=offer['work_ref'],revision=1))['paid'] == '150'
    search(expected=409)
    # A shift without a machine can keep that arrangement or propose a specific replacement.
    solo = dict(offer,work_ref=uid(),max_hours=1,schedule=dict(start_hour=7))
    call('/v1/work-offers',solo)
    assert form(client,'/resident/work-offers/decision',key=decision,work_ref=solo['work_ref'],decision='accept')[0] == 200
    def solo_options(machine_id):
        status, html = form(client,'/operator/calendar/slots',key=key,work_ref=solo['work_ref'],
                            day=target,machine=machine_id)
        assert status == 200
        return SlotForm(html)
    alone = solo_options('')
    assert 7 in alone.starts and 'machine' not in alone.hidden
    alternative = solo_options(alternate)
    assert alternative.hidden['machine'] == alternate and alternative.starts == list(range(10,15))
    submit(dict(alternative.hidden,start=10,reason='Use the reserve bench'))
    assert form(client,'/resident/work-offers/decision',key=decision,work_ref=solo['work_ref'],
                generation=1,decision='decline')[0] == 200
    assert solo_options('').starts == alone.starts
    # Fill one page with unaffected proposals before the single affected proposal.
    for index in range(25):
        period = (date.fromisoformat(target) + timedelta(days=index + 1)).isoformat()
        window = dict(period=period,start_hour=8,end_hour=11)
        call('/v1/work-capacity-days',dict(window,kind='specialist',resource_ref=offer['resident'],label='Technician'))
        schedule = dict(start_hour=8)
        if index == 24:
            call('/v1/work-capacity-days',dict(window,kind='equipment',resource_ref=machine,label='Inspection bench'))
            schedule['equipment_ref'] = machine
        work = uid()
        call('/v1/work-offers',dict(offer,period=period,work_ref=work,max_hours=1,units_per_hour='1',schedule=schedule))
        assert form(client,'/resident/work-offers/decision',work_ref=work,key=decision,decision='accept')[0] == 200
        call(f'/v1/work-offers/{work}/shift-changes',dict(action='propose',expected_generation=0,
             equipment_ref=schedule.get('equipment_ref'),start_hour=9,reason='Start an hour later'))
    call('/v1/equipment-outages/' + uid(),dict(action='report',equipment_ref=machine,period=period,
         start_hour=9,end_hour=10,reason='Final date inspection'))
    assert work not in pending() and work in pending(page=2)
    affected = pending(**filtered)
    assert work in affected and affected.count('Confirm withdrawal') == 1
    assert 'More proposals follow' not in affected and 'Confirm withdrawal' not in pending(page=2,**filtered)
    print('PASS: calendar slot selection, outage filtering before pagination, consent and single funded payment.')


def run(url, interactive, reschedule=False, next_day=False, plan_shift=False):
    registrar = 'qr_' + secrets.token_hex(32)
    fingerprint = hashlib.sha256(registrar.encode()).hexdigest()
    pg_bin = Path(os.environ.get('PG_BIN', '/opt/homebrew/opt/postgresql@16/bin'))
    subprocess.run([pg_bin / 'psql', '-X', url, '-v', 'ON_ERROR_STOP=1', '-c',
                    f"INSERT INTO membership_registrars VALUES ('AA',decode('{fingerprint}','hex'))"],
                   check=True, stdout=subprocess.DEVNULL)
    resident, assignment = uid(), uid()
    day = datetime.now(timezone.utc).date().isoformat()
    with server_client(url, registrar, observer=True) as client:
        call = client.request
        call('/v1/membership', dict(action='enroll', resident=resident, accepted_rules='qazna-standing-v1',
             acceptance_ref=uid()), role='registrar')
        statement = grant(client, resident, 'personal_statement')
        decision = grant(client, resident, 'work_decision')
        call('/v1/allocations', dict(treasury=TREASURY, resident=resident, period=day, category='food',
                                    amount='100', basis='Daily provision'))
        terms = dict(work_ref=assignment, resident=resident, period=day, units_per_hour='25')
        offer = dict(terms, max_hours=6, description='Service the irrigation pump')
        machine = uid()
        def calendar(kind, ref, label, start, end):
            body = dict(kind=kind, resource_ref=ref, period=day, label=label, start_hour=start, end_hour=end)
            return call('/v1/work-capacity-days', body)

        calendar('specialist', resident, 'Pump technician', 7, 22)
        calendar('equipment', machine, 'Mobile pump test bench', 8, 22)
        schedule = dict(start_hour=8, equipment_ref=machine)
        scheduled = dict(offer, schedule=schedule)
        assert call('/v1/work-offers', scheduled, key='publish')['reserved'] == '150'
        assert call('/v1/work-offers', scheduled, key='publish')['reserved'] == '150'

        def report(outage, equipment, start, end, **options):
            return call('/v1/equipment-outages/' + outage, dict(action='report', equipment_ref=equipment,
                        period=day, start_hour=start, end_hour=end, reason='Pressure gauge inspection'), **options)

        def restore(outage, **options):
            return call('/v1/equipment-outages/' + outage, dict(action='restore', reason='Bench released after inspection'), **options)

        def accounts(balance, reserved, own):
            treasury = call('/v1/accounts/' + TREASURY)
            assert (int(treasury['balance']), int(treasury['reserved']), int(treasury['available'])) == (
                balance, reserved, balance-reserved)
            assert int(call('/v1/accounts/' + resident)['balance']) == own

        def view():
            status, html = form(client, '/resident/statement', period=day, key=statement)
            assert status == 200 and statement not in html and decision not in html
            return html

        def choose(key, choice, work=assignment):
            return form(client, '/resident/work-offers/decision', work_ref=work, key=key, decision=choice)[0]

        def confirm(hours, revision, expected=200):
            return call('/v1/work-accruals', dict(terms, hours=hours, expected_revision=revision,
                        confirmation_ref=uid()), expected=expected)

        accounts(900, 150, 100)
        assert offer['description'] in view() and 'Status: offered' in view()
        assert 'Budget 150 · Still reserved 150' in view()
        assert '08:00–14:00 UTC' in view() and 'Mobile pump test bench' in view()
        confirm(4, 0, expected=409)
        assert choose(statement, 'accept') == 403
        if not interactive and not (next_day or plan_shift):
            outage = uid()
            history = f'/v1/work-capacity-days/{machine}/{day}/outages'
            report(outage, machine, 9, 11, role='observer', expected=403)
            call(history,role='observer',expected=403)
            assert 'outage_conflict' in report(outage,machine,7,9,expected=409)
            assert 'invalid_request' in report(outage,machine,9,9,expected=400)
            affected = report(outage,machine,9,11,key='equipment-down')
            assert affected['affected_at_report'] == [assignment]
            assert report(outage,machine,9,11,key='equipment-down') == affected
            assert choose(decision,'accept') == 409 and 'Equipment unavailable' in view()
            overlap = uid()
            report(overlap,machine,10,12)
            restore(outage,key='equipment-up')
            assert restore(outage,key='equipment-up')['state'] == 'restored'
            assert 'outage_conflict' in restore(outage,expected=409)
            assert choose(decision,'accept') == 409
            restore(overlap)
            assert len(call(history)['outages']) == 2
            assert all(row['restoration_reason'] for row in call(history)['outages'])
            accounts(900,150,100)
            expires = (datetime.now(timezone.utc).date() + timedelta(days=1)).isoformat()
            representative = grant(client, resident, 'representative_statement', expires)
            status, html = form(client, '/resident/statement', key=representative, period=day)
            assert status == 200 and offer['description'] in html and 'Accept offer' not in html
            assert choose(representative, 'accept') == 403
            other = uid()
            call('/v1/membership', dict(action='enroll', resident=other, accepted_rules='qazna-standing-v1',
                                        acceptance_ref=uid()), role='registrar')
            other_key = grant(client, other, 'work_decision')
            assert choose(other_key, 'accept') == 403
        if interactive and not (reschedule or next_day or plan_shift):
            print(f'Open {client.base}/resident/statement\nDate (UTC): {day}\nStatement key: {statement}\n'
                  f'Personal work decision key: {decision}', flush=True)
            input('View the offer and accept or decline in the browser, then press Enter here: ')
            if 'Status: declined' in view():
                accounts(900, 0, 100)
                print('Offer declined. The full 150-unit reserve was released.')
                return
            if 'Status: accepted' not in view():
                print('No offer accepted. Ending this disposable session.')
                return
        else:
            assert choose(decision, 'accept') == 200
        assert choose(decision, 'accept') == 200
        assert choose(decision, 'decline') == 409
        call(f'/v1/work-offers/{assignment}/resolve', dict(action='withdraw'), expected=409)
        if plan_shift:
            planner_trial(client, offer, machine, statement, decision, interactive)
            return
        if next_day:
            cross_date_trial(client, offer, machine, statement, decision, interactive)
            return
        if not interactive or reschedule:
            alternate = uid()
            calendar('equipment', alternate, 'Reserve pump test bench', 8, 22)
            path = f'/v1/work-offers/{assignment}/shift-changes'
            def propose(generation, start=12, equipment=alternate, expected=200, key=None):
                return call(path, dict(action='propose', expected_generation=generation, start_hour=start,
                            equipment_ref=equipment, reason='Maintenance on the original bench'), key=key, expected=expected)

            def respond(generation, choice, credential=decision):
                return form(client, '/resident/work-offers/decision', work_ref=assignment,
                            key=credential, decision=choice, generation=generation)[0]

            def probe(start, expected, who=resident, equipment=None):
                slot = dict(start_hour=start, equipment_ref=equipment)
                offer_ref = uid()
                result = call('/v1/work-offers', dict(offer, work_ref=offer_ref, resident=who,
                              max_hours=1, schedule=slot), expected=expected)
                if expected == 200:
                    call(f'/v1/work-offers/{offer_ref}/resolve', dict(action='withdraw'))
                return result

            original_outage = uid()
            assert report(original_outage,machine,9,11)['affected_at_report'] == [assignment]
            assert 'Equipment unavailable' in view()
            receipt = propose(0,key='move-shift')
            assert propose(0,key='move-shift') == receipt and receipt['generation'] == 1
            assert all(item in view() for item in ('08:00–14:00 UTC','12:00–18:00 UTC','Reserve pump test bench',
                                                   'Accept new shift','Keep current shift'))
            accounts(900,150,100)
            if interactive:
                print(f'Open {client.base}/resident/statement\nDate (UTC): {day}\nStatement key: {statement}\n'
                      f'Personal work decision key: {decision}', flush=True)
                input('Review both schedules and accept or keep the current shift. Then press Enter: ')
                if 'Accept new shift' in view():
                    print('The proposal is still pending. Ending this disposable session.')
                    return
                restore(original_outage)
                print('Original bench released after inspection.')
                print('Current booking: ' + ('12:00–18:00' if '12:00–18:00 UTC' in view() else '08:00–14:00') + ' UTC.')
            else:
                alternate_outage = uid()
                assert report(alternate_outage,alternate,16,19)['affected_at_report'] == [assignment]
                assert respond(1,'accept') == 409 and view().count('Equipment unavailable') == 2
                assert 'equipment_outage' in probe(18,409,equipment=alternate)
                probe(19,200,equipment=alternate)
                restore(alternate_outage)
                assert respond(1,'accept',statement) == 403
                assert respond(1,'accept',representative) == 403
                assert respond(1,'accept',other_key) == 403
                assert 'specialist_unavailable' in probe(16,409)
                assert 'equipment_unavailable' in probe(16,409,other,alternate)
                assert respond(1,'decline') == respond(1,'decline') == 200
                assert respond(1,'accept') == 409 and 'Last shift change · declined' in view()
                probe(16,200)
                assert 'specialist_unavailable' in probe(9,409)
                assert 'shift_change_conflict' in propose(0,expected=409)
                propose(1)
                call(path,dict(action='withdraw',generation=2))
                assert respond(2,'accept') == 409 and 'Last shift change · withdrawn' in view()
                assert 'equipment_unavailable' in propose(2,equipment=uid(),expected=409)
                propose(2)
                assert respond(3,'accept') == respond(3,'accept') == 200
                assert '08:00–14:00 UTC' not in view() and '12:00–18:00 UTC' in view()
                probe(9,200)
                assert 'equipment_unavailable' in probe(16,409,other,alternate)
                accounts(900,150,100)
                assert 'equipment_outage' in propose(3,8,machine,expected=409)
                restore(original_outage)
                propose(3,8,machine)
                assert respond(4,'accept') == 200
                # Two simultaneous proposals based on the same generation have one winner.
                def race(start):
                    try:
                        return propose(4,start=start)['generation']
                    except AssertionError as error:
                        route,status,_,body = error.args[0]
                        assert route == path and status == 409 and 'shift_change_conflict' in body
                        return None
                with ThreadPoolExecutor(max_workers=2) as pool:
                    assert [g for g in pool.map(race,(12,13)) if g] == [5]
            accounts(900,150,100)
        confirm(7, 0, expected=409)
        confirm(4, 0)
        if not interactive:
            assert respond(5,'accept') == 409 and 'Proposed shift' not in view()
            probe(16,200)
            assert 'shift_change_conflict' in propose(5,expected=409)
            print('PASS: resident consent, stale decisions, concurrent proposals and single funded reserve.')
        accounts(900, 150, 100)
        call('/v1/work-reserves', dict(work_ref=assignment, revision=1), expected=409)
        call(f'/v1/work-offers/{assignment}/resolve', dict(action='close'), expected=409)
        first = call('/v1/work-payments', dict(work_ref=assignment, revision=1), key='first-pay')
        assert first['paid'] == '100'
        accounts(800, 50, 200)
        confirm(6, 1)
        assert call('/v1/work-payments', dict(work_ref=assignment, revision=2))['paid'] == '50'
        assert call('/v1/work-payments', dict(work_ref=assignment, revision=1), key='first-pay') == first
        call(f'/v1/work-offers/{assignment}/resolve', dict(action='close'))
        confirm(5, 2, expected=409)
        accounts(750, 0, 250)
        assert 'Earned 150 · Paid 150 · Reserved 0' in view() and 'Status: closed' in view()
        print('Offer: 150 reserved. Paid: 100 + 50. Basic provision: 100. Resident balance: 250.', flush=True)
        if interactive:
            input('Reopen the daily statement to view the payments. Press Enter to stop: ')
            return

        # Only one of two simultaneous 600-unit commitments fits the remaining 750.
        def try_offer(work):
            try:
                return call('/v1/work-offers', dict(offer, work_ref=work, units_per_hour='100'))
            except AssertionError as err:
                path, status, _, body = err.args[0]
                assert path == '/v1/work-offers' and status == 409 and 'insufficient_funds' in body
                return None
        with ThreadPoolExecutor(max_workers=2) as pool:
            results = list(pool.map(try_offer, [uid(), uid()]))
        funded, = [r['work_ref'] for r in results if r is not None]
        accounts(750, 600, 250)
        assert choose(decision, 'decline', funded) == 200
        accounts(750, 0, 250)
        surplus = uid()
        call('/v1/work-offers', dict(offer, work_ref=surplus))
        assert choose(decision, 'accept', surplus) == 200
        call('/v1/work-accruals', dict(terms, work_ref=surplus, hours=2, expected_revision=0, confirmation_ref=uid()))
        call('/v1/work-payments', dict(work_ref=surplus, revision=1))
        accounts(700, 100, 300)
        call(f'/v1/work-offers/{surplus}/resolve', dict(action='close'))
        accounts(700, 0, 300)
        withdrawn = uid()
        call('/v1/work-offers', dict(offer, work_ref=withdrawn))
        call(f'/v1/work-offers/{withdrawn}/resolve', dict(action='withdraw'))
        assert choose(decision, 'accept', withdrawn) == 409
        accounts(700, 0, 300)
        # Closed shifts remain in the calendar; the same six hours cannot be sold again.
        def book(start, duration, who=resident, equipment=machine, expected=200, work=None):
            return call('/v1/work-offers', dict(offer, work_ref=work or uid(), resident=who,
                        max_hours=duration, schedule=dict(start_hour=start, equipment_ref=equipment)), expected=expected)

        calendar('specialist', other, 'Second technician', 7, 22)
        assert 'specialist_unavailable' in book(10, 1, equipment=None, expected=409)
        assert 'equipment_unavailable' in book(10, 1, who=other, expected=409)
        assert 'equipment_unavailable' in book(7, 1, who=other, expected=409)
        assert 'specialist_unavailable' in book(6, 1, equipment=None, expected=409)
        assert 'equipment_unavailable' in book(16, 1, equipment=uid(), expected=409)
        assert 'invalid_request' in book(23, 2, expected=400)
        pricey = dict(scheduled, work_ref=uid(), schedule=dict(start_hour=16, equipment_ref=machine),
                      units_per_hour='500')
        assert 'insufficient_funds' in call('/v1/work-offers', pricey, expected=409)
        assert call('/v1/work-offers', dict(pricey, units_per_hour='25'))['reserved'] == '150'
        call(f"/v1/work-offers/{pricey['work_ref']}/resolve", dict(action='withdraw'))
        accounts(700, 0, 300)

        # Either the outage prevents booking or its receipt names the committed job.
        outage, candidate = uid(), uid()
        def race_booking():
            try:
                book(19, 2, work=candidate)
                return True
            except AssertionError as error:
                path, status, _, body = error.args[0]
                assert path == '/v1/work-offers' and status == 409 and 'equipment_outage' in body
                return False
        with ThreadPoolExecutor(max_workers=2) as pool:
            booking = pool.submit(race_booking)
            interruption = pool.submit(report,outage,machine,20,22)
            booked = booking.result()
            assert interruption.result()['affected_at_report'] == ([candidate] if booked else [])
        if booked:
            assert choose(decision,'accept',candidate) == 409
            assert choose(decision,'decline',candidate) == 200
        assert 'equipment_outage' in book(20,1,expected=409)
        restore(outage)
        accounts(700,0,300)
        print('PASS: outage reporting, concurrent booking, overlapping outages and individual restoration.')

        # Two available specialists compete for one free machine at the end of the first shift.
        def simultaneous(who):
            ref = uid()
            try:
                book(14, 2, who=who, work=ref)
            except AssertionError as error:
                path, status, _, body = error.args[0]
                assert path == '/v1/work-offers' and status == 409 and 'equipment_unavailable' in body
                return None
            return ref

        with ThreadPoolExecutor(max_workers=2) as pool:
            winner, = [ref for ref in pool.map(simultaneous, (resident, other)) if ref]
        accounts(700, 50, 300)
        call(f'/v1/work-offers/{winner}/resolve', dict(action='withdraw'))
        declined = book(14, 2)['work_ref']
        assert choose(decision, 'decline', declined) == 200
        ref = book(14, 2, who=other)['work_ref']
        call(f'/v1/work-offers/{ref}/resolve', dict(action='withdraw'))
        accounts(700, 0, 300)
        print('PASS: adjacent shifts, concurrent equipment booking, release and closed shift history.')
        call('/v1/membership', dict(action='set_read_key', resident=resident, scope='work_decision',
                                    expected_generation=1, fingerprint=None, authority_ref=uid()), role='registrar')
        assert choose(decision, 'accept') == 403
        assert 'Status: closed' in view()
        print('PASS: competing offers, decline, withdrawal and unused funding reconcile.')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--check', action='store_true', help='run the HTTP and accounting checks')
    mode.add_argument('--serve', action='store_true', help='inspect and decide an offer in your browser')
    scenario = parser.add_mutually_exclusive_group()
    scenario.add_argument('--plan-shift', action='store_true', help='prepare a proposal from the operator calendar')
    scenario.add_argument('--next-day', action='store_true', help='compare shifts on two UTC dates')
    scenario.add_argument('--reschedule', action='store_true', help='start the browser demo with a proposed replacement shift')
    args = parser.parse_args()
    if (args.reschedule or args.next_day or args.plan_shift) and not args.serve:
        parser.error('select --serve to use an interactive scenario')
    if not __debug__:
        parser.error('run with Python assertions enabled')
    if not (ROOT / 'target/debug/qazna').is_file():
        parser.error('build the service with cargo build --locked first')
    with isolated_database() as url:
        run(url, args.serve, args.reschedule, args.next_day, args.plan_shift)
    if args.check:
        with isolated_database() as url:
            run(url, False, next_day=True)
        with isolated_database() as url:
            run(url, False, plan_shift=True)


if __name__ == '__main__':
    main()
