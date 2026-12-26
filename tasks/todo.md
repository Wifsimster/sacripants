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
- [x] semantic-release sur le dépôt `Wifsimster/sacripants`, devenu public le 23 décembre : v1.0.0 publiée le 23 décembre 2026, téléchargée et jouée à deux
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

## La mise à jour automatique

- [x] Le jeu cherche la dernière version publiée, la télécharge en silence, vérifie taille et empreinte SHA-256
- [x] Il prend sa place sur le disque sans rien casser en cas d'échec ; le lancement suivant fait le ménage
- [x] Annonce dans le coin du titre : avancée, puis « Relancer le jeu » ; dossier protégé : lien de téléchargement
- [x] Réglage pour la couper
- [x] Vraie mise à jour jouée : une 1.0.0 locale est devenue la 1.0.1 publiée, et s'est relancée

## À suivre, demandé le 23 décembre

Chaque lot est publié dès qu'il est prêt.

**Lot « vacances »** (branche `vacances`)
- [x] Les bruits de pas et de la mer, jugés horribles : de vrais enregistrements libres de droits
- [x] Un compte à rebours qui prévient avant chaque épreuve éclair
- [x] S'allonger sur les serviettes de plage, se reposer, bronzer
- [x] Manger les baies des arbustes et les champignons : un coup de fouet
- [x] La pelle creuse partout, et déterre des coffres cachés
- [x] La fusée ramassée doit s'allumer sans chercher la touche : le clic gauche utilise ce que l'on tient
- [x] Le lac et la place ne se raccordent pas : un problème de niveau
- [x] Le toboggan : on y monte à pied, et on glisse
- [x] Des châteaux de sable dans le bac, et sur la plage
- [x] S'asseoir sur les bancs et les chaises
- [x] À plusieurs, c'était trop court : les épreuves s'enchaînent, les résultats tombent le soir, et une autre journée se lève

Vérifié dans le vrai jeu, à pied, pour chaque point. Trouvé en jouant : la rampe invisible du toboggan laissait dépasser le nez
des marches du haut, et l'on y restait bloqué ; le nom des lieux passait sous les bulles ; le repère du trésor passait sous
le panneau ; un géant disparaissait derrière les arbres. Les sons n'ont pas pu être écoutés ici, seulement regardés.

**Lot « autoradio »** (branche `autoradio`)
- [x] De vraies radios, on peut l'attraper et le jeter ; y mettre une musique de son choix : six stations, six cassettes

Vérifié dans le vrai jeu : le direct arrive en une à trois secondes, suit le porteur, change de station au choc, fait danser le
village ; sans réseau, une cassette prend le relais. Trouvé en jouant : la musique se coupait dès qu'on prenait le poste en
main ; la note « ♪ » n'existe pas dans la police.

**Lot « modèles »** (branche `poissons`)
- [x] Les poissons, bien plus détaillés
- [x] L'étal de la marchande de légumes

**Lot « écrans »** (branche `ecrans`)
- [x] La borne d'arcade : de vrais jeux, en plein écran
- [x] Le Minitel en plein écran : services, jeux, et des sites comme à l'époque
- [x] Le Rubik's Cube, jouable pour de vrai

Vérifié dans le vrai jeu : une partie à la borne, le 3615 METEO, le cube, et une épreuve éclair qui prévient puis referme
l'écran. Trouvé en jouant : un villageois planté devant le Minitel prenait la touche E pour lui. Les bips n'ont pas pu être
écoutés ici, et la difficulté des sept jeux reste à juger par de vrais joueurs.

**Lot « commandes »**
- [x] La manette Xbox : marcher, regarder, tous les gestes, les menus, les énigmes, les trois écrans, les vibrations
- [x] Les touches du clavier et les boutons au choix, avec échange quand la touche est déjà prise
- [x] La sensibilité de la souris et du stick, de 5 à 500 %

Vérifié dans le vrai jeu, avec une manette simulée : menus, marche, bulles, énigme du Sphinx, radio, neige, borne, Minitel, cube,
réattribution et annulation. Trouvé en jouant : ouvrir la page des touches fermait le jeu (un essai ouvre maintenant toutes les
pages), les écrans parlaient encore du clavier. Aucune vraie manette n'a pu être branchée ici : les vibrations restent à sentir.

