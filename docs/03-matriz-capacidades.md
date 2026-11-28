# Matriz de capacidades — estado de evidência

Regra aplicada: **uma opção na GUI só existe se houver evidência**. Nada abaixo é "suporte confirmado neste M808" salvo indicação explícita.

Legenda de confiança:

| Nível | Significado |
|---|---|
| **Confirmado-local** | Lido/validado diretamente neste exemplar (ainda **nenhum** item está neste nível) |
| **Evidença-forte** | Mesma família de protocolo, documentada em projeto(s) independente(s), PID listado; sem teste neste exemplar |
| **Hipótese** | Deduzido de código genérico ou de modelo próximo |
| **Desconhecido** | Sem evidência |
| **Não suportado / não aplicável** | Contradito ou fora do escopo |

| Recurso | Estado | Evidência | Ação de validação necessária |
|---|---|---|---|
| Identificação por VID/PID | **Confirmado-local** | `lsusb`, sysfs | — |
| 3 interfaces HID + página vendor `0xffa0` | **Confirmado-local** | report descriptors | — |
| Feature reports 0x02/0x03 como canal de config | **Confirmado-local** | descritor local + dispositivo respondeu a `GET_REPORT` (8 bytes) | — |
| Formato de resposta `08 LO HI LEN 00 fa fa` | **Evidença-forte local** | respostas observadas com LO avançando de 8 em 8; idêntico ao formato documentado por `Dragonize` | — |
| Comandos `f2` (leitura) e `f5` (sessão) | **Confirmado-local** | resposta `02 08 2c 60 01 00 fa fa 00` validada em 2026-11-28 | — |
| Comandos `f3` (escrita) e `f1` (commit) | **Hipótese** | documentados em `Dragonize`/RDCfg; nenhum enviado | write controlado após autorização |
| Perfil ativo (valor lido) | **Confirmado-local** | `0x2c` = `0x00` → perfil 1 | — |
| 5 perfis onboard | **Hipótese** | `mouse_m908` e `Dragonize` usam 5 perfis; bases `0x40..0x310` | ler bases após autorização |
| Troca de perfil ativo (escrita) | **Hipótese** | `mouse_m908` lista M808 como "generic: espere apenas troca de perfil" | teste controlado (escrita) após autorização |
| DPI (5 estágios) | **Valores lidos (confirmado-local)** | bytes em `0x44`: 1200/800/1400/1600/800 CPI pelos códigos de dois projetos; estágio ativo = 1 | medir movimento físico para confirmar CPI |
| Polling 125/250/500/1000 Hz | **Valor gravado lido (confirmado-local)** | `0x32 = 01` → 1000 Hz na tabela | medir intervalo real; reenumeração pode ser necessária |
| RGB cor/brilho | **Valores lidos (confirmado-local)** | `#ff0000`, brilho 3 em `0x449` | — |
| Efeito RGB específico | **Parcial** | bytes `01 08` lidos; `Dragonize` diz "neon", `mouse_m908` diz "rainbow" | teste visual antes de nomear na GUI |
| Seletor de 8 efeitos RDCfg | **Hipótese (implementado com aviso)** | tabela `src/lighting.rs` derivada do `Dragonize`; GUI diz que não foi validado visualmente | confirmar visualmente cada efeito no M808 |
| Remapeamento de botões | **Parcial — mapa confirmado** | 9 slots reconhecidos em `0x82`; slot 3 com código desconhecido | investigar slot 3 e byte extra do slot 2 |
| Número de botões do M808 | **Parcial** | 11 slots lidos, 2 vazios | confirmar quantos são físicos |
| Macros (15 slots, ~67 ações) | **Hipótese** | `mouse_m908`: 15 slots, 67 ações; `Dragonize`: 15 slots × 200 bytes | ler `0x478+200*slot` |
| Gravação de macros no dispositivo | **Hipótese** | `Dragonize` tem gravador; formato de eventos documentado | validar bytecode lido |
| Memória onboard | **Hipótese** | ambos os projetos escrevem 5 perfis e macros no mouse | confirmar leitura persistente após replug |
| Firmware version | **Desconhecido** | nenhuma interface descoberta; `bcdDevice` não é firmware | procurar em feature reports / não exibido se ausente |
| Número de série | **Ausente** | `iSerial = 0` | não exibir campo inventado |
| Ajustes de ponteiro (aceleração/velocidade) | **Não aplicável por enquanto** | `Dragonize` faz por KDE/X11; alvo é Hyprland/Wayland | avaliar separadamente; não prometer |
| Perfis automáticos por aplicativo | **Não implementar** | fora do escopo inicial, risco de privacidade | decisão futura com consentimento |
| Atualização de firmware | **Fora do escopo** | Regra 3 do prompt | — |

## Funcionalidades que DEVEM ser desabilitadas na primeira versão

Até validação no hardware, a GUI deve mostrar como "não confirmado para este dispositivo":

- DPI (qualquer valor/estágio)
- Polling rate
- RGB/efeitos
- Remapeamento de botões
- Macros
- Escrita de perfil
- Restauração/onboard backup

A única operação candidata a habilitação após validação é **leitura** e, se confirmada, **troca de perfil ativo**.

## Estado do dispositivo na UI (obrigatório)

Implementar distinção explícita entre:

`Desconhecido` · `Detectado` · `Permissão negada` · `Conectado (somente leitura)` · `Conectado (escrita disponível)` · `Ocupado` · `Busy` · `Erro` · `Incompatível` · `Comando enviado, não confirmado` · `Confirmado por leitura`.

Nunca usar apenas cor para representar estado.
