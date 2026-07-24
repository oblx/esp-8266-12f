# CI
Standards: `https://git.iot/Infra/Docs/raw/branch/main/01-network/ci-cd/standards.md` · Kiosk: `…/kiosk-api-guide.md`
## Workflows
| file | trigger | jobs |
|-|-|-|
| `.gitea/workflows/ci.yaml` | push/PR `main` | tree + hardcode + docs gates on `RUNNER_T1` |
| `.gitea/workflows/mirror-github.yaml` | push `main` | git push → GitHub (`.gitea` stripped) |
| `.gitea/workflows/ship.yaml` | tag `ship/esp8266-12f-*` | validate → kiosk remote + T4 local |
Iron law: YAML uses `${{ vars.* }}` + `${{ secrets.* }}` only · fail-closed · no hostnames in YAML.
## Ultra org vars
| name | purpose |
|-|-|
| `RUNNER_T1..T4` | runner labels |
| `GH_SSH_HOST` | git SSH host |
| `ESP8266_12F_GH_REPO` | `owner/name` |
| `ESP8266_12F_GH_BRANCH` | mirror branch |
| `KIOSK_FQDN` | remote kiosk health |
| `KIOSK_API_PORT` | T4 local port |
## Ultra org secrets
| name | purpose |
|-|-|
| `GH_DEPLOY_KEY` | base64 ed25519 private · GitHub write deploy key |
## GitHub one-time
1. Repo `ESP8266_12F_GH_REPO` exists · default branch = var branch
2. **Settings → Deploy keys → Add** · paste pubkey · **Allow write**
3. First push: workflow `mirror-github` or `workflow_dispatch`
