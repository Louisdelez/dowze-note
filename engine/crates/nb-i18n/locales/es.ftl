# Dowze Note — Spanish catalog. MACHINE-TRANSLATED DRAFT: to be reviewed by a native speaker before release.

## Formatos

month-long-1 = enero
month-long-2 = febrero
month-long-3 = marzo
month-long-4 = abril
month-long-5 = mayo
month-long-6 = junio
month-long-7 = julio
month-long-8 = agosto
month-long-9 = septiembre
month-long-10 = octubre
month-long-11 = noviembre
month-long-12 = diciembre
month-short-1 = ene.
month-short-2 = feb.
month-short-3 = mar.
month-short-4 = abr.
month-short-5 = may.
month-short-6 = jun.
month-short-7 = jul.
month-short-8 = ago.
month-short-9 = sept.
month-short-10 = oct.
month-short-11 = nov.
month-short-12 = dic.
weekday-long-1 = lunes
weekday-long-2 = martes
weekday-long-3 = miércoles
weekday-long-4 = jueves
weekday-long-5 = viernes
weekday-long-6 = sábado
weekday-long-7 = domingo
weekday-short-1 = lun.
weekday-short-2 = mar.
weekday-short-3 = mié.
weekday-short-4 = jue.
weekday-short-5 = vie.
weekday-short-6 = sáb.
weekday-short-7 = dom.
date-short = { $day } de { $month }
date-long = { $day } de { $month } de { $year }
date-weekday = { $weekday }, { $day } de { $month }
clock-style = h24
time-am = a. m.
time-pm = p. m.
relative-now = ahora mismo
relative-minutes-ago = { $count ->
    [one] hace { $count } minuto
   *[other] hace { $count } minutos
}
relative-hours-ago = { $count ->
    [one] hace { $count } hora
   *[other] hace { $count } horas
}
relative-days-ago = { $count ->
    [one] hace { $count } día
   *[other] hace { $count } días
}
relative-in-minutes = { $count ->
    [one] en { $count } minuto
   *[other] en { $count } minutos
}
relative-in-hours = { $count ->
    [one] en { $count } hora
   *[other] en { $count } horas
}
relative-in-days = { $count ->
    [one] en { $count } día
   *[other] en { $count } días
}
relative-today-at = hoy, { $time }
relative-yesterday-at = ayer, { $time }
relative-tomorrow-at = mañana, { $time }
day-today = Hoy
day-tomorrow = Mañana
day-yesterday = Ayer
duration-under-minute = menos de un minuto
duration-minutes-short = { $count } min
duration-hours-short = { $count } h
duration-days-short = { $count } d
duration-months = { $count ->
    [one] { $count } mes
   *[other] { $count } meses
}
duration-years = { $count ->
    [one] { $count } año
   *[other] { $count } años
}

## Biblioteca

library-all-notes = Todas las notas
library-recents = Recientes
library-favorites = Favoritos
library-unfiled = Sin archivar
library-unfiled-one = Sin archivar
library-trash = Eliminadas recientemente
library-shared-with-me = Compartidas conmigo
library-my-library = Mi biblioteca
library-empty-all = Tus notas e importaciones aparecerán aquí.
library-empty-folder = La carpeta “{ $name }” está vacía.
library-empty-search = No hay coincidencias para esta búsqueda.
library-empty-trash = Las notas eliminadas se guardan aquí durante 30 días.
library-empty-favorites = Marca notas como favoritas para encontrarlas aquí.
library-empty-recents = Las notas que abras aparecerán aquí.
library-search-results = Resultados para “{ $query }”
library-untitled-divider = Separador sin título
library-untitled-subject = Asignatura sin título
library-untitled-folder = Carpeta sin título
library-untitled-note = Nota sin título
library-dated-note = Nota del { $date }
library-untitled = Sin título
library-folders = Carpetas
library-copy-title = { $title } (copia)
library-export-archive-name = Biblioteca Dowze Note.zip
library-folder-not-found = No se encontró la carpeta.
library-folder-too-deep = Las carpetas pueden anidarse hasta seis niveles como máximo.
library-move-impossible = No se puede mover: crearía un bucle o demasiados niveles.

## Editor