La relecture a trouvé douze défauts, tous corrigés, avec des essais qui branchent un clavier et une manette pour de faux : sauter
répondait à la question qui surgissait, un geste mis sur A partait avec la réponse, mettre en pause en courant faisait défiler le
menu, les touches d'un clavier américain gardaient leur nom français, une valeur abîmée effaçait tous les réglages.

**Lot « transports »**
- [x] Le vélo, qu'on doit pouvoir enfourcher : roues, guidon et pédales qui bougent, porte-bagages pour un copain, sonnette, chutes
- [x] Quatre vélos côte à côte devant la borne d'arcade, chacun à l'image d'un membre d'une célèbre bande de copains
- [x] Un téléphérique, pour traverser l'île et prendre de la hauteur : trois gares, huit cabines de quatre places, et l'on peut sauter
- [x] Une course de bolides sur une partie de l'île : le circuit de la ferme, son paddock, et le Grand Prix
- [x] Huit bolides, chacun travaillé en détail : carrosserie, volant, jantes, traînée, moteur et klaxon

*Bilan du vélo.* Vérifié dans le vrai jeu : enfourcher, pédaler, tourner, sauter, tomber sur la fontaine, repartir ; à deux, l'un devant
et l'autre derrière, vus des deux écrans. La relecture a trouvé dix points : le plus sérieux, repasser l'anneau à vélo laissait le
joueur à pied chez lui et en selle chez l'hôte. Un essai passe maintenant l'anneau trois fois de suite. Reste à voir à plusieurs, sur un
vrai réseau, si le passager garde bien sa place dans les grandes descentes.

*Bilan du téléphérique.* Vérifié dans le vrai jeu, seul puis à deux : monter, se rejoindre, voir l'île d'en haut, sauter en route, descendre
au quai. La relecture et les essais ont trouvé quatorze points : la gare du sommet relevait le sentier des ruines, au point que plus aucun
villageois ne pouvait y monter ; la cabine bleue se garait dans celle du village ; un passager qui ouvrait le menu restait, pour les
autres, assis dans le vide au milieu de la place. L'hôte place maintenant lui-même les passagers. Les cabines se balancent quand on y danse.

*Bilan des bolides.* Vérifié dans le vrai jeu, seul puis à deux : choisir son bolide au paddock, le retrouver sur la grille, les feux,
les turbos, quatre tours, le podium avec les villageois. Trouvé en jouant : téléporter quelqu'un projetait à travers l'île ce qui
traînait à ses pieds (`phys::carry`) ; les flammes du turbo restaient une image derrière le pot ; coincé entre les pneus et un arbre,
on n'en sortait plus, d'où la dépanneuse. Les klaxons et les moteurs sont essayés un par un, mais personne ne les a encore écoutés, et
la difficulté des villageois reste à juger par de vrais joueurs.

**Lot « animations »**
- [x] Des coudes et des genoux : la main et le pied vont où on leur dit, un pied posé ne glisse plus
- [x] Des visages qui vivent : regard, paupières, sourcils, bouche qui articule, et des humeurs
- [x] Capes, écharpes, nattes, chapeaux et sacs qui suivent le vent, la course et les chutes
- [x] À vélo, les pieds sur les pédales et les mains sur les poignées

*Bilan des animations.* Jugé dans le vrai jeu sur des photos en rafale : la course, le saut, le crawl, le vélo seul et à deux, la
cabine. Un essai mesure l'écart entre le pied et la pédale, et entre la main et la poignée, sur les cinq modèles de vélo. Reste à voir
en mouvement continu, et les pieds posés sur une vraie pente.

**Lot « chat »** (branche `chat`)
- [x] Un vrai corps : trente-sept pièces, pattes à trois os, queue en six maillons, pupilles qui se fendent au soleil
- [x] Trois chats : Caramel sur la place, Réglisse au port, Biscotte à la ferme
- [x] Seize humeurs animées : marche, trot, galop, bond, toilette, étirement, sieste, pétrissage, gros dos, et le reste
- [x] Du caractère : il réclame le poisson, le mange, se frotte à qui l'a caressé, mord si l'on insiste, se perche, chasse
- [x] De vrais chats enregistrés (six miaous, roucoulades, feulement, bâillement, ronron de près) ; croquettes calculées
- [x] Une bêtise (« C'est pas moi, c'est le chat ») et deux clins d'œil
- [x] À sa place parmi les bolides et le casino : il quitte la piste, saute devant les roues, n'entre ni dans la besace ni dans une mise
- [x] À la flûte du berger il répond « Non. » ; sous la boule à facettes, il chasse les taches de lumière
- [x] Les douze points de la relecture, dont dix ont leur essai

