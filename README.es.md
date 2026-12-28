<div align="center">

<h1>
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="docs/images/logo-light.png">
    <img alt="RustKicket" src="docs/images/logo-dark.png" width="200">
  </picture>
</h1>

**Un cliente de escritorio para Kick en Windows: ligero, rápido y respetuoso con tu privacidad.**

[English](README.md) · [Türkçe](README.tr.md) · **Español** · [Português](README.pt.md) · [Русский](README.ru.md) · [العربية](README.ar.md)

![Plataforma](https://img.shields.io/badge/plataforma-Windows%2010%20%7C%2011-0078D6?logo=windows)
![Lenguaje](https://img.shields.io/badge/lenguaje-Rust-B7410E?logo=rust)
![Licencia](https://img.shields.io/badge/licencia-MIT-green)
![Telemetría](https://img.shields.io/badge/telemetr%C3%ADa-ninguna-brightgreen)

[Características](#características) · [Capturas](#capturas-de-pantalla) · [Instalación](#instalación) · [Opciones de cuenta](#opciones-de-cuenta-opcional) ·
[Privacidad y seguridad](#privacidad-y-seguridad) · [Compilar](#compilar-desde-el-código-fuente)

</div>

https://github.com/user-attachments/assets/5e5dd6bb-17c6-4648-be42-80ede45722f1

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/showcase-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/showcase-light.png">
  <img alt="RustKicket: un cliente de escritorio para Kick ligero, rápido y respetuoso con tu privacidad. Sin cuenta, sin telemetría, 100 % Rust, código abierto." src="docs/images/showcase-dark.png" width="100%">
</picture>

> [!NOTE]
> RustKicket es un proyecto independiente. No es un producto oficial de Kick ni está afiliado a Kick.

## ¿Por qué RustKicket?

- **No necesitas cuenta.** Abre un directo y míralo. Nunca es obligatorio registrarse, iniciar sesión ni configurar nada.
- **Ligero.** Escrito íntegramente en Rust; la app principal no ejecuta ningún motor de navegador. El uso de memoria suele ser de 130–170 MB y por lo general se mantiene por debajo de 200 MB, según la calidad del directo y tu equipo.
- **Sin anuncios ni telemetría.** La app solo se comunica con los servidores de Kick (y con GitHub para las actualizaciones), y cada ejecución de las pruebas lo comprueba automáticamente.
- **Tu contraseña nunca entra en la app.** Si decides iniciar sesión, lo haces en la propia página de Kick, en una ventana aparte.
- **Baja latencia.** De forma predeterminada ves el directo con unos 3–4 segundos de retraso, cerca del reproductor web de Kick. [Cómo funciona](#latencia-en-directo)

## Características

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/features-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/features-light.png">
  <img alt="Características: explorar, ver, leer el chat, favoritos locales, temas y seis idiomas funcionan sin cuenta; enviar mensajes y la lista de seguidos de Kick requieren un inicio de sesión opcional." src="docs/images/features-dark.png" width="100%">
</picture>

| Área | Qué incluye | ¿Requiere cuenta? |
|---|---|---|
| **Explorar** | Directos y categorías, búsqueda de canales, filtro de idioma, orden, vista previa en directo en las tarjetas | No |
| **Ver** | Selección de calidad, modo cine, pantalla completa, modo Estable / Baja latencia, modo solo audio, información del canal con seguidores y espectadores | No |
| **Minirreproductor** | Pasa el directo a una ventana pequeña siempre visible (imagen en imagen) que puedes mover y redimensionar; sigue explorando o minimiza la ventana principal mientras se reproduce | No |
| **Iluminación cinematográfica** | Un brillo suave alrededor del vídeo que sigue los colores del directo y llega al panel izquierdo, al chat y al menú superior. Activada de forma predeterminada; se desactiva en Ajustes → Apariencia o en el menú del reproductor | No |
| **Canales recomendados** | Las sugerencias del panel izquierdo siguen tu región y tu idioma. La región se lee de los ajustes de Windows y nunca se envía a ningún sitio | No |
| **Menú superior** | Inicio, Explorar y Buscar en el centro; en ventanas estrechas los textos se reducen a iconos | No |
| **Leer el chat** | Insignias, emotes, reglas del chat; al cerrar el chat se desconecta por completo | No |
| **Favoritos locales** | Guarda canales con el botón de estrella; la lista se guarda solo en este equipo | No |
| **Escribir en el chat** | Chatea con tu cuenta de Kick | Sí ([opcional](#opciones-de-cuenta-opcional)) |
| **Lista de seguidos de Kick** | Los canales que sigues en Kick y su estado en directo; seguir / dejar de seguir con el propio botón de Kick | Sí ([opcional](#opciones-de-cuenta-opcional)) |
| **Apariencia** | Tres temas (Negro AMOLED, Oscuro, Claro), tamaño de la interfaz del 70 al 130 % | No |
| **Idiomas** | English, Türkçe, Español, Português, Русский, العربية | No |

Kick no ofrece algunas categorías (por ejemplo, Slots & Casino) en ciertas conexiones. RustKicket te avisa cuando ocurre y no elude la restricción.

**¿Cuenta mi visualización?** Por lo que hemos podido comprobar, ver un directo en RustKicket no suma por ahora al número de espectadores del canal. La web de Kick informa de sus espectadores mediante una conexión propia, y no conocemos ninguna vía oficial para que las aplicaciones de terceros hagan lo mismo. Imitar la web podría parecer un bot de visualizaciones, así que RustKicket no lo hace. Añadiremos esta función cuando Kick lo permita. Hasta entonces, si quieres que se te cuente, mira el directo en la web de Kick.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/themes-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/themes-light.png">
  <img alt="Temas e idiomas: temas Negro AMOLED, Oscuro y Claro, tamaño de la interfaz del 70 al 130 %, seis idiomas." src="docs/images/themes-dark.png" width="100%">
</picture>

## Latencia en directo

En el modo **Baja latencia** (el predeterminado), RustKicket suele reproducir con unos **3–4 segundos** de retraso respecto a la emisión. Un reproductor HLS estándar empieza tres duraciones objetivo más atrás, lo que en Kick son unos 18 segundos.

- **Empieza en el borde del directo.** Las listas de reproducción de Kick anuncian por adelantado los próximos segmentos de vídeo (`EXT-X-PREFETCH`), y los reproductores estándar ignoran esas líneas. RustKicket las usa: la reproducción empieza en el segmento que aún se está produciendo y los datos se reproducen a medida que llegan.
- **Se abre rápido.** Con una conexión rápida, el búfer se llena con segmentos ya terminados y lo que sobra se omite antes de empezar, así la emisión se abre antes sin quedarse más atrás. Puedes cambiarlo en Ajustes → Vídeo.
- **Un búfer que se adapta.** Empieza en 3 segundos. Si la conexión se corta, crece por pasos hasta 8 segundos; después vuelve a reducirse y regresa al borde del directo.
- **Medida, no estimada.** El retraso se calcula con las marcas de tiempo de la propia emisión y se muestra en vivo en la barra del reproductor.
- **La calidad de imagen no se sacrifica por velocidad.** La calidad nunca se reduce automáticamente y es la misma en ambos modos. El modo **Estable** reproduce con más retraso, para conexiones poco fiables.

**Comparación con el reproductor web de Kick:** en una prueba en paralelo con un solo directo (diciembre de 2026), RustKicket fue unos 1,5 segundos por detrás. Gran parte de esa diferencia es deliberada: RustKicket mantiene listos unos 3 segundos de vídeo y el reproductor de Kick unos 2, lo que deja más margen para absorber pequeños cortes de red. El resultado varía según el directo y tu conexión.

## Capturas de pantalla

Capturas reales de la aplicación con la interfaz en inglés. Haz clic en una imagen para verla a tamaño completo. Los directos, nombres y mensajes del chat pertenecen a sus autores.

<p align="center">
  <a href="docs/images/screenshots/watch.webp"><img src="docs/images/screenshots/watch.webp" alt="Directo con iluminación cinematográfica" width="100%"></a><br>
  <sub><b>Directo con iluminación cinematográfica</b></sub>
</p>

<table>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/home.webp"><img src="docs/images/screenshots/home.webp" alt="Inicio" width="100%"></a><br><sub><b>Inicio</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/categories.webp"><img src="docs/images/screenshots/categories.webp" alt="Explorar: categorías" width="100%"></a><br><sub><b>Explorar: categorías</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/category.webp"><img src="docs/images/screenshots/category.webp" alt="Página de categoría" width="100%"></a><br><sub><b>Página de categoría</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/player-menu.webp"><img src="docs/images/screenshots/player-menu.webp" alt="Menú del reproductor: calidad, modo audio, iluminación cinematográfica" width="100%"></a><br><sub><b>Menú del reproductor: calidad, modo audio, iluminación cinematográfica</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/theater.webp"><img src="docs/images/screenshots/theater.webp" alt="Modo cine" width="100%"></a><br><sub><b>Modo cine</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/theme-dark.webp"><img src="docs/images/screenshots/theme-dark.webp" alt="Tema oscuro" width="100%"></a><br><sub><b>Tema oscuro</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/theme-light.webp"><img src="docs/images/screenshots/theme-light.webp" alt="Tema claro" width="100%"></a><br><sub><b>Tema claro</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-general.webp"><img src="docs/images/screenshots/settings-general.webp" alt="Ajustes: General" width="100%"></a><br><sub><b>Ajustes: General</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-appearance.webp"><img src="docs/images/screenshots/settings-appearance.webp" alt="Ajustes: Apariencia" width="100%"></a><br><sub><b>Ajustes: Apariencia</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-video.webp"><img src="docs/images/screenshots/settings-video.webp" alt="Ajustes: Vídeo" width="100%"></a><br><sub><b>Ajustes: Vídeo</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-account.webp"><img src="docs/images/screenshots/settings-account.webp" alt="Ajustes: Cuenta" width="100%"></a><br><sub><b>Ajustes: Cuenta</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-about.webp"><img src="docs/images/screenshots/settings-about.webp" alt="Ajustes: Acerca de" width="100%"></a><br><sub><b>Ajustes: Acerca de</b></sub></td>
  </tr>
</table>

## Instalación

**Requisitos:** Windows 10 u 11 (64 bits). Para iniciar sesión con una cuenta de Kick también se necesita Microsoft
Edge WebView2, que viene preinstalado en Windows 11.

1. Descarga `RustKicket-<versión>-setup.exe` desde la página de [Releases](../../releases).
2. Ejecútalo. No hacen falta permisos de administrador; se instala en tu carpeta de usuario y añade accesos directos en el
   escritorio y en el menú Inicio.

**Versión portátil:** descarga `RustKicket-<versión>-windows-x64.zip`, descomprímelo en cualquier carpeta y ejecuta
`rustkicket.exe`.

Los componentes de GStreamer necesarios para el vídeo vienen incluidos en ambas. Para desinstalar, usa Configuración de
Windows → Aplicaciones; en la versión portátil basta con borrar la carpeta. Si también quieres eliminar tus datos
personales, consulta
[¿Dónde se guardan los datos?](#dónde-se-guardan-los-datos)

## Opciones de cuenta (opcional)

RustKicket tiene tres niveles de uso. El predeterminado no necesita cuenta; los otros dos son totalmente opcionales y
se pueden activar o desactivar en cualquier momento.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/account-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/account-light.png">
  <img alt="Opciones de cuenta: invitado (predeterminado), cuenta de Kick (opcional) y tu propia app de desarrollador (avanzado), además de cómo funciona el inicio de sesión de Kick en una ventana aparte." src="docs/images/account-dark.png" width="100%">
</picture>

### 1. Sin cuenta (predeterminado)

No hay nada que configurar. Explorar, buscar, ver, leer el chat, los favoritos locales y todos los ajustes funcionan
sin cuenta. En este nivel no se guarda ningún dato de sesión en tu equipo.

### 2. Iniciar sesión con tu cuenta de Kick

**Qué añade:** escribir en el chat, tu lista de seguidos de Kick, seguir / dejar de seguir en Kick.

**Cómo funciona:**

- Al pulsar **Iniciar sesión con tu cuenta de Kick**, la página de inicio de sesión real de Kick se abre en una
  ventana aparte. Escribes tu contraseña y tu código de verificación en dos pasos directamente en Kick.
- Una vez iniciada la sesión, esa ventana y el proceso de navegador que la acompaña se cierran por completo.
- La app solo recibe la clave de sesión que Kick emite tras iniciar sesión. Se guarda cifrada en el Administrador de
  credenciales de Windows.
- Al **Cerrar sesión**, se eliminan la clave de sesión, las cookies de la ventana de inicio de sesión y la copia local
  de tu lista de seguidos.

### 3. Tu propia app de desarrollador (avanzado)

La mayoría de los usuarios no lo necesita. Si has creado tu propia app de desarrollador en Kick, puedes introducir sus
datos para cargar las listas desde la API oficial de Kick e iniciar sesión mediante OAuth oficial.

1. Crea una app de desarrollador en Kick y usa esta URL de redirección:
   `http://localhost:53682/callback`
2. En RustKicket, abre **Ajustes → Cuenta**, despliega la sección **Avanzado** e introduce tu **Client ID** y tu
   **Client Secret**.

| Detalle | Valor |
|---|---|
| Método de inicio de sesión | OAuth 2.1 (Authorization Code + PKCE) |
| Permisos solicitados | `user:read`, `chat:write` |
| Client Secret | Se guarda en el Administrador de credenciales de Windows; nunca se escribe en el archivo de ajustes ni en los registros |
| Token de acceso | Solo en memoria; el token de actualización se guarda en el Administrador de credenciales |

Puedes eliminar estos datos en cualquier momento desde **Ajustes → Cuenta**; la app vuelve a funcionar sin cuenta.

## Privacidad y seguridad

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/privacy-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/privacy-light.png">
  <img alt="Privacidad y seguridad: RustKicket solo se conecta a los servidores de Kick, sin analíticas, anuncios, informes de errores ni rastreadores, y las pruebas de privacidad lo comprueban en cada ejecución." src="docs/images/privacy-dark.png" width="100%">
</picture>

- **Sin telemetría.** Sin analíticas, informes de errores, anuncios ni código de seguimiento. Cada ejecución de
  `cargo test` revisa las dependencias y todas las direcciones de red del código fuente
  ([app/tests/gizlilik.rs](app/tests/gizlilik.rs)).
- **Solo Kick.** La app solo se conecta a los servidores de Kick (incluidos sus servidores de vídeo e imágenes). La única excepción son las actualizaciones: en cada inicio la app pregunta a GitHub por la última versión y, si hay una nueva, la descarga y la instala. No se envía nada sobre ti.
- **Sin contraseñas.** El inicio de sesión se hace en la propia página de Kick, en un proceso aparte.
- **Los secretos están protegidos.** Las claves de sesión y el Client Secret se guardan solo en el Administrador de
  credenciales de Windows; nunca se escriben en el archivo de ajustes, los registros ni los mensajes de error.
- **Se respetan las protecciones de acceso.** No se intenta eludir las protecciones contra bots ni de acceso de Kick
  (Cloudflare, Kasada). Las acciones protegidas se realizan en la propia página de Kick.
- **Sin claves incrustadas.** El código fuente no contiene claves de API. Los datos de tu propia app de desarrollador
  se quedan en tu equipo.

Si encuentras un problema de seguridad, comunícalo en privado al propietario del repositorio en lugar de abrir una
incidencia (issue) pública.

### ¿Dónde se guardan los datos?

| Ubicación | Contenido |
|---|---|
| `%APPDATA%\RustKicket` | Ajustes y base de datos local (favoritos, copia local de la lista de seguidos) |
| `%APPDATA%\RustKicket\gunlukler` | Registros (últimos 7 días) y `cokme.log` (registro de fallos) |
| `%LOCALAPPDATA%\RustKicket` | Caché de imágenes (hasta 40 MB) |
| Administrador de credenciales de Windows | Entradas llamadas `RustKicket/…`: clave de sesión, Client Secret (solo si se usa) |

> [!TIP]
> Puedes adjuntar un archivo de registro al informar de un error. Revísalo antes de compartirlo: contiene los nombres
> de los canales que has visto.

### Configuración avanzada

Algunas direcciones internas del sitio web de Kick pueden cambiar sin previo aviso. Si ocurre, se pueden actualizar sin
recompilar la app mediante un archivo `%APPDATA%\RustKicket\uclar.json`. El archivo es opcional; solo hay que escribir
los campos que cambian, y las direcciones ajenas a Kick se ignoran:

```json
{ "mesaj_gonder": "/api/v3/messages/send/{oda}" }
```

## Compilar desde el código fuente

**Requisitos:** Rust (MSVC), Visual Studio Build Tools (C++) y los archivos de desarrollo de GStreamer.
Este script instala lo que falte:

```powershell
.\tools\setup-dev.ps1
```

| Comando | Qué hace |
|---|---|
| `cargo run` | Ejecuta la versión de desarrollo |
| `cargo test` | Pruebas unitarias y comprobación de privacidad |
| `cargo build --release` | `target\release\rustkicket.exe` |
| `cargo build --release --no-default-features` | Versión sin vídeo (no necesita GStreamer) |
| `.\tools\build.ps1 -Test -Paket` | Pruebas + compilación + paquete de distribución (`dist\*.zip`) |

La documentación para desarrolladores y los comentarios del código fuente están en turco.
Más: [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) · Estructura del código: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) ·
Contribuir: [CONTRIBUTING.md](CONTRIBUTING.md) · Cambios: [CHANGELOG.md](CHANGELOG.md)

### Estructura del proyecto

```
app/          Aplicación principal (src: código, tests: pruebas, assets: fuentes e icono)
login-helper/ Asistente de inicio de sesión (programa aparte; solo se ejecuta al iniciar sesión)
tools/        Scripts de compilación, empaquetado y medición
docs/         Documentación y resultados de pruebas
```

## Licencia

El código fuente tiene licencia [MIT](LICENSE). Los componentes incluidos (GStreamer, FFmpeg, fuentes y otros) se rigen
por sus propias licencias: [docs/THIRD-PARTY-LICENSES.md](docs/THIRD-PARTY-LICENSES.md).
