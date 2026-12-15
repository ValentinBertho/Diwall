# Site de Diwall : fichiers statiques servis par Caddy (VIG-83).
# Image officielle épinglée par empreinte (mise à jour par Dependabot).
FROM caddy:2.11.9-alpine@sha256:003a97808e781aa9f7e75cc2f43d34d461099031faf5e20faefb9f61126836f0

COPY Caddyfile /etc/caddy/Caddyfile
COPY www /srv

# Utilisateur sans privilège : le port 8080 n'en demande aucun. Caddy peut
# créer ses dossiers de données (vides ici : ni certificat, ni configuration
# sauvegardée) ; on les place dans /tmp, accessible à cet utilisateur.
ENV XDG_DATA_HOME=/tmp/caddy-data XDG_CONFIG_HOME=/tmp/caddy-config
USER 65534:65534
EXPOSE 8080
CMD ["caddy", "run", "--config", "/etc/caddy/Caddyfile", "--adapter", "caddyfile"]
