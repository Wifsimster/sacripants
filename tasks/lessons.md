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
