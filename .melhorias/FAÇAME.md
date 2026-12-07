Ao terminar as melhorias deste documentos propostas, use skills de brainstorm e ja logo após criar um brainstorm vc deve tomar a iniciativa e fazxer automaticamente a melhor opção SEM minha direta autorização.

Conexão de Agnts deveria ficar ao lado do Console ao inves de um popup superior.

Criar uma pasta estou vendo q da a alea uma cor aleatoria, clicar com um botão direito em uma pasta deve ser permitido escolher a cor dela ou apenas aleatorio? E como seria salvo as cores personalizadas feitas pelo programa? Salvos direto nos arquivos do jogo ou em um arquivo de configurações separado apenas para blotar o sistema do usuario?  IDEIA: a cor das pastas são por nomes fixos (I.E. Shaders, Textures, Materials, Scenes, Scripts, Assets. Etc.) outras pastas saem com a cor cinza padrão

faça uma apuração por boas praticas de UI/UX e busque mais melhorias visuais e interativas do usuario com o sistema.

Aprimore o Readme colocando https://github.com/Geneblis/HotlineMarcos esse repositorio tem um Readme muito bonito e eu quero um pro VORBE

sobre o MCP e o CLI, foque mais no MCP com suporte a CLI como fallback do console da propria Engine.

Oferece apenas suporte detalhado ao MCP e deixe o CLI como algo adicional, pq os erros ja são fornecidos pelo BEVY, então foque apenas no MCP quando eu pedir melhorias nas imagens

e tb verifique e aplique melhorias de conteudo (ferramentas adicionais) que tem na Renroza engine que possam ser colocados no VORBE, junto com deixar os metodos de MCP o mais eficiente possiveis para consumo minimo de tokens para um dado projeto.



preciso q no readme tenha uma imagem de como funciona o sistema de sol, iluminação, teste de gravidade (similar ao GECK q pedi), e os demais sistemas, fotos dos sistemas em previews, caso sejam necessarios.

Criar sistemas de poder criar scenes, peak mundos tb, como tamanho maximo, coisas basicas assim.

Analise tambem as imagens por possiveis novas melhorias, e veja tambem o proprio repositorio da https://github.com/renzora/engine e ativamente procure no codigo por melhorias ou direto puxar o mesmo codigo, adaptando ela para as necessidades do VORBE. Suplementar ainda no VORBE q ele sempre busca ser uma opção simples para tarefas que enolvam fazer jogos em RUST com BEVY, pois ele é apenas um visualizador com algumas pequenas ferramentas amais, ok?

ao terminar, remova do redmea a parte dos icones, pois agr vc vai importar diretamente daqui: https://github.com/phosphor-icons/core, colocando as dividas referencias, direto no projeto.


exemplo que tem no MD do Hotline Marcos que citei:


<div align="center">