editor-unknown-panel = Esta vista ya no existe.
editor-invalid-id = Identificador no válido.
editor-unknown-sticker = No se encontró la pegatina.
editor-unknown-template = No se encontró la plantilla.
editor-no-thumbnail = No hay miniatura disponible.
editor-select-two = Selecciona al menos dos elementos.
editor-no-group = La selección no contiene ningún grupo.
editor-empty-selection = No hay nada seleccionado.
editor-select-one-image = Selecciona una sola imagen.
editor-feature-unavailable = Esta función no está disponible aquí.
editor-last-page = No puedes eliminar la última página.
editor-unknown-page = No se encontró la página.
editor-image-unreadable = No se puede leer esta imagen.
editor-no-strokes-in-image = No se encontraron trazos en la imagen.
editor-no-image-selected = No hay ninguna imagen seleccionada.
editor-image-missing = La imagen no está en el almacenamiento.
editor-unknown-tool = Herramienta desconocida.
editor-templates-whiteboard = Las plantillas no se aplican a una pizarra.
editor-unknown-deck = No se encontró el mazo de tarjetas.
editor-unknown-card = No se encontró la tarjeta.
editor-no-text-editing = No se está editando ningún texto.
editor-no-table-cell = No se está editando ninguna celda de tabla.
editor-not-a-formula = Esto no es una fórmula.
editor-pageless-hint = Cambia al diseño sin páginas para escribir fuera de las páginas.
editor-read-only = Esta nota es de solo lectura.
editor-no-open-note = No hay ninguna nota abierta.

## Audio

audio-recording-elsewhere = Ya hay una grabación en curso en otra nota.
audio-recording-other-tab = Hay una grabación en curso en otra pestaña.
audio-mic-permission-denied = Dowze Note no puede usar el micrófono. Permítelo en la configuración del sistema.
audio-no-microphone = No hay ningún micrófono disponible. Conecta o activa un micrófono.
audio-mic-in-use = Otra app está usando el micrófono.
audio-format-unsupported = Este formato de audio no es compatible.
audio-could-not-start = La grabación no se inició. Inténtalo de nuevo.
audio-mic-muted = El micrófono está silenciado: no se está grabando nada.
audio-mic-unplugged = Se desconectó el micrófono. La grabación se detuvo y se guardó.
audio-error = Problema con la grabación.
audio-error-detail = Problema con la grabación: { $detail }
audio-playback-failed = No se puede reproducir esta grabación.
audio-stopped = Grabación detenida.
audio-input-from = Grabando desde { $device }
audio-poor-input = El sonido entrante es de baja calidad.
audio-no-sound = No está entrando sonido.
audio-stopped-silence = La grabación se detuvo tras 15 minutos de silencio.
audio-stopped-meeting-ended = La reunión terminó, así que la grabación se detuvo.
audio-stopped-note-deleted = La nota se eliminó, así que la grabación se detuvo.
audio-recording-deleted = Grabación eliminada.
audio-recovered = Se recuperó una grabación interrumpida.
audio-cannot-delete-recording-note = No puedes eliminar una nota mientras está grabando.
audio-still-saving = Un momento: la grabación todavía se está guardando.
audio-recording-in-progress = Hay una grabación en curso.
audio-stop-before-update = Detén la grabación antes de instalar la actualización.
audio-system-audio-unavailable = El audio del equipo no está disponible. Permite el acceso a Dowze Note en la configuración del sistema.
audio-unavailable = El audio no está disponible.
audio-unknown-recording = No se encontró la grabación.

## Transcripción y reconocimiento

transcribe-unknown-language = Idioma desconocido.
transcribe-unknown-model = Modelo de transcripción desconocido.
transcribe-no-note = No hay nota.
transcribe-unknown-recording = No se encontró la grabación.
transcribe-cut-passage = Fragmento eliminado de la grabación
transcribe-local-unavailable-web = En la web, la transcripción se realiza en el servidor.
transcribe-local-unavailable = La transcripción en el dispositivo no está disponible.
transcribe-audio-missing = Falta el audio de la grabación.
transcribe-not-recording = No se está grabando nada en esta nota.
transcribe-auto-detect = Detectar automáticamente
recognize-no-handwriting = La selección no contiene escritura a mano.
recognize-unavailable = El reconocimiento de escritura a mano no está disponible en este dispositivo.
recognize-math-disabled = La conversión de matemáticas está desactivada en la configuración.
recognize-nothing = No se reconoció ningún texto.
recognize-ocr-unavailable = El reconocimiento de texto en imágenes no está disponible.
graph-not-a-function = “{ $expression }” no es una función de x.
graph-unreadable = No se puede leer esta expresión.
graph-key-root = Raíz de { $name }
graph-key-minimum = Mínimo de { $name }
graph-key-maximum = Máximo de { $name }
graph-key-intersection = Intersección { $f } ∩ { $g }

