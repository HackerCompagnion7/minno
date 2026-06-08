# Minno

**Editor de texto TUI ligero para Termux, inspirado en GNU Nano**

Minno es un editor de terminal escrito en Rust, diseñado para ser extremadamente ligero, de inicio instantáneo y fácil de usar en pantallas pequeñas de Android a través de Termux.

## Características

- Abrir y guardar archivos
- Navegación con flechas
- Soporte UTF-8 completo
- Deshacer y rehacer ilimitado
- Búsqueda de texto incremental
- Resaltado de sintaxis (Rust, C, Python, JS, Go, Shell, TOML, JSON, YAML, Markdown, HTML, CSS)
- Números de línea opcionales
- Temas claro y oscuro
- Barra de estado elegante
- Atajos similares a Nano
- Auto-indentación
- Cortar/copiar/pegar líneas
- Compatible con terminales ANSI

## Compilación

### En Termux

```bash
# Instalar Rust
pkg install rust

# Clonar y compilar
cd minno
cargo build --release

# El binario estará en target/release/minno
```

### En Linux/macOS

```bash
# Necesitas Rust instalado (https://rustup.rs)
cargo build --release
```

### Instalación

```bash
cargo install --path .
```

## Uso

```bash
minno              # Nuevo archivo
minno archivo.txt  # Abrir archivo existente
minno -h           # Ayuda
minno -v           # Versión
```

## Atajos de teclado

| Atajo  | Acción              |
|--------|---------------------|
| ^G     | Ayuda               |
| ^X     | Salir               |
| ^O     | Guardar como        |
| ^S     | Guardar             |
| ^W     | Buscar adelante     |
| M-w    | Buscar atrás        |
| M-n    | Siguiente resultado |
| M-p    | Resultado anterior  |
| ^K     | Cortar línea        |
| M-6    | Copiar línea        |
| ^U     | Pegar               |
| ^Z     | Deshacer            |
| ^A     | Inicio de línea     |
| ^E     | Fin de línea        |
| ^V     | Página abajo        |
| M-l    | Números de línea    |
| M-t    | Cambiar tema        |

## Configuración

Archivo: `~/.config/minno/config`

```
dark_theme=true
line_numbers=false
tab_width=4
soft_tabs=true
auto_indent=true
scroll_margin=3
```

## Licencia

MIT