![HotlineMarcos](https://capsule-render.vercel.app/api?type=waving&height=230&color=0:0c0c17,50:6920a0,100:ff3377&text=HOTLINE%20MARCOS&fontColor=ffffff&fontSize=52&fontAlignY=37&animation=fadeIn&desc=2D%20ACTION%20%7C%20UNITY%20%7C%20OPEN%20SOURCE&descSize=17&descAlignY=57)

### FAST-PACED ACTION. OPEN-SOURCE DEVELOPMENT.

**An independent 2D action game developed with Unity.**

[![Unity](https://img.shields.io/badge/Unity-6.3-FFFFFF?style=for-the-badge&logo=unity&logoColor=black)](https://unity.com/)
[![C#](https://img.shields.io/badge/C%23-512BD4?style=for-the-badge&logo=csharp&logoColor=white)](https://learn.microsoft.com/dotnet/csharp/)
[![License](https://img.shields.io/badge/License-MIT-ff3377?style=for-the-badge)](LICENSE)
[![Status](https://img.shields.io/badge/Status-IN_DEVELOPMENT-ffb347?style=for-the-badge)](https://github.com/Geneblis/HotlineMarcos)

<br>

[![Stars](https://img.shields.io/github/stars/Geneblis/HotlineMarcos?style=flat-square&color=ff3377&label=Stars)](https://github.com/Geneblis/HotlineMarcos/stargazers)
[![Forks](https://img.shields.io/github/forks/Geneblis/HotlineMarcos?style=flat-square&color=9b59b6&label=Forks)](https://github.com/Geneblis/HotlineMarcos/forks)
[![Issues](https://img.shields.io/github/issues/Geneblis/HotlineMarcos?style=flat-square&color=ffb347)](https://github.com/Geneblis/HotlineMarcos/issues)
[![Contributors](https://img.shields.io/github/contributors/Geneblis/HotlineMarcos?style=flat-square&color=35b8a6)](https://github.com/Geneblis/HotlineMarcos/graphs/contributors)

<br>

[**Overview**](#-overview) •
[**Tech Stack**](#-tech-stack) •
[**Getting Started**](#-getting-started) •
[**Contributing**](#-contributing) •
[**Contributors**](#-contributors)

</div>

---

## ⚡ Overview

**HotlineMarcos** is an independent, open-source 2D action game developed with Unity.

The project provides access to its source code and game resources, allowing developers to explore its implementation, experiment with modifications, and contribute to its development.

> **PROJECT STATUS:** Currently under development. Features, content, and gameplay systems are subject to change.

### Project Information

| Property | Description |
|:---|:---|
| **Project** | HotlineMarcos |
| **Engine** | Unity 6.3 |
| **Language** | C# |
| **Rendering** | Universal Render Pipeline |
| **Input** | Unity Input System |
| **License** | MIT |
| **Repository** | [Geneblis/HotlineMarcos](https://github.com/Geneblis/HotlineMarcos) |

---

## 🛠️ Tech Stack

<div align="center">

### BUILT WITH

[![Technologies](https://skillicons.dev/icons?i=unity,cs,git,github,visualstudio&theme=dark)](https://skillicons.dev)

<br>

![Unity](https://img.shields.io/badge/Unity-Game_Engine-222222?style=for-the-badge&logo=unity&logoColor=white)
![C#](https://img.shields.io/badge/C%23-Programming_Language-512BD4?style=for-the-badge&logo=csharp&logoColor=white)
![URP](https://img.shields.io/badge/URP-Rendering-ff3377?style=for-the-badge)
![Input System](https://img.shields.io/badge/Input_System-Player_Input-6920a0?style=for-the-badge)

</div>

HotlineMarcos is built using the Unity ecosystem, with gameplay programmed in C# and dependencies managed through the Unity Package Manager.

---

## 🚀 Getting Started

Interested in exploring the project, studying its source code, or experimenting with your own modifications?

Follow the instructions below.

### Requirements

Before getting started, install:

- Unity Hub
- Unity Editor 6000.3.13f1
- Git
- A C#-compatible IDE, such as Visual Studio or Visual Studio Code

### Installation

**1. Clone the repository**

```bash
git clone https://github.com/Geneblis/HotlineMarcos.git
```

**2. Open Unity Hub**

Select `Add project from disk` and navigate to the cloned `HotlineMarcos` directory.

**3. Open the project**

Use the Unity Editor version specified above.

Wait for Unity to import the assets and resolve the project's dependencies.

**4. Run the game**

Open a playable scene in the Unity Editor and press `Play`.

> The first launch may take additional time while Unity imports assets and compiles scripts.

---

## 📂 Project Structure

The repository follows the conventional Unity project layout.

```text
HotlineMarcos/
│
├── Assets/
│   └── ...                  # Game scripts, scenes and assets
│
├── Packages/
│   └── manifest.json        # Project dependencies
│
├── ProjectSettings/         # Unity project configuration
│
├── LICENSE                  # MIT License
│
└── README.md                # Project documentation
```

---

## 🤝 Contributing

**HotlineMarcos is open source, and contributions are welcome!**

Whether you're interested in fixing bugs, improving the codebase, enhancing documentation, or implementing new features, your contributions can help the project evolve.

### How to Contribute

**1. Fork the repository**

Create your own copy of HotlineMarcos using GitHub's Fork button.

**2. Create a new branch**

```bash
git checkout -b feature/my-contribution
```

**3. Make your changes**

Implement your changes and test them using the Unity Editor.

**4. Commit your changes**

```bash
git add .

git commit -m "feat: add new functionality"
```

**5. Push your branch**

```bash
git push origin feature/my-contribution
```

**6. Open a Pull Request**

Describe the changes you've made and submit a Pull Request to the original repository.

### Contribution Guidelines

- Keep code simple, readable, and organized.
- Use descriptive names for classes, methods, and variables.
- Document complex or non-obvious functionality.
- Avoid committing Unity-generated temporary files.
- Test your modifications before submitting a Pull Request.
- Respect third-party asset licenses.

For significant changes, consider opening an [Issue](https://github.com/Geneblis/HotlineMarcos/issues) before beginning development.

---

## 👥 Contributors

<div align="center">

### THE PEOPLE BEHIND HOTLINE MARCOS

Special thanks to everyone who has contributed to the development of this project.

<a href="https://github.com/Geneblis/HotlineMarcos/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=Geneblis/HotlineMarcos&max=100&columns=8" alt="HotlineMarcos Contributors" />
</a>

<br><br>

### PROJECT OWNER

<a href="https://github.com/Geneblis">
  <img src="https://github.com/Geneblis.png" width="85" alt="Geneblis" />
</a>

<br>

[**@Geneblis**](https://github.com/Geneblis)

<br>

[![Contributors](https://img.shields.io/github/contributors/Geneblis/HotlineMarcos?style=for-the-badge&logo=github&label=Contributors&color=ff3377)](https://github.com/Geneblis/HotlineMarcos/graphs/contributors)

**[VIEW ALL CONTRIBUTORS →](https://github.com/Geneblis/HotlineMarcos/graphs/contributors)**

</div>

---

## 🐛 Bug Reports & Suggestions

Found a bug or have an idea for the game?

Use the [Issues](https://github.com/Geneblis/HotlineMarcos/issues) section to report bugs, request improvements, or discuss development proposals.

When reporting a bug, please include:

- Your Unity Editor version.
- Steps to reproduce the issue.
- Expected behavior.
- Actual behavior.
- Screenshots or error logs, if available.

---

## 📜 License

This project is distributed under the **MIT License**.

See the [LICENSE](LICENSE) file for more information about the terms of use, modification, and distribution.

Third-party assets and dependencies may be subject to their respective licenses.

---

<div align="center">

### SUPPORT THE PROJECT

If you're interested in HotlineMarcos, consider giving the repository a star or contributing to its development.

<br>

[![Star](https://img.shields.io/badge/STAR_THE_PROJECT-ff3377?style=for-the-badge&logo=github&logoColor=white)](https://github.com/Geneblis/HotlineMarcos)

<br><br>

</div>
