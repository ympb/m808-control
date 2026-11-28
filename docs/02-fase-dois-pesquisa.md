# Fase Dois — Pesquisa de projetos existentes

Data: 2026-11-28. Fontes: GitHub (README, código-fonte e API), buscas na web. Nenhum código foi baixado para o sistema; a leitura foi remota e somente de texto.

## Termos pesquisados

`Redragon M808 Linux`, `Redragon Storm M808 HID`, `Redragon M808 USB protocol`, `Redragon M808 VID PID`, `Redragon M808 reverse engineering`, `Redragon M808 RGB control`, `Redragon M808 DPI Linux`, `Redragon M808 polling rate`, `Redragon M808 button mapping`, `Redragon M808 macro Linux`, `Redragon M808 onboard memory`, `Redragon M808 open source`, `Redragon M808 HIDAPI`, `Redragon M808 hidraw`, `Redragon M808 libusb`, `libratbag`, `Piper`, `mouse_m908`, `usb-mouse-config`, `Dragonize`.

## Resultados por projeto

### 1. dokutan/mouse_m908

| Campo | Valor |
|---|---|
| URL | https://github.com/dokutan/mouse_m908 |
| Licença | **GPL-3.0-or-later** |
| Linguagem | C++ |
| Dependências | libusb-1.0 |
| Estado | **Não desenvolvido ativamente**; PRs aceitos, autor não implementa novos recursos |
| Dispositivos | M908 (completo), M719 (completo), vários parciais/experimentais/genéricos |
| M808 especificamente? | **Sim**: `Redragon M998-RGB / M808-RGB` — `0x04d9:0xfc5f`, classificação **generic** |
| Funções suportadas | No backend genérico: perfil ativo, DPI, polling, RGB, botões, macros — **porém o projeto alerta que em "generic" só se deve esperar troca de perfil** |
| Protocolo documentado? | Parcialmente: implementado em código; sem especificação formal. Report IDs e transfers deduzíveis do código |
| Testes | Testes no M908/M719; **nenhum teste no M808** |
| Risco | O próprio README alerta: "pode deixar o mouse inutilizável"; genérico = maior risco |
| Reutilizável? | **Sim, como referência de protocolo**; GPL-3.0 exige compatibilidade se código for copiado |
| Classificação | **Parcialmente confirmado** (protocolo da família, não validado neste PID) |

Trecho relevante do README (tradução): *"generic: nada se conhece sobre este mouse, nenhum código específico foi escrito. Espere nada além de trocar o perfil ativo (outros recursos podem funcionar por sorte). Haverá bugs, potencialmente impedindo o mouse de funcionar corretamente."*

Protocolo observado no código (`include/generic/writers.cpp` e `readers.cpp`):

- Escrita: `libusb_control_transfer(handle, 0x21, 0x09, 0x0302, 0x0002, buf, 16 ou 64, 1000)`
  - `0x21` = HOST→DEVICE | CLASS | INTERFACE
  - `0x09` = `SET_REPORT`
  - `wValue 0x0302` = tipo Feature (3), Report ID `0x02`; `0x0303` = Report ID `0x03`
  - `wIndex 0x0002` = interface 2
- Leitura: `libusb_control_transfer(handle, 0xa1, 0x01, 0x0302|0x0303, 0x0002, buf, len, 1000)`
- `write_profile()` envia 6 pacotes de 16 bytes com `buffer[0][8] = profile`
- `write_settings()` envia blocos de 16/64 bytes para DPI, RGB, polling, mapeamento de botões
- `write_macro()` envia 16 + 256 + 16 bytes (15 slots, até ~67 ações por macro)

**Importante:** a leitura de configuração é marcada no próprio código como "untested" e "This appears to be wrong" em trechos do parser de macros. Não tratar como confiável sem validação.

### 2. vitormoreiradesenvolvedor/dragonize

| Campo | Valor |
|---|---|
| URL | https://github.com/vitormoreiradesenvolvedor/dragonize |
| Licença | **AGPL-3.0** |
| Linguagem | **Rust** |
| UI | `egui` (vendor patchado), Wayland via winit |
| Transporte | **hidraw**, com udev rule `TAG+="uaccess"` restrita a PIDs 04d9 |
| Estado | Ativo — último push 2026-11-27 (3 stars, 1 issue aberto) |
| Dispositivos | 374 modelos (171 mouses, 203 teclados) extraídos do driver universal RDCfg.exe |
| M808 especificamente? | Registro derivado de `RDCfg.exe`, que cobre `04d9:fc2a..fc75` — faixa que inclui `fc5f`. Porém o README afirma: **testado em hardware apenas M801-RGB e M711 Cobra** |
| Funções suportadas | Botões, macros com gravação, DPI, polling, RGB, 5 perfis onboard, detecção/hotplug, dominante em segundo plano |
| Protocolo documentado? | **Sim — detalhadamente em `MECHANICS.md`** |
| Testes | Testes unitários no projeto; hardware apenas para M801 |
| Risco | Mesma família; porém implementação para fc5f não foi testada em hardware real |
| Reutilizável? | **Alta** — Rust, hidraw, protocolo documentado, UI pronta. AGPL-3.0 é compatível com projeto open-source, mas impõe obrigações de rede se hospedado |
| Classificação | **Experimental / não testado para M808** |