*Bilan du chat.* Vu dans le vrai jeu, photo par photo : la marche, la toilette, la sieste au soleil, la chasse au papillon le jour et à la
luciole la nuit, Réglisse qui suit la sardine et la mange, les caresses jusqu'à la morsure, le chat dans les bras, lancé et retombé sur ses
pattes, Caramel roulé en boule sur la table de roulette, Biscotte sur la ligne de départ, le « Non. » à la flûte, les trois chats autour de
la boule à facettes, le chat noir qui passe deux fois, et un chat porté vu par un second joueur. Biscotte attend maintenant sur le chemin de
la ferme, où l'herbe est rase, et Caramel est dans le cadre de l'écran titre.

Prouvé par des essais seulement : l'objet poussé du bord d'un étal, la fuite devant la luge, le vélo, l'oie, le vacarme et l'eau, le saut
devant un bolide, un chat qui se calme quand il n'a pas d'issue, et un chat qui ne sort jamais du monde. Il n'y a pas de chien dans le jeu.

Mesuré sur ce PC, trois chats autour du joueur : de 0 à 0,1 ms par image sur 3,2 à 4,4 ms, moins que l'écart d'un essai à l'autre, dont
0,015 ms de calcul. Chez l'hôte, 1 µs par chat et par pas en moyenne, 0,5 ms au pire sur un pas de 25 ms : rien à étaler.

Reste à entendre les sons, choisis sur leur licence et leur spectre, jamais écoutés ; à voir les allures en mouvement continu.

**Lot « casino »** (branche `casino`)
- [x] Une besace : garder plusieurs objets sur soi, et pouvoir les miser
- [x] Un casino à visiter : roulette à plusieurs, machines à sous en plein écran
- [x] Miser objets ou boutons dorés, jamais autre chose, contre des lots de plus en plus rares

Les règles : 37 cases, la maison ne garde que le zéro. Les machines rendent 91 à 94 boutons sur 100, le jackpot tombe une fois
sur 512 et vide une cagnotte d'au moins 40. Un objet misé revient avec un lot qui vaut au plus ce qu'il a gagné, ou la
différence en boutons : même en comptant les lots à leur prix, on ne s'enrichit pas à miser des tomates. Aucun point ne se gagne
en jouant, sauf cinq bêtises du carnet, une fois chacune.

Vérifié dans le vrai jeu : le lieu de jour et au crépuscule, la besace, les mises au clavier et à la manette, une machine qui
gagne, un chapeau porté puis retrouvé après avoir relancé le jeu, et une partie à deux où l'hôte et l'invité voient la bille
dans la même case. Trouvé en jouant : au coude à coude, la touche E attrapait le voisin au lieu d'ouvrir la table. Trouvé à la
relecture : un lot gagné pendant une coupure se perdait, un double appui pouvait miser ou acheter deux fois, et un petit objet
rapportait plus qu'il ne valait. L'état dit maintenant ce que chacun a gagné, chaque demande nomme ce qu'elle vise, et un essai
tire des centaines de milliers de coups. Trouvé à la seconde relecture : sortir un objet de la besace éjectait de la
télécabine, un chapeau acheté pouvait se perdre dans un vol, un lot posé par terre s'effaçait, et la forêt changeait de
place. Rejoué à deux sur la version avec le circuit. Les sons n'ont pas pu être écoutés ici, et la manette était simulée.

**Lot « vocal »**
- [x] Le vocal de proximité : une touche à tenir (V ou RB, au choix), entendu à vingt mètres, qui faiblit et vient du bon côté
- [x] Le chat écrit : une ligne (T), des bulles, les derniers messages dans un coin ; une roue de phrases à la manette
- [x] Les réglages des voix : micro, force, essai sans être entendu, faire taire quelqu'un ou tout le monde
- [x] Ses propres MP3 dans l'autoradio, entendus par tous

