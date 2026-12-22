# Sacripants !

Le village prépare sa fête du soir. De 1 à 8 enfants ont une journée, de l'aube au crépuscule,
pour remplir leur carnet de bêtises. À la nuit tombée : remise de prix.

## Demandes

- [ ] Clins d'œil : science-fiction, films, jeux vidéo, mangas, années 80 et 90 (52 prévus)
- [ ] Aire de jeux : balançoires, toboggan, tourniquet
- [ ] Col enneigé : batailles de boules de neige, luge
- [ ] Attraper les autres joueurs et les lancer
- [ ] Donner un coup de poing
- [ ] Anneau activable : iris, pupitre, signes à trouver sur l'île, grotte cachée derrière
- [ ] semantic-release sur un dépôt privé `Wifsimster/sacripants`
- [x] Quatre images pour donner envie, et la jaquette (`presentation`, `tools/affiche`)
- [x] Menu

## Fait

- [x] Modèles de Petit Peuple exportés, et les nouveaux (`tools/models`)
- [x] Île, relief, chemins, végétation, collisions, déplacement (`crates/world`)
- [x] Rendu : matières, herbe, eau, ciel, heure du jour, caméra à la troisième personne
- [x] Personnages animés, captures automatiques (`--shots`, `--teaser`, `--pages`)
- [x] Menu : titre vivant, garnement, carnet, réglages, Minitel, pause

## En cours

- [ ] `crates/game` : la partie côté hôte (villageois, objets, bêtises, activités, défis éclairs, score)
- [ ] Client branché sur la partie : objets, villageois, gestes, bulles, carnet, carte, pupitre
- [ ] `crates/net` : rejoindre avec un code, jusqu'à 8 joueurs
- [ ] Sons et musique, volumes dans les réglages
- [ ] Partie complète jouée par des robots, en local puis par le réseau
- [ ] Relecture, CI, semantic-release, version `.zip`
