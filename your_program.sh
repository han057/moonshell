#!/bin/sh
#
# Use this script to run your program LOCALLY.
#
# Note: Changing this script WILL NOT affect how CodeCrafters runs your program.
#
# Learn more: https://codecrafters.io/program-interface

set -e # Exit early if any commands fail

# Copied from .codecrafters/compile.sh
#
# - Edit this to change how your program compiles locally
# - Edit .codecrafters/compile.sh to change how your program compiles remotely
(
  cd "$(dirname "$0")" # Ensure compile steps are run within the repository directory
  cargo build --release --target-dir=/tmp/codecrafters-build-shell-rust --manifest-path Cargo.toml
)

# Copied from .codecrafters/run.sh
#
#m/*/edid | parse-edid 2>/dev/null | grep -E "Modeline|Physical"
❯ sudo pacman -S wdisplays
[sudo] contraseña para han:
resolviendo dependencias...
buscando conflictos entre paquetes...

Paquete (1)                     Versión nueva  Diferencia neta  Tamaño de la descarga

cachyos-extra-znver4/wdisplays  1.1.3-2.1             0,11 MiB               0,04 MiB

Tamaño total de la descarga:     0,04 MiB
Tamaño total de la instalación:  0,11 MiB

:: ¿Continuar con la instalación? [S/n] s
:: Obteniendo los paquetes...
 wdisplays-1.1.3-2.1-x86...    39,9 KiB  28,6 KiB/s 00:01 [------------------------------] 100%
(1/1) comprobando las claves del depósito                 [------------------------------] 100%
(1/1) verificando la integridad de los paquetes           [------------------------------] 100%
(1/1) cargando los archivos de los paquetes               [------------------------------] 100%
(1/1) comprobando conflictos entre archivos               [------------------------------] 100%
:: Ejecutando los «hooks» de preinstalación...
(1/2) Performing snapper pre snapshots for the following configurations...
==> root: 151
(2/2) Waiting for limine-snapper-sync to finish...
:: Procesando los cambios de los paquetes...
(1/1) instalando wdisplays                                [------------------------------] 100%
:: Ejecutando los «hooks» de posinstalación...
(1/4) Arming ConditionNeedsUpdate...
(2/4) Updating icon theme caches... - Edit this to change how your program runs locally
# - Edit .codecrafters/run.sh to change how your program runs remotely
exec /tmp/codecrafters-build-shell-rust/release/codecrafters-shell "$@"
