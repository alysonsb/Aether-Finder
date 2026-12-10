<div align="center">

<img src="assets/aether-logo.png" alt="Aether Finder Logo" width="88" height="88" />

# ✨ Aether Finder

### O explorador de arquivos ultraleve, acelerado por GPU e estilo macOS para Windows — escrito 100% em Rust 🦀

**[🇺🇸 English](README.md)** | **🇧🇷 Português**

<br />

[![Rust](https://img.shields.io/badge/Rust-100%25%20Nativo-orange?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Windows](https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-0078D6?style=for-the-badge&logo=windows11&logoColor=white)](https://www.microsoft.com/windows)
[![Performance](https://img.shields.io/badge/GPU-60%2B%20FPS-7c6efa?style=for-the-badge&logo=opengl&logoColor=white)](#)
[![Size](https://img.shields.io/badge/Binário-~6%20MB%20Standalone-2ecc71?style=for-the-badge)](#)
[![License](https://img.shields.io/badge/Licença-MIT-blue?style=for-the-badge)](LICENSE)

<br />

[📸 Capturas de Tela](#-capturas-de-tela) •
[✨ Recursos](#-principais-recursos) •
[⚡ Comparativo](#-aether-finder-vs-windows-explorer) •
[⬇️ Instalação](#️-instalação) •
[⌨️ Atalhos](#️-atalhos-de-teclado) •
[🛠️ Compilar](#️-como-compilar-do-código-fonte)

</div>

---

## 📸 Capturas de Tela

<div align="center">

### 🗂️ Explorador em Grade 3D — Barra Lateral Flutuante, Multi-Painéis & Cor Predominante
<img src="assets/screenshots/explorer-grid.jpg" alt="Aether Finder — Explorador em Grade 3D" width="100%" />

<br /><br />

<table>
  <tr>
    <td align="center" width="50%">
      <b>🧹 Limpeza Inteligente + Mapa Expansível de C:</b><br /><br />
      <img src="assets/screenshots/smart-clean.jpg" alt="Limpeza Inteligente" width="100%" />
    </td>
    <td align="center" width="50%">
      <b>📦 Pacotes e Apps Instalados (Windows, WinGet, pip, Cargo, npm)</b><br /><br />
      <img src="assets/screenshots/installed.jpg" alt="Pacotes e Apps Instalados" width="100%" />
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <b>💾 Utilitário de Disco (DiskPart, ISO & VHDX)</b><br /><br />
      <img src="assets/screenshots/disk-utility.png" alt="Utilitário de Disco" width="100%" />
    </td>
    <td align="center" width="50%">
      <b>♻️ Recuperar Arquivos Apagados (Lixeira + Varredura Profunda)</b><br /><br />
      <img src="assets/screenshots/recovery.png" alt="Recuperar Arquivos Apagados" width="100%" />
    </td>
  </tr>
</table>

<br />

### ⚙️ Ajustes — Tema, 8 Cores Predominantes, Etiquetas & Integração com o Windows
<img src="assets/screenshots/settings.png" alt="Painel de Ajustes do Aether Finder" width="420" />

</div>

---

## ✨ Principais Recursos

<table>
  <tr>
    <td width="50%" valign="top">

### 🚀 Navegação & Multitarefas
- 🗂️ **3 Modos de Exibição:** **Grade** (pastas 3D + prévia de arquivos), **Lista** moderna e **Colunas de Miller** redimensionáveis.
- 🪟 **Layouts Multi-Painéis:** abra **1, 2, 3 (Principal + 2 Empilhados)** ou **4 painéis (2×2)** ao mesmo tempo com divisórias arrastáveis, `Tab` para alternar foco e `F5`/`F6` para copiar/mover entre painéis.
- 📑 **Abas Múltiplas** (`Ctrl+T` / `Ctrl+W`) e busca instantânea + busca recursiva em segundo plano (`Ctrl+F`).
- 👁️ **Quick Look (`Espaço`):** pré-visualize imagens (com zoom contínuo via `Ctrl+Scroll`) e código-fonte com destaque de sintaxe sem abrir outro app.
- 🖱️ **Drag & Drop Real:** arraste a própria pasta 3D entre painéis, abas ou favoritos (`Ctrl+Arrastar` para copiar).
- 📦 **7-Zip Integrado:** clique com o botão direito para *Extrair aqui*, *Extrair para `<pasta>/`*, *Abrir no 7-Zip* ou *Compactar em `.zip` / `.7z`* (com fallback automático para o `tar.exe` nativo).

    </td>
    <td width="50%" valign="top">

### 🎨 Visual & Personalização
- 🌗 **Modo Escuro & Claro** com cantos arredondados nativos (Win32) e barra lateral flutuante.
- 🎨 **8 Cores Predominantes:** *Violeta, Azul, Ciano, Verde, Laranja, Rosa, Vermelho e Grafite* — adapta pastas 3D, botões, seleções e barras ao vivo.
- 🏷️ **Etiquetas Personalizáveis (Tags):** renomeie, troque cores, crie novas etiquetas ilimitadas e filtre arquivos por tag.
- ⚙️ **Ajustes Inteligentes (`Ctrl+,`):** arquivos ocultos (`Ctrl+H`), extensões de arquivos, pastas sempre primeiro e integração/restauração do Explorer em 1 clique.

### 🛠️ Ferramentas Integradas
- 🧹 **Liberar Espaço:** limpa temporários, caches de dev (`npm`, `pip`, `Cargo`, `Gradle`, `NuGet`), instaladores e mostra um **mapa expansível de uso do disco `C:`** com botão *Abrir Pasta*.
- 📦 **Instalados:** lista programas do Windows + `WinGet`, `npm`, `pip` e `Cargo` com barra segmentada, ordenação por peso/data/A–Z e acesso direto à pasta instalada.
- 💾 **Discos (Utilitário de Disco):** gerencia discos e pendrives, formatação e limpeza **DiskPart** segura para externos (nunca toca em `C:`), montar `.iso`/`.img`/`.vhdx`, criar disco virtual `.vhdx`, reparar e ejetar.
- ♻️ **Recuperação:** restaura arquivos da Lixeira (`$I`/`$R`) para o local original com 1 clique + integração com **Windows File Recovery (`winfr`)**.

    </td>
  </tr>
</table>

---

## ⚡ Aether Finder vs Windows Explorer

| Recurso | ✨ Aether Finder | 📁 Windows Explorer |
| --- | :---: | :---: |
| Renderização GPU nativa (Rust + OpenGL) | ✅ | ❌ |
| Multi-Painéis (2, 3 e 4 pastas simultâneas) | ✅ | ❌ |
| Colunas de Miller estilo macOS | ✅ | ❌ |
| Quick Look (`Espaço`) com zoom e código | ✅ | ❌ |
| Etiquetas coloridas personalizáveis | ✅ | ❌ |
| 8 Cores predominantes nas pastas 3D | ✅ | ❌ |
| Limpeza Inteligente + Mapa de uso de `C:` | ✅ | ❌ |
| Lista de Apps & Pacotes (`WinGet`/`npm`/`pip`/`Cargo`) | ✅ | ❌ |
| Utilitário de Disco (DiskPart + ISO + VHDX) | ✅ | ❌ |
| Recuperação rápida de arquivos apagados | ✅ | ❌ |
| 7-Zip integrado no menu de contexto | ✅ | ⚠️ Parcial |

---

## ⬇️ Instalação

1. Baixe o instalador **`AetherFinder-Setup.exe`** na aba **[Releases](../../releases)**.
2. Execute o instalador e escolha:
   - 👤 **Apenas para o usuário atual** *(sem precisar de Admin)* ou 👥 **Todos os usuários** *(solicita Administrador)*;
   - 📁 A pasta de instalação desejada;
   - ☑️ *(Opcional)* Definir o **Aether Finder** como gerenciador padrão ao abrir pastas.
3. Quer voltar ao Explorador do Windows padrão a qualquer momento? Abra **⚙️ Ajustes (`Ctrl+,`) → Restaurar Explorer Padrão** ou desinstale normalmente pelo Windows.

> **🛡️ Nota sobre Antivírus:** por ser um projeto open-source independente sem certificado comercial de assinatura de código (*Code Signing*), alguns antivírus podem exibir um aviso preventivo na primeira execução. Todo o código é aberto e auditável — você também pode compilar diretamente do código-fonte abaixo.

---

## ⌨️ Atalhos de Teclado

| Atalho | Ação |
| :---: | --- |
| `Espaço` | 👁️ Quick Look (pré-visualização rápida) |
| `Ctrl + T` / `Ctrl + W` | 📑 Nova aba / Fechar aba |
| `Ctrl + F` | 🔍 Focar na busca |
| `Ctrl + L` | 🧭 Digitar caminho manualmente |
| `Ctrl + H` | 👻 Mostrar/ocultar pastas e arquivos ocultos |
| `Ctrl + Shift + N` | 📁 Criar nova pasta |
| `Ctrl + ,` | ⚙️ Abrir Ajustes |
| `F2` | ✏️ Renomear item selecionado |
| `Tab` | 🪟 Alternar painel ativo (modo Multi-Painéis) |
| `F5` / `F6` | 📋 Copiar / Mover para o próximo painel (Multi-Painéis) |
| `Alt + ←` / `Alt + →` | ◀️ Voltar / ▶️ Avançar no histórico |
| `Ctrl + Alt + E` | ⚡ Abrir o Aether Finder (via atalho instalado) |

---

## 🛠️ Como Compilar do Código-Fonte

### Pré-requisitos
- **Windows 10 ou 11 (x64)**
- **Rust** (`rustup` com toolchain `stable-x86_64-pc-windows-gnu` ou `msvc`)
- *(Opcional)* **Inno Setup 6** para gerar o instalador `.exe`

```powershell
# 1. Compilar o executável standalone (~6 MB)
cargo build --release --bin aether-finder

# Saída: target\release\aether-finder.exe
```

```powershell
# 2. (Opcional) Gerar o instalador AetherFinder-Setup.exe
& "C:\Program Files (x86)\Inno Setup 6\ISCC.exe" installer\AetherFinder.iss

# Saída: dist\AetherFinder-Setup.exe
```

---

## 🧩 Arquitetura do Projeto

```text
aether-finder/
├── assets/
│   ├── aether.ico           # Ícone multi-resolução (16/32/48/256px)
│   ├── aether-logo.png      # Logo para o README
│   └── screenshots/         # Capturas de tela do app
├── installer/
│   └── AetherFinder.iss     # Script do instalador Inno Setup 6
└── src/
    ├── main.rs              # Entrada e configuração da janela GPU
    ├── state.rs             # Estado global, abas, painéis e histórico
    ├── config.rs            # Persistência JSON (%APPDATA%\aether-finder\config.json)
    ├── theme.rs             # Temas Dark/Light + cor predominante dinâmica
    ├── fs_engine.rs         # Leitura, ordenação, busca recursiva e cópia assíncrona
    ├── watcher.rs           # Atualização automática em tempo real
    ├── preview.rs           # Miniaturas assíncronas e Quick Look
    ├── icons.rs             # Ícones vetoriais e pastas 3D
    ├── archive.rs           # Integração 7-Zip + fallback tar.exe
    ├── cleaner.rs           # Limpeza Inteligente + mapa de uso de C:
    ├── installed.rs         # Scanner Windows / WinGet / npm / pip / Cargo
    ├── disks.rs             # Utilitário de Disco (DiskPart, ISO, VHDX)
    ├── recovery.rs          # Recuperação da Lixeira ($I/$R) + winfr
    ├── win_native.rs        # Win32 DWM, cantos arredondados e Registro
    └── ui/                  # Interface gráfica modular (views, sidebar, modais e ferramentas)
```

---

## 📄 Licença

Este projeto é distribuído sob a licença **[MIT](LICENSE)**. Sinta-se à vontade para usar, modificar, contribuir e compartilhar!

<div align="center">
  <br />
  <sub>Feito com 🦀 Rust e ❤️ para deixar o Windows mais rápido e bonito.</sub>
</div>
