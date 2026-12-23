# Sacripants !

Le village prépare sa fête du soir. De 1 à 8 enfants ont une journée, de l'aube au crépuscule,
pour remplir leur carnet de bêtises. À la nuit tombée : remise de prix.

## Demandes

- [x] Clins d'œil : science-fiction, films, jeux vidéo, mangas, années 80 et 90
- [x] Aire de jeux : balançoires, toboggan, tourniquet
- [x] Col enneigé : batailles de boules de neige, luge
- [x] Attraper les autres joueurs et les lancer
- [x] Donner un coup de poing
- [x] Anneau activable : iris, pupitre, signes à trouver sur l'île, grotte cachée derrière
- [x] semantic-release sur le dépôt privé `Wifsimster/sacripants` : v1.0.0 publiée le 23 décembre 2026, téléchargée et jouée à deux
- [x] Quatre images pour donner envie, et la jaquette (`presentation`, `tools/affiche`)
- [x] Menu
- [x] La pêche, à fond
- [x] De meilleurs modèles, un meilleur rendu

## La pêche

- [x] Canne en main (R), lancer dosé, bouchon qui vole pour de bon et accroche ce qu'il touche
- [x] 38 prises dans 7 eaux, avec rang, taille, heure, appât et bancs
- [x] Fausses touches, ferrage, combat au moulinet, copains qui aident
- [x] Fiche de prise, page du carnet avec devinettes, records gardés d'une partie à l'autre
- [x] Bêtises de ligne : chapeau, copain, villageois, gifle au poisson
- [x] Ardoise de Firmin (commande du jour), concours de pêche en défi éclair
- [x] Sons et gestes, robots qui pêchent

Vérifié dans le vrai jeu : la mer, la glace, la fontaine, la grotte, l'ardoise, la gifle, le chapeau du maire, le concours à cinq par le réseau.
Trouvé en jouant : le concours posait tout le monde **dans** les planches du ponton, donc à l'eau. Un essai couvre
maintenant tous les défis éclairs qui déplacent les joueurs.

## Le rendu

- [x] État des lieux : une photo de chaque lieu, à plusieurs heures
- [x] Ciel, horizon et mer au loin : nuages peints, volcan qui fume, îles, voiliers
- [x] Lumière, ombres, végétation, matières : roche en blocs, neige bleutée, pâquerettes, chemins de terre
- [x] Personnages et objets les plus vus : cheveux coiffés, yeux, tenues, sac à dos ; fanions, barque, vélo, marelle…
- [x] Avant et après, à 60 images par seconde avec huit joueurs : 351 en moyenne, 208 dans le pire centième (RTX 4070 Ti SUPER)
- [x] Réglage « Image » : légère, belle, grandiose

Mesuré par les chronomètres de la carte, en 4K : belle 2,3 ms, grandiose 2,5 ms, légère 1,1 ms. Presque tout tient au nombre
de points : la première « légère », qui réduisait l'herbe et les ombres, ne gagnait que 10 %. La 3D y est maintenant calculée
aux deux tiers de l'écran, sous une interface restée nette. Pas essayé sur un vrai petit PC.

## La première publication ratée

La version 1.0.0 n'est pas sortie avec la PR 1. Sans carte graphique, une image prend plus d'une seconde : le jeu se fermait
avant d'avoir écrit ses photos. Et le stockage d'artefacts du compte, partagé entre tous ses dépôts, était plein.
Le jeu attend maintenant ses photos, et le `.zip` passe d'une machine à l'autre par le cache du dépôt.
Deuxième échec, après la PR 3 : la photo du menu était noire, prise avant la fin de la compilation des shaders. Le mode de
vérification attend désormais qu'il n'en reste plus.

## Après la première version

Trouvé en jouant avec le `.zip` publié, sans rien régler, comme quelqu'un qui le découvre :

- [x] Tous les nouveaux venus étaient jumeaux : une tête au hasard au premier lancement
- [x] Tous s'appelaient « Sacripant » : les homonymes reçoivent un numéro
- [x] Les noms et les bulles s'écrivaient par-dessus la fiche du salon
