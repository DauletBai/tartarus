"""Exercise family access, recovery and earned-work corrections in the disposable cluster."""
from concurrent.futures import ThreadPoolExecutor
import os
from pathlib import Path
import socket
import subprocess
import time
from urllib.error import HTTPError, URLError
from urllib.parse import urlencode
from urllib.request import Request, urlopen

ROOT = Path(__file__).resolve().parents[1]


def check_households(pg, sock):
    db = "qazna_households_demo"
    connection = ["-h", str(sock), "-U", "qazna"]
    subprocess.run([pg("createdb"), *connection, db], check=True)
    cli = [pg("psql"), *connection, "-d", db, "-XAtq", "-v", "ON_ERROR_STOP=1"]
    subprocess.run([*cli, "-f", str(ROOT / "fixtures/household-trial.sql")], check=True, stdout=subprocess.DEVNULL)

    def sql(query, success=True):
        result = subprocess.run(cli, input=query, text=True, capture_output=True, check=False)
        assert (result.returncode == 0) == success, result.stderr
        return result.stdout.strip()

    a = sql("SELECT household_trial.issue_key('A',0)")
    b = sql("SELECT household_trial.issue_key('B',0)")
    assert len(a) == len(b) == 64 and a != b
    assert sql("SELECT string_agg(hourly_rate::text, ',' ORDER BY id) FROM household_trial.rates") == "3,4,2"
    # New market information can set a future offer without repricing an accepted shift.
    sql("INSERT INTO household_trial.terms VALUES ('eng-later','Engineering','Senior','Study region','Period 2','{6,5,7}')")
    assert sql("SELECT hourly_rate FROM household_trial.rates WHERE id='eng-later'") == "6"
    env = dict(os.environ, DATABASE_URL=f"postgresql://qazna@localhost/{db}?" + urlencode({"host": str(sock)}))
    with socket.socket() as reservation:
        reservation.bind(("127.0.0.1", 0))
        port = reservation.getsockname()[1]
    env["QAZNA_BIND"] = f"127.0.0.1:{port}"

    def read(path, form=None):
        payload = urlencode(form).encode() if form is not None else None
        try:
            response = urlopen(Request(f"http://127.0.0.1:{port}" + path, data=payload), timeout=4)
        except HTTPError as error:
            response = error
        with response:
            assert response.headers.get("Cache-Control") == "no-store"
            assert "Set-Cookie" not in response.headers
            return response.status, response.read().decode()

    def view(key):
        status, body = read("/household", {"key": key})
        assert status == 200 and key not in body
        assert '<nav aria-label="Main navigation">' in body
        return body

    for restart in (False, True):
        with subprocess.Popen([ROOT / "target/debug/qazna", "household-trial"], env=env, stdout=subprocess.DEVNULL) as server:
            try:
                for _ in range(100):
                    assert server.poll() is None, "trial failed to start"
                    try:
                        entry = read("/sign-in")[1]
                        assert 'action="/household"' in entry and "<nav" not in entry
                        break
                    except URLError:
                        time.sleep(.05)
                if restart:
                    assert view(new_key) == corrected and view(b) == initial_b
                    assert read("/household", {"key": a})[0] == 401
                    sql("SELECT household_trial.record_hours('shift-a',2,0,'Shift cancelled on review')")
                    revised = view(new_key)
                    assert "<dt>Total universal provision</dt><dd>110 units</dd>" in revised
                    assert "<dt>Earned work supplement</dt><dd>0 units</dd>" in revised
                    assert "Revision 2: 8 hours" in revised and "Revision 3: 0 hours" in revised
                    assert view(b) == initial_b
                    continue
                initial_a, initial_b = view(a), view(b)
                assert "Learner" in initial_a and "Service operator" not in initial_a
                assert "Adult without an assignment" in initial_b and "Engineer" not in initial_b
                assert "110 units" in initial_a and "90 units" in initial_a and "24 units" in initial_a
                assert "<dt>Total universal provision</dt><dd>140 units</dd>" in initial_b
                assert "<dd>16 units</dd>" in initial_b and "<dd>0 units</dd>" in initial_b
                assert read("/household", {"key": a, "family": "B"})[0] == 422
                assert read("/household?family=B", {"key": a})[1] == initial_a
                assert read("/household", {"key": "0" * 64})[0] == 401
                new_key = sql("SELECT household_trial.issue_key('A',1)")
                assert view(new_key) == initial_a and view(b) == initial_b
                assert read("/household", {"key": a})[0] == 401
                sql("SELECT household_trial.issue_key('A',1)", success=False)
                edit = "SELECT household_trial.record_hours('shift-a',1,8,'Two confirmed hours omitted')"
                with ThreadPoolExecutor(max_workers=2) as pool:
                    assert list(pool.map(sql, [edit, edit])) == ["2", "2"]
                sql("SELECT household_trial.record_hours('shift-a',1,7,'Different correction')", success=False)
                sql("UPDATE household_trial.hours SET confirmed=0 WHERE shift='shift-a'", success=False)
                corrected = view(new_key)
                assert corrected.count("Revision 2:") == 1 and "Revision 1: 6 hours" in corrected
                assert "Revision 2: 8 hours" in corrected and "32 units" in corrected and "24 units" not in corrected
                assert "110 units" in corrected and "90 units" in corrected and view(b) == initial_b
            finally:
                server.terminate()
    print("Verified two household statements, key recovery, market terms and work history across restart.")