## Sincronización

sync-disabled = Sincronización desactivada
sync-connecting = Conectando…
sync-synced = Actualizado
sync-offline = Sin conexión
sync-note-reloaded = La nota se volvió a cargar desde el servidor. Ábrela de nuevo.
sync-change-rejected = El servidor rechazó un cambio.
sync-connection-error = No se puede conectar: { $detail }

## Estudio

study-due-under-minute = < 1 min
study-unknown-extension = Formato no reconocido. Usa un archivo .txt, .csv o .apkg.

## Plantillas y herramientas

template-day = Día
template-todo = Lista de tareas
template-month = Mes
template-cornell = Notas Cornell
template-timeline = Cronología
template-music = Pentagramas
template-tablature = Tablatura (6 cuerdas)
template-engineering = Cuadrícula de ingeniería
template-dot-grid = Cuadrícula de puntos
template-category-creative = Creativo
template-my-week = Mi semana
template-my-day = Mi día
template-priorities = Prioridades
template-deadline = Fecha límite
template-cues = Palabras clave y preguntas
template-summary = Resumen
template-empty = Esta plantilla está vacía.
tool-selection = Seleccionar
tool-insert = Insertar
tool-study-tape = Cinta de estudio
tool-ruler = Regla
tool-laser = Puntero láser
tool-arrow = Flecha

## Importación y exportación

import-pdf-unreadable = No se puede abrir este PDF.
import-ntb-unreadable = No se puede abrir este archivo .ntb.
import-legacy-unreadable = No se puede abrir esta nota de iOS.
import-image-format = Formato de imagen no reconocido.
import-image-format-named = “{ $name }”: formato de imagen no reconocido.
import-image-unreadable-named = “{ $name }”: no se puede leer la imagen.
import-office-failed = No se pudo convertir el documento de Office.
import-pdf-pending = La importación de PDF llegará pronto.
export-pdf-failed = Error al exportar a PDF.
export-ntb-failed = Error al exportar a .ntb.
export-render-failed = No se pudo representar la página.
export-no-image = No hay ninguna imagen para exportar.
export-font-unreadable = No se pudo cargar la fuente de exportación.

## IA