*Bilan des voix et du chat.* Vérifié dans le vrai jeu à deux, sur la même machine, avec une voix de synthèse : elle arrive 50 à 70 ms après
avoir été dite, plus ce que prend la carte son ; la première phrase de quelqu'un traîne jusqu'à 270 ms, et le retard se rattrape en dix
secondes. La force suit la distance, change d'oreille quand on se retourne, et tombe à zéro au-delà de vingt mètres ou dès que l'on coupe
quelqu'un. Fermer le jeu en pleine phrase puis revenir ne casse rien. Trouvé en jouant : les trois boutons au bas des réglages ne tenaient
plus sur une ligne, et le signe de celui que l'on n'entend plus restait rouge.

Trouvé à la relecture, puis corrigé : un bouton de souris tenu pendant que l'on quittait la fenêtre laissait le micro ouvert ; un
casque lent à s'ouvrir pouvait servir l'appui suivant ; deux micros différents portaient le même nom ; la sourdine tombait dès que
l'on revenait sous un autre nom, et ne couvrait pas les messages. Chaque appui porte maintenant son numéro, rien ne part quand il n'y
a personne à portée, une trame trafiquée ne coûte que la voix de qui l'envoie, et l'hôte met dehors qui l'inonde. La sourdine suit
la personne grâce à un numéro que l'hôte tire de son jeton ; qui efface ses réglages redevient quelqu'un d'autre, et l'on n'y peut rien.
Un essai du micro qui rate disait pourquoi dans un coin que la page des voix cachait : c'est maintenant écrit sur la page.
Les bruitages placés dans l'espace sortaient de la mauvaise oreille (la bibliothèque `rodio` 0.22 inverse les deux) : on lui donne
des oreilles croisées, et un essai chiffré préviendra le jour où elle se corrigera.

**Le vrai micro n'a jamais été ouvert ici** : son ouverture, la liste des micros, le refus de Windows et un micro débranché restent à
essayer par un joueur, avec un casque pour ne pas entendre d'écho (rien ne l'annule). À voir aussi : la qualité à l'oreille, à travers
Internet, et avec plus de deux personnes qui parlent à la fois.