Protocolo documentado em `MECHANICS.md` (família Holtek, verificado no M801, derivado de RDCfg.exe para os demais):

| Pacote | Significado |
|---|---|
| `02 f5 00` / `02 f5 01` | abrir / fechar sessão |
| `ID f2 LO HI LEN` + GET | leitura; resposta com dados a partir do endereço pedido |
| `ID f3 LO HI LEN 00 00 00 DATA` | escrita |
| `02 f1 02 MASK` | commit (`0x01` perfil, `0x02` global, `0x04` botões, `0x10` DPI) |

Mapa de memória: `0x2c` perfil ativo; `0x32+2p` intervalo de polling (1/2/4/8 ms = 1000/500/250/125 Hz); bases de perfil `0x40/0x100/0x1b0/0x260/0x310`; DPI em `base+4+6i`; botões em `base+0x42`; iluminação em `0x449+8p`; macros em `0x478+200*slot`.

Aviso do próprio projeto: *"Not verified on hardware: everything specific to models other than the M801"*.

### 3. ernesto-elsaesser/usb-mouse-config

| Campo | Valor |
|---|---|
| URL | https://github.com/ernesto-elsaesser/usb-mouse-config |
| Licença | não verificada em detalhe |
| Linguagem | Python (`pyusb`) |
| Estado | — |
| M808 | Sim: lista `M808 | fc5f` na tabela de PIDs |
| Funções | luz, polling, DPI, mapeamento de teclas via protocolo derivado do `mouse_m908` |
| Testes | Aviso explícito: "never tested on most of these models" |
| Classificação | **Não testado** |
| Utilidade | Referência secundária de códigos (DPI, keycodes, poll rates) |

### 4. GUIs de terceiros para mouse_m908

- https://github.com/Tayvall/m908-gui
- https://github.com/robinsiebler/mouse-config-gui
- https://www.reddit.com/r/Redragon/comments/1unvqo1/ (Mouse Configurator, 2026)

Classificação: **não avaliadas em profundidade**; dependem do backend `mouse_m908`, portanto herdam o status "generic" para o M808.

### 5. libratbag / Piper

| Campo | Valor |
|---|---|
| URL | https://github.com/libratbag/libratbag , https://github.com/libratbag/piper |
| Licença | GPL (projeto livre) |
| M808 / `04d9:fc5f` | **Nenhuma entrada específica encontrada** nas buscas realizadas |
| Classificação | **Desconhecido / sem evidência de suporte ao M808** |

### 6. Salamandra / projetos antigos

Referenciados em discussões como antecessores do `mouse_m908` para mouses Redragon. Não encontrada manutenção recente nem código específico para `fc5f` nesta pesquisa. Classificação: **desconhecido / histórico**.

## Síntese da Decisão Arquitetural (proposta)

Estratégia escolhida preliminarmente: **opção 5 — combinar bibliotecas/projetos existentes**, com these:

1. **Reutilizar o protocolo documentado e a experiência de `Dragonize`** (Rust + hidraw + udev restrita + descoberta de interface por report descriptor). É o projeto mais próximo do alvo: Rust, Wayland, hidraw, e documentação de protocolo.
2. **Usar `mouse_m908` como segunda referência** para o backend genérico e os comandos de feature report (por ser GPL-3.0, evitar copiar código diretamente sem adotar a licença; usar como especificação).
3. **Não fazer fork direto nem reempacotar** nenhum dos dois: o objetivo é um aplicativo próprio (M808 Control) com state model explícito, validação, queue segura e UI AMOLED; forks trariam acoplamento a arquiteturas e licenças distintas (AGPL vs GPL).
4. **Não criar protocolo novo.** O protocolo Holtek/RDCfg é hipótese forte; deve ser **validada** no exemplar do usuário antes de qualquer escrita.

**Motivo:** maximiza evidência e minimiza risco. Ambos os projetos chegaram ao mesmo VID/PID e ao mesmo mecanismo de feature reports de forma independente; nenhum deles, porém, confirma o M808 em hardware. O trabalho restante é de **validação responsável**, não de invenção.

## Lacunas de pesquisa

- Não foi encontrada captura USB pública específica do M808 (`fc5f`).
- Não foi possível confirmar sensor, DPI máximo, número de botões ou efeitos deste exemplar sem leitura do dispositivo.
- Não foi encontrada firmware ou documentação oficial de protocolo da Redragon (esperado).
- A página oficial do Storm M808 não forneceu especificações textuais utilizáveis via fetch; a identidade comercial permanece baseada no relato do usuário.
