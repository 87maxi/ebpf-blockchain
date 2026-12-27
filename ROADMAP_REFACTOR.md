Aquí tienes el **Roadmap de Implementación Exhaustivo y Evolutivo** para el proyecto `ebpf-blockchain`. Está diseñado con rigor de ingeniería de investigación, separando claramente fases, tecnologías, tareas, estrategias de prueba y criterios de aceptación. 

Este documento sirve como tu hoja de ruta técnica y como evidencia de tu metodología de trabajo para tu perfil profesional.

---

# 🗺️ Roadmap de Implementación: eBPF Blockchain Laboratory (PoC)

**Objetivo General:** Evolucionar el esqueleto actual (~30%) hacia una Prueba de Concepto (PoC) de investigación funcional, segura y observable, que demuestre la integración de consenso PoS (quórum 2/3) con optimización y seguridad de red a nivel de kernel (eBPF/XDP), operando estrictamente en un entorno de laboratorio aislado (LXC).

---

## 🏗️ Fase 0: Fundamentos, Calidad de Código y Configuración del Entorno
**Objetivo:** Establecer una base de código robusta, libre de deuda técnica inicial, con herramientas de análisis estático y una estructura modular clara.

### 🛠️ Tecnologías Involucradas
*   **Core:** Rust (Toolchain `nightly` fijada), Cargo Workspaces.
*   **Calidad:** `clippy`, `rustfmt`, `cargo-deny`, `cargo-audit`.
*   **Manejo de Errores:** `thiserror` (para errores de dominio), `anyhow` (para errores de aplicación).

### 📋 Tareas de Implementación
1.  **Estructura de Workspace:** Dividir el proyecto en crates lógicos:
    *   `ebpf-core`: Estructuras de datos, consenso y criptografía.
    *   `ebpf-p2p`: Integración y configuración de `libp2p`.
    *   `ebpf-ebpf`: Programas en espacio de kernel (XDP, KProbes) usando `aya`.
    *   `ebpf-node`: Binario principal, API (Axum) y orquestación.
2.  **Configuración de Toolchain:** Crear `rust-toolchain.toml` fijando una versión `nightly` específica compatible con `bpf-linker` y LLVM 14+.
3.  **Pipeline de Calidad Local:** Configurar `rustfmt.toml` y `clippy.toml` con reglas estrictas (`deny` en warnings).
4.  **Auditoría de Dependencias:** Configurar `deny.toml` para bloquear licencias incompatibles (ej. GPL en código de usuario si se busca dual-licencia Apache/MIT) y CVEs conocidos.

### 🧪 Estrategia de Pruebas (Fase 0)
*   **Prueba de Compilación Estricta:** `cargo build --all-targets --all-features` debe ser exitoso.
*   **Prueba de Linting:** `cargo clippy --all-targets --all-features -- -D warnings` debe retornar 0 advertencias.
*   **Prueba de Auditoría:** `cargo deny check` y `cargo audit` deben pasar sin errores críticos.

### ✅ Criterios de Aceptación
- [ ] El repositorio compila y pasa todos los checks de calidad de forma automática.
- [ ] Existe una separación clara de responsabilidades entre los crates del workspace.
- [ ] El manejo de errores ya no utiliza `.unwrap()` en lógica de negocio, sino errores tipados con `thiserror`.

---

## 🧱 Fase 1: Núcleo del Consenso y Estructura de Datos (PoS 2/3)
**Objetivo:** Definir formalmente la unidad básica de la blockchain (el bloque) y la máquina de estados finita (FSM) que gobierna el acuerdo entre validadores.

### 🛠️ Tecnologías Involucradas
*   **Serialización:** `bincode` (determinista y rápido).
*   **Criptografía:** `blake3` (hashing de bloques), `ed25519-dalek` (firmas de validadores).
*   **Almacenamiento:** `rocksdb` (con Column Families).
*   **Concurrencia:** `tokio` (runtime asíncrono), `parking_lot` (primitivas de sincronización).

### 📋 Tareas de Implementación
1.  **Definición de Structs (Newtype Pattern):**
    *   `Transaction`: `sender`, `receiver`, `amount`, `nonce`, `signature`.
    *   `BlockHeader`: `height`, `timestamp`, `prev_block_hash`, `merkle_root`, `proposer_id`, `round`.
    *   `Block`: `header`, `transactions`, `quorum_certificate`.
    *   `QuorumCertificate (QC)`: `block_hash`, `round`, `signatures` (Vec de firmas Ed25519 que sumen >67% del stake).
