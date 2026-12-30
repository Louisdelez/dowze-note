# MACHINE-TRANSLATED DRAFT: to be reviewed by a native speaker before release.
# Dowze Note — shell texts (Spanish).

## Common
common-ok = OK
common-cancel = Cancelar
common-close = Cerrar
common-later = Más tarde
settings-title = Configuración

## Sign-in
auth-title = Iniciar sesión
auth-intro = Inicia sesión para sincronizar tus notas y usar Learn, el chat y el calendario.
auth-server = Servidor de Dowze Note
auth-server-missing = Primero introduce la dirección del servidor de Dowze Note.
auth-email = Correo electrónico
auth-send-link = Enviarme un enlace de inicio de sesión
auth-link-sent = Enlace enviado a { $email }: ábrelo en este dispositivo.
auth-apple = Continuar con Apple
auth-or = o
auth-signing-in = Iniciando sesión…
auth-signed-in = Sesión iniciada como { $email }.
auth-invalid-email = Correo electrónico no válido.
auth-offline = No se puede conectar con el servidor. Comprueba tu conexión y la dirección del servidor.
auth-sso-required = Tu organización requiere su propio inicio de sesión (SSO).
auth-link-expired = Este enlace caducó o ya se usó. Solicita uno nuevo.
auth-not-supported = Este servidor aún no admite este método de inicio de sesión.
auth-too-many = Demasiados intentos. Inténtalo de nuevo en unos minutos.
auth-failed = No se pudo iniciar sesión.
auth-apple-failed = El inicio de sesión con Apple no se completó.
auth-session-expired = Tu sesión caducó: vuelve a iniciar sesión.

## Account (settings)
account-header = Cuenta
account-signed-in-as = Sesión iniciada: { $email }
account-signed-out = Sin sesión iniciada
account-sign-in = Iniciar sesión…
account-sign-out = Cerrar sesión
account-sign-out-title = ¿Cerrar sesión?
account-sign-out-message = Tus notas se quedan en este dispositivo; la sincronización se detiene hasta que vuelvas a iniciar sesión.
account-delete = Eliminar cuenta…
account-delete-title = ¿Eliminar tu cuenta?
account-delete-message = Tu cuenta y todos tus datos en el servidor (notas, grabaciones, suscripción vinculada) se borrarán de forma definitiva dentro de { $days } días. Se cerrará la sesión en todos tus dispositivos. Durante ese tiempo, basta con volver a iniciar sesión para cancelar. Una suscripción del App Store se cancela en los ajustes de suscripciones de Apple.
account-delete-confirm = Eliminar
account-delete-scheduled = Eliminación programada para el { $date }.
account-delete-cancel-hint = Vuelve a iniciar sesión antes de esa fecha para cancelar la eliminación.
account-delete-cancel = Cancelar eliminación (iniciar sesión)…
account-delete-failed = No se pudo solicitar la eliminación: { $reason }
account-subscriptions = Administrar suscripción del App Store

## AI consent
consent-title-learn = Learn usa IA
consent-title-chat = El chat usa IA
consent-title-syllabus = El análisis del programa del curso usa IA
consent-body = Para responder, el contenido pertinente (texto de las notas, transcripciones, tu pregunta, el documento del programa del curso) se envía a nuestro servidor y luego a Anthropic, que lo procesa para generar la respuesta. Anthropic no lo usa para entrenar sus modelos. Puedes retirar este consentimiento en cualquier momento en Configuración › Cuenta.
consent-body-minor = La IA está desactivada de forma predeterminada en tu cuenta. Si la activas, el contenido pertinente se enviará a Anthropic para su procesamiento.
consent-accept = Acepto
consent-enable = Activar la IA
consent-decline = No usar IA
consent-blocked-minor = Las funciones de IA no están disponibles para tu grupo de edad.
consent-blocked-org = Tu centro educativo desactivó las funciones de IA.
consent-settings = Funciones de IA (Learn, chat, programa del curso)
consent-on = Consentimiento dado el { $date }
consent-off = Sin consentimiento
consent-withdraw = Retirar consentimiento
consent-withdrawn = Consentimiento retirado: ya no se envía ningún contenido a la IA.
consent-grant = Dar consentimiento…

## Reporting an AI answer
report-button = Denunciar esta respuesta
report-title = ¿Por qué denuncias esta respuesta?
report-reason-inaccurate = Inexacta o engañosa
report-reason-harmful = Dañina
report-reason-offensive = Ofensiva
report-reason-sexual = Contenido sexual
report-reason-self-harm = Autolesiones o suicidio
report-reason-privacy = Violación de la privacidad
report-reason-copyright = Infracción de derechos de autor
report-reason-other = Otro motivo
report-comment = Añadir detalles (opcional)
report-send = Enviar
report-thanks = Gracias: se envió la denuncia.
report-queued = Denuncia guardada: se enviará lo antes posible.

## Editor and library
editor-assets-loading = { $count ->
    [one] Descargando 1 elemento…
   *[other] Descargando { $count } elementos…
}
library-duplicate-remote = La copia llegará mediante la sincronización.
transcribe-disk-full = No hay suficiente espacio: se necesitan { $needed } MB y hay { $free } MB disponibles.
billing-restore-none = No hay compras que restaurar.
billing-restore-failed = No se pudieron restaurar las compras: { $reason }

## Shell interface (migrated strings, keys ios-<screen>-…)
ios-app-defaut = Predeterminado
ios-app-import-impossible = Error al importar
ios-app-ouvrir-note = Abrir nota
ios-app-presentation = Presentación
ios-audio-aucun-enregistrement-cette-note = No hay grabaciones en esta nota.
ios-audio-avancer-10-secondes = Avanzar 10 segundos
ios-audio-exporter-wav = Exportar (WAV)…
ios-audio-lire = Reproducir
ios-audio-masquer-encre-venir = Ocultar la tinta posterior
ios-audio-montrer-encre-venir = Mostrar la tinta posterior
ios-audio-passer-decompte = Omitir la cuenta atrás
ios-audio-pause = Pausa
ios-audio-reculer-10-secondes = Retroceder 10 segundos
ios-audio-renommer-enregistrement = Renombrar grabación
ios-audio-reprendre = Reanudar
ios-audio-transcriptions = Transcripciones…
ios-audio-vitesse = Velocidad
ios-audio-vitesse-lecture = Velocidad de reproducción
ios-billing-abonnement = Suscripción
ios-billing-abonnement-gere-par-votre-organisation = Suscripción administrada por tu organización: contacta con tu administrador.
ios-billing-abonnement-indisponible = Suscripción no disponible.
ios-billing-abonnement-votre-organisation-n-est = La suscripción de tu organización ya no está activa.
ios-billing-achat-attente-autorisation = Compra pendiente de aprobación.
ios-billing-activation-abonnement = Activando la suscripción…
ios-billing-actualiser = Actualizar
ios-billing-code-offre = Código de oferta
ios-billing-gere-par-apple = Administrada por Apple
ios-billing-gerer-abonnement = Administrar suscripción
ios-billing-ne-se-reinitialise-jamais = , nunca se restablece
ios-billing-offres = Planes
ios-billing-ouverture-app-store = Abriendo el App Store…
ios-billing-plus-tard = Más tarde
ios-billing-restaurer-achats = Restaurar compras
ios-billing-utiliser-code = Canjear un código
ios-billing-valider = Canjear
ios-billing-verification-achat = Verificando la compra…
ios-billing-vie = de por vida
ios-billing-voir-offres = Ver planes
ios-calendar-acces-calendrier-expire-reconnectez = El acceso al calendario caducó: vuelve a conectarlo.
ios-calendar-ajout-cours = Añadiendo curso…
ios-calendar-ajouter-cours = Añadir curso
ios-calendar-ajouter-url-calendrier = Añadir una URL de calendario…
ios-calendar-analyse-syllabus-echoue = Error al analizar el programa del curso.
ios-calendar-aucun-evenement-venir = No hay eventos próximos.
ios-calendar-calendrier = Calendario
ios-calendar-calendrier-indisponible = Calendario no disponible.
ios-calendar-chargement-evenements = Cargando eventos…
ios-calendar-compte-connecte-ne-donne-pas = La cuenta conectada no da acceso a su calendario: vuelve a conectarla y marca la casilla del calendario.
ios-calendar-comptes = Cuentas
ios-calendar-connecte = Conectado
ios-calendar-connecter-google-agenda = Conectar Google Calendar
ios-calendar-connecter-outlook-microsoft = Conectar Outlook (Microsoft)
ios-calendar-cours = Cursos
ios-calendar-cours-2 = En curso
ios-calendar-deconnecter = Desconectar
ios-calendar-deconnecter-ce-calendrier = ¿Desconectar este calendario?
ios-calendar-evenements-ce-compte-ne-seront = Los eventos de esta cuenta ya no se mostrarán.
ios-calendar-fermer = Cerrar
ios-calendar-flux-ics-webcal = Fuente ICS o webcal
ios-calendar-ignorer = Descartar
ios-calendar-importer-syllabus = Importar un programa del curso…
ios-calendar-impossible-charger-evenements = No se pudieron cargar los eventos.
ios-calendar-jour-precedent = Día anterior
ios-calendar-jour-suivant = Día siguiente
ios-calendar-nom-cours = Nombre del curso
ios-calendar-nom-cours-toucher-modifier = Nombre del curso (toca para editar)
ios-calendar-ouvre-note-lance-enregistrement = Abre la nota e inicia la grabación
ios-calendar-pdf-plan-cours = PDF del programa del curso
ios-calendar-pensez-prevenir-participants-avant-enregistrer = Recuerda avisar a los participantes antes de grabar.
ios-calendar-reconnecter = Hay que volver a conectarlo
ios-calendar-rejoindre-reunion = Unirse a la reunión
ios-calendar-sans-acces-agenda = Sin acceso al calendario
ios-calendar-synchronisation = Sincronizando…
ios-calendar-synchroniser = Sincronizar
ios-calendar-termine = Finalizado
ios-calendar-toucher-retirer = Toca para quitar
ios-calendar-toute-journee = Todo el día
ios-calendar-url-calendrier = URL del calendario
ios-canvas-aucun-format-surface = ningún formato de superficie
ios-canvas-ecrivez-avec-apple-pencil-pincez = Escribe con el Apple Pencil. Pellizca para hacer zoom.
ios-canvas-page-note = Página de la nota
ios-canvas-surface-non-prise-charge = superficie no compatible
ios-common-ajouter = Añadir
ios-common-ajouter-page = Añadir página
ios-common-annuler = Cancelar
ios-common-application-non-prete = la app no está lista
ios-common-arreter-enregistrement = Detener grabación
ios-common-bibliotheque = Biblioteca
ios-common-calendrier = Calendario…
ios-common-desactive = Desactivado
ios-common-dupliquer = Duplicar
ios-common-ecriture = Escritura
ios-common-enregistrer = Grabar
ios-common-export-impossible = Error al exportar
ios-common-image = Imagen
ios-common-inserer = Insertar
ios-common-langue = Idioma
ios-common-legal-us = Legal EE. UU.
ios-common-lettre-us = Carta EE. UU.
ios-common-ligne = Rayado
ios-common-modeles = Plantillas
ios-common-note-fermee = nota cerrada
ios-common-note-sans-titre = Nota sin título
ios-common-ok = OK
ios-common-ouvrir-nouvelle-fenetre = Abrir en una ventana nueva
ios-common-palette = Paleta
ios-common-papier = Papel
ios-common-pointille = Punteado
ios-common-quadrille = Cuadrícula
ios-common-reessayer = Reintentar
ios-common-reglages = Configuración
ios-common-renommer = Renombrar
ios-common-renommer-2 = Renombrar…
ios-common-retirer = Quitar
ios-common-supprimer = Eliminar
ios-common-transcriptions = Transcripciones
ios-common-uni = En blanco
ios-editor-arreter-presentation = Detener presentación
ios-editor-aucun-ecran-externe = No hay pantalla externa
ios-editor-audio-note = Audio de la nota…
ios-editor-autocollants = Pegatinas…
ios-editor-autorisez-encre-utiliser-micro-reglages = Permite que Dowze Note use el micrófono en Ajustes › Privacidad.
ios-editor-branchez-ecran-choisissez-recopie-ecran = Conecta una pantalla o elige “Duplicar pantalla” en un televisor AirPlay y vuelve a intentarlo.
ios-editor-cartes-etude = Tarjetas de estudio…
ios-editor-changer-note = Cambiar de nota…
ios-editor-conversion-impossible = Error de conversión
ios-editor-disposition = Disposición
ios-editor-enregistrement-impossible = No se puede grabar
ios-editor-enregistrer-fichiers = Guardar en Archivos
ios-editor-formule = Fórmula
ios-editor-gestionnaire-pages = Gestor de páginas
ios-editor-graphique = Gráfica…
ios-editor-image-depuis-fichiers = Imagen desde Archivos…
ios-editor-image-encre-depuis-fichiers = Imagen → tinta desde Archivos…
ios-editor-learn-chat = Learn y chat…
ios-editor-micro-non-autorise = Micrófono no permitido
ios-editor-mode-concentration = Modo concentración
ios-editor-modele = Plantilla…
ios-editor-modeles-page = Plantillas de página…
ios-editor-ntb-fichiers = .ntb a Archivos…
ios-editor-options-note = Opciones de la nota
ios-editor-page-vierge = Página en blanco
ios-editor-papier-format = Papel y tamaño…
ios-editor-partager-exporter = Compartir y exportar
ios-editor-pdf-fichiers = PDF a Archivos…
ios-editor-photo = Foto…
ios-editor-photo-encre = Foto → tinta…
ios-editor-photos-pages = Fotos como páginas…
ios-editor-presenter-ecran-externe = Presentar en pantalla externa
ios-editor-quitter-mode-concentration = Salir del modo concentración
ios-editor-rechercher-note = Buscar en la nota…
ios-editor-retablir = Rehacer
ios-editor-tableau = Tabla
ios-editor-zone-texte = Cuadro de texto
ios-features-aucun-autocollant-selectionnez-encre-puis = No hay pegatinas. Selecciona tinta y luego “Guardar como pegatina”.
ios-features-autocollant = Pegatina
ios-features-autocollants = Pegatinas
ios-features-modele = Plantilla
ios-features-nouvel-autocollant = Nueva pegatina
ios-features-nouvelle-page = Nueva página
ios-features-recherche = Búsqueda
ios-features-rechercher = Buscar
ios-features-rechercher-note = Buscar en la nota
ios-files-creation-impossible = no se pudo crear
ios-files-identifiant-invalide = identificador no válido
ios-files-note-introuvable = no se encontró la nota
ios-files-notes-note-ne-sont-pas = Los archivos .note aún no se pueden importar en el iPad (función de notas antiguas).
ios-files-url-sans-chemin = URL sin ruta
ios-graph-active = Activado
ios-graph-ajouter-fonction = Añadir una función
ios-graph-axes = Ejes
ios-graph-bornes-x = Rango de x
ios-graph-bornes-y = Rango de y
ios-graph-convertir-aussi-formules = Convertir también las fórmulas
ios-graph-courbes-seules = Solo curvas
ios-graph-ecriture-manuscrite = Escritura a mano
ios-graph-exemples-x-2-sin-x = Ejemplos: x^2, sin(x), y = 2x + 1, g(x) = ln x.
ios-graph-fonction = Función
ios-graph-fonctions = Funciones
ios-graph-graduations = Marcas en π
ios-graph-graphique = Gráfica
ios-graph-indexer-ecriture-recherche = Indexar la escritura a mano para la búsqueda
ios-graph-langue-ecriture = Idioma de la escritura
ios-graph-modifier-graphique = Editar gráfica
ios-graph-nouvelle-fonction = Nueva función
ios-graph-placer = Colocar
ios-graph-points-remarquables = Puntos notables
ios-graph-quadrillage = Cuadrícula
ios-graph-reconnaissance-indisponible-cet-appareil = Reconocimiento no disponible en este dispositivo.
ios-graph-reconnaissance-utilise-apple-vision-appareil = El reconocimiento usa Apple Vision en el dispositivo. La indexación se hace en segundo plano, una página a la vez.
ios-keys-affichage = Visualización
ios-learn-actions-mener = Tareas pendientes
ios-learn-ajoute-note = , añadido a la nota
ios-learn-annule = Cancelado
ios-learn-arreter = Detener
ios-learn-autoriser = Permitir
ios-learn-commencer-quiz = Empezar cuestionario
ios-learn-completer-mes-notes = Completar mis notas
ios-learn-conversations-precedentes = Conversaciones anteriores
ios-learn-discuter-cette-note = Chatear sobre esta nota
ios-learn-discuter-toutes-mes-notes = Chatear sobre todas mis notas
ios-learn-ecrire-message = Escribe un mensaje…
ios-learn-envoyer = Enviar
ios-learn-etudier-cette-note = Estudiar esta nota
ios-learn-explique-moi = Explícamelo
ios-learn-fermer-quiz = Cerrar cuestionario
ios-learn-fiches = Tarjetas
ios-learn-learn-chat-utilisent-serveur-encre = Learn y el chat usan el servidor de Dowze Note: inicia sesión en Configuración › Cuenta.
ios-learn-message = Mensaje
ios-learn-nouvelle-conversation = Nueva conversación
ios-learn-passer = Omitir
ios-learn-points-cles = Puntos clave
ios-learn-pret = Listo
ios-learn-question-precedente = Pregunta anterior
ios-learn-question-suivante = Pregunta siguiente
ios-learn-quota-ia-atteint-cette-periode = Se alcanzó la cuota de IA de este período.
ios-learn-recommencer = Volver a empezar
ios-learn-refuser = Denegar
ios-learn-synthese = Resumen
ios-learn-textes-trous = Completar huecos
ios-learn-vous = Tú
ios-library-ajouter-aux-favorites = Añadir a Favoritos
ios-library-cette-action-est-irreversible = Esta acción no se puede deshacer.
ios-library-corbeille = Papelera
ios-library-date-creation = Fecha de creación
ios-library-date-modification = Fecha de modificación
ios-library-deplacer-vers = Mover a
ios-library-deplier = Expandir
ios-library-discuter-mes-notes = Chatear sobre mis notas…
ios-library-dossiers = Carpetas
ios-library-favorite = Favorita
ios-library-favorites = Favoritos
ios-library-grille = Cuadrícula
ios-library-importer = Importar…
ios-library-impossible-ouvrir-note = No se pudo abrir la nota
ios-library-liste = Lista
ios-library-mettre-corbeille = Mover a la papelera
ios-library-non-classees = Sin clasificar
ios-library-notes-seront-supprimees-definitivement = Las notas se eliminarán de forma definitiva.
ios-library-nouveau-dossier = Nueva carpeta
ios-library-nouveau-separateur = Nuevo separador
ios-library-nouveau-sujet = Nueva asignatura
ios-library-nouveau-sujet-separateur = Nueva asignatura o separador
ios-library-nouvelle-note = Nueva nota
ios-library-ouvrir = Abrir
ios-library-partager-ntb = Compartir como .ntb…
ios-library-partager-pdf = Compartir como PDF…
ios-library-presentation-tri = Visualización y orden
ios-library-recentes = Recientes
ios-library-rechercher-notes = Buscar notas
ios-library-recuperer = Recuperar
ios-library-renommer-dossier = Renombrar carpeta
ios-library-renommer-note = Renombrar nota
ios-library-replier = Contraer
ios-library-retirer-favorites = Quitar de Favoritos
ios-library-sujets = Asignaturas
ios-library-supprimees-recemment = Eliminado recientemente
ios-library-supprimer = Eliminar…
ios-library-supprimer-definitivement = ¿Eliminar de forma definitiva?
ios-library-supprimer-definitivement-2 = Eliminar definitivamente…
ios-library-supprimer-dossier = ¿Eliminar la carpeta?
ios-library-titre = Título
ios-library-touchez-deux-fois-ouvrir-actions = Toca dos veces para abrir. Acciones en el rotor.
ios-library-trier-par = Ordenar por
ios-library-vider = Vaciar
ios-library-vider-corbeille = ¿Vaciar la papelera?
ios-library-vider-corbeille-2 = Vaciar papelera…
ios-pages-pages = Páginas
ios-pages-pivoter-droite = Girar a la derecha
ios-pages-pivoter-gauche = Girar a la izquierda
ios-pages-signet = , con marcador
ios-pages-signet-2 = Marcador
ios-pages-supprimer-page = Eliminar página
ios-pages-touchez-deux-fois-y-aller = Toca dos veces para ir.
ios-paper-cette-page = Esta página
ios-paper-toutes-pages = Todas las páginas
ios-photos-aucun-trait-insere = No se insertó ningún trazo.
ios-photos-aucun-trait-reconnu-image = No se encontraron trazos en la imagen.
ios-photos-image-illisible = imagen ilegible
ios-photos-photos-indisponibles = Fotos no disponibles
ios-photos-selecteur-photos-n-est-pas = El selector de fotos no está disponible en este dispositivo.
ios-services-achats-desactives-cet-appareil = Las compras están desactivadas en este dispositivo.
ios-services-calendrier-synchronise = Calendario sincronizado.
ios-services-connexion-calendrier-impossible = No se pudo conectar el calendario.
ios-services-deconnexion-impossible = No se pudo desconectar.
ios-services-lien-calendrier-illisible = Enlace de calendario ilegible.
ios-services-produit-indisponible-app-store = Producto no disponible en el App Store.
ios-services-rejoindre = Unirse
ios-services-retirez-aussi-acces-encre-votre = Quita también el acceso de Dowze Note en tu cuenta de Microsoft.
ios-services-synchronisation-calendrier-echoue = Error al sincronizar el calendario.
ios-settings-abonnement = Suscripción…
ios-settings-apercu-pointe-survol = Vista previa de la punta al pasar por encima
ios-settings-apparence = Apariencia
ios-settings-clair = Claro
ios-settings-comme-reglages-systeme = Igual que los ajustes del sistema
ios-settings-dessiner-doigt = Dibujar con el dedo
ios-settings-double-tap = Doble toque
ios-settings-exporter-bibliotheque = Exportar biblioteca…
ios-settings-format = Tamaño
ios-settings-formes-parfaites-tracer-puis-maintenir = Formas perfectas (dibujar y mantener)
ios-settings-gestes = Gestos
ios-settings-gomme-temporaire = Borrador temporal
ios-settings-importer-notes-pdf-images-cartes = Importar (notas, PDF, imágenes, tarjetas, archivo comprimido)…
ios-settings-nouvelles-notes = Notas nuevas
ios-settings-outil-actuel-gomme = Herramienta actual ↔ borrador
ios-settings-outil-actuel-precedent = Herramienta actual ↔ anterior
ios-settings-outil-precedent = Herramienta anterior
ios-settings-outil-precedent-temporaire = Herramienta anterior temporal
ios-settings-palette-couleurs = Paleta de colores
ios-settings-prediction-trait = Predicción del trazo
ios-settings-pression-breve-pencil-pro = Apretar (Pencil Pro)
ios-settings-pression-maintenue = Apretar y mantener
ios-settings-propos = Acerca de
ios-settings-reconnaissance-ecriture = Reconocimiento de escritura…
ios-settings-scribble-zones-texte = Escribir a mano en los cuadros de texto
ios-settings-sombre = Oscuro
ios-settings-style-outil = Estilo de la herramienta
ios-settings-synchronisation = Sincronización
ios-settings-synchroniser-maintenant = Sincronizar ahora
ios-settings-systeme = Sistema
ios-settings-theme = Tema
ios-settings-toucher-deux-doigts-annuler = Tocar con dos dedos para deshacer
ios-settings-toucher-trois-doigts-retablir = Tocar con tres dedos para rehacer
ios-share-export = Exportar
ios-share-image-non-inseree = Imagen no insertada
ios-share-import-cartes = Importación de tarjetas
ios-share-import-incomplet = Importación incompleta
ios-share-lecture-impossible = No se puede leer el archivo
ios-share-rien-exporter = No hay nada que exportar.
ios-study-afficher-reponse = Mostrar respuesta
ios-study-ajouter-carte = Añadir una tarjeta…
ios-study-aucun-paquet-cette-note = No hay mazos en esta nota.
ios-study-cartes-etude = Tarjetas de estudio
ios-study-creer = Crear
ios-study-exporter-csv = Exportar como CSV…
ios-study-importer-cartes = Importar tarjetas…
ios-study-nouveau-paquet = Nuevo mazo
ios-study-nouveau-paquet-2 = Nuevo mazo…
ios-study-recto = Anverso
ios-study-renommer-paquet = Renombrar mazo
ios-study-reviser = Repasar
ios-study-revision = Repaso
ios-study-seance-terminee = Sesión completada.
ios-study-suivant = Siguiente
ios-study-supprimer-paquet = Eliminar mazo
ios-study-terminer = Listo
ios-study-toutes-cartes-jour-sont-revues = Ya repasaste todas las tarjetas de hoy.
ios-study-txt-csv-apkg-3-000 = TXT, CSV o .apkg (hasta 3000 tarjetas)
ios-study-verso = Reverso
ios-switcher-aucune-note = No hay notas.
ios-switcher-changer-note = Cambiar de nota
ios-switcher-rechercher-note = Buscar una nota
ios-toolbox-bas = Abajo
ios-toolbox-boite-outils = Caja de herramientas
ios-toolbox-droite = Derecha
ios-toolbox-gauche = Izquierda
ios-toolbox-haut = Arriba
ios-toolbox-position-boite-outils = Posición de la caja de herramientas
ios-tools-autre-couleur = Otro color
ios-tools-autre-couleur-2 = Otro color…
ios-tools-couleur = Color
ios-tools-epaisseur = Grosor
ios-tools-fixe = Fijo
ios-tools-forme = Forma
ios-tools-formes = Formas
ios-tools-gomme = Borrador
ios-tools-lasso-libre = Lazo libre
ios-tools-mode = Modo
ios-tools-partielle = Parcial
ios-tools-plume = Plumilla
ios-tools-points = Puntos
ios-tools-rectangle = Rectángulo
ios-tools-selection = Selección
ios-tools-stabilisation = Estabilización
ios-tools-taille = Tamaño
ios-tools-texte = Texto
ios-tools-tirets = Guiones
ios-tools-touchez-page-creer-zone-texte = Toca la página para crear un cuadro de texto o escribe en ella con el Pencil (Escribir a mano).
ios-tools-trait = Trazo
ios-tools-trait-entier = Trazo completo
ios-transcript-actives-pendant-enregistrements = Activados durante las grabaciones
ios-transcript-aucun-enregistrement-transcrire = No hay grabaciones que transcribir.
ios-transcript-desactives = Desactivados
ios-transcript-detection-automatique = Detección automática
ios-transcript-direct = En directo
ios-transcript-ecoute = Escuchando…
ios-transcript-interrompre = Pausar
ios-transcript-langue-parlee = Idioma hablado
ios-transcript-modeles-sont-telecharges-fois-puis = Los modelos se descargan una vez y luego la transcripción se realiza en el dispositivo.
ios-transcript-moteur-local-indisponible-transcription-passe = Motor local no disponible: la transcripción se realiza en el servidor.
ios-transcript-sous-titres-direct = Subtítulos en directo
ios-transcript-telecharger = Descargar
ios-transcript-transcription-direct-interrompue = Transcripción en directo interrumpida.
ios-transcript-transcrire = Transcribir
ios-transcript-utiliser-ce-modele = Usar este modelo
ios-billing-prix-indisponible = precio no disponible
ios-settings-indisponible = No disponible
ios-learn-interrompu = (interrumpido)
ios-learn-recherche-notes = (buscó en tus notas)

