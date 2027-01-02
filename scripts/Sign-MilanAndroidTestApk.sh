#!/usr/bin/env bash
set -euo pipefail
umask 077

if [[ "${GITHUB_ACTIONS:-}" != true || "$(git rev-parse HEAD)" != "${GITHUB_SHA:-}" ]]; then
  echo 'The test signing job requires its exact GitHub Actions source.' >&2
  exit 1
fi
unsigned=${1:?Unsigned APK required}
destination=${2:?Artifact directory required}
tools="${ANDROID_HOME:?Android SDK required}/build-tools/${3:?Build Tools version required}"
abi=${4:-arm64-v8a}
case "$abi" in
  arm64-v8a) package_arch=arm64 ;;
  x86_64) package_arch=x86_64 ;;
  *) echo 'Unsupported test package ABI.' >&2; exit 1 ;;
esac
scratch=$(mktemp -d "${RUNNER_TEMP:?Hosted runner temp required}/milan-apk.XXXXXXXX")
mkdir -p "$destination"
signed="$destination/milan-$package_arch-test-signed.apk"

python3 - "$unsigned" "$abi" <<'PY'
import sys
from zipfile import ZipFile

with ZipFile(sys.argv[1]) as apk:
    native = {name.split("/")[1] for name in apk.namelist() if name.startswith("lib/") and name.endswith(".so")}
    assert native == {sys.argv[2]}
    assert f"lib/{sys.argv[2]}/libmilan_lib.so" in apk.namelist()
PY

keytool -genkeypair -noprompt -keyalg RSA -keysize 2048 -validity 2 \
  -dname 'CN=Milan CI Test' -alias milan-fixture -keystore "$scratch/ci.p12" \
  -storetype PKCS12 -storepass milan-ci-test
"$tools/zipalign" -f -P 16 4 "$unsigned" "$scratch/aligned.apk"
"$tools/apksigner" sign --ks "$scratch/ci.p12" --ks-key-alias milan-fixture \
  --ks-pass pass:milan-ci-test --out "$scratch/signed.apk" "$scratch/aligned.apk"
"$tools/apksigner" verify --verbose "$scratch/signed.apk" > "$destination/signature.txt"
grep -Fq 'Verified using v2 scheme (APK Signature Scheme v2): true' "$destination/signature.txt"
grep -Fq 'Verified using v3 scheme (APK Signature Scheme v3): true' "$destination/signature.txt"
"$tools/zipalign" -c -P 16 4 "$scratch/signed.apk"
mv "$scratch/signed.apk" "$signed"

python3 - "$signed" "$abi" <<'PY' | tee "$destination/android-package.json"
import hashlib
import json
import os
from pathlib import Path
import sys

apk = Path(sys.argv[1])
print(json.dumps({
    "sourceSha": os.environ["GITHUB_SHA"],
    "file": apk.name,
    "sha256": hashlib.sha256(apk.read_bytes()).hexdigest(),
    "bytes": apk.stat().st_size,
    "abi": sys.argv[2],
    "signing": "ephemeral CI test key",
    "signatureSchemesVerified": [2, 3],
    "alignmentKiB": 16,
}))
PY
