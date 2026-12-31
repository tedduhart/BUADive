//! Spanish interface of the personal edition. Texts stay in English in the code and are looked up
//! here when they are drawn, so changes from the main project keep merging. A text that is missing
//! here is shown in English.
use crate::edition::{APP_NAME, PERSONAL};
use std::{borrow::Cow, collections::HashMap, sync::LazyLock};

const EXACT: &[(&str, &str)] = &[
    // Window
    ("New session", "Nueva sesión"),
    ("Timeline", "Actividad"),
    ("Settings", "Ajustes"),
    ("Recent", "Reciente"),
    ("Recent activity", "Reciente"),
    ("Your tasks will appear here.", "Aquí aparecerá lo que me pidas."),
    ("Voice", "Voz"),
    ("Ultra-fast", "Modo turbo"),
    ("Ultra-fast mode", "Modo turbo"),
    ("Stop", "Detener"),
    ("Stop execution and mic", "Detener todo y apagar el micrófono"),
    ("Change model", "Cambiar modelo"),
    ("Change microphone shortcut", "Cambiar el atajo del micrófono"),
    ("Record a new shortcut. Press Esc to cancel.", "Graba un atajo nuevo. Esc para cancelar."),
    ("Press keys…", "Pulsa las teclas…"),
    ("Recording shortcut · Press keys (Esc to cancel)", "Grabando atajo · Pulsa las teclas (Esc para cancelar)"),
    ("Next command starts a new session. Saved memory stays available.", "Lo próximo que pidas empieza de cero. La memoria guardada se mantiene."),
    ("Listening…", "Te escucho…"),
    ("What can I do for you?", "¿Qué hacemos?"),
    ("Speak naturally or type below", "Háblame con naturalidad o escribe aquí abajo"),
    ("Listening", "Escuchando"),
    ("Muted", "En silencio"),
    ("Standby", "En espera"),
    ("Describe a task…", "Escribe lo que necesitas…"),
    ("Add a correction…", "Agrega una corrección…"),
    ("Command prompt", "Escribe una orden"),
    ("Send", "Enviar"),
    ("Run", "Hacerlo"),
    ("Clear", "Limpiar"),
    ("Network notice", "Aviso de red"),
    ("Completed", "Listo"),
    ("Stopped", "Detenido"),
    ("Running", "En marcha"),
    ("Summary", "Resumen"),
    ("Details", "Detalles"),
    ("Copy run", "Copiar"),
    ("Copy run as Markdown", "Copiar como texto con formato"),
    ("Copy data", "Copiar datos"),
    ("Copy run as JSON", "Copiar los datos en JSON"),
    ("Copy", "Copiar"),
    ("You", "Tú"),
    ("Handoff", "Traspaso"),
    ("Update", "Agregado"),
    ("Thinking", "Pensando"),
    ("Action", "Acción"),
    ("Error", "Error"),
    ("Done", "Listo"),
    ("Ready", "Listo"),
    ("Local", "Al instante"),
    ("Voice or text", "Voz o texto"),
    ("Screen change", "Cambio en pantalla"),
    ("Screen snapshot", "Lectura de pantalla"),
    ("Thought", "Idea"),
    ("Stream", "En vivo"),
    ("Tool call", "Paso"),
    ("Result", "Resultado"),
    ("Verification", "Comprobación"),
    ("Lens", "Lupa"),
    ("Cancelled", "Cancelado"),
    ("Info", "Dato"),
    // Settings
    ("Save", "Guardar"),
    ("Saved settings", "Ajustes guardados"),
    ("Model", "Modelo"),
    ("Shortcuts", "Mis accesos"),
    ("Controls", "Controles"),
    ("Permissions", "Permisos"),
    ("Refresh models", "Actualizar modelos"),
    ("Refreshing…", "Actualizando…"),
    ("Reduces reasoning, skips cursor glide and starts navigation early.", "Piensa menos, mueve el cursor de golpe y abre las cosas antes de terminar de responder."),
    ("Reduces reasoning and skips cursor glide. Codex Fast can use more credits.", "Piensa menos y mueve el cursor de golpe. Con ChatGPT puede gastar más créditos."),
    ("Connection", "Conexión"),
    ("Provider", "Cerebro"),
    ("Custom model", "Modelo propio"),
    ("Reasoning effort", "Cuánto piensa"),
    ("Off", "Nada"),
    ("Low", "Poco"),
    ("Medium", "Normal"),
    ("High", "Mucho"),
    ("Extra high", "Muchísimo"),
    ("XHigh", "Muchísimo"),
    ("Max", "Máximo"),
    ("Signed in on this computer", "Sesión iniciada en esta Mac"),
    ("Sign in to connect your account.", "Inicia sesión para conectar tu cuenta."),
    ("Manage access in the provider window.", "Administra el acceso en la ventana de tu cuenta."),
    ("Homebrew will install the CLI.", "Se instala con Homebrew."),
    ("Sign in", "Iniciar sesión"),
    ("Sign out", "Cerrar sesión"),
    ("Confirm sign out", "Sí, cerrar sesión"),
    ("Signed in", "Sesión iniciada"),
    ("Signing in…", "Iniciando sesión…"),
    ("Signing out…", "Cerrando sesión…"),
    ("Installing…", "Instalando…"),
    ("Install", "Instalar"),
    ("Cancel", "Cancelar"),
    ("Signed out.", "Sesión cerrada."),
    ("Signed in.", "Sesión iniciada."),
    ("Copy update command", "Copiar el comando para actualizar"),
    ("Codex Fast mode", "ChatGPT con prioridad"),
    ("Request priority processing for supported models. This uses more credits. Turn off to follow your terminal settings.", "Responde antes en los modelos que lo permiten. Gasta más créditos."),
    // Voice
    ("Microphone", "Micrófono"),
    ("Refresh", "Actualizar"),
    ("System default", "El predeterminado de la Mac"),
    ("Input device", "Micrófono"),
    ("Waiting for microphone…", "Esperando el micrófono…"),
    ("Device unavailable", "No disponible"),
    ("Sound from this Mac is left out. To leave out other people and noise, start listening and choose Voice Isolation.", "El sonido de la propia Mac no cuenta. Para dejar fuera a otras personas y el ruido, enciende el micrófono y elige Aislamiento de voz."),
    ("Voice Isolation", "Aislamiento de voz"),
    ("Voice and pointer", "Voz y puntero"),
    ("Use my pointer for questions", "Usar mi puntero en las preguntas"),
    ("Point at a control and ask “What does this mean?” Its position and accessible label help the model answer.", "Apunta a algo y pregunta “¿qué es esto?”. Así sé de qué me hablas."),
    ("Speech recognition", "Reconocimiento de voz"),
    ("Cohere Transcribe 2 Nano is the main model. Speech is transcribed locally on this computer.", "Tu voz se procesa en esta Mac y no sale de ella."),
    ("Spanish speech (Español)", "Siempre español"),
    ("Use Spanish for speech recognition. Turn off to detect the language automatically.", "Todo lo que digas se toma como español. Apágalo para que detecte el idioma solo."),
    ("Wait until I finish speaking", "Esperar a que termine de hablar"),
    ("Starts after your sentence ends, so early wrong guesses never reach the model. Turn on in noisy rooms.", "Actúa con la frase completa, no con lo que cree oír a la mitad. Ideal si hay ruido."),
    ("Show what I say", "Mostrar lo que digo"),
    ("Writes your words in the notch and in this window. Hiding them does not change what is heard.", "Escribe tus palabras en el notch y en esta ventana. Ocultarlas no cambia lo que oye."),
    ("Listen on startup", "Escuchar al abrir"),
    ("The shortcut toggles listening. Stop cancels the task.", "El atajo enciende y apaga el micrófono. Detener cancela la tarea."),
    ("Unload speech model when idle", "Liberar memoria sin uso"),
    ("Free memory after a pause. The shortcut reloads the model.", "Descarga el modelo de voz tras una pausa. El atajo lo vuelve a cargar."),
    ("Never", "Nunca"),
    ("Checking speech files…", "Revisando los archivos de voz…"),
    ("Cohere Transcribe 2 Nano (14 languages)", "Ligero · Cohere Nano"),
    ("Cohere Transcribe 2 (14 languages, most accurate)", "Más preciso · Cohere 2"),
    ("Parakeet Ultra (Romanian + 24 languages)", "Rápido con ruido · Parakeet"),
    // Shortcuts page
    ("Say “Open” and one of these names. It opens at once, without asking the model, even if the name is heard a little wrong.", "Di “abre” y uno de estos nombres. Se abre al instante, sin consultar al modelo, aunque el nombre se oiga un poco mal."),
    ("My places", "Mis lugares"),
    ("Name, other names", "Nombre, otros nombres"),
    ("Address, app or folder", "Dirección web, app o carpeta"),
    ("Add", "Agregar"),
    ("Remove", "Quitar"),
    ("Paste a list", "Pegar una lista"),
    ("Copy my list", "Copiar mi lista"),
    ("Copy one place per line, such as: Final Cut | Final Cut Pro", "Copia un lugar por línea, así: Final Cut | Final Cut Pro"),
    ("Nothing here yet. Add your first place or paste a list.", "Todavía no hay nada. Agrega tu primer lugar o pega una lista."),
    ("Already included", "Ya vienen incluidos"),
    ("Write a name and where it goes.", "Escribe un nombre y a dónde lleva."),
    ("Copied your list.", "Copié tu lista."),
    ("Could not read the clipboard.", "No pude leer lo que copiaste."),
    ("No places found. Write one per line: Name | address", "No encontré lugares. Escribe uno por línea: Nombre | dirección"),
    // Controls
    ("Window and startup", "Ventana y notch"),
    ("Notch style", "Estilo del notch"),
    ("Choose how much detail to show. Click the notch to switch views.", "Cuánto detalle muestra. También puedes cambiarlo con un clic en el notch."),
    ("Compact", "Compacto"),
    ("Detailed", "Detallado"),
    ("Show notch at bottom", "Notch abajo"),
    ("Keep browser tabs clear. The panel floats above the bottom edge and expands upward.", "Deja libres las pestañas del navegador. El panel flota abajo y crece hacia arriba."),
    ("Floating notch", "Notch flotante"),
    ("Show a rounded panel with a gap at the top of the screen.", "Un panel redondeado, separado del borde de arriba."),
    ("Hide notch", "Ocultar el notch"),
    ("Answers on screen", "Respuestas en pantalla"),
    ("Reply only when asked", "Responder solo si pregunto"),
    ("Write a reply only when you ask something or when something goes wrong. Every reply is kept in Activity.", "Escribe una respuesta solo cuando le preguntas algo o cuando algo falla. Todas quedan guardadas en Actividad."),
    ("Show replies on the display with your pointer instead of in the notch. Replies follow the pointer between displays. Skip confirmations of visible actions. Esc hides the reply.", "Escribe las respuestas en un espacio libre de la pantalla donde está tu puntero, en vez del notch. Esc las oculta."),
    ("Task execution", "Cómo trabaja"),
    ("Show agent cursor", "Mostrar su cursor"),
    ("Follow clicks and gestures on screen. The notch shows what BUA is doing.", "Muestra en pantalla dónde hace clic y qué está moviendo."),
    ("Mouse override", "Mi mouse manda"),
    ("Cancel when you move the mouse quickly during a glide.", "Se detiene si mueves el mouse con decisión mientras trabaja."),
    ("Keep my mouse free", "No tocar mi mouse"),
    ("Use accessible controls and skip mouse gestures. Apps can still take keyboard focus.", "Usa los botones por dentro, sin mover tu puntero. Algunas cosas no podrá hacerlas así."),
    ("Permissions and network", "Seguridad"),
    ("Bypass action permissions", "Actuar sin pedir permiso"),
    ("Allow sending, posting, commenting and deleting without asking first.", "Envía, publica, paga y borra sin preguntarte. Mejor déjalo apagado."),
    ("Voice and memory", "Memoria y atajo"),
    ("Saved memory & history", "Memoria e historial"),
    ("Wipe local scratchpad, long-term memory, recent tabs, and session logs, and start a fresh context.", "Borra lo que recuerda, las pestañas recientes y el registro, y empieza de cero."),
    ("Clear memory", "Borrar memoria"),
    ("Cleared saved memory, scratchpad, session log, and recent tabs", "Memoria borrada"),
    ("Microphone shortcut", "Atajo del micrófono"),
    ("Press a combination with Cmd, Ctrl, Option or Shift. Esc cancels.", "Pulsa una combinación con Cmd, Ctrl, Option o Shift. Esc cancela."),
    ("Current shortcut unavailable — record a new one", "Ese atajo no está disponible. Graba otro."),
    ("You can also change this from the sidebar.", "También puedes cambiarlo desde la barra lateral."),
    ("Listening for keys…", "Esperando las teclas…"),
    ("Record shortcut", "Grabar atajo"),
    ("Type a shortcut, e.g. Cmd+Shift+K", "Escribe un atajo, por ejemplo Cmd+Shift+K"),
    ("Apply shortcut", "Usar este atajo"),
    ("Shortcut recording cancelled", "Grabación cancelada"),
    ("Press your new shortcut combination (Esc to cancel)", "Pulsa tu nuevo atajo (Esc para cancelar)"),
    ("Hold Cmd, Ctrl, Option or Shift with the key", "Agrega Cmd, Ctrl, Option o Shift a la tecla"),
    ("Couldn’t capture this key. Type the shortcut below, for example Cmd+Shift+K.", "No pude leer esa tecla. Escribe el atajo aquí abajo, por ejemplo Cmd+Shift+K."),
    ("Stopped · Microphone muted", "Detenido · Micrófono apagado"),
    // Permissions
    ("Screen Recording", "Grabación de pantalla"),
    ("Required to see the screen and take screenshots.", "Para ver tu pantalla."),
    ("Accessibility", "Accesibilidad"),
    ("Required to read apps, click and type.", "Para leer las apps, hacer clic y escribir."),
    ("Only needed for spoken commands.", "Para escucharte."),
    ("Allowed", "Permitido"),
    ("Not asked yet", "Aún no lo pide"),
    ("Not allowed", "Sin permiso"),
    ("Reset", "Restablecer"),
    ("Open System Settings", "Abrir Ajustes del Sistema"),
    ("Check again", "Revisar otra vez"),
    ("BUA Dive has the access it needs to control this Mac.", "Todo en orden: tengo los permisos que necesito."),
    ("One required permission is missing.", "Falta un permiso."),
    ("Two required permissions are missing.", "Faltan dos permisos."),
    ("Turn on BUA Dive in System Settings, then quit and reopen it. If it is already on there, that access may belong to an older build. Press Reset, reopen BUA Dive and allow access again.", "Activa la app en Ajustes del Sistema, ciérrala y ábrela de nuevo. Si ya aparece activada, ese permiso es de una versión anterior: pulsa Restablecer, reabre la app y acepta otra vez."),
    // Welcome
    ("Speak or type a task. You can step in at any time.", "Háblale a tu Mac y ella lo hace. Puedes intervenir cuando quieras."),
    ("Get started", "Empezar"),
    ("Set up voice input", "Prepara la voz"),
    ("Choose a language for local transcription. You can also continue with text.", "Elige el motor que te va a escuchar. Se descarga una sola vez."),
    ("Your chosen model receives commands and screen context.", "Claude recibe tus órdenes y lo que hay en pantalla."),
    ("Continue", "Continuar"),
    ("Continue with text", "Seguir sin voz"),
    ("You’re in control.", "Tú mandas."),
    ("Try saying “Open YouTube” or type a task.", "Prueba con “abre la calculadora”."),
    ("Update needed", "Necesita actualizarse"),
    ("Provider detected", "Conectado"),
    ("Choose one provider to get started", "Conecta tu cuenta para empezar"),
    ("Choose model", "Elegir modelo"),
    ("Open BUA Dive", "Abrir la app"),
    ("Back", "Atrás"),
    ("Skip setup", "Omitir"),
    ("Sign in with your own account.", "Entra con tu propia cuenta."),
    ("The first launch can take a few seconds.", "La primera vez tarda unos segundos."),
    // Notch and status
    ("Speaking", "Te oigo"),
    ("Dictating", "Dictando"),
    ("Working", "Trabajando"),
    ("Verifying", "Revisando"),
    ("Reading", "Mirando"),
    ("Acting", "Haciendo"),
    ("Watching", "Esperando"),
    ("Dictation", "Dictado"),
    ("Click where you want to write and say “Modo dictado”. What you say is typed right there, without the model, until you say “Fin del dictado”.", "Haz clic donde quieres escribir y di “modo dictado”. Lo que digas se escribe ahí mismo, sin pasar por Claude, hasta que digas “fin del dictado”."),
    ("While dictating: “nueva línea”, “nuevo párrafo”, “punto y aparte”, “abre comillas”, “cierra comillas” and “borra eso”.", "Mientras dictas puedes decir: “nueva línea”, “nuevo párrafo”, “punto y aparte”, “abre comillas”, “cierra comillas” y “borra eso”."),
    ("Calibrate my voice", "Calibrar mi voz"),
    ("Read about 20 short sentences aloud. The app compares the speech models with your voice and learns how your names sound. It takes about three minutes, and the recordings are only saved if you choose to.", "Lee unas 20 frases cortas en voz alta. La app compara los motores con tu voz y aprende cómo suenan tus nombres. Toma unos tres minutos y las grabaciones solo se guardan si tú quieres."),
    ("Repeat the previous one", "Repetir la anterior"),
    ("Skip", "Saltar"),
    ("Close", "Cerrar"),
    ("Try again", "Intentar de nuevo"),
    ("In use", "En uso"),
    ("I learned these names:", "Aprendí estos nombres:"),
    ("These still fail. Choose Learn if you never say those words for anything else:", "Estos todavía fallan. Pulsa Aprender solo si nunca dices esas palabras para otra cosa:"),
    ("Use the best one", "Usar el mejor"),
    ("Learn", "Aprender"),
    ("With your voice as an example", "Con tu voz de ejemplo"),
    ("Keeps these sentences on this Mac only and plays them to the speech model before each new one. Nobody hears them:", "Guarda estas frases solo en esta Mac y se las muestra al motor antes de cada frase nueva. Nadie las escucha:"),
    ("Use my voice as an example", "Usar mi voz de ejemplo"),
    ("Using your voice as an example.", "Ya uso tu voz de ejemplo."),
    ("Delete my voice examples", "Borrar mis ejemplos de voz"),
    ("Deleted.", "Borrado."),
    ("The microphone cut out. Read it once more, please.", "Se cortó el micrófono. Léela una vez más, porfa."),
    ("The sound cut out. Say it again", "Se cortó el audio. Dilo de nuevo"),
    ("Save my recordings", "Guardar mis grabaciones"),
    ("Saved in Downloads as SuperDive-mi-voz.zip", "Quedaron en Descargas, en SuperDive-mi-voz.zip"),
    ("Calibrate again", "Calibrar de nuevo"),
    ("No speech model could be loaded.", "No se pudo cargar ningún motor de voz."),
    ("Install a speech model first.", "Primero instala un motor de voz."),
    ("My words", "Mis palabras"),
    ("Words separated by commas", "Palabras separadas por comas"),
    ("Write a word that isn't in the list yet.", "Escribe una palabra que todavía no esté en la lista."),
    ("Names, brands and terms to write your way, also while you dictate. Then calibrate your voice, so I learn how they sound.", "Nombres, marcas y términos que voy a escribir a tu manera, también cuando dictas. Después calibra tu voz para que aprenda cómo suenan."),
    ("What I learned from your voice", "Lo que aprendí de tu voz"),
    ("When a name is heard wrong and the assistant works it out twice, it opens at once from then on.", "Si oigo mal un nombre y Claude lo resuelve dos veces igual, desde ahí lo abro al instante."),
    ("Forget", "Olvidar"),
    ("Forgotten.", "Olvidado."),
    ("Planning the next step", "Pensando el siguiente paso"),
    ("Checking the result", "Revisando el resultado"),
    ("Reading the screen", "Mirando la pantalla"),
    ("Watching for changes", "Esperando cambios"),
    ("Reading aloud", "Leyendo en voz alta"),
    ("First start", "Primera vez"),
    ("Hide", "Ocultar"),
    ("Previous", "Antes"),
    ("Next", "Más"),
    ("(empty)", "(vacío)"),
    ("Plan", "Plan"),
    ("Tools", "Pasos"),
    ("Reply", "Dice"),
    ("Control computer", "¿Qué hacemos?"),
    ("Starting Claude CLI…", "Conectando con Claude…"),
    ("Starting Codex CLI…", "Conectando con ChatGPT…"),
    ("Starting CLI…", "Conectando…"),
    ("Opening app", "Abriendo la app"),
    ("Opening link", "Abriendo el sitio"),
    ("Switching tab", "Cambiando de pestaña"),
    ("Opening file or folder", "Abriendo la carpeta"),
    ("Finding apps", "Buscando apps"),
    ("Listing files", "Revisando archivos"),
    ("Reading file", "Leyendo el archivo"),
    ("Finding windows", "Buscando ventanas"),
    ("Managing window", "Moviendo la ventana"),
    ("Switching windows", "Cambiando de ventana"),
    ("Clicking", "Haciendo clic"),
    ("Typing", "Escribiendo"),
    ("Toggling", "Cambiando"),
    ("Selecting", "Seleccionando"),
    ("Updating menu", "Abriendo el menú"),
    ("Looking in the menus", "Buscando en los menús"),
    ("Reading the page", "Leyendo la página"),
    ("Sending shortcut", "Usando un atajo"),
    ("Scrolling", "Desplazando"),
    ("Dragging", "Arrastrando"),
    ("Dragging and dropping", "Arrastrando"),
    ("Holding key", "Manteniendo la tecla"),
    ("Moving pointer", "Moviendo el puntero"),
    ("Copying files", "Copiando archivos"),
    ("Reading clipboard", "Leyendo lo copiado"),
    ("Copying to clipboard", "Copiando"),
    ("Pasting", "Pegando"),
    ("Drawing", "Dibujando"),
    ("Drawing on screen", "Dibujando en pantalla"),
    ("Capturing region", "Mirando de cerca"),
    ("Capturing screen", "Mirando la pantalla"),
    ("Highlighting", "Señalando"),
    ("Clearing highlights", "Quitando marcas"),
    ("Showing numbers", "Mostrando números"),
    ("Hiding numbers", "Ocultando números"),
    ("Clicking number", "Haciendo clic"),
    ("Reading controls", "Mirando la pantalla"),
    ("Saving memory", "Guardando en memoria"),
    ("Searching memory", "Buscando en memoria"),
    ("Reading memory", "Recordando"),
    ("Cancelled by user.", "Cancelado."),
    ("Stopped by user.", "Detenido."),
    ("Action cancelled by user", "Cancelado."),
    ("Discarded the current task.", "Dejé esa tarea."),
    ("No model selected. Choose a model in Settings.", "Falta elegir un modelo en Ajustes."),
    ("Stopped after three turns without progress. Check the active window or give a more specific instruction.", "Me detuve: tres intentos sin avanzar. Revisa la ventana o dímelo de otra forma."),
    ("Which of the matching controls should I open?", "Hay varios parecidos. ¿Cuál abro?"),
    ("Claude Code returned two unreadable plans. Try again or switch models.", "Claude respondió algo que no entendí. Inténtalo otra vez."),
];