## Messages with arguments
ios-learn-note-created = Nota “{ $title }” creada.
ios-calendar-ics-connected = Calendario { $host } añadido.
ios-files-unsupported = Formato no compatible: { $name }
ios-files-not-a-note = { $name }: no es una nota
ios-features-preview = Vista previa: { $name }
ios-features-find-none = “{ $query }”: sin coincidencias.
ios-features-find-count = “{ $query }”: { $count ->
    [one] 1 coincidencia
   *[other] { $count } coincidencias
}. ⌘G siguiente, ⇧⌘G anterior.
ios-billing-renews = Se renueva automáticamente el { $date }
ios-billing-expires = Caduca el { $date }
ios-billing-ends = Finaliza el { $date }
ios-billing-trial-ends = Prueba: finaliza el { $date } ({ $days } d)
ios-billing-payment-issue = Actualiza tu método de pago antes del { $date }
ios-billing-failed = Error en la compra ({ $error }).
ios-billing-welcome = ¡Te damos la bienvenida al plan { $plan }!
ios-billing-plan = Plan { $plan }
ios-billing-note-limit = Límite de notas · { $used }/{ $limit } notas
ios-billing-resets = , se restablece el { $date }
ios-billing-ai-usage = Uso de IA · { $percent } %{ $reset }
ios-billing-current = { $price } · plan actual
ios-learn-quota = Plan { $plan } · { $badge }
ios-learn-deck = Mazo “{ $name }”: { $count } tarjetas{ $added }
ios-learn-insert = Insertar “{ $kind }” en la nota
ios-learn-quiz-progress = Cuestionario · { $index }/{ $total }
ios-learn-score = Puntuación: { $percent } % ({ $correct } correctas, { $incorrect } incorrectas, { $skipped } omitidas)
ios-learn-turns = { $count ->
    [one] 1 intercambio
   *[other] { $count } intercambios
}
ios-library-folder-count = { $title }, { $count ->
    [one] 1 nota
   *[other] { $count } notas
}
ios-library-folder-delete-notes = { $count ->
    [one] 1 nota se moverá
   *[other] { $count } notas se moverán
} a “Eliminado recientemente”.
ios-transcript-speaker = Hablante { $n }
ios-study-deck-stats = { $cards } tarjetas · { $new } nuevas · { $learning } en aprendizaje · { $review } por repasar
ios-graph-range-prompt = { $label } (vacío: automático)
ios-graph-engine = Motor: { $engine }
ios-calendar-in-minutes = En { $minutes } min
ios-calendar-upcoming = Próximamente · { $day }
ios-calendar-connecting = Termina de conectar { $provider } en la ventana de inicio de sesión.
ios-calendar-connect-error = No se pudo conectar ({ $reason }).
ios-calendar-ics-link = Enlace ICS · { $host }
ios-calendar-last-update = Última actualización: { $time }
ios-calendar-parsing = Analizando “{ $name }”…
ios-settings-about = Dowze Note { $version } — motor PDF: { $engine }
ios-pages-page = Página { $n }
ios-audio-recording-in = Grabando en “{ $note }”

## Shell logic (dowze-note-ios-core)
ios-a11y-touchez-deux-fois-activer-desactiver = Toca dos veces para activar o desactivar.
ios-a11y-outil-actif-touchez-deux-fois = Herramienta activa. Toca dos veces para ajustar su estilo.
ios-a11y-outil-actif = Herramienta activa.
ios-a11y-touchez-deux-fois-choisir-cet = Toca dos veces para elegir esta herramienta.
ios-a11y-note-sans-titre = Nota sin título
ios-a11y-encre-noire = Negro tinta
ios-a11y-ardoise = Pizarra
ios-a11y-sarcelle = Verde azulado
ios-a11y-bleu = Azul
ios-a11y-violet = Morado
ios-a11y-framboise = Frambuesa
ios-a11y-rouge = Rojo
ios-a11y-orange = Naranja
ios-a11y-jaune = Amarillo
ios-a11y-vert = Verde
ios-a11y-brun = Marrón
ios-a11y-blanc = Blanco
ios-bar-enregistrement = Grabando
ios-bar-pause = En pausa
ios-bar-ecriture = Guardando…
ios-menu-appliquer-rognage = Aplicar recorte
ios-menu-image-entiere = Imagen completa
ios-menu-annuler = Cancelar
ios-menu-coller = Pegar
ios-menu-deverrouiller-page = Desbloquear página
ios-menu-couper = Cortar
ios-menu-copier = Copiar
ios-menu-dupliquer = Duplicar
ios-menu-couleur = Color
ios-menu-grouper = Agrupar
ios-menu-degrouper = Desagrupar
ios-menu-ordre = Organizar
ios-menu-premier-plan = Traer al frente
ios-menu-avancer = Traer adelante
ios-menu-reculer = Enviar atrás
ios-menu-arriere-plan = Enviar al fondo
ios-menu-verrouiller = Bloquear
ios-menu-enregistrer-comme-autocollant = Guardar como pegatina…
ios-menu-modifier-graphique = Editar gráfica…
ios-menu-convertir = Convertir
ios-menu-texte = En texto
ios-menu-formule-latex = En fórmula (LaTeX)
ios-menu-graphique = En gráfica
ios-menu-rogner = Recortar
ios-menu-pivoter-gauche = Girar a la izquierda
ios-menu-pivoter-droite = Girar a la derecha
ios-menu-miroir-horizontal = Voltear horizontalmente
ios-menu-miroir-vertical = Voltear verticalmente
ios-menu-supprimer = Eliminar
ios-export-note-encre-ntb = Nota de Dowze Note (.ntb)
ios-export-texte-enrichi-rtf = Texto enriquecido (RTF)
ios-export-texte-brut = Texto sin formato
ios-export-images-png-pages = Imágenes PNG (páginas)
ios-export-images-jpeg-pages = Imágenes JPEG (páginas)
ios-graph-minimum-doit-etre-inferieur-maximum = El mínimo debe ser menor que el máximo.
ios-graph-automatique = Automático
ios-graph-saisissez-expression-par-exemple-x = Introduce una expresión, por ejemplo x^2 o sin(x).
ios-graph-deux-fonctions-plus-par-graphique = Dos funciones como máximo por gráfica.
ios-paywall-fonction-offre-superieure = Función de un plan superior
ios-paywall-cette-fonction-n-est-pas = Esta función no está incluida en tu plan.
ios-paywall-quota-atteint = Cuota alcanzada
ios-paywall-vous-avez-utilise-tout-quota = Usaste toda la cuota de este período.
ios-paywall-contactez-administrateur-votre-organisation = Contacta con el administrador de tu organización.
ios-reminder-evenement = Evento
ios-reminder-commence-maintenant-touchez-enregistrer-prendre = Empieza ahora: toca “Grabar” para tomar notas.
ios-reminder-commence-1-minute = Empieza en 1 minuto.
ios-shortcut-nouvelle-note = Nueva nota
ios-shortcut-nouvelle-note-depuis-modele = Nueva nota desde plantilla
ios-shortcut-nouvelle-fenetre = Nueva ventana
ios-shortcut-reglages = Configuración
ios-shortcut-afficher-masquer-bibliotheque = Mostrar u ocultar la biblioteca
ios-shortcut-aide = Ayuda
ios-shortcut-rechercher = Buscar
ios-shortcut-resultat-suivant = Resultado siguiente
ios-shortcut-resultat-precedent = Resultado anterior
ios-shortcut-dupliquer = Duplicar
ios-shortcut-mettre-corbeille = Mover a la papelera
ios-shortcut-annuler = Deshacer
ios-shortcut-retablir = Rehacer
ios-shortcut-imprimer = Imprimir
ios-shortcut-partager = Compartir
ios-shortcut-gestionnaire-pages = Gestor de páginas
ios-shortcut-selecteur-notes = Selector de notas
ios-shortcut-mode-concentration = Modo concentración
ios-shortcut-mode-nuit = Modo nocturno
ios-shortcut-zoom-100 = Zoom al 100 %
ios-shortcut-zoom-avant = Acercar
ios-shortcut-zoom-arriere = Alejar
ios-shortcut-page-precedente = Página anterior
ios-shortcut-page-suivante = Página siguiente
ios-shortcut-vue-suivante = Vista siguiente
ios-shortcut-vue-precedente = Vista anterior
ios-shortcut-zone-texte = Cuadro de texto
ios-shortcut-photo = Foto
ios-shortcut-maths = Matemáticas
ios-shortcut-graphe = Gráfica
ios-shortcut-audio-10-s = Audio −10 s
ios-shortcut-audio-10-s-2 = Audio +10 s
ios-shortcut-enregistrer = Grabar
ios-shortcut-fermer = Cerrar
ios-shortcut-copier = Copiar
ios-shortcut-couper = Cortar
ios-shortcut-coller = Pegar
ios-shortcut-tout-selectionner = Seleccionar todo
ios-shortcut-supprimer-selection = Eliminar selección
ios-shortcut-gras = Negrita
ios-shortcut-italique = Cursiva
ios-shortcut-souligne = Subrayado
ios-shortcut-augmenter-retrait = Aumentar sangría
ios-shortcut-diminuer-retrait = Reducir sangría
ios-shortcut-terminer-saisie = Terminar edición
ios-shortcut-supprimer = Eliminar
ios-shortcut-outil-1 = Herramienta 1
ios-shortcut-outil-2 = Herramienta 2
ios-shortcut-outil-3 = Herramienta 3
ios-shortcut-outil-4 = Herramienta 4
ios-shortcut-outil-5 = Herramienta 5
ios-shortcut-outil-6 = Herramienta 6
ios-shortcut-outil-7 = Herramienta 7
ios-shortcut-outil-8 = Herramienta 8
ios-shortcut-outil-9 = Herramienta 9
ios-store-transaction-sans-identifiant = transacción sin identificador
ios-store-achat-refuse-par-app-store = compra rechazada por el App Store
ios-study-revoir = Otra vez
ios-study-difficile = Difícil
ios-study-bien = Bien
ios-study-facile = Fácil
ios-sync-adresse-doit-commencer-par-ws = La dirección debe empezar por ws:// o wss://
ios-sync-adresse-incomplete = Dirección incompleta
ios-sync-desactivee-vos-notes-restent-cet = Desactivada: tus notas se quedan en este dispositivo.
ios-transcript-file-attente = En cola
ios-transcript-chargement-modele = Cargando el modelo…
ios-transcript-prete = Lista
ios-transcript-aucune-parole-detectee = No se detectó voz
ios-transcript-echec = Error
ios-transcript-annulee = Cancelada
ios-transcript-pas-encore-transcrit = Aún no transcrita
ios-transcript-model-ready = listo
ios-transcript-model-failed = error
ios-transcript-model-to-download = por descargar

