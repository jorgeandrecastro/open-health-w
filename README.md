# Open Health World Kernel (v0.1.0)

Un noyau (Kernel) d'analyse médicale souverain, ultra-léger, s'exécutant à 100% en local et respectant la confidentialité absolue des données de santé. 

## 🦾 Philosophie du Projet
Contrairement aux architectures d'IA médicales lourdes basées sur le Cloud et dépendantes d'infrastructures centralisées, le Kernel d'Open Health s'exécute directement sur la machine physique de l'utilisateur (Edge AI/Local-first). Aucun octet de données médicales ou personnelles ne quitte jamais l'ordinateur.

## 🚀 Fonctionnalités
- **Mode Questions Flash :** Évaluation clinique rapide, anamnèse et tri local.
- **Mode Analyse de Documents :** Analyse sémantique avancée et extraction automatique de comptes-rendus médicaux locaux (fichiers PDF) directement depuis un dossier sécurisé.
- **Architecture Agnostique :** Le moteur d'inférence est totalement découplé du modèle. Vous pouvez interchanger le cerveau d'IA en une seule ligne de commande.
- **Stockage Embarqué :** Persistance locale et sécurisée des sessions via une base de données embarquée (`Sled`).

## 🛠️ Stack Technique
- **Langage :** Rust (Sécurité mémoire, performances brutes, exécution concurrente asynchrone avec `Tokio`)
- **Moteur d'inférence :** Ollama (Inférence locale optimisée sur CPU)
- **Base de données :** Sled (Embedded database Key-Value)

## 📦 Installation et Utilisation

Le Kernel Open Health est une infrastructure logicielle agnostique. Il ne contient aucun modèle d'IA propriétaire ou tiers. L'inférence est déléguée à l'architecture locale de l'utilisateur via Ollama.

### Étape 1 : Démarrer le moteur d'inférence local
Dans un terminal Linux séparé, installez et lancez le modèle open-source de votre choix (par exemple `deepseek-r1:1.5b` ou `llama3.2` de Meta) :

```bash
ollama run llama3.2
```
Étape 2 : Exécuter le Kernel Open Health

Dans votre terminal principal, à la racine du projet, lancez le noyau.

## Lancement par défaut (DeepSeek-R1) :

```Bash

cargo run --release
```

## Lancement dynamique (Agnostique - sans recompiler le code) :
Pour basculer instantanément sur un autre modèle (ex: Llama 3.2) :

```Bash

cargo run --release -- llama3.2
```


# ⚖️ Licence

Ce projet est distribué sous licence GNU General Public License v2.0 (GPL-2.0). Vous êtes libre de l'utiliser, de le modifier et de le distribuer, à condition de conserver le code source ouvert sous la même licence.


