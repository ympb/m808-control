# Proposta de decisão arquitetural (aguarda aprovação)

Esta é uma **proposta**, não uma decisão executada. Nenhum código foi criado além destes documentos.

## Estratégia recomendada

**Opção 5 do prompt: combinar bibliotecas e projetos existentes**, com as seguintes escolhas:

### Backend

- **Rust** (já disponível: 1.100.0).
- Transporte primário: **hidraw** via `hidapi-hidraw` (0.15.0) ou leitura/escrita direta de `/dev/hidrawN`.
  - Vantagem: `Dragonize` usa exatamente esse caminho e determina o nó correto pelo report descriptor (página `0xffa0`), evitando depender de libusb e de detach de driver de kernel.
  - Atenção: os feature reports 0x02/0x03 têm 16/64 bytes no ar; é preciso confirmar se `HIDIOCSFEATURE`/`HIDIOCGFEATURE` do hidraw funcionam com o tamanho exato esperado pelo dispositivo.
- Transporte secundário (fallback): **libusb 1.0.30** com `SET_REPORT`/`GET_REPORT` (wValue `0x0302`/`0x0303`, wIndex `0x0002`), exatamente como em `mouse_m908`.
- **Sem async por enquanto**: comunicação é serial e curta. Usar uma fila de comandos explicitamente serializada; Tokio só se hotplug exigir.
- Serde/TOML para persistência.

### GUI

- **GTK4 4.24.1 + libadwaita 1.10.0 (Opção A)** — recomendada.
  - Já instaladas no CachyOS; Wayland nativo; sem runtime web; sem npm no runtime; pacote simples no Arch.
  - Alternativa `egui` (usada pelo Dragonize) tem excelente desempenho e facilitaria reuso, mas exige scaffolding próprio e o visual "gamer premium" com AMOLED é mais trabalhoso em immediate-mode.
  - Tauri (Opção B) adicionaria Node/webview como dependência de runtime — contraria "offline, leve, nativo" e é menos apropriado para Hyprland.
  - Qt não é necessário.

### Comparação resumida

| Critério | GTK4/libadwaita | Tauri | egui | Qt |
|---|---|---|---|---|
| Wayland/Hyprland | Nativo | Bom (webview) | Nativo | Bom |
| RAM/CPU | Baixo | Médio/Alto | Baixo | Médio |
| Dependências no CachyOS | Já presentes | webview + node no build | Rust puro | Grandes |
| Aparência AMOLED premium | Boa com CSS | Excelente | Boa, custom | Boa |
| Acesso USB/HID | Independente da GUI | Independente | Independente | Independente |
| Empacotamento Arch | Simples | Complexo | Simples | Médio |
| Reuso de código existente | Baixo | Baixo | **Alto (Dragonize)** | Baixo |

**Decisão:** GTK4/libadwaita para a UI, com o **protocolo e as ideias de transporte** reutilizados de `Dragonize`/`mouse_m908`, sem copiar código-fonte (evita acoplamento AGPL/GPL e mantém identidade própria do M808 Control).

## Arquitetura em camadas (a implementar)

```
GUI (GTK4/libadwaita)  →  App/State  →  DeviceManager  →  Protocol  →  Transport(hidraw|libusb)  →  M808
```

Módulos previstos (sem criação antecipada de pastas vazias):

```
src/
├── main.rs
├── app/            comandos da aplicação, caso de uso "aplicar"
├── state/          real / enviado / confirmado / local / pendente / desconhecido
├── device/         manager, capabilities, hotplug
├── detection/      varredura sysfs/hidraw, leitura de report descriptor
├── transport/      hidraw + libusb (feature reports)
├── protocol/       encoder/decoder das hipóteses validadas, checksums se houver
├── capabilities/   matriz derivada de evidência
├── validation/     DPI/polling/RGB/macro/profile — backend, não só UI
├── profiles/ persistence/ backup/
├── diagnostics/ logging/ permissions/
└── gui/            views, components, theme
```

Regras de implementação já fixadas:

1. Fila de comandos **serial**, com timeout, retry controlado, rate limit e cancelamento.
2. Nenhum comando de escrita antes de: detecção → capacidade → validação → confirmação do usuário.
3. Backend valida valores mesmo que a UI já valide.
4. `Apply` sempre distingue "enviado" de "confirmado por leitura".
5. Permissões por regra udev restrita a `04d9:fc5f`, nunca `0666`.
6. Sem telemetria, sem startup automático sem consentimento, sem root na GUI.

## Dependências a instalar

**Nenhuma neste momento.** Tudo necessário para a próxima etapa (Rust, libusb, hidapi, GTK4, libadwaita) já está instalado. Caso se opte por reutilizar código C++ do `mouse_m908`, `cmake`/`ninja` seriam necessários — mas a estratégia proposta evita isso.

## Riscos conhecidos

- O protocolo pode divergir entre revisões (`bcdDevice 0x0120`). A resposta de GET_REPORT dirá se o mapa do RDCfg se aplica.
- A leitura de configuração em `mouse_m908` é explicitamente marcada como não testada/possivelmente errada; `Dragonize` é mais confiável, porém validado em outro PID.
- Polling pode exigir reenumeração USB (`USBDEVFS_RESET`) — potencialmente disruptivo; exigirá autorização explícita e jamais será automático na fase de diagnóstico.
- A interface de configuração pode ser reivindicada por outro processo; respeitar "dispositivo ocupado".