## Shell logic: messages with arguments
ios-paywall-note-limit-title = Se alcanzó el límite de notas
ios-paywall-note-limit = Tu plan permite { $limit } notas.
ios-paywall-recover-title = No se puede recuperar
ios-paywall-recover = Tu plan permite { $limit } notas: libera espacio o cambia de plan.
ios-paywall-history-title = Historial limitado
ios-paywall-history = Tu plan conserva { $days } días de historial.
ios-paywall-cards-title = Límite de tarjetas
ios-paywall-cards = Puedes importar { $remaining } tarjetas más.
ios-reminder-starts-in = Empieza en { $minutes } minutos.
ios-transcript-downloading-model = Descargando el modelo… { $pct } %
ios-transcript-transcribing = Transcribiendo… { $pct } %
ios-transcript-failed-reason = Error: { $error }
ios-transcript-model-paused = en pausa al { $pct } %
ios-transcript-model-downloading = descargando… { $pct } %
ios-transcript-model-line = { $id } — { $size } MB, { $state }
ios-a11y-page-zoom = Página { $page } de { $pages }, zoom { $zoom } %
ios-a11y-favorite = favorita
ios-a11y-color-hex = Color #{ $hex }
ios-sync-pending = { $count ->
    [one] 1 cambio pendiente
   *[other] { $count } cambios pendientes
}
ios-sync-peers = { $count ->
    [one] 1 dispositivo conectado
   *[other] { $count } dispositivos conectados
}
ios-graph-two-numbers = “{ $input }”: se esperan dos números, por ejemplo −10, 10

## Shell web (apps/dowze-note-web), claves `web-<module>-…`; añadidas el 14 de noviembre de 2026.

# web : account
web-account-connexion-impossible = No se pudo iniciar sesión
web-account-lien-ne-correspond-demande = Este enlace no corresponde a una solicitud de inicio de sesión de este navegador.
web-account-connecte-bibliotheque-compte-arrive = Sesión iniciada en { $server } ({ $email }): la biblioteca de tu cuenta llega mediante la sincronización.
web-account-jeton-absent = falta el token
web-account-appareil-non-enregistre = dispositivo no registrado
web-account-deconnecte-notes-restent-cet = Sesión cerrada: tus notas se quedan en este dispositivo.

# web : audio
web-audio-audio-non-disponible-version = El audio no está disponible en esta versión.
web-audio-enregistrement-impossible = No se pudo grabar
web-audio-micro-indisponible = Micrófono no disponible: { $e }
web-audio-audio = Audio
web-audio-enregistrement-cours-autre-note = Grabación en curso en otra nota
web-audio-depart = Empieza en { $countdown }
web-audio-reprendre-enregistrement = Reanudar grabación
web-audio-mettre-enregistrement-pause = Pausar grabación
web-audio-arreter = Detener
web-audio-reculer-10-secondes = Retroceder 10 segundos
web-audio-pause = Pausa
web-audio-lire = Reproducir
web-audio-avancer-10-secondes = Avanzar 10 segundos
web-audio-position-lecture = Posición de reproducción
web-audio-vitesse-lecture = Velocidad de reproducción
web-audio-pendant-lecture-encre-ecrite = Durante la reproducción, la tinta escrita después se atenúa u oculta
web-audio-encre-venir-masquee = Tinta posterior oculta
web-audio-encre-venir-attenuee = Tinta posterior atenuada
web-audio-enregistrements = Grabaciones
web-audio-nouvel-enregistrement = Nueva grabación
web-audio-lire-2 = Reproducir { $name }
web-audio-nom-enregistrement = Nombre de la grabación
web-audio-exporter-ogg = Exportar (Ogg)
web-audio-exporter-ogg-2 = Exportar { $name } como Ogg
web-audio-exporter-wav = Exportar (WAV)
web-audio-exporter-wav-2 = Exportar { $name } como WAV
web-audio-transcrire = Transcribir
web-audio-transcrire-2 = Transcribir { $name }
web-audio-supprimer = Eliminar { $name }

# web : billing
web-billing-contactez-administrateur-organisation = Contacta con el administrador de tu organización.
web-billing-fonction-desactivee-organisation = Función desactivada por tu organización.
web-billing-limite-notes-atteinte = Límite de notas alcanzado
web-billing-offre-permet-notes-vous =
    Tu plan permite { $limit ->
        [one] { $limit } nota
       *[other] { $limit } notas
    }: todavía puedes crear { $allowed }.
web-billing-offre-permet-notes-passez =
    Tu plan permite { $limit ->
        [one] { $limit } nota
       *[other] { $limit } notas
    }. Mejora tu plan para crear más.
web-billing-restauration-impossible = No se pudo restaurar
web-billing-offre-permet-notes =
    Tu plan permite { $limit ->
        [one] { $limit } nota
       *[other] { $limit } notas
    }.
web-billing-fonction-offre-superieure = Función de un plan superior
web-billing-chat-avec-notes-fait = Chatear con tus notas forma parte del plan superior.
web-billing-syntheses-ia-font-partie = Los resúmenes con IA forman parte del plan superior.
web-billing-quiz-fiches-ia-font = Los cuestionarios y tarjetas con IA forman parte del plan superior.
web-billing-transcription-fait-partie-offre = La transcripción forma parte del plan superior.
web-billing-conversion-maths-fait-partie = La conversión de matemáticas forma parte del plan superior.
web-billing-fonction-fait-partie-offre = Esta función ({ $c }) forma parte del plan superior.
web-billing-quota-atteint = Cuota alcanzada
web-billing-vous-avez-utilise-tout = Has usado toda la cuota del plan gratuito.
web-billing-quota-se-reinitialise = Tu cuota se restablece el { $v0 }.
web-billing-quota-epuise-periode = Tu cuota se ha agotado en este periodo.
web-billing-historique-limite = Historial limitado
web-billing-offre-garde-jours-historique =
    Tu plan conserva { $unlocked_days ->
        [one] { $unlocked_days } día de historial
       *[other] { $unlocked_days } días de historial
    }.
web-billing-limite-cartes = Límite de tarjetas
web-billing-vous-pouvez-encore-importer =
    Todavía puedes importar { $remaining ->
        [one] { $remaining } tarjeta
       *[other] { $remaining } tarjetas
    }.
web-billing-fermer = Cerrar
web-billing-organisation-gere-abonnement-contactez = Tu organización administra tu suscripción: contacta con su administrador.
web-billing-compris = Entendido
web-billing-passer = Pasar a { $plan }
web-billing-voir-offres = Ver planes
web-billing-renouvellement-automatique = Se renueva automáticamente el { $v0 }
web-billing-expire = Caduca el { $v0 }
web-billing-se-termine = Termina el { $v0 }
web-billing-essai-se-termine-j = Prueba: termina el { $v0 } ({ $days_left } d)
web-billing-paiement-refuse-mettez-jour = Pago rechazado: actualiza tu método de pago antes del { $v0 }
web-billing-ouverture-paiement = Abriendo el pago…
web-billing-activation-abonnement = Activando la suscripción…
web-billing-paiement-attente = Pago pendiente
web-billing-achat-impossible = No se pudo completar la compra ({ $error })
web-billing-abonnement-actif-merci = Suscripción { $plan } activa. ¡Gracias!
web-billing-abonnement = Suscripción
web-billing-payant = De pago
web-billing-gerer-abonnement = Administrar suscripción
web-billing-utilisation-ia = Uso de IA · { $percent } %
web-billing-code-cadeau-ou-promotionnel = Código de regalo o promocional
web-billing-utiliser = Canjear
web-billing-actualiser = Actualizar

# web : calendar
web-calendar-calendrier-synchronise = Calendario sincronizado.
web-calendar-synchronisation-calendrier-impossible = No se pudo sincronizar el calendario.
web-calendar-deconnexion-impossible-reessayez = No se pudo desconectar: inténtalo de nuevo.
web-calendar-lien-calendrier-refuse = Enlace de calendario rechazado ({ $v0 }).
web-calendar-calendrier-ajoute = Calendario { $v0 } añadido.
web-calendar-connexion-calendrier-impossible = No se pudo conectar el calendario.
web-calendar-pensez-aussi-retirer-acces = Recuerda también quitar el acceso de Dowze Note en tu cuenta de Microsoft.
web-calendar-min-ouvrez-encre-prendre = En { $minutes_until_start } min · abre Dowze Note para tomar notas
web-calendar-maintenant-ouvrez-encre-prendre = Ahora · abre Dowze Note para tomar notas
web-calendar-commande-illisible = comando ilegible: { $e }
web-calendar-toute-journee = Todo el día
web-calendar-cours = En curso
web-calendar-bientot = Pronto
web-calendar-termine = Terminado
web-calendar-ouvrir-note = Abrir nota
web-calendar-enregistrer = Grabar
web-calendar-prendre-notes = Tomar notas
web-calendar-rejoindre = Unirse
web-calendar-rappel-active = Recordatorio activado
web-calendar-rappel-desactive = Recordatorio desactivado
web-calendar-rappel-avant-evenement = Recordatorio antes del evento
web-calendar-venir = Próximamente
web-calendar-calendrier = Calendario
web-calendar-connectez-calendrier-retrouver-cours = Conecta tu calendario para ver aquí tus clases y reuniones, con una nota lista para cada una.
web-calendar-connecter-calendrier = Conectar un calendario
web-calendar-je-ai-calendrier = No tengo calendario
web-calendar-ajoutez-cours-main-ou = Añade tus clases a mano o importa un programa del curso desde el calendario.
web-calendar-chargement-evenements = Cargando eventos…
web-calendar-encre-acces-agenda-reconnectez = Dowze Note no puede acceder a tu calendario: vuelve a conectarlo y permite la lectura.
web-calendar-connexion-calendrier-expire = La conexión con tu calendario ha caducado.
web-calendar-reconnecter = Volver a conectar
web-calendar-evenements-indisponibles = Eventos no disponibles.
web-calendar-reessayer = Reintentar
web-calendar-rien-prevu-prochains-jours = No hay nada previsto en los próximos días.
web-calendar-min = En { $minutes_until_start } min
web-calendar-maintenant = Ahora
web-calendar-rappel = Recordatorio
web-calendar-ignorer-rappel = Descartar recordatorio
web-calendar-demandez-accord-participants-avant = Pide el consentimiento de los participantes antes de grabar.
web-calendar-ne-plus-prevenir = No volver a avisar
web-calendar-recevoir-aussi-notification-systeme = Recibir también una notificación del sistema
web-calendar-synchronisation = Sincronizando…
web-calendar-synchroniser = Sincronizar
web-calendar-journee = Día
web-calendar-jour-precedent = Día anterior
web-calendar-jour-suivant = Día siguiente
web-calendar-plus-evenements-aujourd-hui = No hay más eventos hoy.
web-calendar-aucun-evenement-jour = No hay eventos ese día.
web-calendar-sources-evenements = Fuentes y eventos
web-calendar-sources = Fuentes
web-calendar-connectez-vous-compte-encre = Inicia sesión en una cuenta de Dowze Note (Configuración → Cuenta) para vincular Google Calendar u Outlook.
web-calendar-deconnecter = Desconectar
web-calendar-connexion = Conectando…
web-calendar-acces-agenda-refuse = Acceso al calendario denegado.
web-calendar-connexion-impossible = No se pudo conectar.
web-calendar-google-agenda = Google Calendar
web-calendar-outlook = Outlook
web-calendar-retirer = Quitar
web-calendar-lien-calendrier-ics = Enlace de calendario ICS
web-calendar-ajouter = Añadir
web-calendar-ajouter-evenement = Añadir un evento
web-calendar-nom-cours-reunion = Nombre (clase, reunión…)
web-calendar-nom-evenement = Nombre del evento
web-calendar-date = Fecha
web-calendar-heure = Hora
web-calendar-chaque-semaine = {" "}Cada semana
web-calendar-syllabus = Programa del curso
web-calendar-analyse-syllabus = Analizando tu programa del curso…
web-calendar-ajout-cours = Añadiendo el curso…
web-calendar-echec-analyse-syllabus = No se pudo analizar el programa del curso
web-calendar-importez-syllabus-cours-pdf = Importa un programa del curso (PDF): Dowze Note propone las clases y exámenes que añadir.
web-calendar-importer-syllabus = Importar un programa del curso…
web-calendar-cours-2 = Cursos
web-calendar-exporter-seances-ics = Exportar clases (ICS)
web-calendar-nom-cours = Nombre del curso
web-calendar-ajouter-cours = Añadir el curso
web-calendar-annuler = Cancelar

# web : canvas
web-canvas-surface-non-configurable = no se puede configurar la superficie

# web : capture
web-capture-webaudio-indisponible = WebAudio no disponible

# web : core
web-core-identifiant-invalide = identificador no válido
web-core-ouverture-impossible = No se puede abrir
web-core-encre-ouverte-ecriture-autre = Dowze Note está abierto para edición en otra pestaña.
web-core-creation-impossible = No se puede crear
web-core-note-placee-supprimees-recemment = Nota movida a Eliminadas recientemente.
web-core-notes-placees-supprimees-recemment =
    { $n ->
        [one] { $n } nota movida
       *[other] { $n } notas movidas
    } a Eliminadas recientemente.
web-core-suppression-impossible = No se puede eliminar

# web : io
web-io-import = Importando “{ $name }” ({ $v1 }/{ $n })…
web-io-import-2 = Importando “{ $name }”…
web-io-import-incomplet = Importación incompleta
web-io-importe = Importado: { $v0 }
web-io-fichiers-importes =
    { $len ->
        [one] { $len } archivo importado
       *[other] { $len } archivos importados
    }.
web-io-documents-ne-peuvent-encore = los documentos aún no pueden ir en una pizarra; impórtalo en una nota nueva
web-io-pages-ajoutees =
    { $name } ({ $n ->
        [one] { $n } página añadida
       *[other] { $n } páginas añadidas
    })
web-io-note-ios-illisible = Nota de iOS ilegible: { $e }
web-io-image-illisible-png-jpeg = imagen ilegible (PNG, JPEG, GIF o WebP)
web-io-aucune-note-ouverte = no hay ninguna nota abierta
web-io-format-non-pris-charge = formato no compatible (PDF, imágenes, .ntb, .note)
web-io-files = Archivos
web-io-note = Nota
web-io-format-non-pris-charge-2 = formato no compatible
web-io-export = Exportando…
web-io-exporte = Exportado: { $v0 }
web-io-fichiers-exportes =
    { $n ->
        [one] { $n } archivo exportado
       *[other] { $n } archivos exportados
    }
web-io-export-impossible = No se pudo exportar
web-io-note-exportee = Nota exportada.
web-io-notes-exportees =
    { $len ->
        [one] { $len } nota exportada
       *[other] { $len } notas exportadas
    }.
web-io-export-incomplet = Exportación incompleta
web-io-impression-impossible = No se puede imprimir
web-io-archive-bibliotheque = Archivo de la biblioteca…
web-io-archive-exportee-ko = Archivo exportado ({ $v0 } KB)
web-io-archive-impossible = No se pudo crear el archivo
web-io-restauration = Restaurando…
web-io-bibliotheque-restauree-note-deja =
    Biblioteca restaurada: { $restored ->
        [one] { $restored } nota
       *[other] { $restored } notas
    }, { $skipped ->
        [one] { $skipped } ya presente
       *[other] { $skipped } ya presentes
    }

# web : learn
web-learn-note-ouverte = Nota abierta
web-learn-note-inconnue = Nota desconocida
web-learn-enregistrement-demarre = Grabación iniciada
web-learn-learn-ouvert = Learn abierto
web-learn-outil-indisponible-web = La herramienta { $other } no está disponible en la web
web-learn-note-creee-elle-arrive = Nota “{ $title }” creada: llega mediante la sincronización.
web-learn-aucun-resultat-inserer = No hay ningún resultado que insertar.
web-learn-note-change-depuis-demande = La nota ha cambiado desde la solicitud: vuelve a ejecutar “Completar mis notas”.
web-learn-regenerer = Regenerar
web-learn-generer = Generar
web-learn-ajoute-note = Añadido a la nota.
web-learn-inserer-note = Insertar en la nota
web-learn-bonnes-reponses-erreurs-passees =
    { $correct ->
        [one] { $correct } correcta
       *[other] { $correct } correctas
    }, { $incorrect ->
        [one] { $incorrect } incorrecta
       *[other] { $incorrect } incorrectas
    }, { $skipped ->
        [one] { $skipped } omitida
       *[other] { $skipped } omitidas
    }.
web-learn-recommencer = Empezar de nuevo
web-learn-question = Pregunta { $v0 } de { $total }
web-learn-precedente = Anterior
web-learn-passer = Omitir
web-learn-explication = Explicando…
web-learn-terminer = Terminar
web-learn-suivante = Siguiente
web-learn-quiz-choix-multiples-contenu = Un cuestionario de opción múltiple sobre el contenido de la nota.
web-learn-nouveau-quiz = Nuevo cuestionario
web-learn-creer-quiz = Crear un cuestionario
web-learn-commencer-questions =
    Empezar ({ $n ->
        [one] { $n } pregunta
       *[other] { $n } preguntas
    })
web-learn-portee-discussion = Alcance de la conversación
web-learn-note = Esta nota
web-learn-toutes-notes = Todas las notas
web-learn-discussions-precedentes = Conversaciones anteriores
web-learn-discussions = Conversaciones…
web-learn-historique = Historial
web-learn-posez-question-notes-assistant = Haz una pregunta sobre tus notas: el asistente cita las notas que usa y te pide permiso antes de actuar.
web-learn-recherche-notes = Buscando en tus notas
web-learn-autoriser = Permitir
web-learn-refuser = Denegar
web-learn-note-citee = Nota citada
web-learn-quota-messages-atteint = Cuota de mensajes alcanzada
web-learn-question-2 = Tu pregunta…
web-learn-message = Mensaje
web-learn-envoyer = Enviar
web-learn-learn = Learn
web-learn-utilisation-ia = Uso de IA
web-learn-fermer-learn = Cerrar Learn
web-learn-chargement-learn = Cargando Learn…
web-learn-learn-chat-passent-serveur = Learn y el chat pasan por el servidor de Dowze Note: inicia sesión (Configuración → Cuenta).
web-learn-se-connecter = Iniciar sesión
web-learn-synthese = Resumen
web-learn-quiz = Cuestionario
web-learn-fiches = Tarjetas
web-learn-chat = Chat
web-learn-points-cles = Puntos clave
web-learn-actions = Tareas
web-learn-completer-mes-notes = Completar mis notas
web-learn-fiches-question-reponse-tirees = Tarjetas de pregunta y respuesta sacadas de la nota, añadidas a sus tarjetas de estudio.
web-learn-fiches-2 =
    { $card_count ->
        [one] { $card_count } tarjeta
       *[other] { $card_count } tarjetas
    } en “{ $deck_name }”
web-learn-cours-synchronisation = {" "}(sincronizando)
web-learn-reviser = Repasar
web-learn-creer-fiches = Crear tarjetas

# web : pdfimport
web-pdfimport-pdf-illisible = PDF ilegible: { $e }
web-pdfimport-pdf-illisible-aucune-page = PDF ilegible: no tiene páginas
web-pdfimport-modele-inconnu = plantilla desconocida
web-pdfimport-modele-vide = plantilla vacía
web-pdfimport-page-inconnue = página desconocida
web-pdfimport-pages-ajoutees =
    { $n ->
        [one] { $n } página añadida
       *[other] { $n } páginas añadidas
    } ({ $file_name }).
web-pdfimport-insertion-impossible = No se pudo insertar: { $e }

