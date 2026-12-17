# FiveRust Documentation

<div class="hero">
    <div class="brand">
        <svg class="brand-icon" viewBox="0 0 32 32" width="48" height="48" aria-hidden="true">
            <rect width="32" height="32" rx="8" fill="currentColor"/>
            <path d="M8 11h16M8 16h12M8 21h8" stroke="white" stroke-width="3" stroke-linecap="round"/>
        </svg>
        <span class="brand-text">FiveRust</span>
    </div>
    <h1>La plateforme multijoueur GTA V, réinventée en Rust</h1>
    <p class="hero-subtitle">FiveRust est un remplacement drop-in pour FiveM (FXServer + client), construit from scratch en Rust pour la performance, la sécurité mémoire et l'expérience développeur moderne.</p>
    <div class="hero-actions">
        <a href="getting-started/" class="btn btn-primary">Commencer →</a>
        <a href="https://github.com/fiverust/fiverust" class="btn btn-secondary" target="_blank" rel="noopener">GitHub</a>
    </div>
</div>

## Pourquoi FiveRust ?

<div class="comparison-table">
<table>
<thead>
<tr><th>Fonctionnalité</th><th>FiveM</th><th>FiveRust</th></tr>
</thead>
<tbody>
<tr><td>Langage principal</td><td>C++ / C#</td><td class="better"><strong>Rust</strong></td></tr>
<tr><td>Sécurité mémoire</td><td>Manuelle</td><td class="yes"><strong>Garantie</strong></td></tr>
<tr><td>Concurrence</td><td>Thread-per-request</td><td class="yes"><strong>Async/await natif</strong></td></tr>
<tr><td>Performance</td><td>Bonne</td><td class="better"><strong>2-5× plus rapide</strong></td></tr>
<tr><td>Type safety</td><td>Partiel</td><td class="yes"><strong>Complet</strong></td></tr>
<tr><td>Hot reload</td><td>Limité</td><td class="yes"><strong>Complet (tous langages)</strong></td></tr>
<tr><td>Observabilité</td><td>Basique</td><td class="yes"><strong>Intégrée (métriques, tracing)</strong></td></tr>
<tr><td>Extensibilité</td><td>Plugins C#</td><td class="yes"><strong>Rust natif + WASM</strong></td></tr>
</tbody>
</table>
</div>

## Fonctionnalités clés

<div class="features">
    <div class="feature">
        <div class="feature-icon">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                <rect x="2" y="3" width="20" height="14" rx="2"/>
                <path d="M8 21h8M12 17v4"/>
            </svg>
        </div>
        <h3>Serveur Haute Performance</h3>
        <p>Architecture async Rust avec Tokio, gestion de ressources zero-copy, métriques Prometheus intégrées.</p>
    </div>
    <div class="feature">
        <div class="feature-icon">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                <rect x="2" y="3" width="7" height="9" rx="1"/>
                <rect x="15" y="3" width="7" height="9" rx="1"/>
                <rect x="2" y="14" width="7" height="7" rx="1"/>
                <rect x="15" y="14" width="7" height="7" rx="1"/>
            </svg>
        </div>
        <h3>Multi-Langage</h3>
        <p>Lua (Luau), JavaScript (Boa), Rust (SDK natif), C# (.NET 8+). Même API, performances natives.</p>
    </div>
    <div class="feature">
        <div class="feature-icon">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                <circle cx="12" cy="12" r="10"/>
                <path d="M12 6v6l4 2"/>
            </svg>
        </div>
        <h3>Networking RakNet-Compatible</h3>
        <p>Protocole compatible FiveM, chiffrement X25519+ChaCha20, compression LZ4/ZSTD, voice Opus spatialisée.</p>
    </div>
    <div class="feature">
        <div class="feature-icon">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                <polyline points="16 18 22 12 16 6"/>
                <polyline points="8 6 2 12 8 18"/>
            </svg>
        </div>
        <h3>Hot Reload Universel</h3>
        <p>Rechargement à chaud instantané pour Lua, JS, C#. Rust via recompilation incrémentale (<1s).</p>
    </div>
    <div class="feature">
        <div class="feature-icon">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                <rect x="2" y="3" width="20" height="14" rx="2"/>
                <path d="M8 21h8M12 17v4"/>
                <line x1="6" y1="9" x2="18" y2="9"/>
            </svg>
        </div>
        <h3>Rust SDK Type-Safe</h3>
        <p>API async-first, macros `#[command]`, `#[event]`, ECS (Bevy), NUI type-safe, SQLx/SeaORM.</p>
    </div>
    <div class="feature">
        <div class="feature-icon">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true">
                <path d="M21 12.79A9 9 0 1111.21 3 7 7 0 0021 12.79z"/>
            </svg>
        </div>
        <h3>Migration FiveM Sans Effort</h3>
        <p>Compatibilité fxmanifest.lua, resources existantes fonctionnent. Guide migration pas-à-pas inclus.</p>
    </div>
</div>

## Langages supportés

| Langage | Runtime | Usage recommandé |
|---------|---------|------------------|
| <span class="badge badge-rust">Rust</span> | Natif (compilé) | Systèmes critiques, haute performance, type safety |
| <span class="badge badge-lua">Lua</span> | Luau (Roblox VM) | Gameplay, UI, prototypage rapide, ressources existantes |
| <span class="badge badge-js">JavaScript</span> | Boa (ES2022) | Développeurs web, intégration NUI/React/Vue |
| <span class="badge badge-csharp">C#</span> | .NET 8+ | Migration FiveM C#, logique métier complexe |

## Démarrage rapide

```bash
# Installer le CLI
cargo install fiverust-cli

# Créer un projet
fiverust new mon-serveur --template lua

# Lancer en dev
cd mon-serveur && fiverust dev
```

## Architecture

```
fiverust/
├── fiverust-server/      # Serveur core (Rust, Tokio)
├── fiverust-client/      # Injection GTA V, hooking, NUI
├── fiverust-sdk/         # SDK Rust (macros, ECS, NUI)
├── fiverust-cli/         # CLI cargo-style
├── fiverust-common/      # Types partagés, protocole
└── resources/            # Resources built-in
```

## Plateformes

| Composant | Supporté |
|-----------|----------|
| **Serveur** | Linux (Ubuntu 22.04+, Debian 12+), Windows Server 2019+ |
| **Client** | Windows 10/11 (Steam/Epic/Rockstar Launcher) |
| **Scripting** | Lua 5.1+/Luau, ES2022 JS, Rust 2021+, C# 12+ |

## Communauté

- **GitHub** : [github.com/fiverust/fiverust](https://github.com/fiverust/fiverust)
- **Discord** : [discord.gg/fiverust](https://discord.gg/fiverust)
- **Issues** : [Signaler un bug](https://github.com/fiverust/fiverust/issues)
- **Discussions** : [Q&A, idées](https://github.com/fiverust/fiverust/discussions)

## Licence

FiveRust est sous **licence MIT**. Voir [LICENSE](https://github.com/fiverust/fiverust/blob/main/LICENSE).

---

<div class="admonition tip">
<p class="admonition-title">💡 Nouveau ?</p>
<p>Commencez par le <a href="getting-started/">Guide de démarrage</a> pour installer FiveRust et créer votre première ressource en 5 minutes.</p>
</div>

<div class="admonition note">
<p class="admonition-title">🔄 Depuis FiveM ?</p>
<p>Consultez le <a href="migration/">Guide de migration</a> pour convertir vos ressources existantes sans réécrire votre code.</p>
</div>