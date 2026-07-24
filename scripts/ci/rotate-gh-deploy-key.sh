#!/usr/bin/env bash
# Rotate GitHub deploy key slot for Ultra org → GH_DEPLOY_KEY_<N>
# Usage: rotate-gh-deploy-key.sh <N> [--apply]
#  default: generate + print pubkey + write gitea secret PUT commands
#  --apply: PUT secret via Gitea API (needs ~/.git-credentials git.iot)
set -euo pipefail
SLOT="${1:?slot N required}"
APPLY="${2:-}"
[[ "$SLOT" =~ ^[0-9]+$ ]] || { echo "slot must be integer"; exit 2; }

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
SEC_DIR="${ROOT}/.ci-secrets"
mkdir -p "$SEC_DIR"
chmod 700 "$SEC_DIR"
KEY="${SEC_DIR}/gh_deploy_${SLOT}"
PUB="${KEY}.pub"
if [[ ! -f "$KEY" ]]; then
	ssh-keygen -t ed25519 -N '' -C "gitea-ultra-esp-8266-12f-deploy-${SLOT}" -f "$KEY"
fi
echo "pubkey (add as GitHub deploy key, allow write):"
cat "$PUB"
echo
echo "fingerprint: $(ssh-keygen -lf "$PUB")"
B64=$(base64 -w0 <"$KEY")
SECRET_NAME="GH_DEPLOY_KEY_${SLOT}"
echo "Gitea secret name: ${SECRET_NAME}"
echo "After GitHub accepts key: set Ultra var ESP8266_12F_GH_DEPLOY_SLOT=${SLOT}"

if [[ "$APPLY" != "--apply" ]]; then
	echo "dry-run only · re-run with --apply to PUT secret"
	exit 0
fi

python3 - <<PY
from pathlib import Path
from urllib.parse import unquote
import urllib.request,ssl,json,base64
line=[l for l in Path.home().joinpath('.git-credentials').read_text().splitlines() if 'git.iot' in l][0]
rest=line.split('://',1)[1]; cred,host=rest.rsplit('@',1); user,token=cred.split(':',1); token=unquote(token)
ctx=ssl.create_default_context(); auth='Basic '+base64.b64encode(f'{user}:{token}'.encode()).decode()
name=${SECRET_NAME!r}
data=${B64!r}
body=json.dumps({'data': data}).encode()
req=urllib.request.Request(f'https://{host}/api/v1/orgs/Ultra/actions/secrets/'+name, data=body, method='PUT',
 headers={'Authorization':auth,'Content-Type':'application/json'})
with urllib.request.urlopen(req, context=ctx, timeout=30) as r:
	print('PUT secret', name, r.status)
PY