# web : pdfworker
web-pdfworker-worker-pdf-indisponible = Worker de PDF no disponible
web-pdfworker-worker-pdf-interrompu = Worker de PDF interrumpido
web-pdfworker-apercu-vide = vista previa vacía
web-pdfworker-stockage-indisponible = almacenamiento no disponible
web-pdfworker-document-pdf-absent = falta el documento PDF
web-pdfworker-page-vide = página vacía

# web : persist
web-persist-echec-requete-indexeddb = Error en la solicitud de IndexedDB
web-persist-transaction-indexeddb-echec = Error en la transacción de IndexedDB
web-persist-transaction-indexeddb-annulee-quota = Transacción de IndexedDB cancelada (¿cuota?)
web-persist-indexeddb-indisponible = IndexedDB no disponible

# web : present
web-present-presentation-impossible = No se puede presentar
web-present-navigateur-bloque-fenetre-presentation = El navegador bloqueó la ventana de presentación (ventanas emergentes).
web-present-presentation-deplacez-fenetre-autre = Presentación: mueve la ventana a la otra pantalla (Esc para detener).
web-present-presentation-autre-ecran-echap = Presentando en la otra pantalla (Esc para detener).
web-present-presentation-seul-ecran-detecte = Presentación: solo se detectó una pantalla; la ventana se queda aquí.
web-present-document = no hay documento
web-present-encre-presentation = Dowze Note — presentación
web-present-body = no hay body

# web : recognize
web-recognize-worker-reconnaissance-indisponible = worker de reconocimiento no disponible
web-recognize-worker-interrompu = worker interrumpido
web-recognize-formule-non-lue = fórmula no leída
web-recognize-selection-ne-contient-ecriture = La selección no contiene escritura a mano
web-recognize-conversion-maths-serveur-connectez = Conversión de matemáticas en el servidor: inicia sesión (Configuración → Cuenta) o activa el modelo local (Configuración → Escritura y dibujo).
web-recognize-conversion-impossible = no se pudo convertir
web-recognize-rien-ete-reconnu = No se reconoció nada
web-recognize-ecriture-convertie-texte = Escritura a mano convertida en texto.
web-recognize-formule-convertie-latex-modifiable = Fórmula convertida (LaTeX editable).
web-recognize-graphique-cree = Gráfica creada.
web-recognize-texte-reconnu-page-il =
    Texto reconocido en { $n ->
        [one] { $n } página
       *[other] { $n } páginas
    }: ya se puede buscar.
web-recognize-image-absente = falta la imagen
web-recognize-reconnaissance-ecriture = Reconocimiento de escritura a mano
web-recognize-convertir-ecriture-texte-chercher = Convierte la escritura a mano en texto y busca en la escritura a mano y en los PDF escaneados. Los modelos abiertos PP-OCRv5 se ejecutan en el navegador (≈ 21 MB, se descargan una vez).
web-recognize-langue-ecriture = Idioma de la escritura
web-recognize-recherche-ecriture = Búsqueda en la escritura a mano
web-recognize-pages-reconnues-repos-fois = Páginas reconocidas en reposo, una a una.
web-recognize-modeles-presents-cet-appareil = Modelos presentes en este dispositivo.
web-recognize-modele-ecriture-present-detecteur = Modelo de escritura presente; falta descargar el detector (OCR).
web-recognize-modeles-non-telecharges = Modelos no descargados.
web-recognize-telechargement-mo-fichiers =
    Descargando… { $v0 } MB ({ $files ->
        [one] { $files } archivo
       *[other] { $files } archivos
    })
web-recognize-telechargement-impossible = No se pudo descargar: { $e }
web-recognize-telecharger-21-mo = Descargar (≈ 21 MB)
web-recognize-conversion-maths-appareil = Conversión de matemáticas en el dispositivo
web-recognize-modele-pix2text-120-mo = Modelo Pix2Text (≈ 120 MB). Si no, el servidor de Dowze Note lee la fórmula (requiere cuenta).
web-recognize-modele-maths-indisponible = Modelo de matemáticas no disponible: { $e }
web-recognize-telechargement-modele-reconnaissance-mo = Descargando el modelo de reconocimiento… { $v0 } MB
web-recognize-reconnaissance = Reconociendo…
web-recognize-bornes-ecrivez-min-max = Límites “{ $s }”: escribe “mín ; máx”
web-recognize-ecrivez-moins-fonction-exemple = Escribe al menos una función (por ejemplo “x^2” o “y = sin x”).
web-recognize-deux-fonctions-plus = Dos funciones como máximo.
web-recognize-modifier-graphique = Editar gráfica
web-recognize-graphique = Gráfica
web-recognize-fonction = Función
web-recognize-seconde-fonction-facultative = Segunda función (opcional)
web-recognize-g-x-sin-x = g(x) = sin x
web-recognize-quadrillage = {" "}Cuadrícula
web-recognize-points-remarquables = {" "}Puntos clave
web-recognize-graduations = {" "}Marcas en π
web-recognize-placer = Colocar

# web : services
web-services-services-indisponibles-module-non = Servicios no disponibles (módulo no cargado).
web-services-module-services-non-charge = módulo de servicios no cargado

# web : text
web-text-occupe = ocupado
web-text-lien-non-pris-charge = Enlace no compatible.

# web : transcribe
web-transcribe-aucune-parole-detectee = No se detectó voz
web-transcribe-audio-illisible-serveur = El servidor no puede leer el audio
web-transcribe-quota-transcription-epuise = Cuota de transcripción agotada
web-transcribe-serveur-pu-transcrire-cet = El servidor no pudo transcribir esta grabación
web-transcribe-serveur-occupe-reessayez-plus = Servidor ocupado: inténtalo más tarde
web-transcribe-echec-transcription = Error de transcripción
web-transcribe-echec-transcription-2 = Error de transcripción ({ $c })
web-transcribe-serveur-injoignable = No se puede contactar con el servidor
web-transcribe-note-absente-serveur-attendez = La nota aún no está en el servidor: espera a que termine la sincronización
web-transcribe-erreur-serveur = Error del servidor ({ $status })
web-transcribe-connectez-vous-compte-encre = Inicia sesión en una cuenta de Dowze Note (Configuración → Cuenta) para transcribir con el servidor.
web-transcribe-audio-enregistrement-introuvable-cet = No se encontró el audio de la grabación en este dispositivo.
web-transcribe-compte-deconnecte = Sesión de la cuenta cerrada
web-transcribe-reponse-serveur-illisible = Respuesta del servidor ilegible
web-transcribe-delai-depasse = Tiempo de espera agotado
web-transcribe-transcription-terminee-aucune-parole = Transcripción terminada: no se detectó voz.
web-transcribe-transcription-terminee-segments =
    Transcripción terminada ({ $n ->
        [one] { $n } segmento
       *[other] { $n } segmentos
    }).
web-transcribe-transcription-copiee = Transcripción copiada.
web-transcribe-transcriptions = Transcripciones
web-transcribe-transcription = Transcripción
web-transcribe-langue-transcription = Idioma de la transcripción
web-transcribe-copier-toute-transcription = Copiar toda la transcripción
web-transcribe-rechercher-transcription = Buscar en la transcripción
web-transcribe-resultats = Resultados
web-transcribe-aucun-passage-trouve = No se encontró ningún fragmento
web-transcribe-file-serveur = En cola en el servidor…
web-transcribe-transcription-cours = Transcribiendo…
web-transcribe-lire-partir = Reproducir desde { $time_label }

# web : dialogs
web-dialogs-supprimer-definitivement-note = ¿Eliminar esta nota de forma definitiva?
web-dialogs-supprimer-definitivement-notes =
    ¿Eliminar { $len ->
        [one] { $len } nota
       *[other] { $len } notas
    } de forma definitiva?
web-dialogs-action-definitive-note-fichiers = Esta acción no se puede deshacer: la nota y sus archivos se borrarán de este dispositivo.
web-dialogs-supprimer-definitivement = Eliminar definitivamente
web-dialogs-supprimee-definitivement = Eliminada definitivamente.
web-dialogs-supprimer = ¿Eliminar “{ $title }”?
web-dialogs-sous-dossiers-sont-supprimes =
    Sus subcarpetas se eliminan y { $n ->
        [one] { $n } nota va
       *[other] { $n } notas van
    } a Eliminadas recientemente (30 días).
web-dialogs-dossier-sous-dossiers-sont = Se eliminan la carpeta y sus subcarpetas.
web-dialogs-supprimer-2 = Eliminar
web-dialogs-vider-supprimees-recemment = ¿Vaciar Eliminadas recientemente?
web-dialogs-toutes-notes-corbeille-seront = Todas las notas de la papelera se borrarán definitivamente de este dispositivo.
web-dialogs-vider = Vaciar
web-dialogs-corbeille-videe = Papelera vaciada.
web-dialogs-passer-disposition-paginee = ¿Cambiar al diseño con páginas?
web-dialogs-contenu-suit-marges-limites = El contenido sigue los márgenes y bordes de la página. Lo que quede fuera se oculta, pero no se pierde nada.
web-dialogs-continuer-paginee = Continuar con páginas
web-dialogs-disposition-paginee-appliquee = Diseño con páginas aplicado.
web-dialogs-passer-disposition-sans-pages = ¿Cambiar al diseño sin páginas?
web-dialogs-plus-limites-page-contenu = Ya no hay bordes de página: el contenido puede reorganizarse un poco, sin perder nada.
web-dialogs-continuer-sans-pages = Continuar sin páginas
web-dialogs-disposition-sans-pages-appliquee = Diseño sin páginas aplicado.
web-dialogs-renommer-note = Renombrar nota
web-dialogs-titre = Título
web-dialogs-renommer = Renombrar
web-dialogs-modifier-dossier = Editar carpeta
web-dialogs-nom = Nombre
web-dialogs-couleur = Color
web-dialogs-aucune-couleur = Sin color
web-dialogs-emoji-facultatif = Emoji (opcional)
web-dialogs-modification-impossible = No se pudo editar
web-dialogs-deplacer-note = Mover nota
web-dialogs-deplacer-notes =
    Mover { $n ->
        [one] { $n } nota
       *[other] { $n } notas
    }
web-dialogs-destination = Destino
web-dialogs-deplacee-non-classees = Movida a Sin clasificar.
web-dialogs-non-classees = Sin clasificar
web-dialogs-deplacee = Movida a “{ $t }”.
web-dialogs-ouvrez-note-personnaliser-boite = Abre una nota para personalizar la caja de herramientas.
web-dialogs-personnaliser-boite-outils = Personalizar la caja de herramientas
web-dialogs-position = Posición
web-dialogs-position-boite-outils = Posición de la caja de herramientas
web-dialogs-haut = Arriba
web-dialogs-bas = Abajo
web-dialogs-outils-affiches = Herramientas visibles
web-dialogs-monter = Subir { $label }
web-dialogs-descendre = Bajar { $label }
web-dialogs-dupliquer = Duplicar { $label }
web-dialogs-masquer = Ocultar { $label }
web-dialogs-outils-masques = Herramientas ocultas
web-dialogs-afficher = Mostrar { $label }

# web : editor
web-editor-sans-titre = Sin título
web-editor-element-deverrouille =
    { $value ->
        [one] { $value } elemento desbloqueado
       *[other] { $value } elementos desbloqueados
    }
web-editor-canevas-ecriture = lienzo de escritura
web-editor-pages-note-ecrivez-stylet = Páginas de la nota. Escribe con un lápiz, el ratón o el dedo; rueda para desplazarte, ⌘ + rueda para hacer zoom.
web-editor-saisie-texte-zone-selectionnee = Entrada de texto del cuadro seleccionado
web-editor-notes-ouvertes = Notas abiertas
web-editor-fermer-onglet = Cerrar la pestaña { $title }
web-editor-ouvrir-note-k = Abrir una nota (⌘K)
web-editor-ouvrir-note = Abrir una nota
web-editor-panneau-droite-actif = Panel derecho activo
web-editor-panneau-gauche-actif = Panel izquierdo activo
web-editor-echanger-panneaux = Intercambiar paneles
web-editor-echanger-deux-notes-vue = Intercambiar las dos notas de la vista dividida
web-editor-echanger = Intercambiar
web-editor-fermer-vue-partagee = Cerrar la vista dividida
web-editor-vue-simple = Vista única
web-editor-barre-note = Barra de la nota
web-editor-bibliotheque = Biblioteca
web-editor-retour-bibliotheque = Volver a la biblioteca
web-editor-masquer-bibliotheque = Ocultar la biblioteca
web-editor-afficher-bibliotheque = Mostrar la biblioteca
web-editor-titre-note = Título de la nota
web-editor-lecture-seule = Solo lectura
web-editor-paginee = Con páginas
web-editor-sans-pages = Sin páginas
web-editor-tableau-blanc = Pizarra
web-editor-pages-p = Páginas (⌥⌘P)
web-editor-gestionnaire-pages = Gestor de páginas
web-editor-inserer = Insertar
web-editor-learn-chat = Learn y chat
web-editor-rechercher-note-f = Buscar en la nota (⌘F)
web-editor-rechercher-note = Buscar en la nota
web-editor-vue-partagee-ouvrir-autre = Vista dividida: abrir otra nota a la derecha
web-editor-vue-partagee = Vista dividida
web-editor-mode-concentration = Modo concentración
web-editor-arreter-presentation = Detener la presentación
web-editor-presenter-autre-ecran = Presentar en otra pantalla
web-editor-presentation = Presentación
web-editor-options-note = Opciones de la nota
web-editor-plus-options = Más opciones
web-editor-affichage = Vista
web-editor-disposition = Diseño
web-editor-tableau-blanc-infini = Pizarra infinita
web-editor-niveaux-zoom = Niveles de zoom
web-editor-reinitialiser-zoom = Restablecer el zoom
web-editor-exporter-pdf = Exportar como PDF
web-editor-exporter-ntb = Exportar como .ntb
web-editor-exporter-texte-markdown = Exportar texto (Markdown)
web-editor-exporter-texte-rtf = Exportar texto (RTF)
web-editor-exporter-texte-txt = Exportar texto (TXT)
web-editor-exporter-pages-png = Exportar páginas como PNG
web-editor-exporter-pages-jpeg = Exportar páginas como JPEG
web-editor-impression-impossible-tableau-blanc = No se puede imprimir una pizarra: expórtala como PDF.
web-editor-imprimer = Imprimir
web-editor-papier-page = Papel de la página…
web-editor-inserer-page-modele = Insertar una página de plantilla…
web-editor-cartes-etude = Tarjetas de estudio
web-editor-personnaliser-boite-outils = Personalizar la caja de herramientas…
web-editor-copie-ouverte = Copia abierta.
web-editor-dupliquer = Duplicar
web-editor-reglages-encre = Configuración de Dowze Note
web-editor-canevas-ne-peut-afficher = No se puede mostrar el lienzo
web-editor-navigateur-ni-webgpu-ni = Este navegador no tiene WebGPU ni WebGL 2 utilizables (¿aceleración por hardware desactivada?).
web-editor-recharger-note = Volver a cargar la nota
web-editor-quitter-mode-concentration-echap = Salir del modo concentración (Esc)
web-editor-quitter-concentration = Salir de concentración
web-editor-telechargement-cours = { $label }: descargando
web-editor-passer-sans-pages = Cambiar a sin páginas
web-editor-navigation-pages = Navegación por páginas
web-editor-page-courante = Página actual, de { $pages }
web-editor-zoom = Zoom
web-editor-zoom-arriere = Alejar
web-editor-zoom-reinitialiser-100 = Zoom { $zoom } %: restablecer al 100 %
web-editor-zoom-avant = Acercar
web-editor-selection-objets =
    Selección: { $count ->
        [one] { $count } objeto
       *[other] { $count } objetos
    }
web-editor-couper = Cortar
web-editor-copier = Copiar
web-editor-copie = Copiado.
web-editor-coller = Pegar
web-editor-grouper = Agrupar
web-editor-degrouper = Desagrupar
web-editor-premier-plan = Traer al frente
web-editor-avancer = Traer adelante
web-editor-avancer-plan = Traer una capa adelante
web-editor-reculer = Enviar atrás
web-editor-reculer-plan = Enviar una capa atrás
web-editor-arriere-plan = Enviar al fondo
web-editor-verrouiller = Bloquear
web-editor-verrouiller-clic-droit-page = Bloquear (clic derecho en la página para desbloquear)
web-editor-verrouille-clic-droit-page = Bloqueado: haz clic derecho en la página para desbloquear.
web-editor-epaisseur-pt = Grosor { $w } pt
web-editor-rogner = Recortar
web-editor-rogner-image = Recortar imagen
web-editor-pivoter = Girar
web-editor-pivoter-quart-tour = Girar un cuarto de vuelta
web-editor-miroir-horizontal = Voltear horizontalmente
web-editor-miroir-vertical = Voltear verticalmente
web-editor-convertir-encre = Convertir en tinta
web-editor-convertir-image-encre = Convertir la imagen en tinta
web-editor-enregistrer-comme-autocollant = Guardar como pegatina
web-editor-convertir-ecriture = Convertir la escritura
web-editor-convertir-texte = Convertir en texto
web-editor-convertir-ecriture-texte = Convertir la escritura a mano en texto
web-editor-convertir-formule-latex = Convertir en fórmula (LaTeX)
web-editor-convertir-ecriture-formule = Convertir la escritura a mano en una fórmula
web-editor-convertir-graphique = Convertir en gráfica
web-editor-convertir-fonction-ecrite-graphique = Convertir la función escrita en una gráfica
web-editor-couleur-selection = Color de la selección
web-editor-rognage-image = Recorte de imagen
web-editor-tirez-poignees-rogner = Arrastra los controles para recortar
web-editor-reinitialiser = Restablecer

# web : extras
web-extras-ouvrir-droite-vue-partagee = Abrir a la derecha (vista dividida)
web-extras-titre-ou-contenu = Título o contenido…
web-extras-rechercher-note = Buscar una nota
web-extras-ouvrir-ouvrir-droite-vue = ⏎ abrir · ⌥⏎ abrir a la derecha (vista dividida)
web-extras-notes = Notas
web-extras-ouverte = Abierta
web-extras-ouvrir-droite = Abrir a la derecha
web-extras-ouvrir-droite-2 = Abrir { $title } a la derecha
web-extras-modeles-page-appliquent-notes = Las plantillas de página se aplican a las notas con páginas.
web-extras-modele = Plantilla
web-extras-modele-applique = Plantilla “{ $name }” aplicada
web-extras-modele-impossible = No se pudo aplicar la plantilla
web-extras-nouvelle-note-partir-modele = Nueva nota a partir de una plantilla
web-extras-inserer-page-modele = Insertar una página de plantilla
web-extras-orientation = Orientación
web-extras-portrait = Vertical
web-extras-paysage = Horizontal
web-extras-modele-2 = Plantilla { $name }
web-extras-pdf-ou-image = PDF o imagen…
web-extras-image-convertie-encre = Imagen convertida en tinta…
web-extras-tableau-3-3 = Tabla (3 × 3)
web-extras-graphique = Gráfica…
web-extras-page-modele = Página de plantilla…
web-extras-autocollants = Pegatinas
web-extras-selectionnez-traits-lasso-puis = Selecciona trazos con el lazo y luego “Guardar como pegatina”.
web-extras-inserer-autocollant = Insertar la pegatina { $name }
web-extras-autocollant-introuvable = No se encontró la pegatina.
web-extras-autocollant = Pegatina { $v0 }
web-extras-enregistre-inserer-autocollants = “{ $name }” guardada (Insertar ▸ Pegatinas)
web-extras-selectionnez-abord-traits-ou = Primero selecciona trazos o formas.
web-extras-image-encre = Imagen a tinta
web-extras-image-illisible-ou-sans = Imagen ilegible o sin líneas utilizables.
web-extras-aucun-trace-trouve-image = No se encontraron líneas en la imagen
web-extras-trait-cree-partir-image =
    { $n ->
        [one] { $n } trazo creado
       *[other] { $n } trazos creados
    } a partir de la imagen
