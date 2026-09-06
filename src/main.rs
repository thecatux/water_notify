// Pequeño programa que opera en segundo plano para enviar recordatorios de beber agua
// Esta pensado para que sea de bajo consumo de memoria y no estorbe con otros procesos del sistema
// Modificando mostrar() y .with_tooltip() de tray_icon puede usarse para otros tipos de recordatorios
// Recuerde tomar awita :v

// El programa ha sido probado solamente en Windows, y es posible que requiera modificaciones para
// la compatibilidad con Linux y MacOS

#![cfg_attr(target_os = "windows", windows_subsystem = "windows")] // Oculta la consola

use notify_rust::Notification;
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, Sender},
    },
    time::Duration,
};
use tao::{
    event::{Event, StartCause},
    event_loop::{ControlFlow, EventLoopBuilder},
};
use tray_icon::{
    Icon, TrayIconBuilder,
    menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, Submenu},
};

// Configuración
#[derive(Serialize, Deserialize, Clone, Debug)]
struct Config {
    interval_secs: u64,
    paused: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            interval_secs: 3600, // Control de tiempo por defecto
            paused: false,
        }
    }
}

impl Config {
    fn load() -> Self {
        let path = config_path();
        match fs::read_to_string(&path) {
            Ok(content) => match serde_json::from_str(&content) {
                Ok(config) => return config,
                Err(error) => log_error(&format!(
                    "No se pudo interpretar {}: {error}",
                    path.display()
                )),
            },
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                log_error(&format!("No se pudo leer {}: {error}", path.display()));
            }
            Err(_) => {}
        }
        // Si el archivo no existe o no se puede leer, empieza con los valores predeterminados.
        let config = Config::default();
        config.save();
        config
    }

    fn save(&self) {
        let path = config_path();
        // Guarda la configuración junto al ejecutable para conservarla entre ejecuciones.
        match serde_json::to_string_pretty(self) {
            Ok(content) => {
                if let Err(error) = fs::write(&path, content) {
                    log_error(&format!("No se pudo guardar {}: {error}", path.display()));
                }
            }
            Err(error) => log_error(&format!("No se pudo serializar la configuración: {error}")),
        }
    }
}

fn config_path() -> PathBuf {
    let mut path = app_directory();
    path.push("config");
    if let Err(error) = fs::create_dir_all(&path) {
        log_error(&format!(
            "No se pudo crear el directorio de configuración: {error}"
        ));
    }
    path.push("config.json");
    path
}

fn app_directory() -> PathBuf {
    let mut path = match std::env::current_exe() {
        Ok(path) => path,
        Err(error) => {
            eprintln!("No se pudo obtener la ruta del ejecutable: {error}");
            match std::env::current_dir() {
                Ok(path) => path,
                Err(error) => {
                    eprintln!("No se pudo obtener el directorio actual: {error}");
                    PathBuf::from(".")
                }
            }
        }
    };
    path.pop(); // Elimina el nombre del ejecutable
    path
}

fn log_error(message: &str) {
    let directory = app_directory().join("errors");
    if let Err(error) = fs::create_dir_all(&directory) {
        eprintln!("{message}. No se pudo crear el directorio de errores: {error}");
        return;
    }

    let path = directory.join("errors.log");
    match OpenOptions::new().create(true).append(true).open(&path) {
        Ok(mut file) => {
            if let Err(error) = writeln!(file, "{message}") {
                eprintln!(
                    "{message}. No se pudo escribir en {}: {error}",
                    path.display()
                );
            }
        }
        Err(error) => eprintln!("{message}. No se pudo abrir {}: {error}", path.display()),
    }
}

enum Command {
    Wake, // Despierta el bucle para aplicar cambios
    Quit,
}

