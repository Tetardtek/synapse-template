# ADR-001 — Kernel Version Gate + Tier Enforcement

**Status:** identified
**Date:** 2026-03-26

## Context

Synapse est un client BaaS — il parle à des brains qui peuvent être à différentes versions kernel et différents tiers. Sans validation, un brain modifié ou incompatible pourrait causer des comportements imprévisibles ou contourner le tier enforcement.

## Decision (à valider)

Double sécurité au handshake :

1. **Kernel version check** — Synapse déclare un `minKernelVersion` dans son manifest. Au connect, il lit `brain-compose.yml` (local) ou le résultat de `brain_boot()` (MCP) et refuse de se connecter si la version kernel est trop ancienne.

2. **Tier + API key gate** — Les features Synapse sont gatées par tier (free/pro/full). La brain_api_key est validée via le key-server, et le tier retourné détermine quelles vues/actions sont disponibles dans l'app.

3. **Combinaison** — Un brain avec un kernel modifié mais sans clé valide au bon tier ne peut pas accéder aux features gatées. La clé authentifie, le kernel version garantit la compatibilité.

## Conséquences

- Synapse refuse les brains trop anciens avec un message clair ("kernel v0.8 detected, v0.9.2+ required")
- Les features pro/full sont grayed out avec indication du tier requis
- Le tier enforcement est côté client (Synapse) ET côté serveur (MCP) — double barrière
