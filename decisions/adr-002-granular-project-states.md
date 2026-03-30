# ADR-002 — Granular Project States in Dashboard

**Status:** identified
**Date:** 2026-03-26

## Context

Le panel AGS Brain Power affichait les projets de manière binaire (warm/cold/hot via context_tier). C'est trop simpliste pour un vrai dashboard. Un projet a un état beaucoup plus riche : sprint actif, intentions liées, dernière activité, blockers, prochaine action.

## Decision (à valider)

Le dashboard Synapse doit afficher une granularité plus fine :

### État projet enrichi
- **Sprint actif** — quel sprint est en cours, progression (steps done/total)
- **Intentions liées** — active/identified/done, avec status individuel
- **Dernière activité** — dernier commit, dernière session, date
- **Blockers** — alertes visibles si blocker actif
- **Prochaine action** — texte court extrait de l'intention ou du todo
- **Santé deploy** — si déployé (VPS), status du service (pm2/health check)

### Vues possibles
- **Grid view** — cartes projet avec indicateurs visuels (comme le backlog AGS mais enrichi)
- **Detail view** — clic sur un projet = vue détaillée (intentions, commits, sprints, deploy)
- **Timeline view** — activité chronologique cross-projets

### Source de données
- Local : `projets/*.md` + `intentions/*.yml` + git log
- MCP : `brain_workflows()` + `brain_focus()` pour les projets actifs

## Conséquences

- Plus de "warm/cold/hot" comme seule info — on voit le vrai état
- Chaque vue projet est un composant Svelte réutilisable (futur @brain/ui-components)
- Le dashboard Synapse devient plus utile que le panel AGS pour le suivi projets