// Función principal
fn main() {
    // Carga la configuración (la creará si no existe)
    let config = Config::load();
    let shared_config = Arc::new(Mutex::new(config));

    // Canal para comunicar el icono de bandeja con el bucle
    let (tx, rx): (Sender<Command>, Receiver<Command>) = mpsc::channel();

    // Obtiene el estado de pausa e intervalo
    let (paused, current_interval) = match shared_config.lock() {
        Ok(config) => (config.paused, config.interval_secs),
        Err(error) => {
            log_error(&format!("No se pudo acceder a la configuración: {error}"));
            (false, 3600)
        }
    };

    // Menú
    let paused_item = CheckMenuItem::with_id("pause", "Pausado", true, paused, None);

    let interval_10s = CheckMenuItem::with_id("interval_10s", "10 segundos", true, current_interval == 10, None);
    let interval_1m  = CheckMenuItem::with_id("interval_1m",  "1 minuto", true, current_interval == 60, None);
    let interval_10m = CheckMenuItem::with_id("interval_10m", "10 minutos", true, current_interval == 600, None);
    let interval_30m = CheckMenuItem::with_id("interval_30m", "30 minutos", true, current_interval == 1800, None);
    let interval_1h  = CheckMenuItem::with_id("interval_1h",  "1 hora", true, current_interval == 3600, None);

    let interval_submenu = Submenu::new("Intervalo", true);
    for item in [
        &interval_10s,
        &interval_1m,
        &interval_10m,
        &interval_30m,
        &interval_1h,
    ] {
        if let Err(error) = interval_submenu.append(item) {
            log_error(&format!(
                "No se pudo añadir una opción de intervalo: {error:?}"
            ));
        }
    }

    let quit_item = MenuItem::with_id("quit", "Salir", true, None);

    let menu = Menu::new();
    if let Err(error) = menu.append(&paused_item) {
        log_error(&format!("No se pudo añadir la opción de pausa: {error:?}"));
    }
    if let Err(error) = menu.append(&interval_submenu) {
        log_error(&format!(
            "No se pudo añadir el submenú de intervalos: {error:?}"
        ));
    }
    if let Err(error) = menu.append(&quit_item) {
        log_error(&format!("No se pudo añadir la opción de salida: {error:?}"));
    }

    // Array con las opciones de intervalo
    let interval_items = [
        (interval_10s.clone(), 10),
        (interval_1m.clone(), 60),
        (interval_10m.clone(), 600),
        (interval_30m.clone(), 1800),
        (interval_1h.clone(), 3600),
    ];

    // Hilo para manejar eventos del menú
    let config_notification = Arc::clone(&shared_config);
    std::thread::spawn(move || {
        // Bucle de notificaciones
        loop {
            // Obtiene el intervalo
            let interval = {
                match config_notification.lock() {
                    Ok(config) => Duration::from_secs(config.interval_secs),
                    Err(error) => {
                        log_error(&format!("No se pudo acceder a la configuración: {error}"));
                        break;
                    }
                }
            };

            match rx.recv_timeout(interval) {
                Ok(Command::Wake) => {
                    // Un cambio en el menú interrumpe la espera para usar el nuevo intervalo.
                }
                Ok(Command::Quit) => {
                    break;
                }
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    // Muestra la notificación al cumplirse el tiempo
                    // Omite si esta pausado
                    match config_notification.lock() {
                        Ok(config) => {
                            if !config.paused {
                                mostrar();
                            }
                        }
                        Err(error) => {
                            log_error(&format!("No se pudo acceder a la configuración: {error}"))
                        }
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    // Si el emisor es destruido, sale
                    // No debería ocurrir, pero es requerido por seguridad
                    break;
                }
            }
        }
    });

    let event_loop = EventLoopBuilder::new().build();
    let receiver = MenuEvent::receiver();
    let mut tray_icon = None;

    event_loop.run(move |event, _, control_flow| {
        *control_flow =
            ControlFlow::WaitUntil(std::time::Instant::now() + Duration::from_millis(150));

        if let Event::NewEvents(StartCause::Init) = event {
            // Crea el icono de bandeja cuando el ciclo de eventos ya está activo
            if let Some(icon) = icono_simple() {
                match TrayIconBuilder::new()
                    .with_tooltip("Recordatorio de tomar agua")
                    .with_menu(Box::new(menu.clone()))
                    .with_icon(icon)
                    .build()
                {
                    Ok(icon) => tray_icon = Some(icon),
                    Err(error) => {
                        log_error(&format!("No se pudo crear el ícono de bandeja: {error:?}"))
                    }
                }
            }
        }

        while let Ok(event) = receiver.try_recv() {
            let id = event.id.0.as_str();
            match id {
                "pause" => match shared_config.lock() {
                    Ok(mut config) => {
                        config.paused = !config.paused;
                        config.save();
                        paused_item.set_checked(config.paused);
                        if let Err(error) = tx.send(Command::Wake) {
                            log_error(&format!("No se pudo actualizar el temporizador: {error}"));
                        }
                    }
                    Err(error) => {
                        log_error(&format!("No se pudo acceder a la configuración: {error}"))
                    }
                },
                "interval_10s" => actualizar_intervalo(&shared_config, &tx, 10, &interval_items),
                "interval_1m" => actualizar_intervalo(&shared_config, &tx, 60, &interval_items),
                "interval_10m" => actualizar_intervalo(&shared_config, &tx, 600, &interval_items),
                "interval_30m" => actualizar_intervalo(&shared_config, &tx, 1800, &interval_items),
                "interval_1h" => actualizar_intervalo(&shared_config, &tx, 3600, &interval_items),
                "quit" => {
                    if let Err(error) = tx.send(Command::Quit) {
                        log_error(&format!("No se pudo detener el temporizador: {error}"));
                    }
                    tray_icon.take();
                    *control_flow = ControlFlow::Exit;
                }
                _ => {}
            }
        }
    });
}

