# FAQ

## O M808 Control funciona no meu CachyOS com Hyprland?

Sim neste ambiente: CachyOS rolling, kernel 7.3.5, Hyprland 0.57.2, Wayland `wayland-1`. O acesso HID é feito por `/dev/hidraw*`, independente do compositor.

## O aplicativo é oficial da Redragon?

Não. É um projeto independente. Nome comercial é usado apenas para indicar compatibilidade.

## Por que preciso instalar uma regra udev?

`/dev/hidraw*` é `root:root 0600` por padrão. Sem a regra, o usuário não consegue nem ler os feature reports. A regra é restrita a `04d9:fc5f`.

## A regra usa `MODE="0666"`?

Não. Usa `GROUP="wheel", MODE="0660", TAG+="uaccess"`. `TAG+="uaccess"` sozinho não criou ACL neste CachyOS, por isso o grupo.

## O aplicativo muda meu DPI/RGB agora?

Sim, agora. Edite o valor e clique em **Aplicar**; aparece um diálogo com os comandos exatos. Após confirmar, o app salva um backup, envia a configuração, faz commits e **reenumera o USB automaticamente** para o DPI/polling serem adotados na hora, depois relê para confirmar. Não é mais preciso reconectar na mão nem trocar de estágio.

## Por que o polling aparece como "1000 Hz (gravado, não medido)"?

Porque o byte lido em `0x32` é `0x01`, que a tabela interpreta como 1000 Hz. Não medimos o intervalo real de interrupções. Regra 13: não afirmar operação sem medição.

## Quais efeitos RGB posso escolher?

O seletor traz os efeitos documentados no driver RDCfg/`Dragonize`: Desligado, Respiração, Arco-íris/Neon, Estático, Onda, Esteira, Reativo e Flash. O efeito atual do seu mouse (`01 08`) aparece como "Arco-íris / Neon" — o `mouse_m908` o chama apenas de "rainbow". A GUI avisa que esses nomes **não foram validados visualmente** neste M808: teste e me diga se algum não bate.

## Por que não tem mais botão Conectar?

O aplicativo conecta e lê o mouse automaticamente ao abrir. Se o mouse não estiver conectado, a tela mostra o erro em vez de um botão.

## O firmware ou serial aparecem?

Não. `iSerial = 0` e nenhuma interface de versão foi identificada. `bcdDevice 0x0120` é revisão USB, **não firmware**.

## Preciso de internet?

Não para uso. Crates Rust foram buscados apenas no build; o aplicativo instalado é offline.

## Como desinstalo?

```sh
sudo pacman -Rns m808-control
sudo /usr/share/m808-control/scripts/uninstall-udev.sh   # opcional
```

## A janela abriu "cortada ao meio". É bug?

Não é corte de conteúdo: o Hyprland ladrilha a janela em metade da tela quando há outra janela no workspace. O Dashboard já usa layout 2×2 para se adaptar. Se quiser que ela abra flutuando e centralizada, aplique a regra opcional `packaging/hyprland/30-m808-control.conf` ao final do seu `~/.config/hypr/hyprland.lua` e rode `hyprctl reload`. Faça backup do arquivo antes.

## E se o mouse parar de funcionar?

A versão atual não escreve no mouse, portanto isso não deve acontecer por culpa do aplicativo. Em versões futuras com escrita, haverá backup automático antes de qualquer alteração.