2.  **Máquina de Estados Finita (FSM) de Consenso:** Implementar las transiciones:
    *   `Propose` → `PreVote` → `PreCommit` → `Commit`.
3.  **Persistencia en RocksDB:** Configurar Column Families: `blocks_cf`, `state_cf`, `votes_cf`. Implementar la escritura atómica del bloque al alcanzar el estado `Commit`.

### 🧪 Estrategia de Pruebas (Fase 1)
*   **Pruebas Unitarias:** Verificar que la serialización `bincode` de un `BlockHeader` es determinista (mismo input = mismo hash `blake3`).
*   **Property-Based Testing (`proptest`):** Generar transacciones aleatorias y verificar que la validación de firma `ed25519-dalek` siempre falla si se altera un solo byte del payload.
*   **Pruebas de Integración Asíncrona:** Usar `tokio-test` para simular 3 validadores en memoria, forzar la transición de estados y verificar que el bloque se escribe en una instancia de `RocksDB` en memoria (o temporal).

### ✅ Criterios de Aceptación
- [ ] Las estructuras de datos están definidas, documentadas y utilizan el patrón Newtype para seguridad de tipos.
- [ ] La FSM puede procesar un flujo completo de propuesta y votación simulada, generando un QC válido.
- [ ] Un bloque con QC válido se persiste correctamente en las Column Families de RocksDB.

---

## 🌐 Fase 2: Red P2P y Comunicación Segura
**Objetivo:** Conectar los nodos del consenso utilizando `libp2p` de forma segura, resiliente y optimizada para la propagación de mensajes de consenso.

### 🛠️ Tecnologías Involucradas
*   **Red:** `libp2p` (v0.54+), `tokio`.
*   **Protocolos:** `gossipsub` (v1.1), `quic` (transporte), `noise` (encriptación), `yamux` (multiplexing), `kad` (DHT para descubrimiento), `mdns` (descubrimiento LAN).

### 📋 Tareas de Implementación
1.  **Configuración del Swarm:** Inicializar el nodo `libp2p` con transporte QUIC + Noise + Yamux.
2.  **Configuración de Gossipsub:**
    *   Crear un Topic específico: `/ebpf/consensus/1.0`.
    *   Activar `ValidationMode::Strict` para rechazar inmediatamente mensajes sin firma o de peers no autorizados.
    *   Habilitar Peer Exchange (PX) para mejorar la resiliencia de la malla.
3.  **Integración Consenso-Red:** Conectar los eventos de la FSM (Fase 1) con la publicación/suscripción de mensajes en el topic de Gossipsub.

### 🧪 Estrategia de Pruebas (Fase 2)
*   **Pruebas de Integración de Red:** Levantar 2-3 nodos `libp2p` en hilos separados dentro de una misma prueba, verificar que se descubren (vía mDNS o bootnodes estáticos) y que un mensaje publicado por el Nodo A es recibido por el Nodo B.
*   **Fuzzing de Deserialización (`cargo fuzz`):** Someter la función que deserializa mensajes entrantes de la red (`bincode::deserialize`) a millones de inputs aleatorios para garantizar que no entra en pánico (`panic`) ante datos malformados.

### ✅ Criterios de Aceptación
- [ ] Los nodos se conectan exitosamente usando QUIC y encriptación Noise.
- [ ] Un mensaje de consenso válido se propaga a todos los nodos suscritos en < 200ms (en red local).
- [ ] El sistema descarta silenciosamente y registra (log) los mensajes que fallan la validación estricta de Gossipsub.
- [ ] El fuzzing de deserialización se ejecuta por 10 minutos sin encontrar crashes.

---

## ⚡ Fase 3: Optimización y Observabilidad con eBPF/XDP
**Objetivo:** Implementar el diferenciador técnico del proyecto: usar el kernel de Linux para proteger el nodo y medir su rendimiento con overhead mínimo.

### 🛠️ Tecnologías Involucradas
*   **eBPF User Space:** `aya`, `aya-obj`.
*   **eBPF Kernel Space:** `aya-ebpf`, `aya-log-ebpf`.
*   **Herramientas de Sistema:** LLVM 14+ (con soporte BTF), `bpftool`.
*   **Observabilidad:** `prometheus`, `grafana`, `loki` (logs), `tempo` (tracing).