web-extras-image-absente-stockage = Falta la imagen en el almacenamiento.

# web : find
web-find-aucun-resultat = Sin resultados
web-find-resultat =
    { $n ->
        [one] { $n } resultado
       *[other] { $n } resultados
    }
web-find-precedent = Anterior (⇧⏎)
web-find-occurrence-precedente = Coincidencia anterior
web-find-suivant = Siguiente (⏎)
web-find-occurrence-suivante = Coincidencia siguiente
web-find-respecter-casse = Distinguir mayúsculas
web-find-aa = Aa
web-find-mot-entier = Palabra completa
web-find-mot = Palabra
web-find-masquer-remplacement = Ocultar reemplazo
web-find-remplacer = Reemplazar…
web-find-remplacer-2 = Reemplazar
web-find-fermer-recherche = Cerrar la búsqueda
web-find-remplacer-3 = Reemplazar por
web-find-tout-remplacer = Reemplazar todo
web-find-lien = Enlace
web-find-adresse = Dirección
web-find-texte = Texto
web-find-retirer-lien = Quitar el enlace
web-find-appliquer = Aplicar
web-find-mise-forme-texte = Formato de texto
web-find-gras-b = Negrita (⌘B)
web-find-gras = Negrita
web-find-italique-i = Cursiva (⌘I)
web-find-italique = Cursiva
web-find-souligne-u = Subrayado (⌘U)
web-find-souligne = Subrayado
web-find-barre = Tachado
web-find-liste-puces = Lista con viñetas
web-find-liste-numerotee = Lista numerada
web-find-cases-cocher = Casillas de verificación
web-find-taille-pt = Tamaño { $s } pt
web-find-couleur-texte = Color del texto
web-find-lien-k = Enlace (⌘K)
web-find-rechercher-f = Buscar (⌘F)
web-find-ligne-dessous = Fila debajo
web-find-colonne-droite = Columna a la derecha
web-find-supprimer-ligne = Eliminar fila
web-find-supprimer-colonne = Eliminar columna
web-find-tete = Encabezado
web-find-commandes = Comandos
web-find-emojis = Emoji

# web : library
web-library-encre = Dowze Note
web-library-theme-clair = Tema claro
web-library-theme-sombre = Tema oscuro
web-library-passer-theme-clair = Cambiar al tema claro
web-library-passer-theme-sombre = Cambiar al tema oscuro
web-library-reglages = Configuración (⌘,)
web-library-reglages-2 = Configuración
web-library-collections = Colecciones
web-library-dossiers = Carpetas
web-library-nouveau-dossier = Nueva carpeta
web-library-rangez-notes-dossiers = Organiza tus notas en carpetas.
web-library-enregistre-cet-appareil = Guardado en este dispositivo
web-library-hors-ligne-enregistre-cet = Sin conexión: guardado en este dispositivo
web-library-stockage-persistant = {" "}· almacenamiento persistente
web-library-rechercher-titre = Buscar por título
web-library-rechercher-notes-dossiers = Buscar notas y carpetas
web-library-effacer-recherche = Borrar la búsqueda
web-library-recherches-recentes = Búsquedas recientes
web-library-retirer = Quitar “{ $r }”
web-library-note-deplacee = Nota movida.
web-library-deplacement-impossible = No se puede mover
web-library-separateur = Separador { $title }
web-library-options-separateur = Opciones del separador { $title }
web-library-deplacement-refuse-profondeur-maximale = Movimiento rechazado (profundidad máxima o carpeta superior).
web-library-replier = Contraer
web-library-deplier = Expandir
web-library-nom-dossier = Nombre de la carpeta
web-library-options-dossier = Opciones de la carpeta { $title }
web-library-date-creation = Fecha de creación
web-library-date-modification = Fecha de modificación
web-library-actions-liste = Acciones de la lista
web-library-trier-actuellement = Ordenar (actualmente: { $sort_label })
web-library-afficher-liste = Ver como lista
web-library-afficher-grille = Ver como cuadrícula
web-library-selectionner-notes = Seleccionar notas
web-library-importer-pdf-images-ntb = Importar (PDF, imágenes, .ntb, .note)
web-library-importer-fichiers = Importar archivos
web-library-nouvelle-note = Nueva nota
web-library-autres-creations = Más opciones de creación
web-library-dossiers-trouves = Carpetas encontradas
web-library-creer-note = Crear una nota
web-library-importer-pdf = Importar un PDF
web-library-supprimee-definitivement-j = { $folder } · se eliminará definitivamente en { $d } d
web-library-trouve = Encontrado en: { $source }
web-library-note-recuperee-non-classees = Nota recuperada en Sin clasificar o en su carpeta.
web-library-recuperer = Recuperar
web-library-options = Opciones de “{ $title }”
web-library-notes-selectionnees = Notas seleccionadas
web-library-1-note-selectionnee = 1 nota seleccionada
web-library-notes-selectionnees-2 =
    { $count ->
        [one] { $count } nota seleccionada
       *[other] { $count } notas seleccionadas
    }
web-library-tout-selectionner-deselectionner = Seleccionar / deseleccionar todo
web-library-favori = Favorita
web-library-deplacer = Mover
web-library-exporter = Exportar
web-library-decroissant = descendente
web-library-trier = Ordenar por
web-library-nouveau-tableau-blanc = Nueva pizarra
web-library-nouvelle-note-avec-papier = Nueva nota con papel…
web-library-importer = Importar…
web-library-ouvrir = Abrir
web-library-retirer-favoris = Quitar de Favoritos
web-library-ajouter-favoris = Añadir a Favoritos
web-library-deplacer-2 = Mover…
web-library-creer = Crear
web-library-dossier = Carpeta
web-library-sujet = Asignatura
web-library-separateur-2 = Separador
web-library-profondeur-maximale-atteinte-6 = Profundidad máxima alcanzada (6 niveles).
web-library-nouveau-sous-dossier = Nueva subcarpeta
web-library-nouvelle-note-ici = Nueva nota aquí
web-library-modifier-couleur-emoji = Editar (color, emoji)…
web-library-importer-ici = Importar aquí…

# web : app
web-app-encre-ouverte-autre-onglet = Dowze Note está abierto en otra pestaña: esta pestaña es de solo lectura.
web-app-utiliser-ici = Usar aquí
web-app-enregistrement-impossible = No se puede guardar: { $e }
web-app-nouvelle-version-encre-prete = Hay una nueva versión de Dowze Note lista.
web-app-mettre-jour = Actualizar
web-app-bienvenue-encre = Te damos la bienvenida a Dowze Note
web-app-prenez-notes-manuscrites-annotez = Toma notas a mano, anota tus PDF y encuéntralo todo, incluso sin conexión.
web-app-ecriture-fluide-stylet-souris = Escritura fluida con lápiz, ratón o dedo
web-app-import-pdf-images-notes = Importa PDF, imágenes y notas .ntb / .note
web-app-notes-restent-cet-appareil = Tus notas se quedan en este dispositivo (sin necesidad de cuenta)
web-app-commencer = Empezar
web-app-comptes-synchronisation-arriveront-avec = Inicia sesión en una cuenta de Dowze Note desde Configuración para sincronizar tus notas.
web-app-deposez-importer-pdf-images = Suelta para importar (PDF, imágenes, .ntb, .note)

# web : pages
web-pages-vierge = En blanco
web-pages-lignes = Rayado
web-pages-carreaux = Cuadriculado
web-pages-points = Punteado
web-pages-lettre-us = Carta (EE. UU.)
web-pages-legal-us = Legal (EE. UU.)
web-pages-page = Página { $v0 }
web-pages-page-pdf = , página { $p } del PDF
web-pages-page-affichee = , página mostrada
web-pages-pages = Páginas
web-pages-fermer-gestionnaire-pages = Cerrar el gestor de páginas
web-pages-pages-note-alt-fleches = Páginas de la nota (Alt + flechas para mover)
web-pages-pdf-p = PDF p. { $p }
web-pages-retirer-signet-page = Quitar el marcador de la página { $v0 }
web-pages-ajouter-signet-page = Añadir marcador a la página { $v0 }
web-pages-faire-pivoter-page = Girar la página { $v0 }
web-pages-inserer-page-apres-page = Insertar una página después de la página { $v0 }
web-pages-inserer-page-apres = Insertar una página después
web-pages-dupliquer-page = Duplicar la página { $v0 }
web-pages-supprimer-page = Eliminar la página { $v0 }
web-pages-page-supprimee-z-annuler = Página eliminada (⌘Z para deshacer).
web-pages-ajouter-page = Añadir una página
web-pages-modele = Plantilla…
web-pages-papier = Papel…
web-pages-papier-page = Papel de la página
web-pages-papier-2 = Papel
web-pages-format = Tamaño
web-pages-appliquer-toutes-pages = Aplicar a todas las páginas
web-pages-utiliser-nouvelles-notes = Usar en las notas nuevas
web-pages-creer-note = Crear nota

# web : settings
web-settings-cours-reunions-venir-note = Próximas clases y reuniones, una nota lista para cada una, recordatorios, importación de programas del curso.
web-settings-ouvrir-calendrier = Abrir el calendario
web-settings-archive-bibliotheque = Archivo de la biblioteca
web-settings-toutes-notes-ntb-dossiers = Todas las notas (.ntb), carpetas y grabaciones en un solo archivo zip; al restaurar se conservan las notas ya presentes.
web-settings-exporter-bibliotheque = Exportar la biblioteca
web-settings-restaurer-archive = Restaurar un archivo…
web-settings-theme = Tema
web-settings-clair = Claro
web-settings-sombre = Oscuro
web-settings-systeme = Sistema
web-settings-papier-nouvelles-notes = Papel de las notas nuevas
web-settings-format-pages = Tamaño de página
web-settings-titre-date = Título con fecha
web-settings-note-13-nov-2026 = “Nota del 13 nov 2026” en lugar de “Nota sin título”.
web-settings-bibliotheque-cote-note = Biblioteca junto a la nota
web-settings-grand-ecran = En pantallas grandes.
web-settings-formes-parfaites = Formas perfectas
web-settings-tracer-puis-maintenir-forme = Dibuja y mantén: la forma se redibuja.
web-settings-lignes-droites = Líneas rectas
web-settings-tracer-puis-maintenir-redresse = Dibuja y mantén para enderezar el trazo.
web-settings-prediction-trait = Predicción del trazo
web-settings-reduit-retard-percu-encre = Reduce el retraso percibido de la tinta respecto a la punta.
web-settings-ecrire-avec-souris-ou = Escribir con el ratón o el dedo
web-settings-sinon-seul-stylet-ecrit = Si no, solo escribe el lápiz; el ratón y el dedo desplazan.
web-settings-stabilisation-defaut = Estabilización predeterminada
web-settings-aucune = Ninguna
web-settings-faible = Baja
web-settings-moyenne = Media
web-settings-forte = Alta
web-settings-affichage-notes = Vista de notas
web-settings-grille = Cuadrícula
web-settings-liste = Lista
web-settings-effacer = Borrar
web-settings-notes-supprimees-restent-30 = Las notas eliminadas permanecen 30 días en Eliminadas recientemente y luego se borran.
web-settings-1-note-trouve-actuellement = Ahora mismo hay 1 nota.
web-settings-notes-trouvent-actuellement =
    { $n ->
        [one] Ahora mismo hay { $n } nota.
       *[other] Ahora mismo hay { $n } notas.
    }
web-settings-ouvrir-supprimees-recemment = Abrir Eliminadas recientemente
web-settings-sections-reglages = Secciones de la configuración
web-settings-fermer-reglages = Cerrar la configuración
web-settings-stockage = Almacenamiento
web-settings-utilise-mo-go-disponibles = Usado: { $v0 } MB de { $v1 } GB disponibles.
web-settings-stockage-persistant-accorde-navigateur = Almacenamiento persistente concedido: el navegador no lo borrará para liberar espacio.
web-settings-stockage-persistant-non-accorde = Almacenamiento persistente no concedido: instala Dowze Note (PWA) para volver a solicitarlo.
web-settings-hayro-web-worker = hayro, en un Web Worker
web-settings-encre-web = Dowze Note { $v0 } (Web)
web-settings-coquille-dioxus-web-canevas = Shell web Dioxus, lienzo nb-render (wgpu), texto nb-text, PDF nb-pdf ({ $pdf }), almacenamiento nb-store (IndexedDB).
web-settings-mesures-session = Mediciones de la sesión: { $lat }
web-settings-licences = Licencias
web-settings-icones-lucide-isc-polices = Iconos Lucide (ISC). Fuentes Inter, JetBrains Mono, Noto Sans Arabic y Hebrew (SIL OFL 1.1). Motores: wgpu, lyon, parley, hayro, krilla (MIT / Apache-2.0).
web-settings-synchronisation-ne-tourne-que = La sincronización solo funciona en la pestaña donde Dowze Note está abierto para edición.
web-settings-statut = Estado
web-settings-op-attente-envoi =
    { $pending_ops ->
        [one] { $pending_ops } operación pendiente de envío
       *[other] { $pending_ops } operaciones pendientes de envío
    }
web-settings-presents = Presentes:{" "}
web-settings-serveur = Servidor
web-settings-jeton-acces = Token de acceso
web-settings-synchronisation-desactivee = Sincronización desactivada
web-settings-synchronisation-configuree = Sincronización configurada
web-settings-desactiver = Desactivar
web-settings-compte-encre = Cuenta de Dowze Note
web-settings-compte = Cuenta
web-settings-apparence = Apariencia
web-settings-editeur-notes = Editor de notas
web-settings-ecriture-dessin = Escritura y dibujo
web-settings-synchronisation = Sincronización
web-settings-supprimees-recemment = Eliminadas recientemente
web-settings-propos = Acerca de
web-settings-serveur-notes-compte-apparaissent = Servidor { $srv } · las notas de la cuenta aparecen en la biblioteca y se sincronizan al abrirlas.
web-settings-mode-local = Modo local
web-settings-encre-fonctionne-sans-compte = Dowze Note funciona sin cuenta: tus notas se guardan en este navegador (IndexedDB) y siguen disponibles sin conexión.
web-settings-lien-connexion-envoye-adresse = Se envía un enlace de inicio de sesión a tu dirección; ábrelo en este navegador. La sincronización se activará sola.
web-settings-envoi-lien-impossible = No se pudo enviar el enlace

# web : study
web-study-cartes-importees = Tarjetas importadas
web-study-revision = Repaso
web-study-revision-2 = Repaso · { $deck_name }
web-study-terminer-seance = Terminar la sesión
web-study-revisee-restante =
    { $done ->
        [one] { $done } repasada
       *[other] { $done } repasadas
    } · { $remaining ->
        [one] { $remaining } restante
       *[other] { $remaining } restantes
    }
web-study-seance-terminee-bravo = Sesión terminada. ¡Bien hecho!
web-study-afficher-reponse-espace = Mostrar respuesta (Espacio)
web-study-difficulte = Dificultad
web-study-revoir = Otra vez
web-study-difficile = Difícil
web-study-correct = Bien
web-study-facile = Fácil
web-study-fermer-cartes-etude = Cerrar las tarjetas de estudio
web-study-cartes-nouvelles-cours-revoir =
    { $cards ->
        [one] { $cards } tarjeta
       *[other] { $cards } tarjetas
    } · { $new ->
        [one] { $new } nueva
       *[other] { $new } nuevas
    } · { $learning } en aprendizaje · { $review } por repasar
web-study-aucun-paquet-note = No hay mazos en esta nota.
web-study-nouveau-paquet = Nuevo mazo
web-study-nom-nouveau-paquet = Nombre del nuevo mazo
web-study-retour-paquets = Volver a los mazos
web-study-reactiver = Reactivar
web-study-suspendre = Suspender
web-study-reactiver-carte = Reactivar la tarjeta
web-study-suspendre-carte = Suspender la tarjeta
web-study-supprimer-carte = Eliminar la tarjeta
web-study-recto = Anverso
web-study-recto-nouvelle-carte = Anverso de la nueva tarjeta
web-study-verso = Reverso
web-study-verso-nouvelle-carte = Reverso de la nueva tarjeta
web-study-ajouter-carte = Añadir tarjeta
web-study-exporter-csv = Exportar como CSV
web-study-supprimer-paquet = Eliminar mazo

# web : toolbox
web-toolbox-boite-outils = Caja de herramientas
web-toolbox-annuler-z = Deshacer (⌘Z)
web-toolbox-retablir-z = Rehacer (⇧⌘Z)
web-toolbox-retablir = Rehacer
web-toolbox-couleur-prise = Color tomado: { $to_hex }
web-toolbox-pipette-touchez-couleur-page = Cuentagotas: toca un color en la página.
web-toolbox-touchez-page-creer-zone = Toca la página para crear un cuadro de texto. Toca un cuadro existente para editarlo.
web-toolbox-reglages = Ajustes: { $label }
web-toolbox-couleurs = Colores
web-toolbox-couleurs-recentes = Colores recientes
web-toolbox-palette-compacte = Paleta compacta
web-toolbox-plus-couleurs = Más colores
web-toolbox-palette-etendue = Paleta ampliada
web-toolbox-palette = Paleta
web-toolbox-hex = Hex
web-toolbox-code-hexadecimal-invalide-6 = Código hexadecimal no válido (6 caracteres).
web-toolbox-pipette = Cuentagotas
web-toolbox-pipette-prendre-couleur = Cuentagotas: tomar un color
web-toolbox-epaisseur = Grosor
web-toolbox-cran = Nivel { $step_label }
web-toolbox-style = Estilo
web-toolbox-style-trait = Estilo del trazo
web-toolbox-pression = Presión
web-toolbox-fixe = Fijo
web-toolbox-tirets = Discontinuo
web-toolbox-stabilisation = Estabilización
web-toolbox-plateau-styles = Bandeja de estilos
web-toolbox-plateau = Bandeja
web-toolbox-style-deja-present-ou = El estilo ya existe o la bandeja está llena (8).
web-toolbox-retirer-style = Quitar el estilo { $v0 }
web-toolbox-type-gomme = Tipo de borrador
web-toolbox-trait-entier = Trazo completo
web-toolbox-partielle = Parcial
web-toolbox-taille = Tamaño
web-toolbox-cran-12 = Nivel { $v0 } de 12
web-toolbox-mode-selection = Modo de selección
web-toolbox-main-levee = A mano alzada
web-toolbox-rectangle = Rectángulo
web-toolbox-entourez-objets-puis-glissez = Rodea los objetos y luego arrastra el interior para moverlos.
web-toolbox-forme = Forma
web-toolbox-remplissage = Relleno
web-toolbox-astuce-avec-stylo-tracez = Consejo: con el bolígrafo, dibuja una forma y mantén para que quede perfecta.
web-toolbox-image-ou-pdf = Imagen o PDF…
web-settings-langue = Idioma
web-settings-langue-navigateur = Idioma del navegador

