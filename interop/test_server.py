# /// script
# requires-python = ">=3.13"
# dependencies = [
#     "scim2-tester[httpx2,testing]==0.6.6",
#     "scim2-client==0.14.1",
#     "scim2-models==0.12.7",
# ]
# ///

import json
import subprocess
from collections.abc import Iterator
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
from threading import Thread
from urllib.parse import parse_qsl, unquote, urlsplit

import httpx2
import pytest
from scim2_client.engines.httpx2 import SyncSCIMClient
from scim2_tester import Status
from scim2_tester.testing import ScimServerContract

ROOT = Path(__file__).resolve().parent


@pytest.fixture
def scim_client() -> Iterator[SyncSCIMClient]:
    class Handler(BaseHTTPRequestHandler):
        timeout = 5

        def dispatch(self) -> None:
            length = int(self.headers.get("Content-Length", "0"))
            if not 0 <= length <= 1024 * 1024 or "Transfer-Encoding" in self.headers:
                self.send_error(413)
                return
            url = urlsplit(self.path)
            request = {
                "method": self.command,
                "path": unquote(url.path),
                "query": parse_qsl(url.query, keep_blank_values=True),
                "body": self.rfile.read(length).decode(),
            }
            assert reader is not None and writer is not None
            print(json.dumps(request), file=writer, flush=True)
            status, body, header = json.loads(reader.readline())
            self.send_response(status)
            if header is not None:
                self.send_header(*header)
            if status != 204:
                self.send_header("Content-Type", "application/scim+json")
            self.end_headers()
            if status != 204:
                self.wfile.write(json.dumps(body).encode())

        do_GET = do_POST = do_PUT = do_PATCH = do_DELETE = dispatch

    with HTTPServer(("127.0.0.1", 0), Handler) as server:
        base = f"http://127.0.0.1:{server.server_port}"
        with subprocess.Popen(
            [ROOT / "target/debug/scimera-interop", base],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            text=True,
            encoding="utf-8",
        ) as worker:
            writer, reader = worker.stdin, worker.stdout
            thread = Thread(target=server.serve_forever)
            thread.start()
            try:
                with httpx2.Client(base_url=base, trust_env=False) as client:
                    yield SyncSCIMClient(client)
            finally:
                server.shutdown()
                thread.join()
                assert writer is not None
                writer.close()
                assert worker.wait(timeout=5) == 0


ISSUES = "https://github.com/salasebas/scimera/issues"
ENTERPRISE = "urn:ietf:params:scim:schemas:extension:enterprise:2.0:User"
MIXED_SEARCH = (Status.ERROR, f"{ISSUES}/92")
NESTED_SCHEMAS = (Status.ERROR, f"{ISSUES}/133 (nested schemas, RFC 7643 §4.3)")
BARE_URN = (Status.ERROR, f"{ISSUES}/133 (no attribute name, RFC 7644 §3.10)")


class TestScimera(ScimServerContract):
    seed = 133
    expected_results = {
        ("Group", "search_with_attributes", "members"): MIXED_SEARCH,
        ("Group", "search_with_excluded_attributes", "members"): MIXED_SEARCH,
        ("User", "check_add_attribute", ENTERPRISE): NESTED_SCHEMAS,
        ("User", "check_remove_attribute", ENTERPRISE): BARE_URN,
        ("User", "check_replace_attribute", ENTERPRISE): NESTED_SCHEMAS,
    }


if __name__ == "__main__":
    subprocess.run(
        ["cargo", "build", "--locked", "--target-dir", "target"], cwd=ROOT, check=True
    )
    warnings = "error::scim2_tester.testing.ScimDeviationWarning"
    raise SystemExit(pytest.main([__file__, "-q", "-W", warnings]))
