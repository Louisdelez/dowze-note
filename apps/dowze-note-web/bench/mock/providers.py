#!/usr/bin/env python3
"""Fournisseurs factices pour les essais de bout en bout de Dowze Note Web contre le serveur local.

* **Stripe** (API + page de paiement de test) : `DOWZE_NOTE_STRIPE_API_BASE=http://127.0.0.1:8096`.
  « Payer (test) » envoie au serveur le webhook `checkout.session.completed` signé avec
  `DOWZE_NOTE_STRIPE_WEBHOOK_SECRET`, puis renvoie vers `success_url` (route https de l'app en
  production, `http://127.0.0.1:8093/billing/success?...` ici).
* **Google Agenda** (OAuth + API v3) : `DOWZE_NOTE_CALENDAR_GOOGLE_AUTH_URL=.../google/authorize`,
  `..._TOKEN_URL=.../google/token`, `DOWZE_NOTE_CALENDAR_GOOGLE_API_BASE=.../google/api`.

Usage : python3 providers.py [port] [serveur Dowze Note] [secret webhook]
"""
import hashlib, hmac, html, json, sys, threading, time, urllib.parse, urllib.request
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

PORT = int(sys.argv[1]) if len(sys.argv) > 1 else 8096
SERVER = sys.argv[2] if len(sys.argv) > 2 else "http://127.0.0.1:8094"
SECRET = sys.argv[3] if len(sys.argv) > 3 else "whsec_test"
BASE = f"http://127.0.0.1:{PORT}"
sessions, lock, counter = {}, threading.Lock(), [0]
log = []

def nid(p):
    with lock:
        counter[0] += 1
        return f"{p}_test_{counter[0]}"

def rfc(ms):
    return time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(ms / 1000))

def events():
    now = int(time.time() * 1000)
    day = now - now % 86_400_000
    soon = now + 4 * 60_000  # carte de rappel : dans 4 minutes
    return [
        {"id": "ev_lecture", "status": "confirmed", "summary": "Cours de chimie organique", "location": "Amphi B",
         "start": {"dateTime": rfc(soon), "timeZone": "UTC"}, "end": {"dateTime": rfc(soon + 75 * 60_000), "timeZone": "UTC"},
         "attendees": [{"email": "moi@example.com", "self": True, "responseStatus": "accepted"}]},
        {"id": "ev_td", "status": "confirmed", "summary": "TD d'analyse", "recurrence": ["RRULE:FREQ=WEEKLY;COUNT=6"],
         "start": {"dateTime": rfc(day + 86_400_000 + 14 * 3_600_000), "timeZone": "UTC"}, "end": {"dateTime": rfc(day + 86_400_000 + 16 * 3_600_000), "timeZone": "UTC"}},
        {"id": "ev_meet", "status": "confirmed", "summary": "Point projet", "hangoutLink": "https://meet.google.com/abc-defg-hij",
         "start": {"dateTime": rfc(day + 2 * 86_400_000 + 10 * 3_600_000)}, "end": {"dateTime": rfc(day + 2 * 86_400_000 + 10 * 3_600_000 + 1_800_000)},
         "attendees": [{"email": "moi@example.com", "self": True, "responseStatus": "accepted"}, {"email": "b@example.com"}, {"email": "c@example.com"}]},
    ]

def webhook(event):
    body = json.dumps(event).encode()
    t = int(time.time())
    sig = hmac.new(SECRET.encode(), f"{t}.".encode() + body, hashlib.sha256).hexdigest()
    req = urllib.request.Request(f"{SERVER}/v1/billing/webhooks/stripe", data=body, method="POST",
                                 headers={"content-type": "application/json", "stripe-signature": f"t={t},v1={sig}"})
    with urllib.request.urlopen(req, timeout=10) as r:
        return r.status