/// `{}` stands for any text, which is translated too when it is known.
const PATTERNS: &[(&str, &str)] = &[
    ("Say “Hey Dive” or press {} to speak", "Pulsa {} para hablar"),
    ("Type a task or press {} to speak", "Escribe o pulsa {} para hablar"),
    ("{} to speak", "{} para hablar"),
    ("{} toggles the microphone. {} ends the task.", "{} enciende y apaga el micrófono. {} termina la tarea."),
    ("{} commands", "{} órdenes"),
    ("Could not save the recordings. {}", "No pude guardar las grabaciones. {}"),
    ("Microphone cuts: {}", "Cortes del micrófono: {}"),
    ("Read aloud · {} of {}", "Lee en voz alta · {} de {}"),
    ("Comparing the models with your voice · {}%", "Comparando los motores con tu voz · {}%"),
    ("Names {} of {} · Sentences {}% · {} ms", "Nombres {} de {} · Frases {}% · {} ms"),
    ("{} · Off", "{} · sin pensar"),
    ("{} · Low", "{} · rápido"),
    ("{} · Medium", "{} · equilibrado"),
    ("{} · High", "{} · a fondo"),
    ("{} (next: {})", "{} (ahora: {})"),
    ("Step {} · {}", "Paso {} · {}"),
    ("Thinking  ·  {}", "Pensando  ·  {}"),
    ("Keep the notch off screen. Shortcuts, the {} icon and Esc to stop still work.", "No se ve en pantalla. El atajo, el icono de la {} y Esc siguen funcionando."),
    ("Close to {}", "Cerrar a la {}"),
    ("Closing the window hides it to the {} while keeping the Dynamic Notch and shortcuts active.", "Al cerrar la ventana queda en la {}, con el notch y el atajo activos."),
    ("Download  ·  {} MB", "Descargar  ·  {} MB"),
    ("Installing {}  ·  {}%", "Instalando {}  ·  {}%"),
    ("Installing {} · {}%", "Instalando {} · {}%"),
    ("{} is ready on this computer.", "{} está listo en esta Mac."),
    ("{} ({}) with voice detection and speech libraries", "{} con todo lo necesario para escucharte|0"),
    ("{} voice model not installed", "Falta descargar el motor de voz {}"),
    ("{} speech recognition on this computer ({} MB).", "Se descarga una vez y funciona sin internet ({} MB).|1"),
    ("Install {}", "Instalar {}"),
    ("Retry {} download", "Reintentar la descarga|-"),
    ("{} Sign in with your own account.", "{} Entra con tu propia cuenta."),
    ("Starting {} CLI", "Conectando con {}"),
    ("Install  ·  {}", "Instalar  ·  {}"),
    ("Sign in  ·  {}", "Entrar  ·  {}"),
    ("Signed in  ·  {}", "Conectado  ·  {}"),
    ("Sign out of the shared {} account? This affects other apps using it.", "¿Cerrar la sesión de {}? También afecta a otras apps que la usan."),
    ("Microphone · {}", "Micrófono · {}"),
    ("Shortcut updated · {}", "Atajo actualizado · {}"),
    ("Found {} microphone(s)", "Encontré {} micrófonos"),
    ("Loading {}…", "Cargando {}…"),
    ("{} installed and active", "{} instalado y activo"),
    ("{} active", "{} activo"),
    ("Save error: {}", "No se pudo guardar: {}"),
    ("{} was reset. Quit and reopen BUA Dive, then allow access.", "Restablecí {}. Cierra la app, ábrela otra vez y acepta el permiso."),
    ("Added {} places.", "Agregué {} lugares."),
    ("Added {}.", "Agregué {}."),
    ("Removed {}.", "Quité {}."),
    // Status
    ("Waiting on {} ({}s · {})", "Esperando a {} ({} s)|0 1"),
    ("Waiting on {}", "Esperando a {}"),
    ("Checking {}…", "Conectando con {}…"),
    ("Starting: {}", "Empezando: {}"),
    ("{} · {} paused", "{} · {} en pausa"),
    ("Opening {}", "Abriendo {}"),
    ("Switching to {}", "Cambiando a {}"),
    ("Switched to {}", "Cambié a {}"),
    ("Focused {}", "Cambié a {}"),
    ("Clicking {}", "Haciendo clic en {}"),
    ("Selecting {}", "Seleccionando {}"),
    ("Toggling {}", "Cambiando {}"),
    ("Pressing {}", "Pulsando {}"),
    ("Choosing {}", "Eligiendo {}"),
    ("Scrolling {}", "Desplazando hacia {}"),
    ("Typing {}", "Escribiendo {}"),
    ("Reading {}", "Leyendo {}"),
    ("Highlighting {}", "Señalando {}"),
    ("Circling {}", "Señalando {}"),
    ("Opened URL {}", "Abrí {}"),
    ("Opened {}", "Abrí {}"),
    ("Launched '{}' ({})", "Abrí {}|0"),
    ("Launched '{}' via {}", "Abrí {}|0"),
    ("Launched '{}'", "Abrí {}"),
    ("Clicked {}", "Hice clic en {}"),
    ("Typed {}", "Escribí {}"),
    ("Pressed {}", "Pulsé {}"),
    ("Scrolled {}", "Desplacé hacia {}"),
    ("Slow internet · {}ms", "Internet lento · {} ms"),
    ("Weak internet ({}ms) · {}", "Internet lento ({} ms)|0"),
    ("Offline - retrying {}", "Sin internet · reintentando {}"),
];

