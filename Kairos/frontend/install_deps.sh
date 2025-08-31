#!/bin/bash

# Script de instalación de dependencias para Kairos Frontend
# Instala Node.js, npm, y todas las dependencias necesarias

echo "🚀 Instalando dependencias para Kairos Frontend..."

# Verificar sistema operativo
if [[ "$OSTYPE" == "linux-gnu"* ]]; then
    OS="linux"
elif [[ "$OSTYPE" == "darwin"* ]]; then
    OS="macos"
elif [[ "$OSTYPE" == "msys" ]] || [[ "$OSTYPE" == "cygwin" ]]; then
    OS="windows"
else
    echo "❌ Sistema operativo no soportado: $OSTYPE"
    exit 1
fi

echo "🖥️  Sistema operativo detectado: $OS"

# Verificar si Node.js está instalado
if command -v node &> /dev/null; then
    NODE_VERSION=$(node --version)
    echo "✅ Node.js ya está instalado: $NODE_VERSION"
else
    echo "📦 Instalando Node.js..."
    
    if [ "$OS" = "linux" ]; then
        # Ubuntu/Debian
        if command -v apt &> /dev/null; then
            curl -fsSL https://deb.nodesource.com/setup_18.x | sudo -E bash -
            sudo apt-get install -y nodejs
        # CentOS/RHEL/Fedora
        elif command -v yum &> /dev/null; then
            curl -fsSL https://rpm.nodesource.com/setup_18.x | sudo bash -
            sudo yum install -y nodejs
        else
            echo "❌ Gestor de paquetes no soportado. Instala Node.js manualmente."
            exit 1
        fi
    elif [ "$OS" = "macos" ]; then
        if command -v brew &> /dev/null; then
            brew install node@18
        else
            echo "❌ Homebrew no está instalado. Instala Node.js manualmente."
            exit 1
        fi
    else
        echo "❌ Instala Node.js manualmente desde https://nodejs.org/"
        exit 1
    fi
fi

# Verificar versión de Node.js
NODE_VERSION=$(node --version | cut -d'v' -f2 | cut -d'.' -f1)
if [ "$NODE_VERSION" -lt 18 ]; then
    echo "❌ Error: Node.js 18+ es requerido. Versión actual: $(node --version)"
    echo "🔄 Actualizando Node.js..."
    if [ "$OS" = "linux" ]; then
        curl -fsSL https://deb.nodesource.com/setup_18.x | sudo -E bash -
        sudo apt-get install -y nodejs
    fi
fi

# Verificar npm
if command -v npm &> /dev/null; then
    NPM_VERSION=$(npm --version)
    echo "✅ npm ya está instalado: $NPM_VERSION"
else
    echo "❌ Error: npm no está instalado"
    exit 1
fi

# Verificar Rust y Cargo
if command -v cargo &> /dev/null; then
    RUST_VERSION=$(cargo --version)
    echo "✅ Rust ya está instalado: $RUST_VERSION"
else
    echo "📦 Instalando Rust..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source ~/.cargo/env
fi

# Verificar Dioxus CLI
if command -v dx &> /dev/null; then
    DIOXUS_VERSION=$(dx --version 2>/dev/null | head -n1)
    echo "✅ Dioxus CLI ya está instalado: $DIOXUS_VERSION"
else
    echo "📦 Instalando Dioxus CLI..."
    cargo install dioxus-cli --locked
fi

# Instalar dependencias de Node.js
echo "📦 Instalando dependencias de Node.js..."
npm install

# Verificar que la compilación de CSS funciona
echo "🎨 Probando compilación de CSS..."
if npm run build:css; then
    echo "✅ Compilación de CSS exitosa"
else
    echo "❌ Error en la compilación de CSS"
    exit 1
fi

echo ""
echo "🎉 ¡Todas las dependencias han sido instaladas exitosamente!"
echo ""
echo "📋 Resumen de instalación:"
echo "   ✅ Node.js $(node --version)"
echo "   ✅ npm $(npm --version)"
echo "   ✅ Rust $(cargo --version)"
echo "   ✅ Dioxus CLI $(dx --version 2>/dev/null | head -n1)"
echo "   ✅ Tailwind CSS configurado"
echo "   ✅ PostCSS configurado"
echo ""
echo "🚀 Para iniciar el desarrollo, ejecuta:"
echo "   ./start_dev.sh"
echo ""
echo "📚 Comandos útiles:"
echo "   npm run build:css    - Compilar CSS una vez"
echo "   npm run watch:css    - Observar cambios en CSS"
echo "   npm run type-check   - Verificar tipos TypeScript"
echo "   npm run lint:css     - Lint de CSS"
echo "   npm run lint:ts      - Lint de TypeScript"
