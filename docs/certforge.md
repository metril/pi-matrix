# HTTPS certificate from CertForge

From OS 0.7.0 the unit serves its web UI and API over HTTPS on port 443. Port 80 only redirects to HTTPS (it still answers `127.0.0.1`, the OS health checks, and everything while the setup hotspot is up).

On first boot the unit makes a self-signed certificate for `<hostname>.local`, `<hostname>` and its own addresses. Replace it with a real one by letting CertForge deliver a certificate to the unit's generic REST API target.

## 1. Create an upload token

Open the unit's web UI, then System, Security. Under "New certificate token" enter a name (for example `CertForge`) and choose "Create token". Copy the secret now; it is shown once. The token can only read, replace and reset the HTTPS certificate: every other endpoint answers 403. Remove it from the same screen at any time.

Via the API (admin token):

```
curl -sk -H "Authorization: Bearer $ADMIN" -H 'Content-Type: application/json' \
  -d '{"name":"CertForge"}' https://pi-matrix.example.com/api/v1/auth/tokens/tls
```

## 2. Make the unit answer to the certificate's name

The certificate must cover at least one name the unit answers to: its hostname, `<hostname>.local`, `<hostname>.<DNS search domain>`, an entry of System, Extra host names (`network.allowed_hosts`), or one of its IP addresses. For `pi-matrix.example.com` add that name under Extra host names first. Otherwise the upload is refused with 422 and the old certificate stays.

## 3. CertForge target settings

Target type: generic REST API.

| Setting | Value |
| --- | --- |
| URL | `https://pi-matrix.example.com/api/v1/system/tls` |
| Header | `Authorization: Bearer {{secret}}` (the token from step 1) |
| CA certificate | the unit's own certificate for the first delivery (below) |

Deploy step:

```
PUT /api/v1/system/tls
Content-Type: application/json

{"fullchain":"{{cert.fullchain}}","key":"{{cert.key}}"}
```

Check step:

```
GET /api/v1/system/tls
```

with `fingerprintPointer` set to `/fingerprint_sha256`. The value is the lowercase hex SHA-256 of the leaf certificate (DER), so CertForge can tell whether the unit already serves the current certificate.

The new certificate applies to new connections at once; no restart. A rejected upload (bad PEM, key does not match, expired, wrong names, body over 64 KiB) changes nothing.

## First delivery

While the unit still has its self-signed certificate, CertForge cannot verify it. Download it from System, Security (copy or download the certificate) or with `GET /api/v1/system/tls/certificate`, and paste it into the target's CA certificate field. After the first delivery the unit serves a certificate from your CA and the field can hold that CA instead.

## Other endpoints

- `GET /api/v1/system/tls` returns `fingerprint_sha256`, `not_after` (RFC 3339), `names`, `self_signed` and `issuer`.
- `DELETE /api/v1/system/tls` goes back to a freshly generated self-signed certificate. The unit also regenerates its self-signed certificate when the hostname changes. A certificate you installed is never replaced automatically.

Files live in `tls/` under the unit's data directory (`fullchain.pem`, `privkey.pem`, mode 0600) and are not part of backups.

## Home Assistant

In the integration's settings (add, Reconfigure or Options, Connection) enable "Use HTTPS" and use the host name from the certificate (for example `pi-matrix.example.com`) as the host. "Verify certificate" checks that name.

With "Verify certificate" off (also for units found by discovery) Home Assistant trusts the unit's certificate on first use: it records the SHA-256 fingerprint at the first connection and from then on accepts only that certificate. When the certificate changes, for example because CertForge replaced the self-signed one, Home Assistant checks whether the new certificate is valid for the configured host name against its trusted authorities; if so, the entry switches to "Verify certificate" by itself. Otherwise a repair issue appears; Reconfigure the entry to trust the new certificate.

Entries made before HTTPS stay on plain HTTP. Once the unit redirects HTTP to HTTPS they stop connecting and a repair issue asks you to reconfigure them with "Use HTTPS". Home Assistant never follows the redirect, so the token is never sent over HTTP twice.