### 📋 Tareas de Implementación
1.  **Programa XDP de Rate Limiting:**
    *   Desarrollar un programa eBPF que se adjunte a la interfaz de red (modo XDP/native o generic).
    *   Usar un mapa eBPF `LpmTrie` o `HashMap` para contar paquetes por IP de origen.
    *   Si la tasa supera un umbral (ej. 1000 pps), retornar `XDP_DROP` para descartar el paquete en el NIC, antes de que consuma CPU en el stack TCP/IP o en `libp2p`.
2.  **KProbes para Observabilidad de Latencia:**
    *   Adjuntar un programa eBPF a funciones internas de `tokio` (ej. `poll_read` o funciones de `libp2p` si los símbolos están disponibles) para medir el tiempo entre la llegada del paquete a la aplicación y su procesamiento.
3.  **Exportación de Métricas:** Usar un mapa `RingBuf` o `PerfEventArray` en eBPF para enviar eventos (ej. "paquete descartado", "latencia de procesamiento") al daemon en espacio de usuario, que los expone como métricas de Prometheus.

### 🧪 Estrategia de Pruebas (Fase 3)
*   **Pruebas Unitarias de eBPF (`aya` test utils):** Verificar que el programa XDP carga correctamente en un kernel de prueba y que los mapas se inicializan.
*   **Prueba de Carga Controlada:** Usar `hping3` o `iperf3` desde una máquina externa para inundar el puerto del nodo. Verificar mediante `bpftool map dump` que el contador de descartes del mapa eBPF aumenta, mientras el uso de CPU del proceso Rust se mantiene estable.

### ✅ Criterios de Aceptación
- [ ] El programa XDP se carga y adjunta exitosamente a la interfaz de red del contenedor LXC.
- [ ] El dashboard de Grafana muestra una métrica en tiempo real de `xdp_dropped_packets_total`.
- [ ] Se demuestra que bajo un ataque de flood de paquetes, la CPU del espacio de usuario (Rust) no se satura gracias al descarte temprano en XDP.

---

## 🧪 Fase 4: Pruebas de Caos, Seguridad y Auditoría del Laboratorio
**Objetivo:** Validar la resiliencia de la arquitectura utilizando el entorno de 7 nodos LXC (3 validadores, 2 víctimas, 2 atacantes) gestionado por Ansible.

### 🛠️ Tecnologías Involucradas
*   **Orquestación:** Ansible.
*   **Virtualización:** LXC (configurado con `lxc.apparmor.profile = unconfined` y permisos `CAP_BPF`).
*   **Inyección de Fallos:** `tc` (Traffic Control), `iptables`/`nftables`, `systemctl kill`.
*   **Auditoría:** `cargo-audit`, `cargo-geiger` (para detectar código `unsafe`).

### 📋 Tareas de Implementación
1.  **Playbooks de Ansible para Caos:**
    *   `chaos-node-kill.yml`: Detiene abruptamente 1 nodo validador.
    *   `chaos-network-partition.yml`: Usa `tc` o `iptables` para aislar completamente a un nodo validador de los demás.
    *   `chaos-network-flood.yml`: Ejecuta un script de flood desde los nodos "atacantes" hacia los puertos P2P de los nodos "víctima".
2.  **Auditoría de Código:** Ejecutar `cargo geiger` para identificar y documentar todo uso de `unsafe` en el proyecto, justificando su necesidad (especialmente en la interfaz con eBPF).

### 🧪 Estrategia de Pruebas (Fase 4)
*   **Prueba de Tolerancia a Fallos Bizantinos (1/3):** Ejecutar el playbook de apagado. *Resultado esperado:* La altura del bloque deja de avanzar (no hay quórum 2/3). Al reiniciar el nodo, este sincroniza el estado desde sus pares y el consenso se reanuda.
*   **Prueba de Partición de Red:** Ejecutar el playbook de aislamiento. *Resultado esperado:* El nodo aislado no produce bloques válidos (o sus bloques son rechazados por falta de QC). Al restaurar la red, se observa la reconciliación del estado.
*   **Prueba de Mitigación DDoS:** Ejecutar el playbook de flood. *Resultado esperado:* Las métricas de Grafana muestran un pico de descartes XDP, pero los nodos "víctima" siguen respondiendo a la API y procesando el tráfico legítimo de consenso.