/// Words that only appear inside a pattern.
const PARTS: &[(&str, &str)] = &[
    ("down", "abajo"), ("up", "arriba"), ("left", "la izquierda"), ("right", "la derecha"), ("menu bar", "barra de menú"),
    ("Esc", "Esc"), ("Stop on the notch", "El botón del notch"),
];

/// The captures of `{}` in `pattern`, or `None` when `text` has another shape.
fn captures<'a>(pattern: &str, text: &'a str) -> Option<Vec<&'a str>> {
    let mut parts = pattern.split("{}");
    let mut rest = text.strip_prefix(parts.next()?)?;
    let mut found = Vec::new();
    let mut parts = parts.peekable();
    while let Some(part) = parts.next() {
        let end = if parts.peek().is_none() {
            rest.strip_suffix(part)?.len()
        } else {
            rest.find(part)?
        };
        found.push(&rest[..end]);
        rest = &rest[end + part.len()..];
    }
    found.iter().all(|f| !f.is_empty()).then_some(found)
}

fn translate(text: &str) -> Option<String> {
    static MAP: LazyLock<HashMap<&str, &str>> = LazyLock::new(|| EXACT.iter().chain(PARTS).copied().collect());
    if let Some(es) = MAP.get(text) {
        return Some((*es).to_owned());
    }
    PATTERNS.iter().find_map(|(en, es)| {
        let found = captures(en, text)?;
        // "text|1 0" picks which captures to use, for a sentence that needs fewer or another order.
        // "text|-" uses none.
        let (es, order) = es.split_once('|').unwrap_or((es, ""));
        let order: Vec<usize> = if order.is_empty() { (0..found.len()).collect() } else {
            order.split(' ').filter_map(|n| n.parse().ok()).collect()
        };
        let mut out = String::new();
        let mut values = order.iter().filter_map(|i| found.get(*i));
        for (i, part) in es.split("{}").enumerate() {
            if i > 0 {
                let value = values.next()?;
                out.push_str(&translate(value).unwrap_or_else(|| (*value).to_owned()));
            }
            out.push_str(part);
        }
        Some(out)
    })
}

