# Bonne année 2027

[Créer une carte](https://lindecker-charles.github.io/new-year-wasm-annimation/)

Les paramètres facultatifs de, deNom, prenom et nom désignent le prénom et le nom de l’expéditeur puis du destinataire. Exemple : ?de=Claude&prenom=Marie&nom=No%C3%ABl. Les noms figurent dans le lien partagé.

## Construction

Dans PowerShell à la racine du dépôt :

    rustup target add wasm32-unknown-unknown
    ./build.ps1
    python -m http.server 8271 --bind 127.0.0.1 --directory docs

Ouvrir http://127.0.0.1:8271/. GitHub Pages sert le dossier docs de main. Versionner docs/index.html après chaque reconstruction.

Rust génère les trajectoires et les triangles en perspective. WebGL les dessine. Le navigateur compose le décor fixe et la typographie. Le fichier HTML contient tout le module WASM. La qualité baisse sur petit écran ou en cas de ralentissement. Le mode de réduction des animations démarre en pause.