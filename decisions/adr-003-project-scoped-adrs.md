# ADR-003 — Project-Scoped ADRs

**Status:** accepted
**Date:** 2026-03-26

## Context

Le brain a ses ADRs dans `profil/decisions/`. Mais Synapse est un projet à part entière avec ses propres décisions architecturales qui ne concernent pas le brain kernel. Mélanger les deux polluerait les ADRs brain.

## Decision

Chaque projet du brain ecosystem peut avoir ses propres ADRs dans `<repo>/decisions/`.

- `brain/profil/decisions/` — ADRs kernel/brain (existant)
- `synapse/decisions/` — ADRs Synapse (ce dossier)
- `<autre-projet>/decisions/` — ADRs projet-spécifiques

Le panel Synapse pourra afficher les ADRs du brain ET les ADRs du projet connecté.

## Conséquences

- Les décisions Synapse sont versionnées avec le code Synapse
- Le brain dashboard (vue ADR) agrège les ADRs de tous les repos si besoin
- Convention de nommage : `adr-NNN-<slug>.md` (même format que le brain)
