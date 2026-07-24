# CI
Standards: `https://git.iot/Infra/Docs/raw/branch/main/01-network/ci-cd/standards.md` · Kiosk: `…/kiosk-api-guide.md`
## Workflows
| file | trigger | jobs |
|-|-|-|
| `.gitea/workflows/ci.yaml` | push/PR `main` | tree + docs gates on `RUNNER_T1` |
| `.gitea/workflows/mirror-github.yaml` | push `main` | git push → GitHub via deploy-key slot |
| `.gitea/workflows/ship.yaml` | tag `ship/esp8266-12f-*` | validate → kiosk remote + T4 local |
Iron law: YAML uses `${{ vars.* }}` + `${{ secrets.* }}` only · fail-closed · no hostnames in YAML.
## Ultra org vars
| name | purpose |
|-|-|
| `RUNNER_T1..T4` | runner labels |
| `GH_SSH_HOST` | git SSH host |
| `ESP8266_12F_GH_REPO` | `owner/name` |
| `ESP8266_12F_GH_BRANCH` | mirror branch |
| `ESP8266_12F_GH_DEPLOY_SLOT` | active key index `1..N` |
| `KIOSK_FQDN` | remote kiosk health |
| `KIOSK_API_PORT` | T4 local port |
## Ultra org secrets
| name | purpose |
|-|-|
| `GH_DEPLOY_KEY_1` | base64 ed25519 private · slot 1 |
| `GH_DEPLOY_KEY_2..N` | rotated slots (create on rotate) |
Active secret = `GH_DEPLOY_KEY_${ESP8266_12F_GH_DEPLOY_SLOT}`. YAML lists slots 1–3; bump var to switch · no YAML edit.
## GitHub one-time
1. Repo `ESP8266_12F_GH_REPO` exists · default branch = var branch
2. **Settings → Deploy keys → Add** · paste `scripts/ci/gh-deploy.pub` (or operator copy of slot pubkey) · **Allow write**
3. First push: workflow `mirror-github` or `workflow_dispatch`
## Rotate deploy key `1→N`
```bash
scripts/ci/rotate-gh-deploy-key.sh <N>   # generates + prints pubkey + PUT secret
# add pubkey on GitHub as new deploy key (write)
# set org var ESP8266_12F_GH_DEPLOY_SLOT=<N>
# remove old GitHub deploy key when green
```
Rotation = new secret value / new slot · **same names in YAML** · SSOT catalog in Infra/Data `gitea-ssot.json`.