# web : live
web-live-transcription-direct = Transcripción en directo
web-live-en-direct = En directo
web-live-connexion = Conectando con la transcripción en directo…
web-live-interrompue = Transcripción en directo interrumpida ({ $reason })
web-live-enregistree =
    Transcripción en directo guardada ({ $n ->
        [one] { $n } segmento
       *[other] { $n } segmentos
    }).

## Shell de escritorio (apps/dowze-note-desktop), claves `desktop-<module>-…`; suscripción (pantalla 43).
desktop-billing-per-month = / mes
desktop-billing-per-year = / año
desktop-billing-price-at-checkout = Precio indicado al pagar
desktop-billing-link-unknown = Enlace de pago no reconocido.
desktop-billing-browser-opened = Pago abierto en tu navegador.
desktop-billing-error-other = No se pudo completar la compra ({ $code }).
desktop-billing-hidden = Tu organización ha desactivado esta función.
desktop-billing-quota-title = Límite alcanzado
desktop-billing-upgrade-body = Elige el plan que te convenga: pagas en tu navegador y el plan se activa en cuanto vuelves.
desktop-billing-free-desc = Funciones básicas con { $limit } notas editables, sin sincronización ni copia de seguridad automática.
desktop-billing-free-desc-unlimited = Acceso limitado a las funciones avanzadas.
desktop-billing-opening-checkout = Abriendo el pago…
desktop-billing-verifying = Verificando tu compra…
desktop-billing-refreshing = Actualizando tu plan…
desktop-billing-bullets-notes = Notas ilimitadas | Sincronización y copia de seguridad | Búsqueda en la escritura a mano
desktop-billing-bullets-study = Todo lo de Notas | Resúmenes, cuestionarios y tarjetas con IA | Transcripción de grabaciones
desktop-billing-bullets-study-max = Todo lo de Estudio | Sin límite mensual de IA | Transcripción en directo | Chat con toda tu biblioteca
desktop-billing-welcome-notes = Tus notas ahora son ilimitadas, están sincronizadas y con copia de seguridad.
desktop-billing-welcome-study = Resúmenes, cuestionarios, tarjetas y transcripciones listos: abre una nota para empezar.
desktop-billing-welcome-study-max = Toda la IA de Dowze Note sin límite mensual, incluida la transcripción en directo.
desktop-billing-welcome-generic = Tu nuevo plan está activo en todos tus dispositivos.
desktop-billing-cap-generic = Esta función no está incluida en tu plan actual.
desktop-billing-cap-ai-chat = Chatear con tus notas está incluido en los planes Estudio.
desktop-billing-cap-ai-summaries = Los resúmenes con IA están incluidos en los planes Estudio.
desktop-billing-cap-ai-study = Los cuestionarios y tarjetas con IA están incluidos en los planes Estudio.
desktop-billing-cap-ai-realtime-notes = “Completar mis notas” está incluido en los planes Estudio.
desktop-billing-cap-live-transcription = La transcripción en directo está incluida en el plan Estudio Max.
desktop-billing-cap-youtube-import = Aprender con vídeos de YouTube está incluido en los planes Estudio.
desktop-billing-cap-link-sharing = Compartir por enlace requiere un plan de pago.
desktop-billing-cap-live-collaboration = La colaboración en directo requiere un plan de pago.

# web : a11y (accessibility, phase 7)
web-a11y-aller-contenu = Saltar al contenido
web-a11y-editeur-note = Editor de notas
web-a11y-plan-note = Esquema de la nota
web-a11y-texte-note = Texto de la nota
web-a11y-page = Página { $n }
web-a11y-page-courante = (página actual)
web-a11y-page-pdf = (página PDF)
web-a11y-page-signet = (con marcador)
web-a11y-aller-page = Mostrar esta página
web-a11y-traits =
    { $n ->
        [one] { $n } trazo manuscrito.
       *[other] { $n } trazos manuscritos.
    }
web-a11y-ecriture-reconnue = Escritura reconocida:
web-a11y-ecriture-non-reconnue = Escritura aún no reconocida (Configuración → Escritura y dibujo → Reconocimiento).
web-a11y-ajouter-bloc-texte = Añadir un cuadro de texto
web-a11y-bloc-texte-ajoute = Cuadro de texto añadido: escribe tu texto, Esc para terminar.
web-a11y-modifier = Editar
web-a11y-modifier-bloc = Editar — { $text }
web-a11y-objets-page = Objetos de la página
web-a11y-objet-texte = Cuadro de texto: { $text }
web-a11y-objet-image = Imagen
web-a11y-objet-forme = Forma
web-a11y-objet-formule = Fórmula: { $latex }
web-a11y-objet-tableau = Tabla
web-a11y-objet-enregistrement = Grabación de audio
web-a11y-objet-selectionne = Objeto seleccionado en el lienzo.
web-a11y-sans-titre = Sin título
web-a11y-resume-note = Nota «{ $title }», { $pages ->
        [one] { $pages } página
       *[other] { $pages } páginas
    }, página { $page } mostrada; { $strokes ->
        [one] { $strokes } trazo
       *[other] { $strokes } trazos
    }, { $objects ->
        [one] { $objects } objeto
       *[other] { $objects } objetos
    }. Pulsa Tab para ir al esquema de la nota, que lee el texto y enumera los objetos.
web-a11y-synchronisation = Sincronización: { $status }
web-a11y-synchronisation-erreur = Error de sincronización: { $error }
web-a11y-enregistrement-demarre = Grabación iniciada
web-a11y-enregistrement-pause = Grabación en pausa
web-a11y-enregistrement-arrete = Grabación detenida
web-a11y-raccourcis-clavier = Atajos de teclado
web-a11y-raccourcis-general = General
web-a11y-raccourcis-editeur = Editor
web-a11y-raccourcis-audio = Audio
web-a11y-raccourcis-lettres-canevas = Los atajos de una sola letra (herramientas) solo funcionan cuando el lienzo tiene el foco.
web-a11y-raccourci-nouvelle-note = Nueva nota
web-a11y-raccourci-ouvrir-note = Abrir una nota
web-a11y-raccourci-rechercher = Buscar (biblioteca o nota)
web-a11y-raccourci-reglages = Configuración
web-a11y-raccourci-aide = Esta lista de atajos
web-a11y-raccourci-echap = Cerrar el cuadro de diálogo, el menú o la selección
web-a11y-raccourci-tab = Ir al control siguiente o anterior
web-a11y-raccourci-fleches-barres = Moverse por una barra de herramientas o un menú
web-a11y-raccourci-annuler = Deshacer · rehacer
web-a11y-raccourci-tout-selectionner = Seleccionar todo en la página
web-a11y-raccourci-copier = Copiar · cortar · pegar
web-a11y-raccourci-dupliquer = Duplicar la selección
web-a11y-raccourci-grouper = Agrupar · desagrupar
web-a11y-raccourci-outil-numero = Elegir una herramienta de la caja por su posición
web-a11y-raccourci-zoom = Acercar · alejar · 100 %
web-a11y-raccourci-imprimer = Imprimir · presentar
web-a11y-raccourci-pages = Página anterior · siguiente
web-a11y-raccourci-defiler = Desplazar la nota (lienzo)
web-a11y-raccourci-supprimer = Eliminar la selección
web-a11y-raccourci-espace = Mantener pulsado para mover la vista
web-a11y-raccourci-lettres = Herramientas: bolígrafo, rotulador, borrador, texto…
web-a11y-raccourci-enregistrer = Iniciar · detener la grabación
web-a11y-raccourci-lecture = Reproducir · pausa
web-a11y-raccourci-sauter = Retroceder · avanzar 10 s
web-a11y-touche-echap = Esc
web-a11y-touche-espace = Espacio
web-a11y-touche-suppr = Supr
web-a11y-touches-pages = Re Pág · Av Pág

## Coquille de bureau : reconnaissance, étude, bibliothèque, audio
desktop-recognize-langue-globale = Idioma global
desktop-recognize-ecriture-reconnaissance = Escritura a mano y reconocimiento
desktop-recognize-reconnaissance-ecriture-n-pas-incluse = El reconocimiento de escritura a mano no está incluido en esta versión.
desktop-recognize-aucun-moteur-ecriture-telechargez-modele = No hay motor de escritura a mano: descarga el modelo PP-OCRv5 a continuación.
desktop-recognize-langue-ecriture = IDIOMA DE ESCRITURA
desktop-recognize-defaut = Predeterminado
desktop-recognize-convertir-formules-latex = Convertir fórmulas a LaTeX
desktop-recognize-indexer-ecriture-documents = Indexar escritura a mano y documentos
desktop-recognize-indexation-tourne-repos-rend-ecriture = La indexación se ejecuta cuando la app está inactiva y permite buscar en la escritura a mano, los PDF escaneados y las imágenes.
desktop-recognize-modeles = MODELOS
desktop-recognize-telecharges-demande-cache-encre-jamais = Se descargan bajo demanda en la caché de Dowze Note; nunca se incluyen con la app.
desktop-recognize-installe = Instalado
desktop-recognize-modele-installe = Modelo instalado.
desktop-recognize-nouveau-graphe = Nueva gráfica
desktop-recognize-modifier-graphe = Editar gráfica
desktop-recognize-fonctions = FUNCIONES
desktop-recognize-bornes = RANGOS
desktop-recognize-axe-x-automatique = Eje x automático
desktop-recognize-x = x desde / hasta
desktop-recognize-axe-y-automatique = Eje y automático
desktop-recognize-y = y desde / hasta
desktop-recognize-affichage = VISUALIZACIÓN
desktop-recognize-courbes-seules-sans-axes = Solo curvas (sin ejes)
desktop-recognize-axe-x = eje x
desktop-recognize-etiquette = etiqueta
desktop-recognize-axe-y = eje y
desktop-recognize-apercu = VISTA PREVIA
desktop-recognize-apercu-graphe = Vista previa de la gráfica
desktop-recognize-points-remarquables = PUNTOS CLAVE
desktop-learn-passez-offre-superieure-continuer = Mejora tu plan para continuar.
desktop-learn-fonction-non-incluse-offre = No está incluido en tu plan.
desktop-learn-fermer-etude = Cerrar estudio
desktop-learn-fonctions-etude-ia-passent-serveur = Las funciones de estudio con IA pasan por el servidor de Dowze Note. Indica su dirección en Configuración › Sincronización.
desktop-learn-ouvrir-reglages = Abrir configuración
desktop-learn-bonne-reponse = , respuesta correcta
desktop-learn-reponse-incorrecte = , respuesta incorrecta
desktop-learn-explication-cours = Explicando…
desktop-learn-explication = EXPLICACIÓN
desktop-learn-precedent = Anterior
desktop-learn-continuer = Continuar
desktop-learn-parfait = ¡Perfecto!
desktop-learn-bien-joue = ¡Bien hecho!
desktop-learn-continuez-reviser = Sigue estudiando
desktop-learn-resume-note-ses-points-cles = Un resumen de la nota, sus puntos clave y las tareas pendientes.
desktop-learn-points-cles = PUNTOS CLAVE
desktop-learn-faire = POR HACER
desktop-learn-questions-choix-multiple-vous-tester = Preguntas de opción múltiple para ponerte a prueba (al menos 250 palabras).
desktop-learn-fiches-recto-verso-generees-depuis = Tarjetas de dos caras generadas a partir de la nota y añadidas a sus tarjetas de estudio.
desktop-learn-ouvrir-cartes-etude = Abrir tarjetas de estudio
desktop-learn-reunit-notes-transcription-enregistrement-notes = Combina tus notas y la transcripción de la grabación en notas completas; tu propio texto queda en negrita.
desktop-learn-completer = Completar
desktop-learn-discuter-avec-notes = Chatea con tus notas
desktop-learn-posez-question-note-toute-bibliotheque = Haz una pregunta sobre esta nota o toda tu biblioteca.
desktop-learn-cours = En curso…
desktop-learn-renvoyer = Reenviar
desktop-learn-discussion = Chat
desktop-learn-conversations = Conversaciones
desktop-learn-fermer-discussion = Cerrar chat
desktop-learn-discussion-passe-serveur-encre-indiquez = El chat pasa por el servidor de Dowze Note. Indica su dirección en Configuración › Sincronización.
desktop-learn-aucune-conversation = No hay conversaciones.
desktop-learn-supprimer-conversation = Eliminar conversación
desktop-learn-posez-question-toute-bibliotheque = Haz una pregunta sobre toda tu biblioteca.
desktop-learn-posez-question-note = Haz una pregunta sobre esta nota.
desktop-learn-assistant-repond-partir-notes-demande = El asistente responde a partir de tus notas y te pide permiso antes de actuar.
desktop-learn-limite-usage-ia-atteinte = Límite de uso de IA alcanzado
desktop-learn-quota-discussions-epuise-periode = Has agotado tu cuota de chat de este período.
desktop-learn-envoi-cours = , subiendo
desktop-learn-echec = , error
desktop-learn-envoi = Enviando…
desktop-learn-joindre-image-4-plus = Adjuntar una imagen (hasta 4)
desktop-learn-limite-usage-atteinte = Límite de uso alcanzado
desktop-learn-demandez-notes = Pregunta a tus notas…
desktop-learn-arreter-reponse = Detener la respuesta
desktop-library-modifier-dossier = Editar carpeta…
desktop-library-inserer-dossier = Insertar una carpeta
desktop-library-inserer-sujet = Insertar una asignatura
desktop-library-barre-laterale-bibliotheque = Barra lateral de la biblioteca
desktop-library-favorite = , favorita
desktop-library-deplacer-vers = Mover a…
desktop-library-exporter = Exportar…
desktop-library-terminer-selection = Terminar selección
desktop-library-discuter-avec-toute-bibliotheque = Chatea con toda tu biblioteca
desktop-library-nouvelle-note-avec-enregistrement = Nueva nota con grabación
desktop-library-nouveau = Nuevo
desktop-library-nouvelle-note-depuis-modele = Nueva nota desde una plantilla…
desktop-library-importer-fichier = Importar un archivo
desktop-library-notes-sont-supprimees-definitivement-apres = Las notas se eliminan definitivamente tras 30 días.
desktop-library-vider-corbeille = Vaciar papelera
desktop-library-dossiers = CARPETAS
desktop-library-aucune-note-selectionnee = No hay notas seleccionadas
desktop-library-tout-deselectionner = Deseleccionar todo
desktop-library-ordre-croissant = Ascendente
desktop-library-ordre-decroissant = Descendente
desktop-audio-extra-niveau-micro = Nivel del micrófono
desktop-audio-extra-niveau-son-ordinateur = Nivel del audio del ordenador
desktop-audio-extra-enregistrer = GRABAR
desktop-audio-extra-micro = Micrófono
desktop-audio-extra-son-ordinateur = Audio del ordenador
desktop-audio-extra-visioconference-video = Videollamada, vídeo
desktop-audio-extra-micro-ordinateur = Micrófono + ordenador
desktop-audio-extra-reunion-voix-celle-autres = Reunión: tu voz y la de los demás
desktop-audio-extra-acces-son-ordinateur-refuse = Se denegó el acceso al audio del ordenador.
desktop-audio-extra-ouvrir-reglages-systeme = Abrir Ajustes del Sistema
desktop-audio-extra-sources = FUENTES
desktop-audio-extra-ordinateur = Ordenador
desktop-audio-extra-gain-micro = Ganancia del micrófono
desktop-audio-extra-gain-ordinateur = Ganancia del ordenador
desktop-audio-extra-gain-son-ordinateur = Ganancia del audio del ordenador
desktop-audio-extra-j-utilise-ecouteurs = Uso auriculares
desktop-audio-extra-voix-n-jamais-attenuee = Tu voz nunca se atenúa.
desktop-audio-extra-sans-ecouteurs-micro-attenue-quand = Sin auriculares, el micrófono se atenúa mientras el ordenador reproduce sonido (evita el eco).
desktop-audio-extra-pret = , listo
desktop-audio-extra-equilibre = equilibrado
desktop-audio-extra-precis = preciso
desktop-audio-extra-pret-utilise = Listo · en uso
desktop-audio-extra-modeles-transcription = Modelos de transcripción
desktop-audio-extra-transcription-se-fait-cet-ordinateur = La transcripción se realiza en este ordenador. Los modelos se descargan la primera vez que se usan en la caché de Dowze Note (nunca se envían a ningún sitio); cuanto más grande es el modelo, más preciso y lento es.
desktop-audio-extra-transcrit = Transcrito
desktop-audio-extra-transcription-indisponible-version = La transcripción no está disponible en esta versión.
desktop-audio-extra-modeles = Modelos…
desktop-audio-extra-pas-moteur-cet-appareil-transcription = No hay motor en este dispositivo: la transcripción pasa por el servidor.
desktop-audio-extra-direct = EN DIRECTO
desktop-audio-extra-transcription-direct-interrompue = Transcripción en directo detenida
desktop-audio-extra-aucun-passage-trouve = No se encontró ningún fragmento.
desktop-audio-extra-aucun-enregistrement-transcrire-note = No hay grabaciones que transcribir en esta nota.
desktop-audio-extra-relancer = Reintentar
desktop-settings-language = Idioma
desktop-settings-language-hint = El idioma de la interfaz se aplica de inmediato a todas las ventanas.