fn actualizar_intervalo(config: &Arc<Mutex<Config>>, tx: &Sender<Command>, segundos: u64, items: &[(CheckMenuItem, u64)]) {
    match config.lock() {
        Ok(mut config) => {
            config.interval_secs = segundos;
            config.save();
            for (item, seg) in items {
                item.set_checked(*seg == segundos); // Marca valor seleccionado
            }
            if let Err(error) = tx.send(Command::Wake) {
                log_error(&format!("No se pudo actualizar el temporizador: {error}"));
            }
        }
        Err(error) => log_error(&format!("No se pudo acceder a la configuración: {error}")),
    }
}

fn icono_simple() -> Option<Icon> {
    // Crea un icono básico para su rápida ubicación en bandeja
    let dimension = 32;
    let mut pixels = vec![0u8; dimension * dimension * 4];

    // Cada píxel usa cuatro valores: rojo, verde, azul y transparencia.
    for pixel_y in 0..dimension {
        for pixel_x in 0..dimension {
            let distance_x = pixel_x as i32 - 16;
            let distance_y = pixel_y as i32 - 16;
            // La fórmula dibuja un círculo azul en el centro del icono.
            if distance_x * distance_x + distance_y * distance_y <= 13 * 13 {
                let offset = (pixel_y * dimension + pixel_x) * 4;
                pixels[offset] = 35;
                pixels[offset + 1] = 150;
                pixels[offset + 2] = 243;
                pixels[offset + 3] = 255;
            }
        }
    }

    match Icon::from_rgba(pixels, dimension as u32, dimension as u32) {
        Ok(icon) => Some(icon),
        Err(error) => {
            log_error(&format!("No se pudo crear el icono de bandeja: {error:?}"));
            None
        }
    }
}

// Función de la notificación
fn mostrar() {
    let result = Notification::new()
        .summary("Hora de tomar agua")
        .body("Recuerda tomar un vaso de agua")
        .timeout(5000)
        .show();
    if let Err(error) = result {
        log_error(&format!("No se pudo mostrar la notificación: {error}"));
    }
}
