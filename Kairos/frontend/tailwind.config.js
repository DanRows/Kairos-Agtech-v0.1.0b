/** @type {import('tailwindcss').Config} */
module.exports = {
  content: [
    "./src/**/*.rs",
    "./public/**/*.html",
    "./index.html"
  ],
  theme: {
    extend: {
      // Preservar colores existentes de Kairos
      colors: {
        primary: {
          50: '#eff6ff',
          100: '#dbeafe',
          200: '#bfdbfe',
          300: '#93c5fd',
          400: '#60a5fa',
          500: '#2c5282', // Color principal de Kairos
          600: '#2563eb',
          700: '#1d4ed8',
          800: '#1e40af',
          900: '#1e3a8a',
        },
        secondary: {
          50: '#f0f9ff',
          100: '#e0f2fe',
          200: '#bae6fd',
          300: '#7dd3fc',
          400: '#38bdf8',
          500: '#4299e1', // Color secundario de Kairos
          600: '#0284c7',
          700: '#0369a1',
          800: '#075985',
          900: '#0c4a6e',
        },
        kairos: {
          green: '#2D7A32',
          'green-light': '#4CAF50',
          'blue-dark': '#2c5282',
          'blue-light': '#4299e1',
        }
      },
      fontFamily: {
        'sans': ['Inter', 'Segoe UI', 'Roboto', 'Arial', 'sans-serif'],
      },
      borderRadius: {
        'sm': '8px',
        'md': '12px',
        'lg': '16px',
      },
      boxShadow: {
        'sm': '0 2px 6px rgba(0, 0, 0, 0.06)',
        'md': '0 8px 24px rgba(0, 0, 0, 0.08)',
        'lg': '0 16px 40px rgba(0, 0, 0, 0.12)',
      }
    },
  },
  plugins: [],
  // Preservar estilos existentes
  corePlugins: {
    preflight: false, // No resetear estilos base
  }
}
