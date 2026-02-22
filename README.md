# Backend CRUD

API REST minimaliste en Rust avec [Axum](https://github.com/tokio-rs/axum), exposant un CRUD utilisateurs en mémoire.

## Prérequis

- [Rust](https://www.rust-lang.org/) (installer via [rustup](https://rustup.rs/))

## Lancer le serveur

```bash
cargo run
```

Le serveur écoute sur **http://127.0.0.1:3000**.

## API

Base URL : `http://localhost:3000`

| Méthode | Route       | Description              |
|---------|-------------|--------------------------|
| GET     | `/user`     | Liste tous les utilisateurs |
| POST    | `/user`     | Crée un utilisateur      |
| PUT     | `/user/:id` | Met à jour un utilisateur |
| DELETE  | `/user/:id` | Supprime un utilisateur  |

### Exemples avec `curl`

**Lister les utilisateurs**
```bash
curl http://localhost:3000/user
```

**Créer un utilisateur**
```bash
curl -X POST http://localhost:3000/user \
  -H "Content-Type: application/json" \
  -d '{"name": "momo", "email": "momo@rust.com", "password": "456"}'
```

**Modifier un utilisateur** (remplacer `1` par l’id voulu)
```bash
curl -X PUT http://localhost:3000/user/1 \
  -H "Content-Type: application/json" \
  -d '{"name": "momomod", "email": "momo@rust.com", "password": "456"}'
```

**Supprimer un utilisateur**
```bash
curl -X DELETE http://localhost:3000/user/1
```

## Structure du projet

```
backend/
├── Cargo.toml
├── README.md
└── src/
    ├── main.rs   # Point d’entrée, routes et serveur
    └── user.rs   # Modèle User, type DB, handlers CRUD
```

Les données sont stockées en mémoire (`Vec<User>` dans un `Arc<Mutex<>>`) et sont perdues au redémarrage du serveur.

## Dépendances

- **axum** – framework web
- **tokio** – runtime async
- **serde** / **serde_json** – sérialisation JSON
