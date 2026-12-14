# Site de Diwall : fichiers statiques servis par Caddy (VIG-83).
# Image officielle épinglée par empreinte (mise à jour par Dependabot).
FROM caddy:2.10.2-alpine@sha256:4c6e91c6ed0e2fa03efd5b44747b625fec79bc9cd06ac5235a779726618e530d

COPY Caddyfile /etc/caddy/Caddyfile
COPY www /srv

# Utilisateur sans privilège : le port 8080 n'en demande aucun. Caddy peut
# créer ses dossiers de données (vides ici : ni certificat, ni configuration
# sauvegardée) ; on les place dans /tmp, accessible à cet utilisateur.
ENV XDG_DATA_HOME=/tmp/caddy-data XDG_CONFIG_HOME=/tmp/caddy-config
USER 65534:65534
EXPOSE 8080
CMD ["caddy", "run", "--config", "/etc/caddy/Caddyfile", "--adapter", "caddyfile"]
