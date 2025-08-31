# 🧱 Tetris - Rust WebAssembly

Um jogo de Tetris completo implementado em Rust usando Macroquad, que roda tanto no desktop quanto no navegador via WebAssembly.

## 🎮 Características

- ✅ Mecânicas clássicas do Tetris
- ✅ Peça fantasma (preview) para melhor jogabilidade
- ✅ Sistema de pontuação
- ✅ Limpeza de múltiplas linhas simultâneas
- ✅ Hard drop com pontos bônus
- ✅ Interface responsiva
- ✅ Multiplataforma: Desktop + Web

## 🎯 Controles

- **← →** Mover peça esquerda/direita
- **↓** Hard Drop (descida instantânea)
- **Space** Rotacionar peça
- **Contorno branco** = Previsão de onde a peça vai parar

## 🚀 Como executar

### Desktop (nativo)
```bash
cargo run
```

### Navegador (WebAssembly)

1. **Compilar para WebAssembly:**
```bash
rustup target add wasm32-unknown-unknown
cargo build --target wasm32-unknown-unknown --release
cp target/wasm32-unknown-unknown/release/just-other-tetris-implementation.wasm ./tetris.wasm
```

2. **Iniciar servidor local:**
```bash
# Python 3
python -m http.server 8000

# Ou Node.js
npx http-server -p 8000

# Ou PHP
php -S localhost:8000
```

3. **Abrir no navegador:**
```
http://localhost:8000
```

## 🛠️ Tecnologias

- **Rust** - Linguagem de programação
- **Macroquad** - Game engine multiplataforma  
- **WebAssembly** - Para execução no navegador
- **HTML5 Canvas** - Renderização web

## 📁 Estrutura do projeto

```
src/
├── main.rs      # Loop principal do jogo
├── types.rs     # Tipos básicos (Position, Piece, etc.)
├── pieces.rs    # Formas e cores das peças do Tetris
└── game.rs      # Lógica principal do jogo

index.html       # Interface web
tetris.wasm      # Módulo WebAssembly compilado
```

## 🎲 Como jogar

1. Complete linhas horizontais para ganhar pontos
2. Use a peça fantasma (contorno branco) para ver onde a peça vai parar
3. Use o hard drop (↓) para ganhar pontos extras
4. Tente fazer múltiplas linhas simultâneas para mais pontos!

---

**Feito com ❤️ em Rust + WebAssembly**