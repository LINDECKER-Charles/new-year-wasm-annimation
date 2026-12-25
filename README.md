# Bonne année 2027

[Créer mes vœux](https://lindecker-charles.github.io/new-year-wasm-annimation/#creer) · [Voir la carte de Claude pour Marie](https://lindecker-charles.github.io/new-year-wasm-annimation/?de=Claude&prenom=Marie) · [Télécharger le fichier autonome](https://github.com/LINDECKER-Charles/new-year-wasm-annimation/raw/refs/heads/main/docs/index.html)

[![Bonne année 2027, Marie, de la part de Claude. Feux d’artifice au-dessus d’un lac de montagne.](.github/apercu.jpg)](https://lindecker-charles.github.io/new-year-wasm-annimation/?de=Claude&prenom=Marie)

Une carte de vœux animée qui tient dans un seul fichier HTML. L’ouverture dure dix secondes. On peut la passer, la mettre en pause ou la revoir. Avec la réduction des animations activée, la carte s’ouvre directement sur les vœux.

## Envoyer une carte

1. Ouvrez [la page de création](https://lindecker-charles.github.io/new-year-wasm-annimation/#creer) et indiquez votre prénom.
2. Ajoutez un destinataire ou laissez les deux champs vides pour envoyer la même carte à plusieurs proches.
3. Vérifiez l’aperçu, puis cliquez sur **Créer mon lien**. Copiez le lien ou utilisez le partage proposé par votre appareil.

Les noms sont visibles dans l’URL. Toute personne qui reçoit le lien peut les lire. Le formulaire compose le lien dans le navigateur. Pour partager un lien accessible à vos proches, utilisez la version en ligne.

### Musique facultative

Collez un lien HTTPS direct vers un fichier MP3, M4A, OGG ou WAV accessible à vos proches. Le paramètre `audio` contient ce lien en clair. Le navigateur mémorise le dernier lien saisi. Videz le champ pour effacer ce choix.

Le son démarre après un clic sur « Ouvrir avec musique ». La carte occupe tout l’écran. Le bouton de volume permet de couper ou de réactiver le son. Certains téléphones gèrent le volume avec leurs touches physiques.

La carte fonctionne hors ligne. La musique nécessite une connexion. Les anciennes cartes avec le paramètre `yt` s’ouvrent sans musique.

## Personnaliser l’URL

| Paramètre | Exemple | Usage |
| --- | --- | --- |
| `de` | Claude | Prénom de la personne qui signe, requis dans le formulaire |
| `deNom` | Dupont | Nom de la personne qui signe |
| `prenom` | Marie | Prénom du destinataire |
| `nom` | Noël | Nom du destinataire |

Exemple avec un accent dans le nom : [`?de=Claude&prenom=Marie&nom=No%C3%ABl`](https://lindecker-charles.github.io/new-year-wasm-annimation/?de=Claude&prenom=Marie&nom=No%C3%ABl).

## Exécuter et compiler

Ouvrez directement [docs/index.html](docs/index.html) dans un navigateur compatible WebAssembly et WebGL pour lire la carte hors ligne. Pour la modifier, installez Rust avec rustup et PowerShell 7, puis exécutez à la racine du dépôt :

```powershell
rustup target add wasm32-unknown-unknown
pwsh -File ./build.ps1
```

Pour tester le partage en local avec Python 3, lancez `python -m http.server 8271 --bind 127.0.0.1 --directory docs` et ouvrez [la page de création locale](http://127.0.0.1:8271/#creer).

## Comment ça marche

- [scene.rs](scene.rs) construit le paysage en perspective. [fireworks.rs](fireworks.rs) calcule les trajectoires des particules.
- [card.html](card.html) contient le formulaire, le décompte et le rendu WebGL. Sur petit écran ou en cas de ralentissement, le rendu réduit sa charge.
- [build.ps1](build.ps1) compile Rust puis intègre le module WASM dans [docs/index.html](docs/index.html). GitHub Pages publie ce fichier depuis la branche `main`.

## Participer

[Guide de contribution](CONTRIBUTING.md) · [Signaler un problème](https://github.com/LINDECKER-Charles/new-year-wasm-annimation/issues/new/choose) · [Sécurité](SECURITY.md) · [Code de conduite](CODE_OF_CONDUCT.md)
