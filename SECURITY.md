# Política de segurança

## Escopo

M808 Control acessa um dispositivo HID (Redragon Storm M808, `04d9:fc5f`) e grava arquivos locais em `~/.config/m808-control/`.

## Modelo de ameaças

- A GUI **nunca roda como root**.
- A regra udev instalada é **restrita ao PID exato** e concede no máximo `GROUP="wheel", MODE="0660"` + `TAG+="uaccess"`. Não usa `MODE="0666"` e não afeta outros Holtek.
- Nenhuma telemetria, nenhuma conexão automática com a internet, nenhum startup automático sem consentimento.
- Nenhuma macro executa shell, scripts ou programas — apenas eventos de teclado/mouse.
- Logs locais não armazenam capturas USB completas nem número de série (o dispositivo não informa serial).

## Estado atual de escrita

Nesta versão, escrita (`f3`) e commit (`f1`) só acontecem depois de: (1) leitura real do mouse, (2) edição local, (3) diálogo de confirmação com os comandos exatos, (4) backup do estado atual. A confirmação final é feita por releitura; falha é reportada como "enviado, mas não confirmado". Nenhum comando é enviado ao abrir o aplicativo.

## Vulnerabilidades

Reporte privadamente abrindo uma issue marcada como segurança ou via contato do mantenedor. Inclua versão (`m808-control --version`), passos de reprodução e impacto. Não divulgue publicamente antes da correção.

## Dependências

Rust/GTK4 via Cargo e pacotes oficiais do Arch/CachyOS. Atualizações de dependência devem ser testadas com `cargo test`.