ai-error-server-missing-title = No hay ningún servidor configurado
ai-error-server-missing-body = Introduce la dirección del servidor en Configuración › Sincronización para usar la IA.
ai-error-offline-title = Sin conexión
ai-error-offline-body = Comprueba tu conexión e inténtalo de nuevo.
ai-error-session-title = La sesión caducó
ai-error-session-body = Vuelve a iniciar sesión en Configuración › Sincronización.
ai-error-quota-title = Alcanzaste tu límite de uso de IA
ai-error-quota-resets = Tu cuota se renueva el { $date }.
ai-error-quota-lifetime = Esta cuota no se renueva.
ai-error-capability-title = Esta función no está incluida en tu plan
ai-error-capability-body = Mejora tu plan para usarla.
ai-error-disabled-title = IA desactivada
ai-error-disabled-body = La IA está desactivada para esta cuenta o por tu organización.
ai-error-context-title = No hay suficiente información
ai-error-context-body = Tus notas no contienen lo suficiente para responder.
ai-error-too-short-title = Demasiado corto
ai-error-too-short-body = Un cuestionario o unas tarjetas necesitan al menos { $count } palabras. Completa la nota e inténtalo de nuevo.
ai-error-too-long-title = Nota muy larga
ai-error-too-long-body = Solo se usan las primeras { $count } palabras.
ai-error-no-transcript-title = No hay transcripción
ai-error-no-transcript-body = Graba y transcribe audio en esta nota para completar tus notas.
ai-error-note-missing-title = La nota aún no está en el servidor
ai-error-note-missing-body = Sincroniza la nota e inténtalo de nuevo.
ai-error-model-title = El modelo no respondió
ai-error-model-body = Inténtalo de nuevo en un momento.
ai-error-superseded-title = Solicitud reemplazada
ai-error-superseded-body = Una solicitud más reciente ocupó su lugar.
ai-error-cancelled = Cancelado
ai-error-busy = El servidor está muy ocupado. Inténtalo de nuevo pronto.
ai-error-turn-conflict-title = La conversación cambió en otro lugar
ai-error-turn-conflict-body = La conversación cambió en otro dispositivo y se volvió a cargar.
ai-error-interrupted-title = Respuesta interrumpida
ai-error-interrupted-body = La conexión se perdió durante la respuesta.
ai-error-no-captions-title = Sin subtítulos
ai-error-no-captions-body = Este video no tiene subtítulos utilizables.
ai-error-youtube-off-title = Importación de YouTube no disponible
ai-error-youtube-off-body = El servidor no está configurado para importar videos.
ai-error-convert-off-title = Conversión no disponible
ai-error-convert-off-body = El servidor no puede convertir documentos de Office.
ai-error-too-large-title = Archivo demasiado grande
ai-error-stale-title = La nota cambió durante el procesamiento
ai-error-stale-body = Tus cambios se conservan. Vuelve a ejecutar el completado.
ai-error-max-images = Cuatro imágenes como máximo por mensaje.
ai-error-images-only-title = Solo imágenes
ai-error-images-only-body = Para otros archivos, impórtalos como nota desde la biblioteca.
ai-error-image-too-large-title = Imagen demasiado grande
ai-error-image-too-large-body = 20 MB como máximo por imagen.
ai-error-uploading-title = Subiendo imágenes
ai-error-uploading-body = Espera a que terminen de subirse las imágenes.
ai-error-nothing-to-insert-title = Nada que insertar
ai-error-nothing-to-insert-body = Primero genera el contenido.
ai-error-outdated-title = Se necesita una actualización
ai-error-outdated-body = Esta versión de Dowze Note es demasiado antigua para el servidor.
ai-error-generic-title = Algo salió mal
ai-error-generic-body = Código: { $code }
ai-progress-summary = Redactando el resumen…
ai-progress-key-points = Buscando los puntos clave…
ai-progress-actions = Buscando las tareas pendientes…
ai-progress-quiz = Preparando el cuestionario…
ai-progress-flashcards = Preparando las tarjetas…
ai-progress-blanks = Preparando el ejercicio de completar huecos…
ai-progress-finish = Leyendo tus notas…
ai-progress-thinking = Pensando…
ai-progress-waiting = Esperando…
ai-progress-retry = Reintentando…
ai-progress-searching = Buscando en tus notas…
ai-progress-indexing = Preparando tus notas para el chat…
ai-progress-youtube = Importando el video…
ai-progress-captions = Leyendo los subtítulos…
ai-progress-upload = Subiendo el documento…
ai-progress-convert = Convirtiendo a PDF…
ai-progress-download = Descargando el PDF…
ai-failed = Error: { $detail }
ai-approve-record = ¿Permitir que el chat inicie una grabación?
ai-approve-open-note = ¿Permitir que el chat abra una nota?
ai-approve-create-note-named = ¿Permitir que el chat cree la nota “{ $title }”?
ai-approve-create-note = ¿Permitir que el chat cree una nota?
ai-approve-read-note = ¿Permitir que el chat lea una nota?
ai-approve-open-study = ¿Permitir que el chat abra el modo de estudio?
ai-approve-tool = ¿Permitir que el chat use “{ $tool }”?
ai-tool-record-ok = Grabación iniciada
ai-tool-record-denied = Grabación rechazada
ai-tool-open-ok = Nota abierta
ai-tool-open-denied = Apertura rechazada
ai-tool-create-ok = Nota creada
ai-tool-create-denied = Creación rechazada
ai-tool-read-ok = Nota leída
ai-tool-read-denied = Lectura rechazada
ai-tool-study-ok = Estudio abierto
ai-tool-ok = Acción permitida
ai-tool-denied = Acción rechazada
ai-usage-actions = Acciones de IA
ai-usage-summaries = Resúmenes
ai-usage-uploads = Imágenes enviadas
ai-usage-youtube = Importaciones de YouTube
ai-usage-flashcards = Tarjetas importadas
ai-usage-transcription = Transcripción (segundos)
ai-usage-unlimited = IA: sin límite
ai-new-conversation = Nueva conversación
ai-todo = Pendiente
ai-youtube-invalid = Este enlace de YouTube no es válido.
ai-youtube-imported = Video importado
ai-youtube-imported-body = Se importó “{ $title }”: la nota llegará con la próxima sincronización.
ai-document-converted = Documento convertido
ai-deck-added = { $count ->
    [one] El mazo “{ $deck }” ({ $count } tarjeta) se añadió a la nota y llegará con la próxima sincronización.
   *[other] El mazo “{ $deck }” ({ $count } tarjetas) se añadió a la nota y llegará con la próxima sincronización.
}
ai-connector-default-name = Una app de IA
ai-connector-scope-search = Buscar en tus notas
ai-connector-scope-read = Leer tus notas y sus resúmenes
ai-connector-scope-transcripts = Leer tus transcripciones
ai-error-busy-title = Servidor ocupado
ai-index-ready = { $count ->
    [one] 1 nota lista para el chat
   *[other] { $count } notas listas para el chat
}
ai-notice-prefix = IA: { $text }
ai-usage-badge = IA: { $used } / { $limit }
ai-usage-other = Contador
ai-deck-default-name = Tarjetas
ai-report-reason-inaccurate = Inexacta o engañosa
ai-report-reason-harmful = Peligrosa
ai-report-reason-offensive = Ofensiva o de odio
ai-report-reason-sexual = Contenido sexual
ai-report-reason-self-harm = Autolesión
ai-report-reason-privacy = Violación de la privacidad
ai-report-reason-copyright = Derechos de autor
ai-report-reason-other = Otro
ai-report-unknown-reason = Motivo de denuncia desconocido
ai-report-answer-missing-title = Respuesta no encontrada
ai-report-answer-missing-body = Esta respuesta aún no está guardada en el servidor.
ai-report-result-missing = Resultado no encontrado
ai-report-sent = Gracias: tu denuncia se ha enviado.
ai-report-already = Ya has denunciado esta respuesta.
ai-report-rate-title = Demasiadas denuncias
ai-report-rate-body = Has alcanzado el límite de denuncias de hoy. Vuelve a intentarlo mañana.

