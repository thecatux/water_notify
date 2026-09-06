# Water Notify

Un programa simple que envía recordatorios para beber agua según el tiempo seleccionado por el usuario. Está pensado para ejecutarse en segundo plano, con un bajo consumo de memoria y sin interferir en otros procesos del sistema.

## Características

- Notificaciones automáticas cada cierto intervalo (configurable).
- Icono en la bandeja del sistema para controlar el programa sin ventanas.
- Menú contextual con opciones para pausar, cambiar el intervalo y salir.
- Configuración persistente: los ajustes se guardan en un archivo `config.json` junto al ejecutable.
- Bajo consumo de recursos: escrito en Rust, sin interfaz gráfica pesada.
- Código abierto y fácilmente modificable (puedes cambiar el mensaje o el ícono).

## Instalación

### Requisitos

- [Rust](https://www.rust-lang.org/tools/install) (versión estable).
- Sistema operativo: probado en **Windows**, pero debería funcionar en Linux y macOS con algunos ajustes (ver [Compatibilidad](#compatibilidad)).

### Clonar y compilar

```bash
git clone https://github.com/thecatux/water_notify.git
cd water_notify
cargo build --release
```

### Ejecución

En Windows, puedes ejecutar el `.exe` directamente. En Linux/macOS, ejecuta el binario desde la terminal o añádelo a tus aplicaciones de inicio.

## Uso

Una vez en ejecución, verás un icono (un círculo azul) en la bandeja del sistema. Haz clic derecho para abrir el menú:

- **Pausar:** alterna entre pausar y reanudar los recordatorios.
- **Intervalo:** selecciona la frecuencia de los recordatorios (10 segundos, 1 minuto, 10 minutos, 30 minutos, 1 hora).
- **Salir:** cierra la aplicación.

Cuando se cumple el intervalo, aparece una notificación con el mensaje **"Hora de tomar agua"** y el cuerpo **"Recuerda tomar un vaso de agua"**.

## Compatibilidad

El programa ha sido probado exclusivamente en Windows, y se recomienda usarlo principalmente con dicho sistema. Para usarlo en Linux o macOS, es posible que necesites:

- Ajustar la creación del icono (las dimensiones y el formato pueden variar según el tema).
- Verificar que `notify-rust` sea compatible con el entorno de notificaciones de tu escritorio.
- En Linux, asegúrate de que el sistema tenga soporte para notificaciones (`libnotify`, `dbus`, etc.).

Para futuras versiones se espera añadir soporte para sistemas Linux. Si encuentras problemas, no dudes en abrir un *issue*.

## Contribuciones

¡Las contribuciones son bienvenidas! Si deseas mejorar el proyecto:

1. Haz un *fork* del repositorio.
2. Crea una rama con tu nueva funcionalidad:
   ```bash
   git checkout -b feature/mejora
   ```
3. Realiza tus cambios y haz *commit*:
   ```bash
   git commit -am 'Añade nueva funcionalidad'
   ```
4. Sube la rama:
   ```bash
   git push origin feature/mejora
   ```
5. Abre un *Pull Request*.

Verifica siempre que el código no contenga errores usando `cargo clippy`.

## Licencia

Este proyecto está bajo la licencia MIT. Consulta el archivo `LICENSE` para más detalles.

¡Mantente hidratado! 💧
