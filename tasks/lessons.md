# Leçons

- **Montrer tôt, avant de creuser.** La première version (salles de quiz, caméra fixe) a été refusée après beaucoup
  de travail invisible. Règle : une image jouable du cœur du jeu avant toute mécanique profonde.
- **Le mot « jeu » passe avant la liste de fonctions.** La demande parlait de quiz, l'envie était un monde ouvert où
  l'on fait des bêtises. Règle : reformuler l'expérience vécue par la personne qui joue, et la faire valider.
- **Rapier : `grounded` ne suffit pas.** Quand la chute est rapide, le contrôleur dit « en l'air » même posé au sol.
  On lit aussi la normale des contacts.
- **glam doit être la même version partout** (0.33 avec Bevy 0.20 et Rapier 0.36).
- **`bevy_embedded_assets` cherche le dossier `assets` à la racine** : `BEVY_ASSET_PATH` est fixé dans `.cargo/config.toml`.