/// The Spanish text in the personal edition, the same text otherwise.
pub fn tr(text: &str) -> Cow<'_, str> {
    if !PERSONAL || text.is_empty() {
        return Cow::Borrowed(text);
    }
    if let Some(es) = translate(text) {
        return Cow::Owned(es);
    }
    if text.contains("BUA Dive") {
        return Cow::Owned(text.replace("BUA Dive", APP_NAME));
    }
    Cow::Borrowed(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_texts_and_patterns_are_translated() {
        for (en, es) in [
            ("Settings", "Ajustes"), ("Opening YouTube", "Abriendo YouTube"), ("Scrolling down", "Desplazando hacia abajo"),
            ("Step 3 · Result", "Paso 3 · Resultado"), ("Close to menu bar", "Cerrar a la barra de menú"),
            ("Waiting on Claude · Claude Sonnet 5.6 · Low (6s · internet ok 4ms)", "Esperando a Claude · Claude Sonnet 5.6 · rápido (6 s)"),
            ("14 languages speech recognition on this computer (1339 MB).", "Se descarga una vez y funciona sin internet (1339 MB)."),
            ("Offline - retrying 1/3", "Sin internet · reintentando 1/3"),
        ] {
            assert_eq!(translate(en).as_deref(), Some(es), "{en}");
        }
        for text in ["Abre la calculadora", "Canva", "Opening", "gpt-6.1-terra"] {
            assert_eq!(translate(text), None, "{text}");
        }
    }

    #[test]
    fn the_tables_are_consistent() {
        let mut seen = std::collections::HashSet::new();
        for (en, es) in EXACT.iter().chain(PATTERNS) {
            assert!(seen.insert(en), "twice: {en}");
            assert!(!es.contains('—'), "{es}");
        }
        for (en, es) in PATTERNS {
            let (es, order) = es.split_once('|').unwrap_or((es, ""));
            let wanted = if order.is_empty() { en.matches("{}").count() } else { order.split(' ').filter(|n| *n != "-").count() };
            assert_eq!(es.matches("{}").count(), wanted, "{en}");
        }
    }

    #[test]
    fn only_the_personal_edition_changes_the_text() {
        assert_eq!(tr("Settings"), if PERSONAL { "Ajustes" } else { "Settings" });
    }
}
