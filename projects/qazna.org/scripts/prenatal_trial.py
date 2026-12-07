"""Verify durable maternal credits with independent CLI processes on a disposable ledger."""
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import subprocess
from urllib.parse import urlencode
from uuid import uuid4

ROOT = Path(__file__).resolve().parents[1]


def check_prenatal(pg, sock):
    name = "qazna_prenatal_demo"
    conn = ["-h", str(sock), "-U", "qazna"]
    subprocess.run([pg("createdb"), *conn, name], check=True)
    env = dict(os.environ, DATABASE_URL=f"postgresql://qazna@localhost/{name}?" + urlencode({"host": str(sock)}))
    binary = str(ROOT / "target/debug/qazna")
    subprocess.run([binary, "migrate"], env=env, check=True)
    psql = [pg("psql"), *conn, "-d", name, "-XAtq", "-v", "ON_ERROR_STOP=1"]
    subprocess.run([*psql, "-f", str(ROOT / "fixtures/demo.sql")], check=True)

    def sql(query):
        return subprocess.check_output(psql, input=query, text=True).strip()

    def run(action, ok=True):
        result = subprocess.run([binary, "prenatal"], env=env, input=json.dumps(action),
                                text=True, capture_output=True, timeout=20)
        if ok:
            assert result.returncode == 0, result.stderr
            return json.loads(result.stdout)
        assert result.returncode != 0

    mother = "00000000-0000-0000-0000-000000000003"
    reg = dict(action="register", episode=str(uuid4()), mother=mother,
               registered_on="2024-02-28", daily_units="30")
    def balance():
        return int(sql(f"SELECT balance FROM account_totals WHERE id='{mother}'"))

    assert run(reg)["posted_days"] == 1 and balance() == 30
    assert run(reg)["posted_days"] == 0
    run(dict(reg, daily_units="31"), False)
    run(dict(reg, episode=str(uuid4())), False)
    assert run(dict(action="settle_all", through="2024-02-27"))["posted_days"] == 0
    catch_up = dict(action="settle_all", through="2024-03-01")
    with ThreadPoolExecutor(2) as pool:
        results = list(pool.map(run, [catch_up, catch_up]))
    assert sum(r["posted_days"] for r in results) == 2 and balance() == 90
    assert sql("SELECT string_agg(due_on::text,',' ORDER BY due_on) FROM prenatal_payments") == "2024-02-28,2024-02-29,2024-03-01"
    close = dict(action="close", episode=reg["episode"], first_day_outside="2024-03-02")
    assert run(close)["posted_days_requiring_reconciliation"] == 0
    assert run(close)["closed"]
    assert run(dict(catch_up, through="2024-04-01"))["posted_days"] == 0
    assert balance() == 90
    run(dict(close, first_day_outside="2024-03-01"), False)
    reg2 = dict(reg, episode=str(uuid4()), registered_on="2025-01-01", daily_units="500")
    assert run(reg2)["posted_days"] == 1
    short = run(dict(action="settle", episode=reg2["episode"], through="2025-01-02"))
    assert short["first_unfunded_day"] == "2025-01-02" and balance() == 590
    # Existing units circulate back to the treasury. A fresh process resumes on the unpaid day.
    transfer = uuid4()
    sql(f"""BEGIN;
        INSERT INTO journal_transactions(id,idempotency_key,kind,request) VALUES ('{transfer}','trial-circulation','transfer','{{}}');
        INSERT INTO postings SELECT '{transfer}',id,120 FROM accounts WHERE kind='treasury'
          UNION ALL SELECT '{transfer}'::uuid,'{mother}'::uuid,-120;
        COMMIT;""")
    assert run(dict(action="settle", episode=reg2["episode"], through="2025-01-02"))["posted_days"] == 1
    assert balance() == 970
    # A delayed closure flags an already settled day and preserves its postings.
    assert run(dict(close, episode=reg2["episode"], first_day_outside="2025-01-02"))["posted_days_requiring_reconciliation"] == 1
    assert run(dict(catch_up, through="2025-01-03"))["posted_days"] == 0
    assert sql("SELECT sum(balance) FROM account_totals") == "0"
    assert sql("SELECT balance FROM account_totals WHERE kind='issuer'") == "-1000"
    print("Prenatal registration, leap-day catch-up, concurrent replay, closure and conservation verified.")

    # A delivery can have two children. Each stable birth record gets its own account.
    child = str(uuid4())
    # A compressed effective-date fixture exercises both sides of majority in a four-day ledger.
    birth = dict(majority_on="2024-03-04", action="birth", episode=reg["episode"], born_on="2024-03-02", child=child, daily_units="4")
    with ThreadPoolExecutor(2) as pool:
        receipts = list(pool.map(run, [birth, birth]))
    assert sum(r["settlement"]["posted_days"] for r in receipts) == 1
    assert all(r["prenatal_days_requiring_reconciliation"] == 0 for r in receipts)
    run(dict(birth, daily_units="5"), False)
    run(dict(birth, majority_on="2024-03-05"), False)
    run(dict(birth, majority_on=birth["born_on"]), False)
    run(dict(birth, child=mother), False)
    twin = str(uuid4())
    assert run(dict(birth, child=twin, daily_units="3"))["settlement"]["posted_days"] == 1
    assert run(dict(catch_up, through="2024-03-01"))["posted_days"] == 0
    assert run(dict(action="child_last_day", child=twin, last_day="2024-03-03"))["posted_days_requiring_reconciliation"] == 0
    revision = dict(action="assess_child", child=child, effective_on="2024-03-03", daily_units="5", basis_ref="test-basket-v2")
    with ThreadPoolExecutor(2) as pool:
        assert len(list(pool.map(run, [revision, revision]))) == 2
    at_majority = dict(revision, effective_on="2024-03-04", daily_units="3", basis_ref="test-basket-v3")
    run(at_majority)
    run(dict(revision, daily_units="6"), False)
    run(dict(revision, effective_on=birth["born_on"]), False)
    with ThreadPoolExecutor(2) as pool:
        batches = list(pool.map(run, [dict(catch_up, through="2024-03-04")] * 2))
    assert sum(r["posted_days"] for r in batches) == 3
    for account, expected in [(child, 3), (twin, 0), (mother, 985)]:
        assert int(sql(f"SELECT balance FROM account_totals WHERE id='{account}'")) == expected
    statement = sql(f"SELECT string_agg(recipient::text,',' ORDER BY due_on) FROM child_payment_statement WHERE child='{child}'")
    assert statement == ','.join([mother, mother, child])
    assert sql("SELECT count(*) FROM child_payment_statement WHERE recipient IS DISTINCT FROM expected_recipient") == "0"
    assert sql(f"SELECT string_agg(units::text || '/' || coalesce(basis_ref,'birth'),',' ORDER BY due_on) FROM child_payment_statement WHERE child='{child}' AND units=assessed_units") == '4/birth,5/test-basket-v2,3/test-basket-v3'
    run(revision)
    run(dict(at_majority, basis_ref="test-basket-other"), False)
    run(dict(revision, child=twin), False)
    last = dict(action="child_last_day", child=child, last_day="2024-03-04")
    run(last)
    run(dict(last, last_day="2024-03-03"), False)

    # A late birth records the overlap; an empty treasury leaves the newborn's right durable.
    late = dict(birth, child=str(uuid4()), episode=reg2["episode"], born_on="2025-01-02", majority_on="2043-01-02", daily_units="15")
    receipt = run(late)
    assert receipt["prenatal_days_requiring_reconciliation"] == 1
    assert receipt["settlement"]["first_unfunded_day"] == late["born_on"]
    batch = run(dict(catch_up, through=late["born_on"]))
    assert batch["unfunded_children"] == 1 and batch["posted_days"] == 0
    transfer = uuid4()
    sql(f"""BEGIN;
        INSERT INTO journal_transactions(id,idempotency_key,kind,request) VALUES ('{transfer}','child-trial-circulation','transfer','{{}}');
        INSERT INTO postings SELECT '{transfer}',id,15 FROM accounts WHERE kind='treasury'
          UNION ALL SELECT '{transfer}'::uuid,'{mother}'::uuid,-15;
        COMMIT;""")
    assert run(dict(catch_up, through=late["born_on"]))["posted_days"] == 1
    assert run(late)["settlement"]["posted_days"] == 0
    assert sql("SELECT sum(balance) FROM account_totals") == "0"
    assert sql("SELECT balance FROM account_totals WHERE kind='issuer'") == "-1000"

    # On an open pregnancy a conflicting child must roll back the proposed closure.
    third = dict(reg, episode=str(uuid4()), registered_on="2025-02-01", daily_units="1")
    run(third)
    third_birth = dict(birth, episode=third["episode"], born_on="2025-02-02", majority_on="2043-02-02", child=mother)
    run(third_birth, False)
    assert sql(f"SELECT count(*) FROM prenatal_closures WHERE episode='{third['episode']}'") == "0"
    assert run(dict(third_birth, child=str(uuid4())))["settlement"]["posted_days"] == 1
    assert run(dict(action="settle", episode=third["episode"], through="2025-02-02"))["posted_days"] == 0
    print("Birth-day transfer, twins, rollback, concurrent catch-up, last living day and late registration verified.")
    legacy = str(uuid4())
    sql(f"""BEGIN;
        INSERT INTO accounts(id,kind) VALUES ('{legacy}','resident');
        INSERT INTO birth_provisions VALUES ('{legacy}','{third["episode"]}','2025-02-02',1);
        COMMIT;""")
    assert run(dict(catch_up, through="2025-02-02"))["missing_majority_dates"] == 1
    restore = dict(third_birth, child=legacy, daily_units="1")
    run(restore)
    assert run(dict(catch_up, through="2025-02-02"))["missing_majority_dates"] == 0
    assert sql(f"SELECT recipient FROM child_payment_statement WHERE child='{legacy}'") == mother
    print("Minority, majority, sibling statements and legacy recipient registration verified.")
