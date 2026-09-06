## [0.2.0] - 2026-09-06
### Añadido
- El menú de bandeja marca visualmente el intervalo de recordatorio seleccionado.

### Cambiado
- El bucle de eventos ahora sondea cada 150ms en vez de 50ms, reduciendo el consumo de CPU en segundo plano sin afectar la respuesta del menú.

### Interno
- Refactor de la inicialización del menú y de `actualizar_intervalo` para sincronizar las marcas de intervalo.