*Bilan de sa propre musique.* MP3, WAV, FLAC, OGG et M4A, rangés dans un dossier `musique` à côté des réglages ou lâchés sur la fenêtre.
L'ordinateur de qui passe le morceau le décode, l'envoie en direct (Opus, mono, 64 kbit/s, 300 ms d'avance), et l'hôte ne le relaie qu'à ceux
qui entendent l'autoradio ; le fichier ne part jamais. L'hôte dit qui tient la platine, et lui seul peut envoyer.

Vérifié dans le vrai jeu à deux, sur la même machine, avec des morceaux fabriqués. L'invité a reçu 90 secondes de musique sans une trame
perdue. À la sortie du jeu, le niveau vaut 0,0058 à dix mètres, 0,0033 à vingt, 0,0003 à cinquante-quatre et zéro à soixante-douze.
L'invité a pris la platine, l'hôte a éteint, l'invité a quitté le jeu en plein morceau : à chaque fois tout s'arrête en moins d'une demi-seconde.
La sourdine et la musique à zéro coupent chez soi seulement. Porté, l'autoradio continue ; lancé, il saute au programme suivant. Un faux
MP3 est refusé avec son nom, sans arrêter celui qui passe ; rangé entre deux bons, il est sauté sans un mot. Posé sur la place, l'autoradio
fait venir et danser deux villageois. D'un morceau au suivant, une trame manque : vingt millisecondes.

Trouvé en jouant : les flèches passaient d'une colonne à l'autre en descendant, un vieux refus restait affiché sous le morceau suivant,
et sur une machine à la peine dix trames ont manqué d'un coup, chez les deux joueurs à la fois : l'envoi avait calé. Il a maintenant deux
secondes préparées devant lui, et cela n'est plus arrivé. Trouvé en relisant : supprimer le dossier des réglages efface aussi la musique, le LISEZ-MOI le dit.

*Après une relecture de sécurité.* Un fichier audio piégé pouvait fermer le jeu de qui l'ouvrait, et de lui seul : il ne part jamais chez les autres.
Quatre fichiers fabriqués par les essais l'ont montré, chacun dans un processus à part. Une étiquette ID3 qui s'emboîte dans elle-même
faisait déborder la pile ; un M4A d'un demi-kilooctet demandait 32 Go d'un coup ; un OGG de 6 Ko en prenait 68 en une minute. Les trois sont
maintenant refusés ou lus en un dixième de seconde. Le jeu lit lui-même l'étiquette ID3, sans récursion et avec des bornes, n'accepte que
les formats annoncés, et compte les tables de codes d'un OGG avant de l'ouvrir : le pire qu'il accepte prend 200 Mo un instant.

Changé en même temps : « Éteindre » lève l'aiguille dès le clic, sans attendre l'hôte, qui n'a plus aucune raison de refuser ; le menu Pause
propose « Arrêter ma musique » tant qu'elle passe ; un témoin en bas à gauche dit qui peut l'entendre, sur toutes les pages et jusque sur
la borne ; un fichier lâché sur la fenêtre passe seul ; rien ne part quand personne n'est à portée ; un fichier qui ne s'ouvre pas en quinze secondes
est abandonné ; une vraie radio ne peut plus envoyer que du MP3. Vérifié à deux : l'invité garde la platine 28 secondes sans personne autour,
et le son revient quand l'hôte revient. Pendant un des essais, le processeur était pris par autre chose et des trames ont manqué
vingt secondes durant, chez les deux joueurs : les deux secondes d'avance ne suffisent pas à une machine saturée.

*Après une seconde relecture.* Un fichier sur un disque qui se fige gardait la platine jusqu'à la relance du jeu : le décodeur a maintenant son
fil, que personne n'attend. Choisir une station oublie le morceau qui s'ouvrait. Reprendre aussitôt le titre que l'on vient d'arrêter marche.
L'hôte attend seize secondes, un peu plus que le joueur, avant de reprendre une platine muette. Dans la pause, « Arrêter ma musique » devient
« Musique arrêtée » au lieu de disparaître : les autres lignes ne bougent plus sous la souris.

Reste à essayer par un joueur : glisser un vrai fichier à la souris et ouvrir le dossier depuis la page (l'essai simule l'un et s'arrête avant
l'autre), la qualité à l'oreille, à travers Internet et en Wi-Fi, et plus de deux personnes autour de l'autoradio.

**Lot « clins d'œil »**
- [x] Le socle : une façon simple de donner à chacun sa scène, son bruit et son message caché
- [x] Le requin, son aileron et son air à lui ; la porte des étoiles, de bout en bout ; le monolithe
- [ ] La cabine bleue, le dragon aux sept étoiles, « jamais après minuit »
- [ ] Les autres, par vagues de trois, dans l'ordre des préférés

*Revue (première vague).* Une scène, c'est une ligne dans `Egg`, un module côté hôte et un côté joueur ; l'hôte la mène, tout le
monde la voit. Trois mots cachés se tapent sur le Minitel, et chacun livre deux des six signes d'une seconde adresse.
Chaque scène a été relue. Le plus sérieux : la vue restait élargie après une pause en plein voyage ; les lampes de l'île clignotaient
trop vite pendant que l'anneau compose ; un défi éclair coupait le voyage, ou l'attendait pendant quatre minutes ; sur une liaison
lente, la position d'avant le voyage ramenait le joueur au point de départ. Un lot du casino lancé contre l'iris d'en face
disparaissait pour toujours : il revient maintenant d'où il était parti.
Les sons n'ont été vérifiés que par la mesure. Reste à écouter, et à voir à plus de deux.

**Et ensuite, sur le circuit**
- [ ] Des caisses surprises, à la façon des courses de karts : de quoi accélérer, de quoi embêter

## La ménagerie

Une passe d'animation et de modèles. Les enfants, les villageois et le chat ont des articulations ; toutes les autres bêtes sont
encore d'un seul bloc, des boules empilées qui font de petits bonds. C'est là que l'écart se voit le plus.

- [x] Photos « avant » : enclos, lac, pré, port
- [x] Des modèles en pièces, au niveau du chat : mouton, poule, poule dorée, oie, canard, vache (`tools/models/beasts.ts`)
- [x] Un squelette et des postures calculées, sans rien changer au réseau ni à l'hôte (`crates/client/src/beasts`)
    - [x] Au repos : brouter, ruminer, picorer, gratter, se lisser, regarder qui passe
    - [x] En route : un pas, un trot, un galop dont les pattes ne glissent pas ; nager
    - [x] Tenue, lancée, montée, en planeur : elle se débat, elle bat des ailes, elle galope sous son cavalier
- [x] Les mouettes se posent, marchent, crient et s'envolent si l'on court ; le lapin de garde fait sa toilette et bondit ; des
      papillons vont de fleur en fleur le jour (`crates/client/src/fauna.rs`)
- [x] L'écran titre, les scènes de présentation et la jaquette jouent les nouvelles bêtes
- [x] Essais : rien ne se détache, les pattes trouvent le sol, une patte posée ne glisse pas, la cadence ne change rien
- [x] Vérifié dans le vrai jeu, avec des photos et la cadence

**Relecture.** Rien ne change pour l'hôte ni pour le réseau : tout se calcule chez chacun, d'après la position que l'on reçoit déjà.
Trois défauts n'ont été vus que dans le vrai jeu : des mouettes sans plage où se poser au phare, une aile de papillon sur deux
toute noire, et les scènes de `--teaser` vides de leurs bêtes. La cadence, mesurée sur une machine occupée par d'autres
compilations, ne montre pas de recul mais ne prouve rien : à remesurer au calme.

## L'installateur

Demandé le 26 décembre : publier le jeu en `.msi`, avec la mise à jour automatique. Celle-ci existe depuis la 1.0.2 et remplace le
programme là où il est ; il suffit donc de le poser dans un dossier où il a le droit d'écrire.

- [x] `Sacripants.msi` à côté du `.zip` à chaque version (`tools/publication/installateur`) ; le `.zip` reste, c'est lui que lit la mise à jour
- [x] Pour une seule personne, sans mot de passe administrateur : raccourcis, « Applications installées », réparer, supprimer
- [x] Le jeu corrige lui-même la version que Windows affiche après une mise à jour
- [x] Vraie mise à jour jouée : une 1.13.0 installée est devenue la 1.14.0 publiée ; relancée, elle a fait son ménage
- [x] Un vieil installateur ouvert par-dessus un jeu plus récent laisse un jeu qui marche ; la suppression ne laisse rien
- [x] La publication installe puis supprime le jeu avant de l'offrir
- [ ] Signer le jeu et l'installateur : sans certificat, Windows demande confirmation la première fois

**Relecture.** Trois surprises, toutes trouvées en installant pour de vrai : Windows range la fiche d'un `.msi` là où le jeu ne peut pas
la corriger ; il crée un point de restauration à chaque installation avec fenêtre, 3 min 37 s ici ; et l'action toute simple qui
devait lancer le jeu à la dernière page ne le lançait pas, sans le dire.

## Aux joueurs de décider

Demandé le 26 décembre : des défis et des journées qui ne partent plus tout seuls, des villageois que l'on ne renverse plus en
passant, un port mieux fini, et un affichage sans bordure.

- [x] Un défi se propose au feu de camp ou à Basile, un seul ou cinq d'affilée ; il part si plus de la moitié des joueurs en est
- [x] Qui ne répond pas ne vote pas pour ; après un refus, vingt secondes de paix ; une série s'arrête quand plus personne ne joue
- [x] Après le podium, on revient au salon : la journée suivante part quand l'hôte le veut
- [x] À pied, on contourne les villageois ; il faut frapper pour bousculer (les véhicules renversent toujours)
- [x] Le port refait, en mètres (`tools/models/port.ts`) : ponton, barque « La Sieste » et ses amarres, claies à poisson, caisses,
      casiers, filet, bouées
- [x] « Affichage » : fenêtre, sans bordure, plein écran ; F11 passe de l'un à l'autre des deux premiers
- [x] Vérifié dans le vrai jeu : vote à deux joueurs, soir et salon, port avant et après, trois modes d'affichage

**Relecture.** L'ancien ponton était enterré sous le sable sur ses sept premiers mètres et ses pieux flottaient au-dessus du fond : les
planches sont passées de 1,30 m à 1,62 m, les pieux descendent à 8 m. Version du protocole : 16, tout le monde doit être à jour.
