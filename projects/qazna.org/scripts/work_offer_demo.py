"""Exercise the funded work offer through the local Rust service and a disposable database."""
import argparse
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime, timedelta, timezone
import hashlib
import os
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


def run(url, interactive):
    registrar = 'qr_' + secrets.token_hex(32)
    fingerprint = hashlib.sha256(registrar.encode()).hexdigest()
    pg_bin = Path(os.environ.get('PG_BIN', '/opt/homebrew/opt/postgresql@16/bin'))
    subprocess.run([pg_bin / 'psql', '-X', url, '-v', 'ON_ERROR_STOP=1', '-c',
                    f"INSERT INTO membership_registrars VALUES ('AA',decode('{fingerprint}','hex'))"],
                   check=True, stdout=subprocess.DEVNULL)
    resident, assignment = uid(), uid()
    day = datetime.now(timezone.utc).date().isoformat()
    with server_client(url, registrar) as client:
        call = client.request
        call('/v1/membership', dict(action='enroll', resident=resident, accepted_rules='qazna-standing-v1',
             acceptance_ref=uid()), role='registrar')
        statement = grant(client, resident, 'personal_statement')
        decision = grant(client, resident, 'work_decision')
        call('/v1/allocations', dict(treasury=TREASURY, resident=resident, period=day, category='food',
                                    amount='100', basis='Daily provision'))
        terms = dict(work_ref=assignment, resident=resident, period=day, units_per_hour='25')
        offer = dict(terms, max_hours=6, description='Service the irrigation pump')
        assert call('/v1/work-offers', offer, key='publish')['reserved'] == '150'
        assert call('/v1/work-offers', offer, key='publish')['reserved'] == '150'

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
        confirm(4, 0, expected=409)
        assert choose(statement, 'accept') == 403
        if not interactive:
            expires = (datetime.now(timezone.utc).date() + timedelta(days=1)).isoformat()
            representative = grant(client, resident, 'representative_statement', expires)
            status, html = form(client, '/resident/statement', key=representative, period=day)
            assert status == 200 and offer['description'] in html and 'Accept offer' not in html
            assert choose(representative, 'accept') == 403
            other = uid()
            call('/v1/membership', dict(action='enroll', resident=other, accepted_rules='qazna-standing-v1',
                                        acceptance_ref=uid()), role='registrar')
            assert choose(grant(client, other, 'work_decision'), 'accept') == 403
        if interactive:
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
        confirm(7, 0, expected=409)
        confirm(4, 0)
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
    args = parser.parse_args()
    if not __debug__:
        parser.error('run with Python assertions enabled')
    if not (ROOT / 'target/debug/qazna').is_file():
        parser.error('build the service with cargo build --locked first')
    with isolated_database() as url:
        run(url, args.serve)


if __name__ == '__main__':
    main()
