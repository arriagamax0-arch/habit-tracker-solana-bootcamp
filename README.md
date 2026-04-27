# Habit Tracker Web3 - Gestor de Hábitos en Solana 📅

Proyecto final para el Solana LATAM Builders Bootcamp. Es un Smart Contract desarrollado en Rust usando el framework Anchor. 

## ¿Qué hace el proyecto?
Habit Tracker Web3 permite a los usuarios registrar y gestionar sus hábitos diarios directamente en la blockchain de Solana de forma descentralizada. Garantiza que los usuarios sean los únicos dueños de su información y mantiene un registro inmutable de sus rachas de cumplimiento, evitando que terceros puedan alterar su progreso.

## Arquitectura (CRUD + PDA)
El programa utiliza Program Derived Addresses (PDAs) para almacenar cada hábito de forma individual. Las semillas (seeds) utilizadas para generar la PDA son `[b"habito", owner_pubkey, nombre_habito]`, lo que permite que un mismo usuario registre múltiples hábitos diferentes de manera eficiente, funcionando como una tabla Hash.

### Operaciones (CRUD):
1. **Crear (Create):** `crear_habito` inicializa una cuenta PDA reservando el espacio exacto mediante `InitSpace`. Guarda el nombre del hábito, la meta de días y establece la racha inicial en cero.
2. **Leer (Read):** `ver_habito` lee los datos de la PDA y los imprime en los logs de la transacción (mostrando nombre, racha actual y estado de hoy).
3. **Actualizar (Update):** `actualizar_habito` permite marcar el hábito como completado por el día de hoy. Si se marca como verdadero, incrementa automáticamente la racha. Está protegida con `require!` para que solo el dueño de la PDA pueda hacer cambios.
4. **Borrar (Delete):** `eliminar_habito` cierra la cuenta PDA y le devuelve el SOL (renta) de almacenamiento a la wallet del creador.

## ¿Cómo usarlo en Solana Playground?
1. Importa el código `lib.rs` a [Solana Playground](https://beta.solpg.io/).
2. Haz build y Deploy en la red Devnet.
3. En la pestaña de pruebas (Test), ejecuta `crear_habito` ingresando un nombre (ej. "Leer_30_minutos") y una meta de días (ej. 100).
4. Para interactuar con las instrucciones de leer, actualizar o eliminar, asegúrate de derivar la cuenta usando las semillas correctas: el string `"habito"`, tu llave pública (`owner`) y el nombre exacto del hábito que creaste.