## Bureau : application, éditeur, calendrier, abonnement
desktop-app-outils-boite = Herramientas de la caja
desktop-app-outils-masques = HERRAMIENTAS OCULTAS
desktop-app-titre-dossier = Título de la carpeta
desktop-app-emoji = Emoji
desktop-app-facultatif-remplace-couleur = (opcional, sustituye al color)
desktop-app-papier-format = Papel y tamaño
desktop-app-page-courante = Página actual
desktop-app-passer-tableau-blanc = ¿Cambiar a pizarra?
desktop-app-contenu-suivra-marges-limites-pages = El contenido seguirá los márgenes y bordes de las páginas. Lo que quede fuera se ocultará, pero se podrá recuperar.
desktop-app-limites-page-disparaissent-contenu-peut = Los bordes de página desaparecen. El contenido puede reorganizarse ligeramente; no se pierde nada.
desktop-app-note-devient-surface-infinie = La nota se convierte en un lienzo infinito.
desktop-app-glissez-poignee-reordonner-dupliquez-stylo = Arrastra el tirador para reordenar. Duplica un bolígrafo para tener dos ajustes; oculta las herramientas que casi no usas. ⌘1…⌘9 siguen este orden.
desktop-app-pdf = PDF
desktop-app-note-encre-notability-ntb = Nota de Dowze Note / Notability (.ntb)
desktop-app-images-png = Imágenes PNG
desktop-app-images-jpeg = Imágenes JPEG
desktop-app-texte-note-zones-corps-tableaux = Texto de la nota (cuadros, cuerpo, tablas, fórmulas)
desktop-app-markdown = Markdown
desktop-app-rtf = RTF
desktop-app-rechercher-note = Buscar una nota…
desktop-app-ouvrir-ici = Abrir aquí
desktop-app-ajouter-page-depuis-modele = Añadir una página desde una plantilla
desktop-app-format-celui-reglages = Tamaño: el de Configuración
desktop-app-connexion-reussie = Conectado
desktop-app-demande-refusee = Solicitud rechazada
desktop-app-application-non-verifiee-n-autorisez = App no verificada: permítela solo si confías en ella.
desktop-app-creer-notes-accorde = Crear notas (concedido)
desktop-app-ne-pourra-rien-creer-modifier = No podrá crear, editar ni eliminar nada
desktop-app-autoriser-aussi-creation-notes = Permitir también crear notas
desktop-app-annuler-revenir-arriere = Cancelar y volver
desktop-app-signalement-aide-ameliorer-reponses-ia = Tu informe ayuda a mejorar las respuestas de la IA. Se envía un extracto de la respuesta para su revisión.
desktop-app-motif = MOTIVO
desktop-app-commentaire-facultatif = Comentario (opcional)
desktop-app-importer-video-youtube = Importar un vídeo de YouTube
desktop-app-encre-cree-note-avec-transcription = Dowze Note crea una nota con la transcripción del vídeo con marcas de tiempo (si hay subtítulos disponibles).
desktop-app-https-www-youtube-com-watch = https://www.youtube.com/watch?v=…
desktop-app-importer = Importar
desktop-app-audio-transcription = Audio y transcripción
desktop-app-ia-apps-ia = IA y apps de IA
desktop-app-afficher-bibliotheque-cote-editeur = Mostrar la biblioteca junto al editor
desktop-app-francais = Français
desktop-app-english = English
desktop-app-reconnaissance-formes-tracer-puis-maintenir = Reconocimiento de formas (dibuja y mantén)
desktop-app-ecrire-avec-souris-trackpad-sinon = Escribir con el ratón o el trackpad (si no: desplazar)
desktop-app-titre-defaut-date = Título predeterminado con fecha
desktop-app-tri = Orden
desktop-app-archive = Archivo
desktop-app-toute-bibliotheque-fichier-zip-notes = Toda tu biblioteca en un archivo .zip (notas .ntb, carpetas, grabaciones, repasos), restaurable aquí o en otro dispositivo. Una nota que ya existe se restaura como copia.
desktop-app-audio-indisponible-cet-ordinateur = El audio no está disponible en este ordenador.
desktop-app-transcription = TRANSCRIPCIÓN
desktop-app-sous-titres-direct-pendant-enregistrement = Subtítulos en directo durante la grabación
desktop-app-modeles-telecharges-premier-usage-cache = Modelos (se descargan la primera vez en la caché de Dowze Note)
desktop-app-desactivee-defaut-notes-restent-cet = Desactivada por defecto: tus notas se quedan en este dispositivo hasta que configures un servidor.
desktop-app-adresse-serveur = Dirección del servidor
desktop-app-wss-serveur-exemple-v1-sync = wss://servidor.ejemplo/v1/sync (vacío = desactivada)
desktop-app-jeton = Token
desktop-app-presents-note = En esta nota ahora
desktop-app-demarrage = Inicio
desktop-app-ouvrir-encre-ouverture-session = Abrir Dowze Note al iniciar sesión
desktop-app-icone-barre-menus-reunions-enregistrement = Icono en la barra de menús (reuniones, grabación)
desktop-app-sans-icone-encre-ne-s = Sin el icono, Dowze Note no se abre al iniciar sesión y se cierra con su última ventana.
desktop-app-garder-ordinateur-eveille-pendant-enregistrement = Mantener el ordenador activo durante la grabación
desktop-app-mises-jour = Actualizaciones
desktop-app-canal = Canal
desktop-app-stable = Estable
desktop-app-beta = Beta
desktop-app-rechercher-mises-jour = Buscar actualizaciones
desktop-app-redemarrer-mettre-jour = Reiniciar para actualizar
desktop-app-services-systeme-inactifs-session-captures = Los servicios del sistema están desactivados en esta sesión (capturas o pruebas).
desktop-app-ia = IA
desktop-app-fonctions-ia-passent-serveur-encre = Las funciones de IA pasan por el servidor de Dowze Note: indica su dirección en Sincronización.
desktop-app-apps-ia = Apps de IA
desktop-app-apps-ia-peuvent-chercher-lire = Las apps de IA pueden buscar y leer tus notas, sin modificarlas.
desktop-app-revoquer = Revocar
desktop-app-aucune-app-connectee = No hay apps conectadas.
desktop-app-autoriser-app-lien-encre-mcp = Autorizar una app (enlace dowze-note://mcp-consent…)
desktop-app-encre-mcp-consent-request-id = dowze-note://mcp-consent?request_id=…
desktop-app-afficher-notes-supprimees = Mostrar notas eliminadas
desktop-app-prise-notes-manuscrites-icones-lucide = Toma de notas a mano. Iconos Lucide (licencia ISC).
desktop-app-fichier = Archivo
desktop-app-imprimer = Imprimir…
desktop-app-exporter-pages-images = Exportar páginas como imágenes…
desktop-app-importer-video-youtube-2 = Importar un vídeo de YouTube…
desktop-app-convertir-document-office-serveur = Convertir un documento de Office (servidor)…
desktop-app-reglages = Configuración…
desktop-app-fermer-fenetre = Cerrar ventana
desktop-app-edition = Edición
desktop-app-taille-reelle = Tamaño real
desktop-app-etude-ia = Estudio (IA)
desktop-app-basculer-clair-sombre = Alternar claro / oscuro
desktop-app-propos-encre = Acerca de Dowze Note
desktop-app-retourner-note = Volver a la nota
desktop-app-enregistrement-cours = Hay una grabación en curso
desktop-app-enregistrement-sera-arrete-sauvegarde-sa = La grabación se detendrá y se guardará en su nota antes de cerrar la ventana.
desktop-app-continuer-enregistrement = Seguir grabando
desktop-app-arreter-fermer = Detener y cerrar
desktop-editor-retirer-plateau = Quitar de la bandeja
desktop-editor-autres-outils = Más herramientas
desktop-editor-roue-chromatique-teinte-saturation = Rueda de color: tono y saturación
desktop-editor-luminosite = Brillo
desktop-editor-roue = Rueda
desktop-editor-pipette-prendre-couleur-page = Cuentagotas: toma un color de la página
desktop-editor-palette-14-teintes-5-nuances = Paleta: 14 tonos × 5 matices
desktop-editor-code-hexadecimal = Código hexadecimal
desktop-editor-ajouter-plateau = Añadir a la bandeja
desktop-editor-cotes-polygone = Lados del polígono
desktop-editor-moins-cotes = Menos lados
desktop-editor-plus-cotes = Más lados
desktop-editor-image-cours-telechargement = Imagen descargándose
desktop-editor-chargement-page = Cargando página…
desktop-editor-telechargement-image = Descargando imagen…
desktop-editor-g = N
desktop-editor-i = K
desktop-editor-s = S
desktop-editor-b = S̶
desktop-editor-ligne = +fila
desktop-editor-ajouter-ligne-dessous = Añadir una fila debajo
desktop-editor-col = +col.
desktop-editor-ajouter-colonne-droite = Añadir una columna a la derecha
desktop-editor-ligne-2 = −fila
desktop-editor-col-2 = −col.
desktop-editor-ligne-tete = Fila de encabezado
desktop-editor-avec-signet = , con marcador
desktop-editor-monter-page = Subir página
desktop-editor-descendre-page = Bajar página
desktop-editor-dupliquer-page = Duplicar página
desktop-editor-pivoter-page = Girar página
desktop-editor-enregistrement-cours-ecriture = Guardando la grabación
desktop-editor-enregistrer-audio-r = Grabar audio (⌘R)
desktop-editor-mettre-pause-espace = Pausa (Espacio)
desktop-editor-lire-audio-espace = Reproducir audio (Espacio)
desktop-editor-telechargement-enregistrement = Descargando grabación…
desktop-editor-mettre-pause = Pausa
desktop-editor-lire-audio = Reproducir audio
desktop-editor-vitesse = VELOCIDAD
desktop-editor-0-7 = 0,7×
desktop-editor-normale = Normal
desktop-editor-1-25 = 1,25×
desktop-editor-1-5 = 1,5×
desktop-editor-2 = 2×
desktop-editor-reglage-son = SONIDO
desktop-editor-amplification-voix = Realce de voz
desktop-editor-egaliseur-neutre = Ecualizador plano
desktop-editor-microphone = MICRÓFONO
desktop-editor-aucun-enregistrement-bouton-enregistrer-barre = No hay grabaciones. El botón Grabar de la barra superior capta el sonido mientras escribes; tu tinta se sincronizará con él.
desktop-editor-monter = Subir
desktop-editor-descendre = Bajar
desktop-editor-modifier-extrait = Editar fragmento
desktop-editor-rogner-faites-glisser-debut-fin = Recortar: arrastra el inicio y el final.
desktop-editor-debut = Inicio
desktop-editor-debut-extrait = Inicio del fragmento
desktop-editor-fin = Final
desktop-editor-fin-extrait = Final del fragmento
desktop-editor-scinder-ici = Dividir aquí
desktop-editor-exporter-ogg = Exportar OGG
desktop-editor-wav = WAV
desktop-editor-m4a = M4A
desktop-editor-fusionner-enregistrements = Combinar grabaciones
desktop-editor-enregistrement-commence = La grabación empieza en
desktop-editor-demarrer-maintenant = Empezar ahora
desktop-editor-terminee = terminado
desktop-editor-seance-terminee-cartes-reviendront-leur = Sesión terminada. Las tarjetas volverán cuando toque repasarlas.
desktop-editor-arreter-seance = Terminar sesión
desktop-editor-paquets = MAZOS
desktop-editor-aucun-paquet-creez-importez-fichier = No hay mazos. Crea uno o importa un archivo TXT, CSV o Anki (.apkg).
desktop-editor-exporter-csv = Exportar CSV…
desktop-editor-reviser-paquet = Repasar este mazo
desktop-editor-cartes = TARJETAS
desktop-editor-recto-terme-question = Anverso (término, pregunta)
desktop-editor-verso-definition-reponse = Reverso (definición, respuesta)
desktop-editor-barre-superieure-note = Barra superior de la nota
desktop-editor-local = Local
desktop-editor-changer-note-k = Cambiar de nota (⌘K)
desktop-editor-vue-partagee-deux-notes = Vista dividida (dos notas)
desktop-editor-intervertir-notes = Intercambiar notas
desktop-editor-mode-concentration = Modo concentración (⌘.)
desktop-editor-statistiques-rendu = Estadísticas de renderizado
desktop-editor-partager-bientot-disponible = Compartir (próximamente)
desktop-editor-lecture-seule-acces-ecriture-note = Solo lectura: se retiró el acceso de escritura a esta nota. Puedes leerla, recorrerla y copiarla.
desktop-editor-separateur-vue-partagee = Separador de la vista dividida
desktop-editor-navigateur-pages = Navegador de páginas
desktop-editor-page = Página
desktop-editor-menu-selection = Menú de selección
desktop-editor-convertir-latex = Convertir a LaTeX
desktop-editor-convertir-graphe = Convertir en gráfica
desktop-editor-recolorer = Cambiar color
desktop-editor-https = https://…
desktop-editor-adresse-lien = Dirección del enlace
desktop-editor-texte-affiche = Texto mostrado
desktop-editor-texte-lien = Texto del enlace
desktop-editor-tout = Todo
desktop-editor-nouvelle-formule = Nueva fórmula
desktop-editor-latex-apercu-direct-page = LaTeX (vista previa en directo en la página)
desktop-editor-source-latex-formule = Código LaTeX de la fórmula
desktop-editor-moins-lignes = Menos filas
desktop-editor-plus-lignes = Más filas
desktop-editor-colonnes = Columnas
desktop-editor-moins-colonnes = Menos columnas
desktop-editor-plus-colonnes = Más columnas
desktop-editor-inserer-tableau = Insertar tabla
desktop-editor-quitter-concentration-echap = Salir del modo concentración (Esc)
desktop-editor-pipette-cliquez-couleur-prendre-echap = Cuentagotas: haz clic en el color que quieras tomar (Esc para cancelar)
desktop-editor-document-pdf = Documento PDF…
desktop-editor-image = Imagen…
desktop-editor-graphe = Gráfica…
desktop-editor-tableau = Tabla…
desktop-editor-formule = Fórmula…
desktop-editor-image-encre = Imagen a tinta…
desktop-editor-page-depuis-modele = Página desde una plantilla…
desktop-editor-autocollant = Pegatina…
desktop-editor-reinitialiser-0 = Restablecer (⌘0)
desktop-editor-langue-ecriture = Idioma de escritura…
desktop-editor-disposition = DISEÑO
desktop-editor-completer-mes-notes-ia = Completar mis notas (IA)
desktop-editor-imprimer-p = Imprimir… (⌘P)
desktop-editor-recopie-note-gauche = Duplicar pantalla: nota izquierda
desktop-editor-recopie-note-droite = Duplicar pantalla: nota derecha
desktop-editor-reglages-application = Configuración de la app
desktop-calendar-ne-plus-me-prevenir-cet = No avisarme de este evento
desktop-calendar-me-prevenir-avant-cet-evenement = Avisarme antes de este evento
desktop-calendar-options-calendrier = Opciones del calendario
desktop-calendar-plus-rien-prevu-aujourd-hui = No hay nada más previsto hoy.
desktop-calendar-importer-syllabus = Importar un programa de curso
desktop-calendar-mettre-jour-evenements = Actualizar eventos…
desktop-calendar-cours-examens = Cursos y exámenes…
desktop-calendar-ajouter-evenement = Añadir un evento…
desktop-calendar-connecter-calendrier = Conectar un calendario…
desktop-calendar-note-cours-reunion-rappel-moment = Una nota por clase o reunión, y un aviso cuando sea hora de grabar.
desktop-calendar-microsoft-outlook = Microsoft Outlook
desktop-calendar-google-microsoft-passent-serveur-encre = Google y Microsoft pasan por tu servidor de Dowze Note: configúralo en Configuración ▸ Sincronización.
desktop-calendar-lien-ics = ENLACE ICS
desktop-calendar-https-calendrier-ics = https://…/calendario.ics
desktop-calendar-cours-chimie-reunion-equipe = Clase de química, reunión de equipo…
desktop-calendar-se-repete-chaque-semaine = Se repite cada semana
desktop-calendar-date-aaaa-mm-jj = Fecha (AAAA-MM-DD)
desktop-calendar-jours = Días
desktop-calendar-heure-hh-mm = Hora (HH:MM)
desktop-calendar-duree-minutes = Duración (minutos)
desktop-calendar-mettre-jour-evenements-2 = Actualizar eventos
desktop-calendar-choisissez-evenements-qui-apparaissent-venir = Elige qué eventos aparecen en “Próximamente” y cuáles te avisan.
desktop-calendar-aucun-evenement-instant = Aún no hay eventos.
desktop-calendar-prevenir = Avisar
desktop-calendar-supprimer-evenement = Eliminar evento
desktop-calendar-enregistrer-modifications = Guardar cambios
desktop-calendar-cours-examens-2 = Cursos y exámenes
desktop-calendar-aucun-cours-ajoutez-importez-syllabus = No hay cursos. Añade uno o importa un programa de curso.
desktop-calendar-ouvrir-dossier = Abrir carpeta
desktop-calendar-creer-dossier = Crear carpeta
desktop-calendar-supprimer-cours = Eliminar curso
desktop-calendar-ajouter-examen = Añadir un examen
desktop-calendar-ajouter-seances = Añadir sesiones
desktop-calendar-modifier-date = Editar fecha
desktop-calendar-ajouter-date = Añadir una fecha
desktop-calendar-partiel-rendu-devoir = Parcial, entrega de trabajo…
desktop-calendar-heure-facultative = Hora (opcional)
desktop-calendar-hh-mm = HH:MM
desktop-calendar-modifier-seances = Editar sesiones
desktop-calendar-cours-magistral-td = Clase magistral, prácticas…
desktop-calendar-debut-hh-mm = Inicio (HH:MM)
desktop-calendar-fin-hh-mm = Fin (HH:MM)
desktop-calendar-lieu-facultatif = Lugar (opcional)
desktop-calendar-verifier-cours = Revisar el curso
desktop-calendar-import-syllabus = Importación del programa de curso
desktop-calendar-seances = SESIONES
desktop-calendar-ajouter-seance = Añadir una sesión
desktop-calendar-dates = FECHAS
desktop-calendar-cours-n-pas-pu-etre = No se pudo añadir el curso. Inténtalo de nuevo.
desktop-calendar-ajout = Añadiendo…
desktop-calendar-encre-rappel = Dowze Note — aviso
desktop-calendar-enregistrez-sa-note = Grábalo en su nota.
desktop-billing-conseillee = Recomendado
desktop-billing-offre = Tu plan
desktop-billing-offre-geree-organisation-contactez-son = Tu plan lo gestiona tu organización: contacta con su administrador para mejorarlo.
desktop-billing-paiement-s-ouvre-navigateur-paiement = El pago se abre en tu navegador (pago seguro). Después vuelves a Dowze Note automáticamente.
desktop-billing-connectez-compte-encre-reglages-synchronisation = Conecta tu cuenta de Dowze Note (Configuración ▸ Sincronización) para cambiar de plan.
desktop-billing-toujours-cours-paiement-bien-recu = Aún en curso: hemos recibido tu pago, la activación puede tardar un minuto.
desktop-billing-instant-nous-confirmons-paiement = Un momento, estamos confirmando tu pago.
desktop-billing-abonnement-lie-compte-encre-sans = Tu suscripción está vinculada a tu cuenta de Dowze Note. Sin cuenta (sin servidor en Configuración ▸ Sincronización), Dowze Note funciona en este dispositivo sin límite de notas; las funciones de IA y la sincronización requieren una cuenta.
desktop-billing-offre-actuelle = PLAN ACTUAL
desktop-billing-abonne = Suscrito
desktop-billing-allez-plus-loin-avec-notes = Saca más partido a tus notas
desktop-billing-notes-illimitees-synchronisation-resumes-quiz = Notas ilimitadas, sincronización, resúmenes, cuestionarios y transcripción, según el plan.
desktop-billing-code-essai = CÓDIGO O PRUEBA
desktop-billing-actualiser-mes-droits = Actualizar mi plan
desktop-billing-questions-frequentes = Preguntas frecuentes
desktop-billing-abonnement-suit-compte-encre-connectez = • Tu suscripción va con tu cuenta de Dowze Note: inicia sesión con la misma cuenta en tus otros dispositivos.
desktop-billing-vous-avez-paye-mais-offre = • ¿Has pagado pero tu plan no ha cambiado? Usa “Actualizar mi plan”; si no, contacta con el soporte.

## Bureau : textes avec valeurs (Tr.t1 / t2 / t3)
desktop-app-deplacer = Mover { $a }
desktop-app-dupliquer = Duplicar { $a }
desktop-app-masquer = Ocultar { $a }
desktop-app-ajouter = Añadir { $a }
desktop-app-papier = Papel { $a }
desktop-app-exporter = Exportar “{ $a }”
desktop-app-ouverte = { " " }· abierta
desktop-app-modele = Plantilla { $a }, { $b }
desktop-app-connecter-encre = Conectar { $a } a Dowze Note
desktop-app-pourra = { $a } PODRÁ:
desktop-app-autoriser = Permitir { $a }
desktop-app-retournez-continuer = Vuelve a { $a } para continuar.
desktop-app-modification = Modificación
desktop-app-creation = Creación
desktop-app-modification-s-attente-envoi = { $a } cambio(s) pendiente(s) de envío
desktop-app-serveur = Servidor: { $a }
desktop-app-usage-mois-ci = Uso este mes: { $a }
desktop-app-note-s-recuperables-pendant-30 = { $a } nota(s). Recuperables durante 30 días y después eliminadas definitivamente. Una nota recuperada vuelve a su carpeta o a “Sin clasificar”.
desktop-app-enregistrement-cours-2 = Grabación en curso en { $a }
desktop-app-enregistrement-cours-3 = Grabación en curso en “{ $a }” · { $b }
desktop-audio-extra-source-enregistrement = Fuente de grabación: { $a }
desktop-audio-extra-autorise = Permitido
desktop-audio-extra-refuse-autorisez-encre-reglages-systeme = Denegado: permite Dowze Note en Ajustes del Sistema
desktop-audio-extra-pas-encore-demande-systeme-demandera = Aún no solicitado: el sistema lo pedirá en la primera grabación
desktop-audio-extra-verifie-enregistrement-systeme-ne-permet = Se comprueba al grabar (el sistema no permite que las apps lo consulten)
desktop-audio-extra-indisponible-cet-ordinateur = No disponible en este ordenador
desktop-audio-extra-db = { $a } dB
desktop-audio-extra-telechargement = , descargando { $a } %
desktop-audio-extra-telechargement-2 = Descargando… { $a } %
desktop-audio-extra-telechargement-interrompu-reprise-possible = Descarga pausada al { $a } % (se puede reanudar)
desktop-audio-extra-supprimer-modele = Eliminar el modelo { $a }
desktop-audio-extra-langue-transcription = Idioma de transcripción: { $a }
desktop-audio-extra-telechargement-modele = Descargando modelo… { $a } %
desktop-audio-extra-transcription = Transcribiendo… { $a } %
desktop-audio-extra-modele = Modelo: { $a }
desktop-audio-extra-lire-passage = Reproducir desde { $a }: { $b }
desktop-audio-extra-sous-titres-direct = Subtítulos en directo: { $a }
desktop-billing-mensuel = Mensual
desktop-billing-annuel = Anual
desktop-billing-choisir = Elegir { $a }
desktop-calendar-connecte = Conectado a { $a }
desktop-calendar-ajoute-vous = { " " }· añadido por ti
desktop-calendar-supprimer = Eliminar “{ $a }”
desktop-calendar-examen = Examen
desktop-calendar-termine = { " " }· terminado
desktop-calendar-modifier = Editar “{ $a }”
desktop-calendar-retirer = Quitar “{ $a }”
desktop-editor-style-favori = Estilo favorito { $a }
desktop-editor-couleur-recente = Color reciente { $a }
desktop-editor-teinte-nuance = Tono { $a }, matiz { $b }
desktop-editor-page-note = Página { $a } de la nota
desktop-editor-taille = Tamaño { $a }
desktop-editor-page-2 = Página { $a }
desktop-editor-arreter-enregistrement = Detener la grabación, { $a }
desktop-editor-vitesse-2 = Velocidad { $a }
desktop-editor-pause = En pausa ·{ " " }
desktop-editor-enregistrement = Grabando ·{ " " }
desktop-editor-graves = Graves
desktop-editor-bas-mediums = Medios bajos
desktop-editor-mediums = Medios
desktop-editor-aigus = Agudos
desktop-editor-brillance = Presencia
desktop-editor-microphone-2 = Micrófono { $a }
desktop-editor-enregistrement-commence-2 = La grabación empieza en { $a }
desktop-editor-restante-s = Quedan { $a }
desktop-editor-vue-s = { $a } vistas
desktop-editor-cartes-2 = { $a }, { $b } tarjetas
desktop-editor-carte-s = { $a } tarjeta(s)
desktop-editor-nouvelle-s = { $a } nuevas
desktop-editor-cours-apprentissage = { $a } en aprendizaje
desktop-editor-revoir = { $a } por repasar
desktop-editor-supprimer-carte = Eliminar la tarjeta { $a }
desktop-editor-modification-s-attente = , { $a } cambio(s) pendiente(s)
desktop-editor-synthese-quiz-fiches = Resumen, cuestionario, tarjetas
desktop-editor-etude-ia-serveur-non-configure = Estudio con IA: servidor no configurado
desktop-editor-discussion-serveur-non-configure = Chat: servidor no configurado
desktop-editor-fermer-onglet = Cerrar la pestaña { $a }
desktop-editor-zoom = Zoom { $a }
desktop-editor-convertir-texte-indisponible-version = Convertir en texto: no disponible en esta versión
desktop-editor-convertir-latex-indisponible-version = Convertir a LaTeX: no disponible en esta versión
desktop-editor-convertir-graphe-indisponible-version = Convertir en gráfica: no disponible en esta versión
desktop-editor-aucun-autocollant-selectionnez-traits-lasso = No hay pegatinas. Selecciona trazos con el lazo y elige “Guardar como pegatina”.
desktop-editor-autocollant-2 = Pegatina { $a }
desktop-learn-usage-ia = Uso de IA: { $a }
desktop-learn-question = Pregunta { $a } de { $b }
desktop-learn-score = Puntuación: { $a } %
desktop-learn-juste-s-fausse-s-passee = { $a } correctas · { $b } incorrectas · { $c } omitidas
desktop-learn-courte = Corto
desktop-learn-longue = Largo
desktop-learn-synthese = Resumen { $a }
desktop-learn-questions-pretes = { $a } preguntas listas
desktop-learn-paquet-fiches-ajoute-note-il = Mazo “{ $a }” ({ $b } tarjetas) añadido a la nota: llegará con la sincronización.
desktop-learn-fiches-generees-note-lecture-seule = { $a } tarjetas generadas (nota de solo lectura: no se añadieron).
desktop-learn-inserer-quand-meme = Insertar de todos modos
desktop-learn-vous = Tú: { $a }
desktop-learn-image-s-jointe-s = { $a } imagen(es) adjunta(s)
desktop-learn-interrompu = { " " }(detenido)
desktop-learn-assistant = Asistente: { $a }
desktop-learn-sources-note-s-citee-s = Fuentes: { $a } nota(s) citada(s)
desktop-learn-toute-bibliotheque = Toda la biblioteca
desktop-learn-retirer = Quitar { $a }
desktop-library-separateur = Separador { $a }
desktop-library-dossier-notes = Carpeta { $a }, { $b } notas
desktop-library-note = Nota { $a }, { $b }
desktop-library-supprimee-j-restants = Eliminada · quedan { $a } días
desktop-library-pages = { $a } páginas
desktop-library-page = { $a } página
desktop-library-menu-note = Menú de la nota { $a }
desktop-library-notes-selectionnees = { $a } notas seleccionadas
desktop-library-trier = Ordenar por { $a }
desktop-recognize-langue-globale-2 = Idioma global ({ $a })
desktop-recognize-non-reconnue-moteur = { " " }(no compatible con este motor)
desktop-recognize-langue-ecriture-note = Idioma de escritura de la nota: { $a }
desktop-recognize-langue-ecriture-2 = Idioma de escritura: { $a }
desktop-recognize-moteur-ecriture = Motor de escritura a mano: { $a }
desktop-recognize-mo = { $a } · { $b } MB
desktop-recognize-echec = Error: { $a }
desktop-recognize-telecharger = Descargar { $a }
desktop-recognize-taille-mo-enregistre-cache-encre = Tamaño: { $a } MB · se guarda en la caché de Dowze Note (se reutiliza después y se puede eliminar en Configuración).
desktop-recognize-telechargement-mo = Descargando… { $a } % ({ $b } / { $c } MB)
desktop-recognize-apercu-indisponible = Vista previa no disponible: { $a }
desktop-audio-extra-transcrit-2 = Transcrito · { $a }

## Bureau : messages produits par Rust (toasts, erreurs, dialogues)
desktop-audio-enregistrement-exporte = Grabación exportada
desktop-calendar-cours = CURSOS
desktop-calendar-examens-echeances = EXÁMENES Y PLAZOS
desktop-calendar-autres = OTROS
desktop-calendar-min = { $a } · en { $b } min
desktop-calendar-1-min = { $a } · en 1 min
desktop-calendar-commence-maintenant = { $a } · empieza ahora
desktop-calendar-cours-ajoute-calendrier = Curso añadido al calendario.
desktop-engines-copie-arrive = La copia está en camino…
desktop-engines-copies-creees-notes-synchronisees-arrivent = Copias creadas; las notas sincronizadas están en camino…
desktop-engines-importer-cartes = Importar tarjetas
desktop-engines-cartes-txt-csv-anki = Tarjetas (TXT, CSV, Anki)
desktop-engines-exporter-texte = Exportar texto
desktop-engines-exporter-pages-images = Exportar páginas como imágenes
desktop-engines-image-s-exportee-s = { $a } imagen(es) exportada(s) a { $b }
desktop-engines-images-ajoutees-pages = Imágenes añadidas como páginas
desktop-engines-images-importees-page-image = Imágenes importadas (una página por imagen)
desktop-engines-import-images-impossible = No se pudieron importar las imágenes
desktop-engines-export-bibliotheque-impossible = No se pudo exportar la biblioteca
desktop-engines-restaurer-archive = Restaurar un archivo
desktop-engines-archive-encre = Archivo de Dowze Note
desktop-engines-note-s-restauree-s = { $a } nota(s) restaurada(s)
desktop-engines-ignoree-s = , { $a } omitida(s)
desktop-engines-choisissez-abord-paquet = Elige primero un mazo
desktop-engines-exporter-cartes = Exportar tarjetas
desktop-learn-importee-note-arrive-synchronisation = “{ $a }” importado: la nota llegará con la sincronización.
desktop-learn-note-n-pas-encore-cet = esta nota aún no está en este dispositivo
desktop-learn-ouverture-impossible = No se pudo abrir: { $a }
desktop-learn-page-s-ajoutee-s-depuis = { $a } página(s) añadida(s) desde “{ $b }”
desktop-learn-importe-nouvelle-note = “{ $a }” importado como nota nueva
desktop-learn-creee-serveur-elle-arrive-synchronisation = “{ $a }” creada en el servidor: llegará con la sincronización
desktop-learn-ouvrez-abord-note = Abre primero una nota
desktop-learn-texte-transcriptions-reunis-notes-completes = Texto y transcripciones combinados en notas completas
desktop-learn-synthese-inseree-note-z-annuler = Resumen insertado en la nota (⌘Z para deshacer)
desktop-learn-copie-presse-papiers-markdown = Copiado al portapapeles (Markdown)
desktop-learn-joindre-images = Adjuntar imágenes
desktop-learn-images = Imágenes
desktop-learn-lecture-impossible = No se pudo leer: { $a }
desktop-learn-ouvrez-abord-note-qui-recevra = Abre primero la nota que recibirá el documento
desktop-learn-convertir-document-office-serveur = Convertir un documento de Office (servidor)
desktop-learn-conversion-serveur = Convirtiendo “{ $a }” en el servidor…
desktop-phase2-presentation-note-gauche-recopiee-autre = Presentación: la nota izquierda se duplica en la otra pantalla (Esc para detener).
desktop-phase2-ouvrez-seconde-note-vue-partagee = Abre una segunda nota (vista dividida) para duplicarla.
desktop-phase2-reponse-inattendue = respuesta inesperada
desktop-phase2-modele-applique = Plantilla “{ $a }” aplicada
desktop-phase2-enregistre-inserer-autocollant = “{ $a }” guardada (Insertar ▸ Pegatina)
desktop-phase2-trait-s-cree-s-partir = { $a } trazo(s) creado(s) a partir de la imagen
desktop-phase2-pipette-rien-lire-ici = Cuentagotas: no hay nada que leer aquí.
desktop-phase2-import-impossible = No se pudo importar “{ $a }”
desktop-phase2-fichier-s-importe-s = { $a } archivo(s) importado(s)
desktop-phase2-aucune-note = Ninguna nota
desktop-platform-pdf-illisible-impression = Este PDF no se puede leer para imprimirlo
desktop-platform-aucune-application-ne-sait-imprimer = Ninguna app puede imprimir PDF
desktop-platform-ouverture-code = abriendo { $a }: código { $b }
desktop-platform-ouverture = abriendo { $a }: { $b }
desktop-platform-lien-non-ouvert-schema-non = enlace no abierto (esquema no compatible): { $a }
desktop-platform-affichage = mostrando { $a }: { $b }
desktop-recognize-lecture-pdf-scannes-images-ecriture = Lee PDF escaneados e imágenes, y escritura a mano fuera de macOS (Apache-2.0).
desktop-recognize-formules-manuscrites-latex-mit = Fórmulas manuscritas → LaTeX (MIT).
desktop-recognize-lecture-secours-alphabet-latin-sans = Lector de respaldo, alfabeto latino sin acentos (MIT / Apache-2.0).
desktop-recognize-pages-ecriture-indexees-attente = Páginas de escritura indexadas: { $a }, en espera: { $b }
desktop-recognize-page-s-document-lire = { $a } página(s) de documento por leer
desktop-recognize-modele-installe-2 = Modelo { $a } instalado
desktop-recognize-telechargement-impossible = Error de descarga: { $a }
desktop-recognize-ecriture-convertie-texte = Escritura a mano convertida en texto
desktop-recognize-formule-convertie-latex = Fórmula convertida a LaTeX
desktop-recognize-graphe-place = Gráfica colocada
desktop-recognize-conversion-formules-manuscrites-latex-utilise = La conversión de fórmulas manuscritas a LaTeX usa el modelo Pix2Text MFR, que se descarga una sola vez. La conversión continúa en cuanto se instala.
desktop-sys-transcription-terminee = Transcripción terminada
desktop-sys-enregistrement-transcrit = Tu grabación está transcrita.
desktop-sys-transcrite = “{ $a }” está transcrita.
desktop-sys-arretez-enregistrement-avant-quitter = Detén la grabación antes de salir.
desktop-sys-arretez-enregistrement-avant-redemarrer-mettre = Detén la grabación antes de reiniciar para actualizar.
desktop-sys-desactivee-reglages-systeme = Desactivado en Ajustes del Sistema.
desktop-sys-autoriser-reglages-systeme-general-ouverture = Permítelo en Ajustes del Sistema ▸ General ▸ Ítems de inicio.
desktop-sys-indisponible = No disponible: { $a }
desktop-sys-mises-jour-gerees-hors-encre = Las actualizaciones se gestionan fuera de Dowze Note (versión de desarrollo o paquete del sistema).
desktop-sys-aucun-flux-mises-jour-configure = No hay ningún canal de actualizaciones configurado.
desktop-sys-pas-encore-verifie = Aún no comprobado.
desktop-sys-recherche-mises-jour = Buscando actualizaciones…
desktop-sys-encre-jour = Dowze Note está actualizado.
desktop-sys-telechargement-mise-jour = Descargando la actualización… { $a } %
desktop-sys-version-prete-redemarrer-installer = Versión { $a } lista: reinicia para instalarla.
desktop-sys-echec-mise-jour = Error de actualización: { $a }
desktop-sys-ouverture-session = Ítem de inicio: { $a }
desktop-text-sur = { $a } de { $b }
desktop-text-resultat-s = { $a } resultado(s)
desktop-transcribe-passage-trouve-enregistrement = Fragmento encontrado en la grabación en { $a }
desktop-transcribe-aucune-transcription-copier = No hay transcripción que copiar
desktop-transcribe-transcription-copiee = Transcripción copiada
desktop-app-supprimer-definitivement-notes = ¿Eliminar { $a } notas definitivamente?
desktop-app-supprimer-note = ¿Eliminar esta nota?
desktop-app-supprimer-notes = ¿Eliminar { $a } notas?
desktop-app-notes-restent-30-jours-supprimees = Las notas permanecen en “Eliminadas recientemente” durante 30 días.
desktop-app-supprimer = ¿Eliminar “{ $a }”?
desktop-app-dossier-ses-sous-dossiers-note = La carpeta, sus subcarpetas y { $a } nota(s) irán a “Eliminadas recientemente”.
desktop-app-deplacer-note-vers = Mover la nota a…
desktop-app-deplacer-notes-vers = Mover { $a } notas a…
desktop-app-toutes-notes-supprimees-seront-effacees = Todas las notas eliminadas se borrarán definitivamente.
desktop-app-inserer-image = Insertar una imagen
desktop-app-aucune-note-ouverte = No hay ninguna nota abierta
desktop-app-insertion-impossible = No se pudo insertar “{ $a }”
desktop-app-importer-encre = Importar a Dowze Note
desktop-app-documents-images = Documentos e imágenes
desktop-app-inserer-pdf-images-pages = Insertar un PDF o imágenes como páginas
desktop-app-pdf-images = PDF e imágenes
desktop-app-page-s = { $a } página(s)
desktop-app-import-note-compiler-avec-fonction = Importación de .note: compila con la función legacy-note
desktop-app-conversion-office-compiler-avec-fonction = Conversión de Office: compila con la función office (requiere LibreOffice)
desktop-app-note-importee = Nota importada
desktop-app-disposition-paginee-appliquee = Diseño con páginas aplicado
desktop-app-disposition-sans-pages-appliquee = Diseño sin páginas aplicado
desktop-app-tableau-blanc-applique = Pizarra aplicada
desktop-app-six-niveaux-dossiers-plus = Seis niveles de carpetas como máximo.
desktop-app-deplacement-impossible-boucle-plus-six = No se puede mover (bucle o más de seis niveles).
desktop-app-rien-verrouille-page = No hay nada bloqueado en esta página
desktop-app-element-s-deverrouille-s = { $a } elemento(s) desbloqueado(s)
desktop-app-verrouille-clic-droit-page-deverrouiller = Bloqueado: haz clic derecho en la página para desbloquear
desktop-engines-exporte = Exportado: { $a }
desktop-engines-ecriture-impossible = No se pudo escribir el archivo
desktop-audio-exporter-enregistrement = Exportar grabación
desktop-learn-conversion-office = Conversión de Office
desktop-learn-documents = Documentos
desktop-phase2-autocollant-numero = Pegatina { $a }
desktop-phase2-couleur-prise = Color tomado: { $a }
desktop-sys-enregistrement-audio-cours = Grabación de audio en curso
desktop-sys-lien-non-reconnu = Enlace de Dowze Note no reconocido.
desktop-text-formule-erreur = Fórmula: { $a }
desktop-app-conversion-erreur = Conversión: { $a }
desktop-calendar-kind-course = Curso
desktop-calendar-kind-deadline = Fecha límite

# Compte : e-mail et mot de passe (comptes Supabase)
web-account-intro = Una sola cuenta para el sitio y todas las apps de Dowze Note.
web-account-name = Nombre (opcional)
web-account-password = Contraseña
web-account-sign-in = Iniciar sesión
web-account-create = Crear cuenta
web-account-switch-login = ¿Ya tienes cuenta? Inicia sesión
web-account-switch-register = ¿Sin cuenta? Crea una

# Étiquettes et barre latérale de la bibliothèque
desktop-library-tags = Tags
desktop-library-edit-tags = Edit tags…
desktop-library-tags-hint = Separate tags with commas.
desktop-library-collapse-sidebar = Collapse sidebar
desktop-library-expand-sidebar = Expand sidebar
desktop-library-resize-sidebar = Resize sidebar