## Calendario

calendar-new-course = Nuevo curso
calendar-meeting = Reunión
calendar-event = Evento
calendar-note-title-dated = { $title } — { $date }
calendar-action-items-from = Tareas pendientes del { $date }
calendar-recurrence-daily = todos los días
calendar-recurrence-weekdays = entre semana
calendar-recurrence-weekends = fines de semana
calendar-recurrence-every-two-weeks = cada dos semanas
calendar-recurrence-weekly = cada semana
calendar-recurrence-monthly = cada mes
calendar-recurrence-yearly = cada año
calendar-recurrence-frequent = varias veces al día
calendar-recurrence-recurring = periódico
calendar-happening-now = Ahora
calendar-starting-soon = Pronto
calendar-no-more-today = Nada más por hoy
calendar-coming-up = Próximamente
calendar-start-note = Empezar una nota
calendar-start-note-for = Empezar una nota para { $title }
calendar-open-note = Abrir nota
calendar-record = Grabar
calendar-join = Unirse a la reunión
calendar-join-prompt = ¿Unirte también a la reunión?
calendar-reminder-title = { $title } está empezando
calendar-reminder-title-untitled = Una llamada está empezando
calendar-reminder-subtitle = Grábala en una nota nueva.
calendar-reminder-mute-cant-record = No puedo grabar
calendar-reminder-mute-no-notes = No necesito notas
calendar-recording-consent = Al grabar, confirmas que avisaste a los participantes.
calendar-connect-title = Conectar un calendario
calendar-connecting = Conectando…
calendar-finish-in-browser = Termina la conexión en tu navegador y luego vuelve aquí.
calendar-connected-as = Conectado a { $service } como { $email }
calendar-link-connected-to = Conectado a { $host }
calendar-sync-complete = Calendario sincronizado.
calendar-sync-failed = Error al sincronizar el calendario.
calendar-disconnect-failed = No se pudo desconectar. Inténtalo de nuevo.
calendar-connect-failed = No se pudo iniciar la conexión. Inténtalo de nuevo.
calendar-microsoft-revoke-hint = Para quitar el acceso por completo, abre la configuración de tu cuenta de Microsoft.
calendar-link-invalid = Este enlace no es válido.
calendar-link-not-calendar = Este enlace abre una página web. Pega el enlace que termina en .ics.
calendar-link-failed = No se pudo cargar el calendario. Inténtalo de nuevo.
calendar-link-too-large = Este calendario es demasiado grande.
calendar-state-not-connected = Conecta tu calendario para tener una nota para cada clase o reunión.
calendar-state-no-calendar = ¿No tienes calendario? Añade tus eventos tú mismo.
calendar-state-loading = Cargando eventos…
calendar-state-no-events = Este calendario no tiene eventos.
calendar-state-no-access = Dowze Note no puede ver tu calendario. Vuelve a conectarlo y permite el acceso al calendario.
calendar-state-reconnect = Vuelve a conectar tu calendario para ver tus eventos.
calendar-state-load-failed = No se pudo cargar el calendario. Inténtalo de nuevo.
calendar-form-missing-name = Ponle un nombre al evento.
calendar-form-missing-time = Elige una hora.
calendar-form-missing-date = Elige una fecha o los días en que se repite.
calendar-error-server-required = Inicia sesión para usar esta función.
calendar-error-unknown-event = No se encontró el evento.
calendar-error-unknown-course = No se encontró el curso.
calendar-error-empty-name = El nombre no puede estar vacío.
calendar-error-past-date = Esta fecha ya pasó.
calendar-error-folder-not-created = No se pudo crear la carpeta.
calendar-error-no-card = No se muestra ningún recordatorio.
calendar-error-no-file = No hay ningún archivo seleccionado.
calendar-error-no-retry = No se puede reintentar.
calendar-error-no-review = Nada que revisar.
calendar-error-nothing-to-add = Nada que añadir.
calendar-error-adding = Añadiendo…
calendar-error-folder-deleted = La carpeta se eliminó.
syllabus-analyzing-title = Leyendo tu programa del curso…
syllabus-analyzing-body = Buscando clases, exámenes y fechas límite.
syllabus-not-syllabus-title = Esto no parece un programa del curso
syllabus-not-syllabus-body = Prueba con un documento que incluya horarios de clase, exámenes o fechas límite.
syllabus-invalid-pdf-title = No se puede leer el archivo
syllabus-invalid-pdf-body = Este archivo no se abre como PDF. Vuelve a exportarlo o elige otro.
syllabus-too-large-title = Archivo demasiado grande
syllabus-too-large-body = Los programas del curso pueden ocupar hasta { $limit }.
syllabus-rate-limited-title = Se alcanzó el límite por hora
syllabus-rate-limited-body = Importaste muchos programas del curso en poco tiempo.
syllabus-retry-at = Vuelve a intentarlo después de las { $time }.
syllabus-unavailable-title = No disponible
syllabus-unavailable-body = La importación de programas del curso no está disponible para esta cuenta.
syllabus-busy-title = Servidores ocupados
syllabus-busy-body = Se están leyendo muchos programas del curso ahora mismo. Inténtalo de nuevo pronto.
syllabus-network-blocked = Puede que tu red esté bloqueando la importación. Prueba con otra red.
syllabus-generic-error = Algo salió mal. Inténtalo de nuevo.
syllabus-import-anyway = Importar el documento como nota
syllabus-report = Informar de un problema
syllabus-banner-review = Revisa el curso y las fechas: se añadirán a tu calendario.
syllabus-banner-all-past = Todo está en el pasado: no se añadirá nada.
syllabus-banner-no-dates = Revisa el nombre del curso.
syllabus-no-classes = No se encontraron clases.
syllabus-classes-all-past = Estas clases ya terminaron.
syllabus-no-dates = No hay fechas próximas.
syllabus-dates-all-past = Todas las fechas ya pasaron.
syllabus-end-before-start = La hora de finalización debe ser posterior a la hora de inicio.
syllabus-fill-required = Completa los campos obligatorios para guardar.
syllabus-add-course = Añadir curso

