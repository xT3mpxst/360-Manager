# Laboratorio FTP de 360 Manager

Este servidor permite probar el cliente de 360 Manager en el mismo PC con Windows. La raíz remota `/` corresponde a `ftp-lab/storage/`. Al iniciar, el servidor crea las carpetas `/Hdd/Content`, `/Hdd/Games` y `/Usb0` que falten. El repositorio incluye `/Hdd/test.txt` para la primera descarga.

## Instalar e iniciar desde PowerShell

Con Python 3 instalado, abre PowerShell en la raíz del repositorio. Prepara el entorno una vez:

```powershell
cd .\ftp-lab
py -m venv .venv
.\.venv\Scripts\python.exe -m pip install -r requirements.txt
```

Desde `ftp-lab`, inicia el servidor con el Python del entorno virtual:

```powershell
.\.venv\Scripts\python.exe .\server.py
```

Deja la terminal abierta para ver los comandos y las respuestas. El servidor escucha en `127.0.0.1:2121` y enmascara el argumento de `PASS`. Presiona **Ctrl+C** para detenerlo. Los archivos que subas, renombres o elimines cambian directamente en `storage/`.

## Comprobar la conexión con FileZilla Client

En **Archivo → Gestor de sitios → Nuevo sitio**, configura estos valores:

| Ajuste | Valor |
| --- | --- |
| Protocolo | FTP |
| Servidor | `127.0.0.1` |
| Puerto | `2121` |
| Cifrado | Usar solo FTP plano (inseguro) |
| Modo de acceso | Normal |
| Usuario | `xbox` |
| Contraseña | `test123` |
| Ajustes de transferencia → Modo de transferencia | Pasivo |

1. Pulsa **Conectar**. En el panel remoto deben aparecer `Hdd` y `Usb0`. En PowerShell verás el saludo `220` y la respuesta `230` al autenticarte.
2. Entra en `Hdd` y descarga `test.txt` al panel local. Abre el archivo y comprueba que contiene «360 Manager - archivo de prueba FTP.».
3. En `/Usb0`, crea una carpeta llamada `prueba`. Sube allí el archivo descargado, renómbralo y vuelve a descargarlo para comprobar su contenido.
4. Sube un nivel, renombra la carpeta a `prueba-final`, elimina la copia remota del archivo y después la carpeta vacía. Desconéctate.

## Qué observar al desarrollar el cliente

| Operación | Intercambio esperado |
| --- | --- |
| Abrir la conexión TCP | El servidor envía una línea de bienvenida con código `220`. |
| Autenticarse | `USER xbox` → `331`, luego `PASS` → `230`. |
| Navegar | `PWD` devuelve la ruta con `257`. `CWD Hdd` entra en la carpeta y `CDUP` vuelve al padre. |
| Listar o transferir | `PASV` devuelve `227` con la dirección y el puerto de datos. Abre esa conexión antes de enviar `LIST`, `STOR` o `RETR`. Tras la respuesta preliminar y el cierre del canal de datos, lee `226` en el canal de control. Repite `PASV` para la siguiente operación. |
| Modificar archivos y carpetas | `MKD` crea una carpeta. Para renombrar, envía `RNFR` y después `RNTO`. Usa `DELE` para archivos y `RMD` para carpetas vacías. |
| Cerrar la sesión | `QUIT` → `221`. |

FileZilla puede listar con `MLSD`. Para observar específicamente `PASV` y `LIST`, ejecuta en otra ventana de PowerShell:

```powershell
curl.exe --user xbox --ftp-pasv --disable-epsv ftp://127.0.0.1:2121/Hdd/
```

Introduce la contraseña cuando curl la solicite. El puerto `2121` corresponde al canal de control. Para cada operación pasiva, el servidor abre un puerto temporal en `127.0.0.1`.
