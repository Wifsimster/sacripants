# Leçons

- **Montrer tôt, avant de creuser.** La première version (salles de quiz, caméra fixe) a été refusée après beaucoup
  de travail invisible. Règle : une image jouable du cœur du jeu avant toute mécanique profonde.
- **Le mot « jeu » passe avant la liste de fonctions.** La demande parlait de quiz, l'envie était un monde ouvert où
  l'on fait des bêtises. Règle : reformuler l'expérience vécue par la personne qui joue, et la faire valider.
- **Rapier : `grounded` ne suffit pas.** Quand la chute est rapide, le contrôleur dit « en l'air » même posé au sol.
  On lit aussi la normale des contacts.
- **glam doit être la même version partout** (0.33 avec Bevy 0.20 et Rapier 0.36).
- **`bevy_embedded_assets` cherche le dossier `assets` à la racine** : `BEVY_ASSET_PATH` est fixé dans `.cargo/config.toml`.
- **Un lieu posé sur un ouvrage n'est pas à la hauteur du sol.** Ponton, estrade, toit : demander la hauteur à la
  physique, et vérifier par un essai que les pieds arrivent sur du solide.
- **Une photo où « il ne se passe rien » est un défaut à comprendre**, pas un hasard : le concours de pêche raté
  se voyait déjà sur deux planches de captures.
- **`git ls-files` avant d'effacer un dossier** : un fichier de travail jetable peut avoir des voisins suivis.
- **Les événements de l'hôte arrivent avant l'état.** Un client ne suppose jamais l'inverse.
- **Un nombre reçu du réseau ne sert jamais d'indice sans contrôle** (`game::sane`).
- **Un essai de non-régression doit d'abord échouer** sans la correction.
- **Mesurer avant d'alléger.** La première image « légère » coupait ce qui semblait lourd et ne gagnait presque rien.
  Règle : les temps par passe de la carte graphique d'abord, le réglage ensuite.
- **Attendre un fait, pas une durée.** « 1,5 s suffisent pour écrire la photo » était vrai ici et faux sur la machine de GitHub.
  Et chercher **toutes** les durées du même essai d'un coup : « 4 s suffisent pour voir le menu » était la suivante.
- **Simuler la machine de GitHub avant d'y envoyer 45 minutes de compilation** :
  `WGPU_BACKEND=dx12 WGPU_FORCE_FALLBACK_ADAPTER=1` puis `tools/publication/essai.ps1`.
- **Essayer une version publiée avec un dossier de réglages vide.** Mes essais avaient tous un nom et une tenue : ils
  cachaient ce que voit un nouveau joueur.
- **Un son ne se juge pas à ses chiffres.** Les bruits de pas et la mer calculés avaient le bon niveau et la bonne durée, et ils
  étaient horribles. Règle : pour un bruit du monde réel, partir d'un vrai enregistrement libre de droits.
- **Essayer chaque activité à pied, depuis le sol.** Le toboggan marchait, à condition d'être téléporté en haut : à pied, on
  restait bloqué à trois marches du sommet. Un essai qui accepte « à 50 cm près » avait caché le même défaut une seconde fois.
  Règle : le trajet complet, avec des arrêts, de travers, et à plusieurs cadences.
- **Ce que l'on tient doit dire à quoi il sert.** La pelle et la fusée fonctionnaient, mais rien ne le montrait. Règle : une bulle
  avec le bouton de la souris pour tout objet utilisable.
- **Rien ne s'ouvre à l'écran pendant que quelqu'un joue.** Les essais passent par un bureau caché.
- **Un appui ne sert qu'une fois.** Ce qui répond en premier (la question posée, puis la page, puis les jambes) mange l'appui.
  Et ce qui était déjà tenu quand une page s'ouvre ne compte pas pour elle.
- **Une scène et un défi éclair se marchent dessus.** Un défi qui emmène tout le monde coupait un voyage, et une scène de quatre
  minutes empêchait tout défi. Règle : une scène dit où elle se joue. Sur l'île, le défi l'attend ; au loin, il commence sans elle.
- **Après une téléportation, l'ancienne position arrive encore.** Un tiers de seconde de silence ne suffit pas sur une liaison
  lente : l'hôte ignore ce qui vient de loin tant que le joueur ne s'est pas montré à l'arrivée.
- **Une bulle s'efface au-delà de 34 m.** Une réplique criée depuis le large ne se lit pas sur le ponton : la dire de plus près.
- **Rien ne clignote plus de trois fois par seconde en grand.** Des lampes « qui sautent » au hasard dépassaient la limite, et sur
  toute l'île. Une lumière qui peine baisse en continu, elle ne saute pas.
- **Une valeur de matière libre a peut-être déjà un locataire.** La gerbe de l'anneau reprenait la lueur numéro 4, et les plaques
  de turbo du circuit se sont mises à bouillonner. Chercher tous les usages avant de donner un nouveau sens à un numéro.
- **Un essai qui suit une bête pendant une minute ne donne pas le même trajet partout.** La vérification automatique tourne
  sous Linux, où les sinus n'ont pas le même dernier chiffre : le chat y a fait 10 bonds au lieu de 3, et la limite était à 9.
  Juger l'habitude (la médiane de sept essais aux dés différents), jamais une seule course contre une limite serrée.
- **Un fichier choisi par le joueur est aussi dangereux qu'un message reçu.** `catch_unwind` rattrape une panique, pas une pile qui
  déborde ni une mémoire refusée : les deux ferment le jeu. Règle : avant de confier un fichier à une bibliothèque, chercher ce qui s'y
  rappelle soi-même et quels nombres du fichier y deviennent une taille, puis fabriquer le pire fichier et le lancer dans un processus à part.
- **Mesurer la mémoire d'une bibliothèque, ne pas la déduire de son code.** La relecture disait 4 Go, la mesure 68 : la première borne
  prévue n'aurait pas suffi.
- **Une échelle négative montre l'envers.** Le moteur ne retourne pas le sens des faces : un modèle en miroir perd ses couches du dessus.
  Tourner une pièce symétrique, ou dessiner les deux côtés.
- **« Loin » se mesure depuis la caméra, pas depuis ce qu'elle suit d'habitude.** Pendant un plan imposé, le joueur peut attendre à l'autre
  bout de l'île, et tout ce qui se règle sur lui disparaît de l'image. Après un changement de ce qui se voit, refaire `--teaser`.
- **Un installateur s'essaie avec ses fenêtres.** En silencieux (`/qn`), Windows saute le point de restauration, la dernière page et le
  lancement du jeu : tout passait, et deux des trois défauts étaient justement là.
