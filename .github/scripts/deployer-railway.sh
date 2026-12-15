#!/usr/bin/env bash
# Demande à Railway le déploiement du site pour un commit précis.
#
# Railway met en attente (« Needs approval ») les déploiements déclenchés par
# un commit du bot, qui n'est pas membre du projet Railway. Les workflows qui
# commitent sur main (publication de la base, release) appellent donc ce
# script avec un jeton de PROJET Railway limité à l'environnement production
# (secret RAILWAY_TOKEN). Sans jeton : simple avertissement, le déploiement
# attend une approbation dans le tableau de bord.
#
# Entrées (variables d'environnement) : RAILWAY_TOKEN, COMMIT.
set -euo pipefail

SERVICE=b535a916-ae91-4b99-998e-5631b93c9f5e
ENVIRONNEMENT=b2512ce6-07ef-49f8-bba9-d2f2f3b858d1

if [ -z "${RAILWAY_TOKEN:-}" ]; then
  echo "::warning::Secret RAILWAY_TOKEN absent : déploiement du site à approuver dans Railway (voir docs/base-reputation.md)"
  exit 0
fi
if [[ ! "${COMMIT:-}" =~ ^[0-9a-f]{40}$ ]]; then
  echo "::error::Commit à déployer invalide"
  exit 1
fi

requete="$(SERVICE="$SERVICE" ENVIRONNEMENT="$ENVIRONNEMENT" python3 -c 'import json,os;print(json.dumps({"query":"mutation($s:String!,$e:String!,$c:String){serviceInstanceDeployV2(serviceId:$s,environmentId:$e,commitSha:$c)}","variables":{"s":os.environ["SERVICE"],"e":os.environ["ENVIRONNEMENT"],"c":os.environ["COMMIT"]}}))')"
reponse="$(curl -sS --fail-with-body --max-time 60 https://backboard.railway.com/graphql/v2 \
  -H "Content-Type: application/json" -H "Project-Access-Token: ${RAILWAY_TOKEN}" -d "$requete")"
if ! echo "$reponse" | python3 -c 'import json,sys;d=json.load(sys.stdin);sys.exit(0 if (d.get("data") or {}).get("serviceInstanceDeployV2") and not d.get("errors") else 1)'; then
  echo "::error::Railway a refusé le déploiement : $(echo "$reponse" | head -c 500)"
  exit 1
fi
echo "Déploiement Railway demandé pour ${COMMIT:0:12}." | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}"
