# 360-Manager

### Description

**360 Manager** is a desktop application developed in **Rust**, designed for managing content on **Xbox 360** consoles, featuring:

- Automatic console discovery on the local network.
- Intelligent recognition of locally stored content.
- Automated installation of games, DLCs, and Title Updates (TUs).

This application aims to simplify the manual procedures involved in transferring, identifying, organizing, and installing content on **modified** Xbox 360 consoles.

### Motivation

Managing Xbox 360 content through conventional FTP clients requires users to understand different storage formats (GOD, XeX, etc.), the console's directory structure, and the corresponding paths for each type of content.

**360 Manager** aims to centralize these operations within a specialized application, reducing the complexity of manual procedures and providing a more intuitive content management experience.

### Objectives

- Develop a specialized FTP client for file transfer and management.
- Implement mechanisms for discovering and identifying Xbox 360 consoles on the local network.
- Recognize and classify different Xbox 360 content formats.
- Automate content installation procedures.
- Provide an intuitive user interface that integrates the application's capabilities.

### Planned Features

- Manual console connection and automatic console discovery.
- Remote file and directory management via FTP.
- Bidirectional file transfer.
- Recognition of games in GOD and XeX formats.
- Recognition of DLCs and Title Updates (TUs).
- Metadata extraction and interpretation.
- Console registration and persistence.
- Intelligent content installation.
- File transfer visualization and monitoring.

## Roadmap

The development of 360 Manager will follow an incremental approach, divided into five main phases. The first three establish the technical foundation of the application, while the remaining two focus on building and integrating the final product.

### Phase 1 — FTP Client

- [ ] Connection establishment and termination.
- [ ] FTP server authentication.
- [ ] Command transmission and response interpretation.
- [ ] Remote directory navigation.
- [ ] File and directory management.
- [ ] Bidirectional file transfer.
- [ ] Communication error handling.

### Phase 2 — Console Discovery and Metadata Recognition

- [ ] Device discovery on the local network.
- [ ] Research into Xbox 360 console identification mechanisms.
- [ ] Research into metadata that Xbox 360 consoles can expose.
- [ ] Verification of discovered consoles.
- [ ] Manual console registration.
- [ ] Persistent connection settings.

### Phase 3 — Content Format Recognition (GOD and XeX Games, TUs, and DLCs) and Metadata Extraction

- [ ] Research into Xbox 360 content formats.
- [ ] Recognition of games in GOD format.
- [ ] Recognition of games in XeX format.
- [ ] Recognition of DLCs and Title Updates.
- [ ] Metadata extraction.
- [ ] Content classification and validation.

### Phase 4 — User Interface

- [ ] User interface design.
- [ ] Integration of technical components.
- [ ] Local and remote file explorer.
- [ ] Console management panel.
- [ ] Content library.
- [ ] File transfer status visualization.

### Phase 5 — Intelligent Content Installation

- [ ] Automatic determination of installation paths on the console.
- [ ] Content and compatibility validation.
- [ ] Automated content transfer and installation.
- [ ] Verification of installed content.
- [ ] Installation conflict and error handling.

## Technologies

| Technology | Purpose |
| --- | --- |
| Rust | Development language |
| Cargo | Dependency management, compilation, and testing |
| FTP | Communication and file transfer protocol |
| TCP/IP | Communication between network devices |

Additional technologies will be selected as research progresses and the project's technical requirements are defined.

## Project Status

**360 Manager** is currently in the early stages of planning, research, and development.

The features described above represent the preliminary scope of the project and are subject to change as development progresses and their technical feasibility is validated.

### Disclaimer

**360 Manager** is an independent project and is not affiliated with, sponsored by, or endorsed by Microsoft or Xbox.

The application is intended for managing consoles and content that users are authorized to access and use.

**THIS PROJECT DOES NOT PROVIDE ANY COPYRIGHTED CONTENT, INCLUDING GAMES, DLCs, OR TITLE UPDATES.**