## Planes y compras

billing-current-plan = Plan actual
billing-renews-on = Se renueva automáticamente el { $date }
billing-expires-on = Vence el { $date }
billing-ends-on = Termina el { $date }
billing-trial-ends = { $count ->
    [one] Prueba: queda { $count } día
   *[other] Prueba: quedan { $count } días
}
billing-trial-ends-today = Tu prueba termina hoy.
billing-payment-issue = El pago no se realizó. Actualiza tu método de pago antes del { $date }.
billing-manage = Administrar suscripción
billing-managed-by-apple = Apple administra esta suscripción, desde la configuración de tu cuenta de Apple.
billing-managed-by-google = Esta suscripción se administra en Google Play.
billing-contact-admin = Contacta con el administrador de tu organización.
billing-note-limit = Límite de notas
billing-note-count = { $used } / { $limit } notas
billing-note-limit-reached = Alcanzaste el límite de notas de tu plan.
billing-ai-usage = Uso de IA
billing-ai-usage-percent = { $percent } % usado
billing-ai-resets-on = Se renueva el { $date }
billing-ai-never-resets = No se renueva
billing-upgrade = Mejorar plan
billing-restore = Restaurar compras
billing-start-trial = Pruébalo gratis
billing-subscribed-title = Te damos la bienvenida a { $plan }
billing-activating = Activando tu suscripción…
billing-pending = Compra pendiente de aprobación.
billing-org-inactive-title = La suscripción de tu organización está inactiva
billing-org-inactive-owner = Actualiza la facturación para continuar.
billing-org-inactive-member = Contacta con el propietario de la organización.
billing-org-inactive-notes = Puedes seguir viendo tus notas.
paywall-note-limit-title = Se alcanzó el límite de notas
paywall-note-limit-body = { $allowed ->
    [0] Mejora tu plan para crear más notas.
    [one] Puedes crear { $allowed } nota más. Mejora tu plan para quitar el límite.
   *[other] Puedes crear { $allowed } notas más. Mejora tu plan para quitar el límite.
}
paywall-recover-blocked = Estas notas no se pueden restaurar mientras estés en el límite.
paywall-capability-title = Disponible en planes superiores
paywall-quota-monthly = Usaste la cuota de este mes. Se renueva el { $date }.
paywall-quota-lifetime = Usaste tu cuota, que no se renueva.
paywall-history-locked = { $days ->
    [one] Tu plan incluye { $days } día de historial.
   *[other] Tu plan incluye { $days } días de historial.
}
paywall-flashcard-limit = { $remaining ->
    [one] Puedes importar { $remaining } tarjeta más.
   *[other] Puedes importar { $remaining } tarjetas más.
}
purchase-error-cancelled = Compra cancelada.
purchase-error-not-allowed = Las compras están desactivadas en este dispositivo.
purchase-error-unavailable = Este producto no está disponible.
purchase-error-other-account = Esta compra pertenece a otra cuenta de Dowze Note.
purchase-error-invalid = No se pudo verificar la compra.
purchase-error-store = La tienda de apps no responde.
purchase-error-network = Necesitas conexión para comprar.
purchase-error-session-expired = La sesión de pago caducó. Vuelve a empezar.
purchase-error-no-subscription = No hay ninguna suscripción que administrar.