class H(BaseHTTPRequestHandler):
    def _send(self, code, body, ctype="application/json", headers=()):
        b = body if isinstance(body, bytes) else (json.dumps(body) if ctype == "application/json" else body).encode()
        self.send_response(code)
        self.send_header("content-type", ctype)
        self.send_header("content-length", str(len(b)))
        for k, v in headers:
            self.send_header(k, v)
        self.end_headers()
        self.wfile.write(b)

    def _form(self):
        n = int(self.headers.get("content-length") or 0)
        raw = self.rfile.read(n).decode() if n else ""
        return dict(urllib.parse.parse_qsl(raw, keep_blank_values=True))

    def log_message(self, fmt, *args):
        log.append(fmt % args)
        sys.stderr.write("[mock] " + (fmt % args) + "\n")

    def do_GET(self):
        u = urllib.parse.urlparse(self.path)
        q = dict(urllib.parse.parse_qsl(u.query))
        if u.path.startswith("/pay/"):
            s = sessions.get(u.path[5:])
            if not s:
                return self._send(404, "session inconnue", "text/plain")
            page = f"""<!doctype html><meta charset=utf-8><title>Paiement de test</title>
<body style="font:16px system-ui;max-width:420px;margin:60px auto">
<h1>Paiement de test</h1><p>Offre <b>{html.escape(s['metadata[plan]'])}</b> · {html.escape(s['metadata[period]'])}</p>
<p style="color:#777">Prestataire factice (aucun paiement réel).</p>
<form method=post><button id=pay style="font-size:16px;padding:8px 16px">Payer (test)</button></form>
<p><a id=cancel href="{html.escape(s['cancel_url'])}">Annuler</a></p></body>"""
            return self._send(200, page, "text/html; charset=utf-8")
        if u.path == "/portal":
            page = f"""<!doctype html><meta charset=utf-8><title>Portail de test</title><body style="font:16px system-ui;max-width:420px;margin:60px auto">
<h1>Portail client (test)</h1><p><a id=back href="{html.escape(q.get('return', '/'))}">Retour à Dowze Note</a></p></body>"""
            return self._send(200, page, "text/html; charset=utf-8")
        if u.path == "/google/authorize":
            target = q["redirect_uri"] + "?" + urllib.parse.urlencode({"code": "code-" + q.get("state", "")[:8], "state": q.get("state", "")})
            return self._send(302, b"", "text/plain", [("location", target)])
        if u.path == "/google/api/users/me/calendarList/primary":
            return self._send(200, {"id": "etudiant@example.com", "summary": "etudiant@example.com", "timeZone": "Europe/Paris"})
        if u.path == "/google/api/calendars/primary/events":
            if q.get("syncToken"):
                return self._send(200, {"items": [], "nextSyncToken": q["syncToken"]})
            return self._send(200, {"items": events(), "nextSyncToken": "sync-1"})
        if u.path == "/log":
            return self._send(200, log[-200:])
        return self._send(404, {"error": {"message": "inconnu"}})

    def do_POST(self):
        u = urllib.parse.urlparse(self.path)
        f = self._form()
        if u.path == "/v1/customers":
            return self._send(200, {"id": nid("cus"), "email": f.get("email")})
        if u.path == "/v1/checkout/sessions":
            sid = nid("cs")
            sessions[sid] = f
            return self._send(200, {"id": sid, "url": f"{BASE}/pay/{sid}"})
        if u.path == "/v1/billing_portal/sessions":
            return self._send(200, {"id": nid("bps"), "url": f"{BASE}/portal?" + urllib.parse.urlencode({"return": f.get("return_url", "")})})
        if u.path.startswith("/pay/"):
            sid = u.path[5:]
            s = sessions.get(sid)
            if not s:
                return self._send(404, "session inconnue", "text/plain")
            sub = nid("sub")
            ev = {"id": nid("evt"), "type": "checkout.session.completed", "created": int(time.time()),
                  "data": {"object": {"id": sid, "object": "checkout.session", "mode": s.get("mode"), "customer": s.get("customer"),
                                      "client_reference_id": s.get("client_reference_id"), "subscription": sub,
                                      "metadata": {"plan": s.get("metadata[plan]"), "period": s.get("metadata[period]"), "user_id": s.get("metadata[user_id]")}}}}
            st = webhook(ev)
            sys.stderr.write(f"[mock] webhook checkout.session.completed → {st}\n")
            target = s["success_url"].replace("{CHECKOUT_SESSION_ID}", sid)
            return self._send(303, b"", "text/plain", [("location", target)])
        if u.path == "/google/token":
            g = f.get("grant_type")
            body = {"access_token": nid("ya29"), "expires_in": 3600, "token_type": "Bearer",
                    "scope": "openid email https://www.googleapis.com/auth/calendar.readonly"}
            if g == "authorization_code":
                body["refresh_token"] = "g-refresh-1"
            return self._send(200, body)
        if u.path == "/google/revoke":
            return self._send(200, {})
        return self._send(404, {"error": {"message": "inconnu"}})

if __name__ == "__main__":
    print(f"fournisseurs factices sur {BASE} (serveur {SERVER})", flush=True)
    ThreadingHTTPServer(("127.0.0.1", PORT), H).serve_forever()