### ✅ Criterios de Aceptación
- [ ] Existe un reporte en Markdown (`docs/CHAOS_TESTING_REPORT.md`) con los resultados (éxito/fallo) de cada escenario de caos.
- [ ] El sistema se recupera automáticamente de una partición de red temporal sin requerir reinicio manual o borrado de estado.
- [ ] El uso de `unsafe` está minimizado, documentado y justificado en el README.

---

## 📊 Fase 5: Documentación, Presentación y Cierre de la PoC
**Objetivo:** Empaquetar el proyecto para que sea auditable, presentable y útil como material de investigación, reflejando profesionalismo y honestidad técnica.

### 🛠️ Tecnologías Involucradas
*   **Documentación:** Markdown, Mermaid.js (para diagramas de arquitectura y FSM).
*   **Visualización:** Dashboards de Grafana (exportados como JSON).

### 📋 Tareas de Implementación
1.  **Architectural Decision Records (ADRs):** Crear `docs/adr/` con al menos 3 registros:
    *   ADR-001: Elección de LXC sobre Docker para privilegios eBPF.
    *   ADR-002: Uso de XDP para mitigación de flood en capa de red.
    *   ADR-003: Estructura de consenso PoS simplificada para PoC.
2.  **Actualización de Estado:** Reescribir `docs/IMPLEMENTATION_STATUS.md` reflejando el estado real (ej. "Consenso: Funcional en PoC", "ZK-SNARKs: Fuera de alcance actual").
3.  **Disclaimer de Producción:** Agregar una advertencia prominente en el `README.md`: *"⚠️ ADVERTENCIA: Este proyecto es un entorno de investigación y laboratorio. No ha sido auditado para uso en producción, no maneja activos reales y no incluye optimizaciones de MEV."*
4.  **Guía de Despliegue del Laboratorio:** Documentar paso a paso cómo levantar los 7 nodos con Ansible, incluyendo los requisitos del kernel (`CONFIG_BPF=y`, `CONFIG_DEBUG_INFO_BTF=y`).

### 🧪 Estrategia de Pruebas (Fase 5)
*   **Prueba de "Dogfooding" (Validación Externa):** Seguir la guía de despliegue desde cero en una máquina virtual limpia. El entorno completo (7 nodos + Grafana) debe estar operativo en menos de 60 minutos siguiendo solo la documentación.

### ✅ Criterios de Aceptación
- [ ] La documentación es visualmente atractiva, coherente y utiliza diagramas Mermaid para explicar la arquitectura.
- [ ] El `README.md` establece claramente los límites del proyecto (laboratorio, sin MEV, sin claims de producción).
- [ ] Se incluye un archivo JSON del Dashboard de Grafana para que cualquier revisor pueda importarlo y ver las métricas de la PoC.

---

### 💡 Recomendaciones Transversales de Implementación

1. **Legibilidad del Código:**
   * Usa el patrón **Builder** para construir bloques y transacciones en las pruebas, haciendo el código de test más legible.
   * Documenta todas las structs públicas con comentarios `///` que expliquen el *porqué* de cada campo, no solo el *qué*.
2. **Seguridad en la Red:**
   * Asegúrate de que `gossipsub` esté configurado para rechazar mensajes de peers que no estén en una lista de permisos (whitelist) o que no tengan un ID de nodo válido, mitigando ataques de Sybil en el entorno de laboratorio.
3. **Gestión de Configuración:**
   * Usa la crate `config` o `clap` con archivos TOML para que todos los parámetros (puertos, direcciones de bootnodes, umbrales de XDP) sean configurables sin recompilar.

Este roadmap te proporciona una ruta técnica, defendible y altamente profesional. Al ejecutarlo, generarás no solo código, sino **artefactos de ingeniería** (ADRs, reportes de caos, dashboards) que demuestran tu capacidad como Research Engineer para evaluar tecnologías, aislar variables y garantizar la estabilidad arquitectónica. 

¿Deseas que desarrolle el código de ejemplo para alguna tarea específica de este roadmap (por ejemplo, la definición de las structs del bloque con `bincode` o el programa XDP de rate limiting)?