## Herramientas, formas y plantillas (etiquetas)

tool-pen = Bolígrafo
tool-pencil = Lápiz
tool-highlighter = Resaltador
tool-calligraphy = Pluma caligráfica
tool-eraser = Borrador
tool-shapes = Formas
tool-text = Texto
tool-hand = Desplazar
tool-zoom = Lupa
tool-comment = Comentario
tool-record = Grabar
shape-line = Línea
shape-rectangle = Rectángulo
shape-ellipse = Elipse
shape-triangle = Triángulo
shape-star = Estrella
shape-diamond = Rombo
shape-polygon = Polígono
template-week = Semana
template-hexagons = Hexágonos
template-storyboard = Guion gráfico
template-category-organization = Planificación
template-category-study = Estudio
template-category-music = Música
template-category-grids = Cuadrículas

## Ajouts : synchronisation, saisie, reconnaissance
sync-session-expired = Sesión caducada
sync-update-required = Actualización necesaria
sync-asset-rejected = El servidor rechazó un archivo adjunto.
sync-asset-retry = Un archivo adjunto llegó incompleto; reintentando.
sync-request-failed = Falló una solicitud de sincronización (estado { $status }).
sync-log-unreadable = No se puede leer el registro de sincronización.
editor-sample-outside-stroke = Esta muestra no pertenece al trazo actual.
recognize-language-unsupported = El idioma { $language } no es compatible.
recognize-math-blocks-unavailable = Los bloques matemáticos no están disponibles en esta versión.

## Plans: name from the server's plan id (the server's display name is only a fallback)
plan-name-free = Gratis
plan-name-notes = Notas
plan-name-study = Estudio
plan-name-study-max = Estudio Max
plan-name-team = Equipo
plan-name-team-max = Equipo Max
plan-name-school = Escuela
plan-name-perpetual = Compra única
plan-name-unlimited = Autoalojado
recognize-model-too-long = { $file }: respuesta más larga de lo previsto
recognize-model-incomplete = { $file }: descarga incompleta ({ $have } / { $size } bytes)
recognize-model-checksum = Suma de comprobación incorrecta: { $file }
