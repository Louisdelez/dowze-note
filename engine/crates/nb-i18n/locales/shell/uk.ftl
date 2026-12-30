# MACHINE-TRANSLATED DRAFT: to be reviewed by a native speaker before release.
# Dowze Note — shell texts (Ukrainian).

## Загальне
common-ok = OK
common-cancel = Скасувати
common-close = Закрити
common-later = Пізніше
settings-title = Налаштування

## Вхід
auth-title = Увійти
auth-intro = Увійдіть, щоб синхронізувати нотатки й користуватися Learn, чатом і календарем.
auth-server = Сервер Dowze Note
auth-server-missing = Спершу введіть адресу сервера Dowze Note.
auth-email = Адреса електронної пошти
auth-send-link = Надіслати мені посилання для входу
auth-link-sent = Посилання надіслано на { $email }: відкрийте його на цьому пристрої.
auth-apple = Продовжити з Apple
auth-or = або
auth-signing-in = Вхід…
auth-signed-in = Ви ввійшли як { $email }.
auth-invalid-email = Недійсна адреса електронної пошти.
auth-offline = Не вдається звʼязатися із сервером. Перевірте зʼєднання та адресу сервера.
auth-sso-required = Ваша організація вимагає власного способу входу (SSO).
auth-link-expired = Термін дії цього посилання минув або його вже використано. Запросіть нове.
auth-not-supported = Цей сервер поки що не підтримує такий спосіб входу.
auth-too-many = Забагато спроб. Спробуйте знову за кілька хвилин.
auth-failed = Не вдалося ввійти.
auth-apple-failed = Вхід з Apple не завершено.
auth-session-expired = Ваш сеанс завершився: увійдіть знову.

## Обліковий запис (налаштування)
account-header = Обліковий запис
account-signed-in-as = Ви ввійшли: { $email }
account-signed-out = Вхід не виконано
account-sign-in = Увійти…
account-sign-out = Вийти
account-sign-out-title = Вийти?
account-sign-out-message = Ваші нотатки залишаться на цьому пристрої; синхронізацію буде зупинено, доки ви знову не ввійдете.
account-delete = Видалити обліковий запис…
account-delete-title = Видалити ваш обліковий запис?
account-delete-message = Ваш обліковий запис і всі ваші дані на сервері (нотатки, записи, повʼязана підписка) буде остаточно стерто через { $days } дн. Ви вийдете з облікового запису на всіх своїх пристроях. Протягом цього часу просто ввійдіть знову, щоб скасувати видалення. Підписку App Store скасовують у налаштуваннях підписок Apple.
account-delete-confirm = Видалити
account-delete-scheduled = Видалення заплановано на { $date }.
account-delete-cancel-hint = Увійдіть знову до цієї дати, щоб скасувати видалення.
account-delete-cancel = Скасувати видалення (увійти)…
account-delete-failed = Не вдалося надіслати запит на видалення: { $reason }
account-subscriptions = Керувати підпискою App Store

## Згода на використання ШІ
consent-title-learn = Learn використовує ШІ
consent-title-chat = Чат використовує ШІ
consent-title-syllabus = Аналіз навчальної програми використовує ШІ
consent-body = Щоб відповісти, відповідний вміст (текст нотатки, транскрипції, ваше запитання, документ навчальної програми) надсилається на наш сервер, а потім до Anthropic, яка обробляє його, щоб сформувати відповідь. Anthropic не використовує його для навчання своїх моделей. Ви можете будь-коли відкликати цю згоду в розділі Налаштування › Обліковий запис.
consent-body-minor = ШІ у вашому обліковому записі за замовчуванням вимкнено. Якщо ввімкнете його, відповідний вміст надсилатиметься до Anthropic для обробки.
consent-accept = Я погоджуюся
consent-enable = Увімкнути ШІ
consent-decline = Не використовувати ШІ
consent-blocked-minor = Функції ШІ недоступні для вашої вікової групи.
consent-blocked-org = Ваш навчальний заклад вимкнув функції ШІ.
consent-settings = Функції ШІ (Learn, чат, навчальна програма)
consent-on = Згоду надано { $date }
consent-off = Згоду не надано
consent-withdraw = Відкликати згоду
consent-withdrawn = Згоду відкликано: вміст більше не надсилається до ШІ.
consent-grant = Надати згоду…

## Скарга на відповідь ШІ
report-button = Поскаржитися на відповідь
report-title = Чому ви скаржитеся на цю відповідь?
report-reason-inaccurate = Неточна або оманлива
report-reason-harmful = Шкідлива
report-reason-offensive = Образлива
report-reason-sexual = Сексуальний вміст
report-reason-self-harm = Самоушкодження або суїцид
report-reason-privacy = Порушення конфіденційності
report-reason-copyright = Порушення авторських прав
report-reason-other = Інше
report-comment = Додайте подробиці (необовʼязково)
report-send = Надіслати
report-thanks = Дякуємо: скаргу надіслано.
report-queued = Скаргу збережено: її буде надіслано якнайшвидше.

## Редактор і бібліотека
editor-assets-loading = { $count ->
    [one] Завантажується { $count } елемент…
    [few] Завантажуються { $count } елементи…
    [many] Завантажується { $count } елементів…
   *[other] Завантажується { $count } елемента…
}
library-duplicate-remote = Копія надійде через синхронізацію.
transcribe-disk-full = Недостатньо місця: потрібно { $needed } МБ, доступно { $free } МБ.
billing-restore-none = Немає покупок для відновлення.
billing-restore-failed = Не вдалося відновити покупки: { $reason }

## Інтерфейс оболонки (перенесені рядки, ключі ios-<екран>-…)
ios-app-defaut = За замовчуванням
ios-app-import-impossible = Не вдалося імпортувати
ios-app-ouvrir-note = Відкрити нотатку
ios-app-presentation = Презентація
ios-audio-aucun-enregistrement-cette-note = У цій нотатці немає записів.
ios-audio-avancer-10-secondes = Уперед на 10 секунд
ios-audio-exporter-wav = Експортувати (WAV)…
ios-audio-lire = Відтворити
ios-audio-masquer-encre-venir = Сховати наступне чорнило
ios-audio-montrer-encre-venir = Показати наступне чорнило
ios-audio-passer-decompte = Пропустити відлік
ios-audio-pause = Пауза
ios-audio-reculer-10-secondes = Назад на 10 секунд
ios-audio-renommer-enregistrement = Перейменувати запис
ios-audio-reprendre = Продовжити
ios-audio-transcriptions = Транскрипції…
ios-audio-vitesse = Швидкість
ios-audio-vitesse-lecture = Швидкість відтворення
ios-billing-abonnement = Підписка
ios-billing-abonnement-gere-par-votre-organisation = Підпискою керує ваша організація: звʼяжіться з адміністратором.
ios-billing-abonnement-indisponible = Підписка недоступна.
ios-billing-abonnement-votre-organisation-n-est = Підписка вашої організації більше не активна.
ios-billing-achat-attente-autorisation = Покупка очікує схвалення.
ios-billing-activation-abonnement = Активація підписки…
ios-billing-actualiser = Оновити
ios-billing-code-offre = Код пропозиції
ios-billing-gere-par-apple = Керується Apple
ios-billing-gerer-abonnement = Керувати підпискою
ios-billing-ne-se-reinitialise-jamais = , ніколи не оновлюється
ios-billing-offres = Плани
ios-billing-ouverture-app-store = Відкриття App Store…
ios-billing-plus-tard = Пізніше
ios-billing-restaurer-achats = Відновити покупки
ios-billing-utiliser-code = Активувати код
ios-billing-valider = Активувати
ios-billing-verification-achat = Перевірка покупки…
ios-billing-vie = довічно
ios-billing-voir-offres = Переглянути плани
ios-calendar-acces-calendrier-expire-reconnectez = Доступ до календаря закінчився: підключіть його знову.
ios-calendar-ajout-cours = Додавання курсу…
ios-calendar-ajouter-cours = Додати курс
ios-calendar-ajouter-url-calendrier = Додати URL календаря…
ios-calendar-analyse-syllabus-echoue = Не вдалося проаналізувати навчальну програму.
ios-calendar-aucun-evenement-venir = Немає найближчих подій.
ios-calendar-calendrier = Календар
ios-calendar-calendrier-indisponible = Календар недоступний.
ios-calendar-chargement-evenements = Завантаження подій…
ios-calendar-compte-connecte-ne-donne-pas = Підключений обліковий запис не надає доступу до свого календаря: підключіть його знову й позначте пункт календаря.
ios-calendar-comptes = Облікові записи
ios-calendar-connecte = Підключено
ios-calendar-connecter-google-agenda = Підключити Google Календар
ios-calendar-connecter-outlook-microsoft = Підключити Outlook (Microsoft)
ios-calendar-cours = Курси
ios-calendar-cours-2 = Зараз триває
ios-calendar-deconnecter = Відʼєднати
ios-calendar-deconnecter-ce-calendrier = Відʼєднати цей календар?
ios-calendar-evenements-ce-compte-ne-seront = Події з цього облікового запису більше не показуватимуться.
ios-calendar-fermer = Закрити
ios-calendar-flux-ics-webcal = Канал ICS або webcal
ios-calendar-ignorer = Відхилити
ios-calendar-importer-syllabus = Імпортувати навчальну програму…
ios-calendar-impossible-charger-evenements = Не вдалося завантажити події.
ios-calendar-jour-precedent = Попередній день
ios-calendar-jour-suivant = Наступний день
ios-calendar-nom-cours = Назва курсу
ios-calendar-nom-cours-toucher-modifier = Назва курсу (торкніться, щоб змінити)
ios-calendar-ouvre-note-lance-enregistrement = Відкриває нотатку й починає запис
ios-calendar-pdf-plan-cours = PDF плану курсу
ios-calendar-pensez-prevenir-participants-avant-enregistrer = Не забудьте попередити учасників перед записом.
ios-calendar-reconnecter = Потрібно підключити знову
ios-calendar-rejoindre-reunion = Приєднатися до зустрічі
ios-calendar-sans-acces-agenda = Немає доступу до календаря
ios-calendar-synchronisation = Синхронізація…
ios-calendar-synchroniser = Синхронізувати
ios-calendar-termine = Завершено
ios-calendar-toucher-retirer = Торкніться, щоб вилучити
ios-calendar-toute-journee = Увесь день
ios-calendar-url-calendrier = URL календаря
ios-canvas-aucun-format-surface = немає формату поверхні
ios-canvas-ecrivez-avec-apple-pencil-pincez = Пишіть за допомогою Apple Pencil. Зведіть пальці, щоб масштабувати.
ios-canvas-page-note = Сторінка нотатки
ios-canvas-surface-non-prise-charge = поверхня не підтримується
ios-common-ajouter = Додати
ios-common-ajouter-page = Додати сторінку
ios-common-annuler = Скасувати
ios-common-application-non-prete = застосунок не готовий
ios-common-arreter-enregistrement = Зупинити запис
ios-common-bibliotheque = Бібліотека
ios-common-calendrier = Календар…
ios-common-desactive = Вимкнено
ios-common-dupliquer = Дублювати
ios-common-ecriture = Письмо
ios-common-enregistrer = Записати
ios-common-export-impossible = Не вдалося експортувати
ios-common-image = Зображення
ios-common-inserer = Вставити
ios-common-langue = Мова
ios-common-legal-us = US Legal
ios-common-lettre-us = US Letter
ios-common-ligne = У лінійку
ios-common-modeles = Шаблони
ios-common-note-fermee = нотатку закрито
ios-common-note-sans-titre = Нотатка без назви
ios-common-ok = OK
ios-common-ouvrir-nouvelle-fenetre = Відкрити в новому вікні
ios-common-palette = Палітра
ios-common-papier = Папір
ios-common-pointille = У крапку
ios-common-quadrille = У клітинку
ios-common-reessayer = Спробувати ще раз
ios-common-reglages = Налаштування
ios-common-renommer = Перейменувати
ios-common-renommer-2 = Перейменувати…
ios-common-retirer = Вилучити
ios-common-supprimer = Видалити
ios-common-transcriptions = Транскрипції
ios-common-uni = Чистий
ios-editor-arreter-presentation = Зупинити презентацію
ios-editor-aucun-ecran-externe = Немає зовнішнього дисплея
ios-editor-audio-note = Аудіо нотатки…
ios-editor-autocollants = Наліпки…
ios-editor-autorisez-encre-utiliser-micro-reglages = Дозвольте Dowze Note використовувати мікрофон у розділі Налаштування › Приватність.
ios-editor-branchez-ecran-choisissez-recopie-ecran = Підключіть дисплей або виберіть «Дублювання екрана» на телевізор AirPlay, а потім спробуйте ще раз.
ios-editor-cartes-etude = Навчальні картки…
ios-editor-changer-note = Змінити нотатку…
ios-editor-conversion-impossible = Не вдалося перетворити
ios-editor-disposition = Макет
ios-editor-enregistrement-impossible = Неможливо записати
ios-editor-enregistrer-fichiers = Зберегти у Файли
ios-editor-formule = Формула
ios-editor-gestionnaire-pages = Менеджер сторінок
ios-editor-graphique = Графік…
ios-editor-image-depuis-fichiers = Зображення з Файлів…
ios-editor-image-encre-depuis-fichiers = Зображення → чорнило з Файлів…
ios-editor-learn-chat = Learn і чат…
ios-editor-micro-non-autorise = Мікрофон не дозволено
ios-editor-mode-concentration = Режим зосередження
ios-editor-modele = Шаблон…
ios-editor-modeles-page = Шаблони сторінок…
ios-editor-ntb-fichiers = .ntb у Файли…
ios-editor-options-note = Параметри нотатки
ios-editor-page-vierge = Порожня сторінка
ios-editor-papier-format = Папір і розмір…
ios-editor-partager-exporter = Поширити й експортувати
ios-editor-pdf-fichiers = PDF у Файли…
ios-editor-photo = Фото…
ios-editor-photo-encre = Фото → чорнило…
ios-editor-photos-pages = Фото як сторінки…
ios-editor-presenter-ecran-externe = Показати на зовнішньому дисплеї
ios-editor-quitter-mode-concentration = Вийти з режиму зосередження
ios-editor-rechercher-note = Знайти в нотатці…
ios-editor-retablir = Повторити
ios-editor-tableau = Таблиця
ios-editor-zone-texte = Текстове поле
ios-features-aucun-autocollant-selectionnez-encre-puis = Немає наліпок. Виберіть чорнило, а потім «Зберегти як наліпку».
ios-features-autocollant = Наліпка
ios-features-autocollants = Наліпки
ios-features-modele = Шаблон
ios-features-nouvel-autocollant = Нова наліпка
ios-features-nouvelle-page = Нова сторінка
ios-features-recherche = Пошук
ios-features-rechercher = Знайти
ios-features-rechercher-note = Знайти в нотатці
ios-files-creation-impossible = не вдалося створити
ios-files-identifiant-invalide = недійсний ідентифікатор
ios-files-note-introuvable = нотатку не знайдено
ios-files-notes-note-ne-sont-pas = Файли .note поки що не імпортуються на iPad (функція старих нотаток).
ios-files-url-sans-chemin = URL без шляху
ios-graph-active = Увімкнено
ios-graph-ajouter-fonction = Додати функцію
ios-graph-axes = Осі
ios-graph-bornes-x = Діапазон x
ios-graph-bornes-y = Діапазон y
ios-graph-convertir-aussi-formules = Також перетворювати формули
ios-graph-courbes-seules = Лише криві
ios-graph-ecriture-manuscrite = Рукописний текст
ios-graph-exemples-x-2-sin-x = Приклади: x^2, sin(x), y = 2x + 1, g(x) = ln x.
ios-graph-fonction = Функція
ios-graph-fonctions = Функції
ios-graph-graduations = Поділки в π
ios-graph-graphique = Графік
ios-graph-indexer-ecriture-recherche = Індексувати рукописний текст для пошуку
ios-graph-langue-ecriture = Мова рукописного тексту
ios-graph-modifier-graphique = Редагувати графік
ios-graph-nouvelle-fonction = Нова функція
ios-graph-placer = Розмістити
ios-graph-points-remarquables = Ключові точки
ios-graph-quadrillage = Сітка
ios-graph-reconnaissance-indisponible-cet-appareil = Розпізнавання недоступне на цьому пристрої.
ios-graph-reconnaissance-utilise-apple-vision-appareil = Розпізнавання використовує Apple Vision на пристрої. Індексування виконується під час простою, по одній сторінці.
ios-keys-affichage = Вигляд
ios-learn-actions-mener = Завдання
ios-learn-ajoute-note = , додано до нотатки
ios-learn-annule = Скасовано
ios-learn-arreter = Зупинити
ios-learn-autoriser = Дозволити
ios-learn-commencer-quiz = Почати тест
ios-learn-completer-mes-notes = Доповнити мої нотатки
ios-learn-conversations-precedentes = Попередні розмови
ios-learn-discuter-cette-note = Обговорити цю нотатку
ios-learn-discuter-toutes-mes-notes = Обговорити всі мої нотатки
ios-learn-ecrire-message = Напишіть повідомлення…
ios-learn-envoyer = Надіслати
ios-learn-etudier-cette-note = Вивчати цю нотатку
ios-learn-explique-moi = Поясни
ios-learn-fermer-quiz = Закрити тест
ios-learn-fiches = Картки
ios-learn-learn-chat-utilisent-serveur-encre = Learn і чат використовують сервер Dowze Note: увійдіть у розділі Налаштування › Обліковий запис.
ios-learn-message = Повідомлення
ios-learn-nouvelle-conversation = Нова розмова
ios-learn-passer = Пропустити
ios-learn-points-cles = Ключові моменти
ios-learn-pret = Готово
ios-learn-question-precedente = Попереднє запитання
ios-learn-question-suivante = Наступне запитання
ios-learn-quota-ia-atteint-cette-periode = Ліміт ШІ на цей період вичерпано.
ios-learn-recommencer = Почати знову
ios-learn-refuser = Відхилити
ios-learn-synthese = Підсумок
ios-learn-textes-trous = Заповніть пропуски
ios-learn-vous = Ви
ios-library-ajouter-aux-favorites = Додати в обране
ios-library-cette-action-est-irreversible = Цю дію не можна скасувати.
ios-library-corbeille = Кошик
ios-library-date-creation = Дата створення
ios-library-date-modification = Дата зміни
ios-library-deplacer-vers = Перемістити до
ios-library-deplier = Розгорнути
ios-library-discuter-mes-notes = Обговорити мої нотатки…
ios-library-dossiers = Папки
ios-library-favorite = Обране
ios-library-favorites = Обране
ios-library-grille = Сітка
ios-library-importer = Імпортувати…
ios-library-impossible-ouvrir-note = Не вдалося відкрити нотатку
ios-library-liste = Список
ios-library-mettre-corbeille = Перемістити в кошик
ios-library-non-classees = Без папки
ios-library-notes-seront-supprimees-definitivement = Нотатки буде остаточно видалено.
ios-library-nouveau-dossier = Нова папка
ios-library-nouveau-separateur = Новий розділювач
ios-library-nouveau-sujet = Нова тема
ios-library-nouveau-sujet-separateur = Нова тема або розділювач
ios-library-nouvelle-note = Нова нотатка
ios-library-ouvrir = Відкрити
ios-library-partager-ntb = Поширити як .ntb…
ios-library-partager-pdf = Поширити як PDF…
ios-library-presentation-tri = Вигляд і сортування
ios-library-recentes = Нещодавні
ios-library-rechercher-notes = Пошук у нотатках
ios-library-recuperer = Відновити
ios-library-renommer-dossier = Перейменувати папку
ios-library-renommer-note = Перейменувати нотатку
ios-library-replier = Згорнути
ios-library-retirer-favorites = Вилучити з обраного
ios-library-sujets = Теми
ios-library-supprimees-recemment = Нещодавно видалені
ios-library-supprimer = Видалити…
ios-library-supprimer-definitivement = Видалити остаточно?
ios-library-supprimer-definitivement-2 = Видалити остаточно…
ios-library-supprimer-dossier = Видалити папку?
ios-library-titre = Назва
ios-library-touchez-deux-fois-ouvrir-actions = Двічі торкніться, щоб відкрити. Дії в ротері.
ios-library-trier-par = Сортувати за
ios-library-vider = Очистити
ios-library-vider-corbeille = Очистити кошик?
ios-library-vider-corbeille-2 = Очистити кошик…
ios-pages-pages = Сторінки
ios-pages-pivoter-droite = Повернути праворуч
ios-pages-pivoter-gauche = Повернути ліворуч
ios-pages-signet = , із закладкою
ios-pages-signet-2 = Закладка
ios-pages-supprimer-page = Видалити сторінку
ios-pages-touchez-deux-fois-y-aller = Двічі торкніться, щоб перейти.
ios-paper-cette-page = Ця сторінка
ios-paper-toutes-pages = Усі сторінки
ios-photos-aucun-trait-insere = Штрихи не вставлено.
ios-photos-aucun-trait-reconnu-image = На зображенні не знайдено штрихів.
ios-photos-image-illisible = не вдається прочитати зображення
ios-photos-photos-indisponibles = Фото недоступні
ios-photos-selecteur-photos-n-est-pas = Вибір фото недоступний на цьому пристрої.
ios-services-achats-desactives-cet-appareil = Покупки вимкнено на цьому пристрої.
ios-services-calendrier-synchronise = Календар синхронізовано.
ios-services-connexion-calendrier-impossible = Не вдалося підключити календар.
ios-services-deconnexion-impossible = Не вдалося відʼєднатися.
ios-services-lien-calendrier-illisible = Не вдається прочитати посилання на календар.
ios-services-produit-indisponible-app-store = Продукт недоступний в App Store.
ios-services-rejoindre = Приєднатися
ios-services-retirez-aussi-acces-encre-votre = Також скасуйте доступ Dowze Note у своєму обліковому записі Microsoft.
ios-services-synchronisation-calendrier-echoue = Не вдалося синхронізувати календар.
ios-settings-abonnement = Підписка…
ios-settings-apercu-pointe-survol = Попередній перегляд кінчика під час наведення
ios-settings-apparence = Вигляд
ios-settings-clair = Світла
ios-settings-comme-reglages-systeme = Як у системних налаштуваннях
ios-settings-dessiner-doigt = Малювати пальцем
ios-settings-double-tap = Подвійне торкання
ios-settings-exporter-bibliotheque = Експортувати бібліотеку…
ios-settings-format = Розмір
ios-settings-formes-parfaites-tracer-puis-maintenir = Ідеальні фігури (намалюйте й утримуйте)
ios-settings-gestes = Жести
ios-settings-gomme-temporaire = Тимчасова гумка
ios-settings-importer-notes-pdf-images-cartes = Імпортувати (нотатки, PDF, зображення, картки, архів)…
ios-settings-nouvelles-notes = Нові нотатки
ios-settings-outil-actuel-gomme = Поточний інструмент ↔ гумка
ios-settings-outil-actuel-precedent = Поточний інструмент ↔ попередній
ios-settings-outil-precedent = Попередній інструмент
ios-settings-outil-precedent-temporaire = Тимчасово попередній інструмент
ios-settings-palette-couleurs = Палітра кольорів
ios-settings-prediction-trait = Передбачення штриха
ios-settings-pression-breve-pencil-pro = Стискання (Pencil Pro)
ios-settings-pression-maintenue = Стискання з утриманням
ios-settings-propos = Про програму
ios-settings-reconnaissance-ecriture = Розпізнавання рукописного тексту…
ios-settings-scribble-zones-texte = Scribble у текстових полях
ios-settings-sombre = Темна
ios-settings-style-outil = Стиль інструмента
ios-settings-synchronisation = Синхронізація
ios-settings-synchroniser-maintenant = Синхронізувати зараз
ios-settings-systeme = Системна
ios-settings-theme = Тема
ios-settings-toucher-deux-doigts-annuler = Торкання двома пальцями — скасувати
ios-settings-toucher-trois-doigts-retablir = Торкання трьома пальцями — повторити
ios-share-export = Експорт
ios-share-image-non-inseree = Зображення не вставлено
ios-share-import-cartes = Імпорт карток
ios-share-import-incomplet = Імпорт неповний
ios-share-lecture-impossible = Не вдається прочитати файл
ios-share-rien-exporter = Нічого експортувати.
ios-study-afficher-reponse = Показати відповідь
ios-study-ajouter-carte = Додати картку…
ios-study-aucun-paquet-cette-note = У цій нотатці немає колод.
ios-study-cartes-etude = Навчальні картки
ios-study-creer = Створити
ios-study-exporter-csv = Експортувати як CSV…
ios-study-importer-cartes = Імпортувати картки…
ios-study-nouveau-paquet = Нова колода
ios-study-nouveau-paquet-2 = Нова колода…
ios-study-recto = Лицьовий бік
ios-study-renommer-paquet = Перейменувати колоду
ios-study-reviser = Повторити
ios-study-revision = Повторення
ios-study-seance-terminee = Сеанс завершено.
ios-study-suivant = Далі
ios-study-supprimer-paquet = Видалити колоду
ios-study-terminer = Готово
ios-study-toutes-cartes-jour-sont-revues = Усі картки на сьогодні повторено.
ios-study-txt-csv-apkg-3-000 = TXT, CSV або .apkg (до 3 000 карток)
ios-study-verso = Зворотний бік
ios-switcher-aucune-note = Немає нотаток.
ios-switcher-changer-note = Змінити нотатку
ios-switcher-rechercher-note = Пошук нотатки
ios-toolbox-bas = Унизу
ios-toolbox-boite-outils = Панель інструментів
ios-toolbox-droite = Праворуч
ios-toolbox-gauche = Ліворуч
ios-toolbox-haut = Угорі
ios-toolbox-position-boite-outils = Розташування панелі інструментів
ios-tools-autre-couleur = Інший колір
ios-tools-autre-couleur-2 = Інший колір…
ios-tools-couleur = Колір
ios-tools-epaisseur = Товщина
ios-tools-fixe = Фіксована
ios-tools-forme = Фігура
ios-tools-formes = Фігури
ios-tools-gomme = Гумка
ios-tools-lasso-libre = Довільне ласо
ios-tools-mode = Режим
ios-tools-partielle = Часткова
ios-tools-plume = Перо
ios-tools-points = Крапки
ios-tools-rectangle = Прямокутник
ios-tools-selection = Вибір
ios-tools-stabilisation = Стабілізація
ios-tools-taille = Розмір
ios-tools-texte = Текст
ios-tools-tirets = Штрихи
ios-tools-touchez-page-creer-zone-texte = Торкніться сторінки, щоб створити текстове поле, або пишіть у ньому за допомогою Pencil (Scribble).
ios-tools-trait = Штрих
ios-tools-trait-entier = Увесь штрих
ios-transcript-actives-pendant-enregistrements = Увімкнено під час записів
ios-transcript-aucun-enregistrement-transcrire = Немає записів для транскрибування.
ios-transcript-desactives = Вимкнено
ios-transcript-detection-automatique = Автоматичне визначення
ios-transcript-direct = Наживо
ios-transcript-ecoute = Слухаю…
ios-transcript-interrompre = Призупинити
ios-transcript-langue-parlee = Мова мовлення
ios-transcript-modeles-sont-telecharges-fois-puis = Моделі завантажуються один раз, а потім транскрибування виконується на пристрої.
ios-transcript-moteur-local-indisponible-transcription-passe = Локальний рушій недоступний: транскрибування виконується на сервері.
ios-transcript-sous-titres-direct = Субтитри наживо
ios-transcript-telecharger = Завантажити
ios-transcript-transcription-direct-interrompue = Транскрибування наживо перервано.
ios-transcript-transcrire = Транскрибувати
ios-transcript-utiliser-ce-modele = Використати цю модель
ios-billing-prix-indisponible = ціна недоступна
ios-settings-indisponible = Недоступно
ios-learn-interrompu = (перервано)
ios-learn-recherche-notes = (виконано пошук у ваших нотатках)

## Повідомлення з аргументами
ios-learn-note-created = Нотатку «{ $title }» створено.
ios-calendar-ics-connected = Календар { $host } додано.
ios-files-unsupported = Непідтримуваний формат: { $name }
ios-files-not-a-note = { $name }: не нотатка
ios-features-preview = Попередній перегляд: { $name }
ios-features-find-none = «{ $query }»: збігів немає.
ios-features-find-count = «{ $query }»: { $count ->
    [one] { $count } збіг
    [few] { $count } збіги
    [many] { $count } збігів
   *[other] { $count } збігу
}. ⌘G — наступний, ⇧⌘G — попередній.
ios-billing-renews = Автоматично поновлюється { $date }
ios-billing-expires = Закінчується { $date }
ios-billing-ends = Завершується { $date }
ios-billing-trial-ends = Пробний період: завершується { $date } ({ $days } дн.)
ios-billing-payment-issue = Оновіть спосіб оплати до { $date }
ios-billing-failed = Покупка не вдалася ({ $error }).
ios-billing-welcome = Ласкаво просимо до плану { $plan }!
ios-billing-plan = План { $plan }
ios-billing-note-limit = Ліміт нотаток · { $used }/{ $limit }
ios-billing-resets = , оновлюється { $date }
ios-billing-ai-usage = Використання ШІ · { $percent }%{ $reset }
ios-billing-current = { $price } · поточний план
ios-learn-quota = План { $plan } · { $badge }
ios-learn-deck = Колода «{ $name }»: карток — { $count }{ $added }
ios-learn-insert = Вставити «{ $kind }» у нотатку
ios-learn-quiz-progress = Тест · { $index }/{ $total }
ios-learn-score = Результат: { $percent }% (правильно: { $correct }, неправильно: { $incorrect }, пропущено: { $skipped })
ios-learn-turns = { $count ->
    [one] { $count } обмін
    [few] { $count } обміни
    [many] { $count } обмінів
   *[other] { $count } обміну
}
ios-library-folder-count = { $title }, { $count ->
    [one] { $count } нотатка
    [few] { $count } нотатки
    [many] { $count } нотаток
   *[other] { $count } нотатки
}
ios-library-folder-delete-notes = { $count ->
    [one] { $count } нотатку буде переміщено
    [few] { $count } нотатки буде переміщено
    [many] { $count } нотаток буде переміщено
   *[other] { $count } нотатки буде переміщено
} до «Нещодавно видалених».
ios-transcript-speaker = Мовець { $n }
ios-study-deck-stats = Картки: { $cards } · нові: { $new } · вивчаються: { $learning } · до повторення: { $review }
ios-graph-range-prompt = { $label } (порожньо: автоматично)
ios-graph-engine = Рушій: { $engine }
ios-calendar-in-minutes = За { $minutes } хв
ios-calendar-upcoming = Найближчі · { $day }
ios-calendar-connecting = Завершіть підключення { $provider } у вікні входу.
ios-calendar-connect-error = Не вдалося підключитися ({ $reason }).
ios-calendar-ics-link = Посилання ICS · { $host }
ios-calendar-last-update = Останнє оновлення: { $time }
ios-calendar-parsing = Аналіз «{ $name }»…
ios-settings-about = Dowze Note { $version } — рушій PDF: { $engine }
ios-pages-page = Сторінка { $n }
ios-audio-recording-in = Запис у «{ $note }»

## Логіка оболонки (dowze-note-ios-core)
ios-a11y-touchez-deux-fois-activer-desactiver = Двічі торкніться, щоб увімкнути або вимкнути.
ios-a11y-outil-actif-touchez-deux-fois = Активний інструмент. Двічі торкніться, щоб налаштувати його стиль.
ios-a11y-outil-actif = Активний інструмент.
ios-a11y-touchez-deux-fois-choisir-cet = Двічі торкніться, щоб вибрати цей інструмент.
ios-a11y-note-sans-titre = Нотатка без назви
ios-a11y-encre-noire = Чорнильний чорний
ios-a11y-ardoise = Сланцевий
ios-a11y-sarcelle = Бірюзовий
ios-a11y-bleu = Синій
ios-a11y-violet = Фіолетовий
ios-a11y-framboise = Малиновий
ios-a11y-rouge = Червоний
ios-a11y-orange = Помаранчевий
ios-a11y-jaune = Жовтий
ios-a11y-vert = Зелений
ios-a11y-brun = Коричневий
ios-a11y-blanc = Білий
ios-bar-enregistrement = Запис
ios-bar-pause = Пауза
ios-bar-ecriture = Збереження…
ios-menu-appliquer-rognage = Застосувати обтинання
ios-menu-image-entiere = Усе зображення
ios-menu-annuler = Скасувати
ios-menu-coller = Вставити
ios-menu-deverrouiller-page = Розблокувати сторінку
ios-menu-couper = Вирізати
ios-menu-copier = Копіювати
ios-menu-dupliquer = Дублювати
ios-menu-couleur = Колір
ios-menu-grouper = Згрупувати
ios-menu-degrouper = Розгрупувати
ios-menu-ordre = Упорядкувати
ios-menu-premier-plan = На передній план
ios-menu-avancer = Перемістити вперед
ios-menu-reculer = Перемістити назад
ios-menu-arriere-plan = На задній план
ios-menu-verrouiller = Заблокувати
ios-menu-enregistrer-comme-autocollant = Зберегти як наліпку…
ios-menu-modifier-graphique = Редагувати графік…
ios-menu-convertir = Перетворити
ios-menu-texte = На текст
ios-menu-formule-latex = На формулу (LaTeX)
ios-menu-graphique = На графік
ios-menu-rogner = Обтяти
ios-menu-pivoter-gauche = Повернути ліворуч
ios-menu-pivoter-droite = Повернути праворуч
ios-menu-miroir-horizontal = Віддзеркалити горизонтально
ios-menu-miroir-vertical = Віддзеркалити вертикально
ios-menu-supprimer = Видалити
ios-export-note-encre-ntb = Нотатка Dowze Note (.ntb)
ios-export-texte-enrichi-rtf = Форматований текст (RTF)
ios-export-texte-brut = Звичайний текст
ios-export-images-png-pages = Зображення PNG (сторінки)
ios-export-images-jpeg-pages = Зображення JPEG (сторінки)
ios-graph-minimum-doit-etre-inferieur-maximum = Мінімум має бути меншим за максимум.
ios-graph-automatique = Автоматично
ios-graph-saisissez-expression-par-exemple-x = Введіть вираз, наприклад x^2 або sin(x).
ios-graph-deux-fonctions-plus-par-graphique = Не більше двох функцій на графік.
ios-paywall-fonction-offre-superieure = Функція вищого плану
ios-paywall-cette-fonction-n-est-pas = Ця функція не входить у ваш план.
ios-paywall-quota-atteint = Ліміт вичерпано
ios-paywall-vous-avez-utilise-tout-quota = Ви використали весь ліміт цього періоду.
ios-paywall-contactez-administrateur-votre-organisation = Звʼяжіться з адміністратором вашої організації.
ios-reminder-evenement = Подія
ios-reminder-commence-maintenant-touchez-enregistrer-prendre = Починається зараз — торкніться «Записати», щоб вести нотатки.
ios-reminder-commence-1-minute = Почнеться за 1 хвилину.
ios-shortcut-nouvelle-note = Нова нотатка
ios-shortcut-nouvelle-note-depuis-modele = Нова нотатка із шаблону
ios-shortcut-nouvelle-fenetre = Нове вікно
ios-shortcut-reglages = Налаштування
ios-shortcut-afficher-masquer-bibliotheque = Показати або сховати бібліотеку
ios-shortcut-aide = Довідка
ios-shortcut-rechercher = Знайти
ios-shortcut-resultat-suivant = Наступний результат
ios-shortcut-resultat-precedent = Попередній результат
ios-shortcut-dupliquer = Дублювати
ios-shortcut-mettre-corbeille = Перемістити в кошик
ios-shortcut-annuler = Скасувати дію
ios-shortcut-retablir = Повторити
ios-shortcut-imprimer = Друкувати
ios-shortcut-partager = Поширити
ios-shortcut-gestionnaire-pages = Менеджер сторінок
ios-shortcut-selecteur-notes = Перемикач нотаток
ios-shortcut-mode-concentration = Режим зосередження
ios-shortcut-mode-nuit = Нічний режим
ios-shortcut-zoom-100 = Масштаб 100%
ios-shortcut-zoom-avant = Збільшити
ios-shortcut-zoom-arriere = Зменшити
ios-shortcut-page-precedente = Попередня сторінка
ios-shortcut-page-suivante = Наступна сторінка
ios-shortcut-vue-suivante = Наступне подання
ios-shortcut-vue-precedente = Попереднє подання
ios-shortcut-zone-texte = Текстове поле
ios-shortcut-photo = Фото
ios-shortcut-maths = Математика
ios-shortcut-graphe = Графік
ios-shortcut-audio-10-s = Аудіо −10 с
ios-shortcut-audio-10-s-2 = Аудіо +10 с
ios-shortcut-enregistrer = Записати
ios-shortcut-fermer = Закрити
ios-shortcut-copier = Копіювати
ios-shortcut-couper = Вирізати
ios-shortcut-coller = Вставити
ios-shortcut-tout-selectionner = Вибрати все
ios-shortcut-supprimer-selection = Видалити вибране
ios-shortcut-gras = Жирний
ios-shortcut-italique = Курсив
ios-shortcut-souligne = Підкреслений
ios-shortcut-augmenter-retrait = Збільшити відступ
ios-shortcut-diminuer-retrait = Зменшити відступ
ios-shortcut-terminer-saisie = Завершити редагування
ios-shortcut-supprimer = Видалити
ios-shortcut-outil-1 = Інструмент 1
ios-shortcut-outil-2 = Інструмент 2
ios-shortcut-outil-3 = Інструмент 3
ios-shortcut-outil-4 = Інструмент 4
ios-shortcut-outil-5 = Інструмент 5
ios-shortcut-outil-6 = Інструмент 6
ios-shortcut-outil-7 = Інструмент 7
ios-shortcut-outil-8 = Інструмент 8
ios-shortcut-outil-9 = Інструмент 9
ios-store-transaction-sans-identifiant = транзакція без ідентифікатора
ios-store-achat-refuse-par-app-store = покупку відхилено App Store
ios-study-revoir = Ще раз
ios-study-difficile = Важко
ios-study-bien = Добре
ios-study-facile = Легко
ios-sync-adresse-doit-commencer-par-ws = Адреса має починатися з ws:// або wss://
ios-sync-adresse-incomplete = Неповна адреса
ios-sync-desactivee-vos-notes-restent-cet = Вимкнено — ваші нотатки залишаються на цьому пристрої.
ios-transcript-file-attente = У черзі
ios-transcript-chargement-modele = Завантаження моделі…
ios-transcript-prete = Готово
ios-transcript-aucune-parole-detectee = Мовлення не виявлено
ios-transcript-echec = Помилка
ios-transcript-annulee = Скасовано
ios-transcript-pas-encore-transcrit = Ще не транскрибовано
ios-transcript-model-ready = готово
ios-transcript-model-failed = помилка
ios-transcript-model-to-download = потрібно завантажити

## Логіка оболонки: повідомлення з аргументами
ios-paywall-note-limit-title = Досягнуто ліміту нотаток
ios-paywall-note-limit = Ваш план дозволяє нотаток: { $limit }.
ios-paywall-recover-title = Неможливо відновити
ios-paywall-recover = Ваш план дозволяє нотаток: { $limit }. Звільніть місце або змініть план.
ios-paywall-history-title = Обмежена історія
ios-paywall-history = Ваш план зберігає історію за { $days } дн.
ios-paywall-cards-title = Ліміт карток
ios-paywall-cards = Ви можете імпортувати ще карток: { $remaining }.
ios-reminder-starts-in = Почнеться за { $minutes } хв.
ios-transcript-downloading-model = Завантаження моделі… { $pct }%
ios-transcript-transcribing = Транскрибування… { $pct }%
ios-transcript-failed-reason = Помилка: { $error }
ios-transcript-model-paused = призупинено на { $pct }%
ios-transcript-model-downloading = завантаження… { $pct }%
ios-transcript-model-line = { $id } — { $size } МБ, { $state }
ios-a11y-page-zoom = Сторінка { $page } з { $pages }, масштаб { $zoom }%
ios-a11y-favorite = в обраному
ios-a11y-color-hex = Колір #{ $hex }
ios-sync-pending = { $count ->
    [one] { $count } зміна очікує
    [few] { $count } зміни очікують
    [many] { $count } змін очікують
   *[other] { $count } зміни очікують
}
ios-sync-peers = { $count ->
    [one] Підключено { $count } пристрій
    [few] Підключено { $count } пристрої
    [many] Підключено { $count } пристроїв
   *[other] Підключено { $count } пристрою
}
ios-graph-two-numbers = «{ $input }»: очікується два числа, наприклад −10, 10

## Вебоболонка (apps/dowze-note-web), ключі `web-<module>-…`; додано 14 листопада 2026 р.

# web : account
web-account-connexion-impossible = Не вдалося ввійти
web-account-lien-ne-correspond-demande = Це посилання не відповідає запиту на вхід із цього браузера.
web-account-connecte-bibliotheque-compte-arrive = Ви ввійшли на { $server } ({ $email }): бібліотека облікового запису надійде через синхронізацію.
web-account-jeton-absent = токен відсутній
web-account-appareil-non-enregistre = пристрій не зареєстровано
web-account-deconnecte-notes-restent-cet = Ви вийшли: нотатки залишаються на цьому пристрої.

# web : audio
web-audio-audio-non-disponible-version = Аудіо недоступне в цій версії.
web-audio-enregistrement-impossible = Не вдалося записати
web-audio-micro-indisponible = Мікрофон недоступний: { $e }
web-audio-audio = Аудіо
web-audio-enregistrement-cours-autre-note = Триває запис в іншій нотатці
web-audio-depart = Початок через { $countdown }
web-audio-reprendre-enregistrement = Продовжити запис
web-audio-mettre-enregistrement-pause = Призупинити запис
web-audio-arreter = Зупинити
web-audio-reculer-10-secondes = Назад на 10 секунд
web-audio-pause = Пауза
web-audio-lire = Відтворити
web-audio-avancer-10-secondes = Уперед на 10 секунд
web-audio-position-lecture = Позиція відтворення
web-audio-vitesse-lecture = Швидкість відтворення
web-audio-pendant-lecture-encre-ecrite = Під час відтворення чорнило, написане пізніше, приглушується або ховається
web-audio-encre-venir-masquee = Наступне чорнило сховано
web-audio-encre-venir-attenuee = Наступне чорнило приглушено
web-audio-enregistrements = Записи
web-audio-nouvel-enregistrement = Новий запис
web-audio-lire-2 = Відтворити { $name }
web-audio-nom-enregistrement = Назва запису
web-audio-exporter-ogg = Експортувати (Ogg)
web-audio-exporter-ogg-2 = Експортувати { $name } як Ogg
web-audio-exporter-wav = Експортувати (WAV)
web-audio-exporter-wav-2 = Експортувати { $name } як WAV
web-audio-transcrire = Транскрибувати
web-audio-transcrire-2 = Транскрибувати { $name }
web-audio-supprimer = Видалити { $name }

# web : billing
web-billing-contactez-administrateur-organisation = Зверніться до адміністратора вашої організації.
web-billing-fonction-desactivee-organisation = Функцію вимкнено вашою організацією.
web-billing-limite-notes-atteinte = Досягнуто ліміту нотаток
web-billing-offre-permet-notes-vous =
    Ваш план дозволяє { $limit ->
        [one] { $limit } нотатку
        [few] { $limit } нотатки
        [many] { $limit } нотаток
       *[other] { $limit } нотатки
    }: ще можна створити { $allowed }.
web-billing-offre-permet-notes-passez =
    Ваш план дозволяє { $limit ->
        [one] { $limit } нотатку
        [few] { $limit } нотатки
        [many] { $limit } нотаток
       *[other] { $limit } нотатки
    }. Оновіть план, щоб створити більше.
web-billing-restauration-impossible = Не вдалося відновити
web-billing-offre-permet-notes =
    Ваш план дозволяє { $limit ->
        [one] { $limit } нотатку
        [few] { $limit } нотатки
        [many] { $limit } нотаток
       *[other] { $limit } нотатки
    }.
web-billing-fonction-offre-superieure = Функція вищого плану
web-billing-chat-avec-notes-fait = Чат із нотатками входить у вищий план.
web-billing-syntheses-ia-font-partie = Підсумки ШІ входять у вищий план.
web-billing-quiz-fiches-ia-font = Тести й картки ШІ входять у вищий план.
web-billing-transcription-fait-partie-offre = Транскрибування входить у вищий план.
web-billing-conversion-maths-fait-partie = Перетворення математики входить у вищий план.
web-billing-fonction-fait-partie-offre = Ця функція ({ $c }) входить у вищий план.
web-billing-quota-atteint = Ліміт вичерпано
web-billing-vous-avez-utilise-tout = Ви використали весь ліміт безплатного плану.
web-billing-quota-se-reinitialise = Ліміт оновиться { $v0 }.
web-billing-quota-epuise-periode = Ліміт на цей період вичерпано.
web-billing-historique-limite = Обмежена історія
web-billing-offre-garde-jours-historique =
    Ваш план зберігає історію за { $unlocked_days ->
        [one] { $unlocked_days } день
        [few] { $unlocked_days } дні
        [many] { $unlocked_days } днів
       *[other] { $unlocked_days } дня
    }.
web-billing-limite-cartes = Ліміт карток
web-billing-vous-pouvez-encore-importer =
    Ще можна імпортувати { $remaining ->
        [one] { $remaining } картку
        [few] { $remaining } картки
        [many] { $remaining } карток
       *[other] { $remaining } картки
    }.
web-billing-fermer = Закрити
web-billing-organisation-gere-abonnement-contactez = Підпискою керує ваша організація: зверніться до її адміністратора.
web-billing-compris = Зрозуміло
web-billing-passer = Перейти на { $plan }
web-billing-voir-offres = Переглянути плани
web-billing-renouvellement-automatique = Автоматично поновлюється { $v0 }
web-billing-expire = Спливає { $v0 }
web-billing-se-termine = Закінчується { $v0 }
web-billing-essai-se-termine-j = Пробний період: закінчується { $v0 } ({ $days_left } дн.)
web-billing-paiement-refuse-mettez-jour = Платіж відхилено: оновіть спосіб оплати до { $v0 }
web-billing-ouverture-paiement = Відкриття сторінки оплати…
web-billing-activation-abonnement = Активація підписки…
web-billing-paiement-attente = Платіж очікується
web-billing-achat-impossible = Покупка не вдалася ({ $error })
web-billing-abonnement-actif-merci = Підписка { $plan } активна. Дякуємо!
web-billing-abonnement = Підписка
web-billing-payant = Платний
web-billing-gerer-abonnement = Керувати підпискою
web-billing-utilisation-ia = Використання ШІ · { $percent } %
web-billing-code-cadeau-ou-promotionnel = Подарунковий або промокод
web-billing-utiliser = Активувати
web-billing-actualiser = Оновити

# web : calendar
web-calendar-calendrier-synchronise = Календар синхронізовано.
web-calendar-synchronisation-calendrier-impossible = Не вдалося синхронізувати календар.
web-calendar-deconnexion-impossible-reessayez = Не вдалося відʼєднати: спробуйте ще раз.
web-calendar-lien-calendrier-refuse = Посилання на календар відхилено ({ $v0 }).
web-calendar-calendrier-ajoute = Календар { $v0 } додано.
web-calendar-connexion-calendrier-impossible = Не вдалося підключити календар.
web-calendar-pensez-aussi-retirer-acces = Не забудьте також скасувати доступ Dowze Note у своєму обліковому записі Microsoft.
web-calendar-min-ouvrez-encre-prendre = Через { $minutes_until_start } хв · відкрийте Dowze Note, щоб робити нотатки
web-calendar-maintenant-ouvrez-encre-prendre = Зараз · відкрийте Dowze Note, щоб робити нотатки
web-calendar-commande-illisible = не вдається прочитати команду: { $e }
web-calendar-toute-journee = Увесь день
web-calendar-cours = Зараз
web-calendar-bientot = Незабаром
web-calendar-termine = Завершено
web-calendar-ouvrir-note = Відкрити нотатку
web-calendar-enregistrer = Записати
web-calendar-prendre-notes = Робити нотатки
web-calendar-rejoindre = Приєднатися
web-calendar-rappel-active = Нагадування ввімкнено
web-calendar-rappel-desactive = Нагадування вимкнено
web-calendar-rappel-avant-evenement = Нагадування перед подією
web-calendar-venir = Найближчі
web-calendar-calendrier = Календар
web-calendar-connectez-calendrier-retrouver-cours = Підключіть календар, щоб бачити тут свої заняття й зустрічі з готовою нотаткою для кожного.
web-calendar-connecter-calendrier = Підключити календар
web-calendar-je-ai-calendrier = У мене немає календаря
web-calendar-ajoutez-cours-main-ou = Додайте заняття вручну або імпортуйте навчальну програму з календаря.
web-calendar-chargement-evenements = Завантаження подій…
web-calendar-encre-acces-agenda-reconnectez = Dowze Note не має доступу до календаря: підключіть його знову й дозвольте читання.
web-calendar-connexion-calendrier-expire = Термін підключення календаря минув.
web-calendar-reconnecter = Підключити знову
web-calendar-evenements-indisponibles = Події недоступні.
web-calendar-reessayer = Спробувати ще раз
web-calendar-rien-prevu-prochains-jours = На найближчі дні нічого не заплановано.
web-calendar-min = Через { $minutes_until_start } хв
web-calendar-maintenant = Зараз
web-calendar-rappel = Нагадування
web-calendar-ignorer-rappel = Закрити нагадування
web-calendar-demandez-accord-participants-avant = Перед записом попросіть згоди учасників.
web-calendar-ne-plus-prevenir = Більше не нагадувати
web-calendar-recevoir-aussi-notification-systeme = Також отримувати системне сповіщення
web-calendar-synchronisation = Синхронізація…
web-calendar-synchroniser = Синхронізувати
web-calendar-journee = День
web-calendar-jour-precedent = Попередній день
web-calendar-jour-suivant = Наступний день
web-calendar-plus-evenements-aujourd-hui = Сьогодні більше немає подій.
web-calendar-aucun-evenement-jour = Того дня немає подій.
web-calendar-sources-evenements = Джерела й події
web-calendar-sources = Джерела
web-calendar-connectez-vous-compte-encre = Увійдіть в обліковий запис Dowze Note (Налаштування → Обліковий запис), щоб підключити Google Календар або Outlook.
web-calendar-deconnecter = Відʼєднати
web-calendar-connexion = Підключення…
web-calendar-acces-agenda-refuse = Доступ до календаря заборонено.
web-calendar-connexion-impossible = Не вдалося підключитися.
web-calendar-google-agenda = Google Календар
web-calendar-outlook = Outlook
web-calendar-retirer = Вилучити
web-calendar-lien-calendrier-ics = Посилання на календар ICS
web-calendar-ajouter = Додати
web-calendar-ajouter-evenement = Додати подію
web-calendar-nom-cours-reunion = Назва (заняття, зустріч…)
web-calendar-nom-evenement = Назва події
web-calendar-date = Дата
web-calendar-heure = Час
web-calendar-chaque-semaine = {" "}Щотижня
web-calendar-syllabus = Навчальна програма
web-calendar-analyse-syllabus = Аналіз навчальної програми…
web-calendar-ajout-cours = Додавання курсу…
web-calendar-echec-analyse-syllabus = Не вдалося проаналізувати навчальну програму
web-calendar-importez-syllabus-cours-pdf = Імпортуйте навчальну програму курсу (PDF): Dowze Note запропонує заняття й іспити, які варто додати.
web-calendar-importer-syllabus = Імпортувати навчальну програму…
web-calendar-cours-2 = Курси
web-calendar-exporter-seances-ics = Експортувати заняття (ICS)
web-calendar-nom-cours = Назва курсу
web-calendar-ajouter-cours = Додати курс
web-calendar-annuler = Скасувати

# web : canvas
web-canvas-surface-non-configurable = не вдається налаштувати поверхню

# web : capture
web-capture-webaudio-indisponible = WebAudio недоступний

# web : core
web-core-identifiant-invalide = недійсний ідентифікатор
web-core-ouverture-impossible = Не вдається відкрити
web-core-encre-ouverte-ecriture-autre = Dowze Note відкрито для редагування в іншій вкладці.
web-core-creation-impossible = Не вдається створити
web-core-note-placee-supprimees-recemment = Нотатку переміщено до «Нещодавно видалених».
web-core-notes-placees-supprimees-recemment =
    { $n ->
        [one] { $n } нотатку переміщено
        [few] { $n } нотатки переміщено
        [many] { $n } нотаток переміщено
       *[other] { $n } нотатки переміщено
    } до «Нещодавно видалених».
web-core-suppression-impossible = Не вдається видалити

# web : io
web-io-import = Імпорт «{ $name }» ({ $v1 }/{ $n })…
web-io-import-2 = Імпорт «{ $name }»…
web-io-import-incomplet = Імпорт неповний
web-io-importe = Імпортовано: { $v0 }
web-io-fichiers-importes =
    Імпортовано { $len ->
        [one] { $len } файл
        [few] { $len } файли
        [many] { $len } файлів
       *[other] { $len } файла
    }.
web-io-documents-ne-peuvent-encore = документи поки не можна розміщувати на дошці; імпортуйте документ у нову нотатку
web-io-pages-ajoutees =
    { $name } (додано { $n ->
        [one] { $n } сторінку
        [few] { $n } сторінки
        [many] { $n } сторінок
       *[other] { $n } сторінки
    })
web-io-note-ios-illisible = Не вдається прочитати нотатку iOS: { $e }
web-io-image-illisible-png-jpeg = не вдається прочитати зображення (PNG, JPEG, GIF або WebP)
web-io-aucune-note-ouverte = немає відкритої нотатки
web-io-format-non-pris-charge = непідтримуваний формат (PDF, зображення, .ntb, .note)
web-io-files = Файли
web-io-note = Нотатка
web-io-format-non-pris-charge-2 = непідтримуваний формат
web-io-export = Експорт…
web-io-exporte = Експортовано: { $v0 }
web-io-fichiers-exportes =
    Експортовано { $n ->
        [one] { $n } файл
        [few] { $n } файли
        [many] { $n } файлів
       *[other] { $n } файла
    }
web-io-export-impossible = Не вдалося експортувати
web-io-note-exportee = Нотатку експортовано.
web-io-notes-exportees =
    Експортовано { $len ->
        [one] { $len } нотатку
        [few] { $len } нотатки
        [many] { $len } нотаток
       *[other] { $len } нотатки
    }.
web-io-export-incomplet = Експорт неповний
web-io-impression-impossible = Не вдається надрукувати
web-io-archive-bibliotheque = Архів бібліотеки…
web-io-archive-exportee-ko = Архів експортовано ({ $v0 } КБ)
web-io-archive-impossible = Не вдалося створити архів
web-io-restauration = Відновлення…
web-io-bibliotheque-restauree-note-deja =
    Бібліотеку відновлено: { $restored ->
        [one] { $restored } нотатка
        [few] { $restored } нотатки
        [many] { $restored } нотаток
       *[other] { $restored } нотатки
    }, уже наявних: { $skipped }

# web : learn
web-learn-note-ouverte = Нотатку відкрито
web-learn-note-inconnue = Невідома нотатка
web-learn-enregistrement-demarre = Запис почато
web-learn-learn-ouvert = Learn відкрито
web-learn-outil-indisponible-web = Інструмент { $other } недоступний у вебверсії
web-learn-note-creee-elle-arrive = Нотатку «{ $title }» створено: вона надійде через синхронізацію.
web-learn-aucun-resultat-inserer = Немає результату для вставлення.
web-learn-note-change-depuis-demande = Нотатка змінилася після запиту: знову запустіть «Доповнити мої нотатки».
web-learn-regenerer = Згенерувати знову
web-learn-generer = Згенерувати
web-learn-ajoute-note = Додано до нотатки.
web-learn-inserer-note = Вставити в нотатку
web-learn-bonnes-reponses-erreurs-passees = Правильно: { $correct }, неправильно: { $incorrect }, пропущено: { $skipped }.
web-learn-recommencer = Почати знову
web-learn-question = Запитання { $v0 } з { $total }
web-learn-precedente = Попереднє
web-learn-passer = Пропустити
web-learn-explication = Пояснення…
web-learn-terminer = Завершити
web-learn-suivante = Далі
web-learn-quiz-choix-multiples-contenu = Тест із вибором відповіді за змістом нотатки.
web-learn-nouveau-quiz = Новий тест
web-learn-creer-quiz = Створити тест
web-learn-commencer-questions =
    Почати ({ $n ->
        [one] { $n } запитання
        [few] { $n } запитання
        [many] { $n } запитань
       *[other] { $n } запитання
    })
web-learn-portee-discussion = Обсяг розмови
web-learn-note = Ця нотатка
web-learn-toutes-notes = Усі нотатки
web-learn-discussions-precedentes = Попередні розмови
web-learn-discussions = Розмови…
web-learn-historique = Історія
web-learn-posez-question-notes-assistant = Поставте запитання про свої нотатки: асистент посилається на використані нотатки й просить вашого дозволу, перш ніж діяти.
web-learn-recherche-notes = Пошук у ваших нотатках
web-learn-autoriser = Дозволити
web-learn-refuser = Відхилити
web-learn-note-citee = Цитована нотатка
web-learn-quota-messages-atteint = Ліміт повідомлень вичерпано
web-learn-question-2 = Ваше запитання…
web-learn-message = Повідомлення
web-learn-envoyer = Надіслати
web-learn-learn = Learn
web-learn-utilisation-ia = Використання ШІ
web-learn-fermer-learn = Закрити Learn
web-learn-chargement-learn = Завантаження Learn…
web-learn-learn-chat-passent-serveur = Learn і чат працюють через сервер Dowze Note: увійдіть (Налаштування → Обліковий запис).
web-learn-se-connecter = Увійти
web-learn-synthese = Підсумок
web-learn-quiz = Тест
web-learn-fiches = Картки
web-learn-chat = Чат
web-learn-points-cles = Ключові точки
web-learn-actions = Завдання
web-learn-completer-mes-notes = Доповнити мої нотатки
web-learn-fiches-question-reponse-tirees = Картки «запитання / відповідь» на основі нотатки, додаються до її навчальних карток.
web-learn-fiches-2 =
    { $card_count ->
        [one] { $card_count } картка
        [few] { $card_count } картки
        [many] { $card_count } карток
       *[other] { $card_count } картки
    } у «{ $deck_name }»
web-learn-cours-synchronisation = {" "}(синхронізація)
web-learn-reviser = Повторити
web-learn-creer-fiches = Створити картки

# web : pdfimport
web-pdfimport-pdf-illisible = Не вдається прочитати PDF: { $e }
web-pdfimport-pdf-illisible-aucune-page = Не вдається прочитати PDF: немає сторінок
web-pdfimport-modele-inconnu = невідомий шаблон
web-pdfimport-modele-vide = порожній шаблон
web-pdfimport-page-inconnue = невідома сторінка
web-pdfimport-pages-ajoutees =
    Додано { $n ->
        [one] { $n } сторінку
        [few] { $n } сторінки
        [many] { $n } сторінок
       *[other] { $n } сторінки
    } ({ $file_name }).
web-pdfimport-insertion-impossible = Не вдалося вставити: { $e }

# web : pdfworker
web-pdfworker-worker-pdf-indisponible = Обробник PDF недоступний
web-pdfworker-worker-pdf-interrompu = Роботу обробника PDF перервано
web-pdfworker-apercu-vide = порожній попередній перегляд
web-pdfworker-stockage-indisponible = сховище недоступне
web-pdfworker-document-pdf-absent = документ PDF відсутній
web-pdfworker-page-vide = порожня сторінка

# web : persist
web-persist-echec-requete-indexeddb = Помилка запиту IndexedDB
web-persist-transaction-indexeddb-echec = Помилка транзакції IndexedDB
web-persist-transaction-indexeddb-annulee-quota = Транзакцію IndexedDB скасовано (квота?)
web-persist-indexeddb-indisponible = IndexedDB недоступна

# web : present
web-present-presentation-impossible = Не вдається показати презентацію
web-present-navigateur-bloque-fenetre-presentation = Браузер заблокував вікно презентації (спливні вікна).
web-present-presentation-deplacez-fenetre-autre = Презентація: перемістіть вікно на інший екран (Esc, щоб зупинити).
web-present-presentation-autre-ecran-echap = Презентація на іншому екрані (Esc, щоб зупинити).
web-present-presentation-seul-ecran-detecte = Презентація: виявлено лише один екран; вікно залишається тут.
web-present-document = немає документа
web-present-encre-presentation = Dowze Note — презентація
web-present-body = немає body

# web : recognize
web-recognize-worker-reconnaissance-indisponible = обробник розпізнавання недоступний
web-recognize-worker-interrompu = роботу обробника перервано
web-recognize-formule-non-lue = формулу не прочитано
web-recognize-selection-ne-contient-ecriture = У вибраному немає рукописного тексту
web-recognize-conversion-maths-serveur-connectez = Математику перетворює сервер: увійдіть (Налаштування → Обліковий запис) або ввімкніть локальну модель (Налаштування → Рукописний текст і малювання).
web-recognize-conversion-impossible = не вдалося перетворити
web-recognize-rien-ete-reconnu = Нічого не розпізнано
web-recognize-ecriture-convertie-texte = Рукописний текст перетворено на текст.
web-recognize-formule-convertie-latex-modifiable = Формулу перетворено (LaTeX, можна редагувати).
web-recognize-graphique-cree = Графік створено.
web-recognize-texte-reconnu-page-il =
    Текст розпізнано на { $n ->
        [one] { $n } сторінці
        [few] { $n } сторінках
        [many] { $n } сторінках
       *[other] { $n } сторінки
    }: тепер його можна шукати.
web-recognize-image-absente = зображення відсутнє
web-recognize-reconnaissance-ecriture = Розпізнавання рукописного тексту
web-recognize-convertir-ecriture-texte-chercher = Перетворюйте рукописний текст на текст, шукайте в рукописах і сканованих PDF. Відкриті моделі PP-OCRv5 працюють у браузері (≈ 21 МБ, завантажуються один раз).
web-recognize-langue-ecriture = Мова рукописного тексту
web-recognize-recherche-ecriture = Пошук у рукописному тексті
web-recognize-pages-reconnues-repos-fois = Сторінки розпізнаються по одній у режимі простою.
web-recognize-modeles-presents-cet-appareil = Моделі є на цьому пристрої.
web-recognize-modele-ecriture-present-detecteur = Модель рукописного тексту є; детектор (OCR) ще треба завантажити.
web-recognize-modeles-non-telecharges = Моделі не завантажено.
web-recognize-telechargement-mo-fichiers =
    Завантаження… { $v0 } МБ ({ $files ->
        [one] { $files } файл
        [few] { $files } файли
        [many] { $files } файлів
       *[other] { $files } файла
    })
web-recognize-telechargement-impossible = Не вдалося завантажити: { $e }
web-recognize-telecharger-21-mo = Завантажити (≈ 21 МБ)
web-recognize-conversion-maths-appareil = Перетворення математики на пристрої
web-recognize-modele-pix2text-120-mo = Модель Pix2Text (≈ 120 МБ). Інакше формулу прочитає сервер Dowze Note (потрібен обліковий запис).
web-recognize-modele-maths-indisponible = Математична модель недоступна: { $e }
web-recognize-telechargement-modele-reconnaissance-mo = Завантаження моделі розпізнавання… { $v0 } МБ
web-recognize-reconnaissance = Розпізнавання…
web-recognize-bornes-ecrivez-min-max = Межі «{ $s }»: напишіть «min ; max»
web-recognize-ecrivez-moins-fonction-exemple = Напишіть принаймні одну функцію (наприклад, «x^2» або «y = sin x»).
web-recognize-deux-fonctions-plus = Не більше двох функцій.
web-recognize-modifier-graphique = Редагувати графік
web-recognize-graphique = Графік
web-recognize-fonction = Функція
web-recognize-seconde-fonction-facultative = Друга функція (необовʼязково)
web-recognize-g-x-sin-x = g(x) = sin x
web-recognize-quadrillage = {" "}Сітка
web-recognize-points-remarquables = {" "}Ключові точки
web-recognize-graduations = {" "}Поділки π
web-recognize-placer = Розмістити

# web : services
web-services-services-indisponibles-module-non = Служби недоступні (модуль не завантажено).
web-services-module-services-non-charge = модуль служб не завантажено

# web : text
web-text-occupe = зайнято
web-text-lien-non-pris-charge = Посилання не підтримується.

# web : transcribe
web-transcribe-aucune-parole-detectee = Мовлення не виявлено
web-transcribe-audio-illisible-serveur = Сервер не може прочитати аудіо
web-transcribe-quota-transcription-epuise = Ліміт транскрибування вичерпано
web-transcribe-serveur-pu-transcrire-cet = Серверу не вдалося транскрибувати цей запис
web-transcribe-serveur-occupe-reessayez-plus = Сервер зайнятий: спробуйте пізніше
web-transcribe-echec-transcription = Не вдалося транскрибувати
web-transcribe-echec-transcription-2 = Не вдалося транскрибувати ({ $c })
web-transcribe-serveur-injoignable = Сервер недоступний
web-transcribe-note-absente-serveur-attendez = Нотатки ще немає на сервері: дочекайтеся завершення синхронізації
web-transcribe-erreur-serveur = Помилка сервера ({ $status })
web-transcribe-connectez-vous-compte-encre = Увійдіть в обліковий запис Dowze Note (Налаштування → Обліковий запис), щоб транскрибувати через сервер.
web-transcribe-audio-enregistrement-introuvable-cet = Аудіо запису не знайдено на цьому пристрої.
web-transcribe-compte-deconnecte = Ви вийшли з облікового запису
web-transcribe-reponse-serveur-illisible = Не вдається прочитати відповідь сервера
web-transcribe-delai-depasse = Час очікування минув
web-transcribe-transcription-terminee-aucune-parole = Транскрибування завершено: мовлення не виявлено.
web-transcribe-transcription-terminee-segments =
    Транскрибування завершено ({ $n ->
        [one] { $n } сегмент
        [few] { $n } сегменти
        [many] { $n } сегментів
       *[other] { $n } сегмента
    }).
web-transcribe-transcription-copiee = Транскрипцію скопійовано.
web-transcribe-transcriptions = Транскрипції
web-transcribe-transcription = Транскрипція
web-transcribe-langue-transcription = Мова транскрибування
web-transcribe-copier-toute-transcription = Копіювати всю транскрипцію
web-transcribe-rechercher-transcription = Пошук у транскрипції
web-transcribe-resultats = Результати
web-transcribe-aucun-passage-trouve = Нічого не знайдено
web-transcribe-file-serveur = У черзі на сервері…
web-transcribe-transcription-cours = Транскрибування…
web-transcribe-lire-partir = Відтворити з { $time_label }

# web : dialogs
web-dialogs-supprimer-definitivement-note = Остаточно видалити цю нотатку?
web-dialogs-supprimer-definitivement-notes =
    Остаточно видалити { $len ->
        [one] { $len } нотатку
        [few] { $len } нотатки
        [many] { $len } нотаток
       *[other] { $len } нотатки
    }?
web-dialogs-action-definitive-note-fichiers = Цю дію не можна скасувати: нотатку та її файли буде стерто з цього пристрою.
web-dialogs-supprimer-definitivement = Видалити остаточно
web-dialogs-supprimee-definitivement = Остаточно видалено.
web-dialogs-supprimer = Видалити «{ $title }»?
web-dialogs-sous-dossiers-sont-supprimes =
    Її вкладені папки буде видалено, а { $n ->
        [one] { $n } нотатка перейде
        [few] { $n } нотатки перейдуть
        [many] { $n } нотаток перейдуть
       *[other] { $n } нотатки перейдуть
    } до «Нещодавно видалених» (30 днів).
web-dialogs-dossier-sous-dossiers-sont = Папку та її вкладені папки буде видалено.
web-dialogs-supprimer-2 = Видалити
web-dialogs-vider-supprimees-recemment = Очистити «Нещодавно видалені»?
web-dialogs-toutes-notes-corbeille-seront = Усі нотатки в кошику буде остаточно стерто з цього пристрою.
web-dialogs-vider = Очистити
web-dialogs-corbeille-videe = Кошик очищено.
web-dialogs-passer-disposition-paginee = Перейти на макет зі сторінками?
web-dialogs-contenu-suit-marges-limites = Вміст підлаштовується під поля й межі сторінок. Усе, що поза ними, ховається, але нічого не втрачається.
web-dialogs-continuer-paginee = Продовжити зі сторінками
web-dialogs-disposition-paginee-appliquee = Застосовано макет зі сторінками.
web-dialogs-passer-disposition-sans-pages = Перейти на макет без сторінок?
web-dialogs-plus-limites-page-contenu = Меж сторінок більше немає: вміст може трохи переміститися, нічого не втрачається.
web-dialogs-continuer-sans-pages = Продовжити без сторінок
web-dialogs-disposition-sans-pages-appliquee = Застосовано макет без сторінок.
web-dialogs-renommer-note = Перейменувати нотатку
web-dialogs-titre = Назва
web-dialogs-renommer = Перейменувати
web-dialogs-modifier-dossier = Редагувати папку
web-dialogs-nom = Назва
web-dialogs-couleur = Колір
web-dialogs-aucune-couleur = Без кольору
web-dialogs-emoji-facultatif = Емодзі (необовʼязково)
web-dialogs-modification-impossible = Не вдалося змінити
web-dialogs-deplacer-note = Перемістити нотатку
web-dialogs-deplacer-notes =
    Перемістити { $n ->
        [one] { $n } нотатку
        [few] { $n } нотатки
        [many] { $n } нотаток
       *[other] { $n } нотатки
    }
web-dialogs-destination = Розташування
web-dialogs-deplacee-non-classees = Переміщено до «Без папки».
web-dialogs-non-classees = Без папки
web-dialogs-deplacee = Переміщено до «{ $t }».
web-dialogs-ouvrez-note-personnaliser-boite = Відкрийте нотатку, щоб налаштувати панель інструментів.
web-dialogs-personnaliser-boite-outils = Налаштувати панель інструментів
web-dialogs-position = Розташування
web-dialogs-position-boite-outils = Розташування панелі інструментів
web-dialogs-haut = Угорі
web-dialogs-bas = Унизу
web-dialogs-outils-affiches = Показані інструменти
web-dialogs-monter = Перемістити { $label } вище
web-dialogs-descendre = Перемістити { $label } нижче
web-dialogs-dupliquer = Дублювати { $label }
web-dialogs-masquer = Сховати { $label }
web-dialogs-outils-masques = Сховані інструменти
web-dialogs-afficher = Показати { $label }

# web : editor
web-editor-sans-titre = Без назви
web-editor-element-deverrouille =
    Розблоковано { $value ->
        [one] { $value } елемент
        [few] { $value } елементи
        [many] { $value } елементів
       *[other] { $value } елемента
    }
web-editor-canevas-ecriture = полотно для письма
web-editor-pages-note-ecrivez-stylet = Сторінки нотатки. Пишіть стилусом, мишею або пальцем; коліщатко прокручує, ⌘ + коліщатко масштабує.
web-editor-saisie-texte-zone-selectionnee = Введення тексту для вибраного поля
web-editor-notes-ouvertes = Відкриті нотатки
web-editor-fermer-onglet = Закрити вкладку { $title }
web-editor-ouvrir-note-k = Відкрити нотатку (⌘K)
web-editor-ouvrir-note = Відкрити нотатку
web-editor-panneau-droite-actif = Активна права панель
web-editor-panneau-gauche-actif = Активна ліва панель
web-editor-echanger-panneaux = Поміняти панелі місцями
web-editor-echanger-deux-notes-vue = Поміняти місцями дві нотатки в розділеному поданні
web-editor-echanger = Поміняти
web-editor-fermer-vue-partagee = Закрити розділене подання
web-editor-vue-simple = Одне подання
web-editor-barre-note = Панель нотатки
web-editor-bibliotheque = Бібліотека
web-editor-retour-bibliotheque = Назад до бібліотеки
web-editor-masquer-bibliotheque = Сховати бібліотеку
web-editor-afficher-bibliotheque = Показати бібліотеку
web-editor-titre-note = Назва нотатки
web-editor-lecture-seule = Лише читання
web-editor-paginee = Зі сторінками
web-editor-sans-pages = Без сторінок
web-editor-tableau-blanc = Дошка
web-editor-pages-p = Сторінки (⌥⌘P)
web-editor-gestionnaire-pages = Менеджер сторінок
web-editor-inserer = Вставити
web-editor-learn-chat = Learn і чат
web-editor-rechercher-note-f = Пошук у нотатці (⌘F)
web-editor-rechercher-note = Пошук у нотатці
web-editor-vue-partagee-ouvrir-autre = Розділене подання: відкрийте іншу нотатку праворуч
web-editor-vue-partagee = Розділене подання
web-editor-mode-concentration = Режим зосередження
web-editor-arreter-presentation = Зупинити презентацію
web-editor-presenter-autre-ecran = Показати на іншому екрані
web-editor-presentation = Презентація
web-editor-options-note = Параметри нотатки
web-editor-plus-options = Інші параметри
web-editor-affichage = Вигляд
web-editor-disposition = Макет
web-editor-tableau-blanc-infini = Нескінченна дошка
web-editor-niveaux-zoom = Рівні масштабу
web-editor-reinitialiser-zoom = Скинути масштаб
web-editor-exporter-pdf = Експортувати як PDF
web-editor-exporter-ntb = Експортувати як .ntb
web-editor-exporter-texte-markdown = Експортувати текст (Markdown)
web-editor-exporter-texte-rtf = Експортувати текст (RTF)
web-editor-exporter-texte-txt = Експортувати текст (TXT)
web-editor-exporter-pages-png = Експортувати сторінки як PNG
web-editor-exporter-pages-jpeg = Експортувати сторінки як JPEG
web-editor-impression-impossible-tableau-blanc = Дошку не можна надрукувати: експортуйте її як PDF.
web-editor-imprimer = Друкувати
web-editor-papier-page = Папір сторінки…
web-editor-inserer-page-modele = Вставити сторінку із шаблону…
web-editor-cartes-etude = Навчальні картки
web-editor-personnaliser-boite-outils = Налаштувати панель інструментів…
web-editor-copie-ouverte = Копію відкрито.
web-editor-dupliquer = Дублювати
web-editor-reglages-encre = Налаштування Dowze Note
web-editor-canevas-ne-peut-afficher = Не вдається показати полотно
web-editor-navigateur-ni-webgpu-ni = У цьому браузері немає ні придатного WebGPU, ні WebGL 2 (апаратне прискорення вимкнено?).
web-editor-recharger-note = Перезавантажити нотатку
web-editor-quitter-mode-concentration-echap = Вийти з режиму зосередження (Esc)
web-editor-quitter-concentration = Вийти із зосередження
web-editor-telechargement-cours = { $label }: завантаження
web-editor-passer-sans-pages = Перейти на макет без сторінок
web-editor-navigation-pages = Навігація сторінками
web-editor-page-courante = Поточна сторінка, усього { $pages }
web-editor-zoom = Масштаб
web-editor-zoom-arriere = Зменшити
web-editor-zoom-reinitialiser-100 = Масштаб { $zoom } %: скинути до 100 %
web-editor-zoom-avant = Збільшити
web-editor-selection-objets =
    Вибрано: { $count ->
        [one] { $count } обʼєкт
        [few] { $count } обʼєкти
        [many] { $count } обʼєктів
       *[other] { $count } обʼєкта
    }
web-editor-couper = Вирізати
web-editor-copier = Копіювати
web-editor-copie = Скопійовано.
web-editor-coller = Вставити
web-editor-grouper = Згрупувати
web-editor-degrouper = Розгрупувати
web-editor-premier-plan = На передній план
web-editor-avancer = Перемістити вперед
web-editor-avancer-plan = Перемістити на шар вище
web-editor-reculer = Перемістити назад
web-editor-reculer-plan = Перемістити на шар нижче
web-editor-arriere-plan = На задній план
web-editor-verrouiller = Заблокувати
web-editor-verrouiller-clic-droit-page = Заблокувати (клацніть сторінку правою кнопкою, щоб розблокувати)
web-editor-verrouille-clic-droit-page = Заблоковано — клацніть сторінку правою кнопкою, щоб розблокувати.
web-editor-epaisseur-pt = Товщина { $w } pt
web-editor-rogner = Обтяти
web-editor-rogner-image = Обтяти зображення
web-editor-pivoter = Повернути
web-editor-pivoter-quart-tour = Повернути на чверть оберту
web-editor-miroir-horizontal = Віддзеркалити горизонтально
web-editor-miroir-vertical = Віддзеркалити вертикально
web-editor-convertir-encre = Перетворити на чорнило
web-editor-convertir-image-encre = Перетворити зображення на чорнило
web-editor-enregistrer-comme-autocollant = Зберегти як наліпку
web-editor-convertir-ecriture = Перетворити рукописний текст
web-editor-convertir-texte = Перетворити на текст
web-editor-convertir-ecriture-texte = Перетворити рукописний текст на текст
web-editor-convertir-formule-latex = Перетворити на формулу (LaTeX)
web-editor-convertir-ecriture-formule = Перетворити рукописний текст на формулу
web-editor-convertir-graphique = Перетворити на графік
web-editor-convertir-fonction-ecrite-graphique = Перетворити написану функцію на графік
web-editor-couleur-selection = Колір вибраного
web-editor-rognage-image = Обтинання зображення
web-editor-tirez-poignees-rogner = Перетягніть маркери, щоб обтяти
web-editor-reinitialiser = Скинути

# web : extras
web-extras-ouvrir-droite-vue-partagee = Відкрити праворуч (розділене подання)
web-extras-titre-ou-contenu = Назва або вміст…
web-extras-rechercher-note = Пошук нотатки
web-extras-ouvrir-ouvrir-droite-vue = ⏎ відкрити · ⌥⏎ відкрити праворуч (розділене подання)
web-extras-notes = Нотатки
web-extras-ouverte = Відкрито
web-extras-ouvrir-droite = Відкрити праворуч
web-extras-ouvrir-droite-2 = Відкрити { $title } праворуч
web-extras-modeles-page-appliquent-notes = Шаблони сторінок застосовуються до нотаток зі сторінками.
web-extras-modele = Шаблон
web-extras-modele-applique = Шаблон «{ $name }» застосовано
web-extras-modele-impossible = Не вдалося застосувати шаблон
web-extras-nouvelle-note-partir-modele = Нова нотатка із шаблону
web-extras-inserer-page-modele = Вставити сторінку із шаблону
web-extras-orientation = Орієнтація
web-extras-portrait = Книжкова
web-extras-paysage = Альбомна
web-extras-modele-2 = Шаблон { $name }
web-extras-pdf-ou-image = PDF або зображення…
web-extras-image-convertie-encre = Зображення, перетворене на чорнило…
web-extras-tableau-3-3 = Таблиця (3 × 3)
web-extras-graphique = Графік…
web-extras-page-modele = Сторінка із шаблону…
web-extras-autocollants = Наліпки
web-extras-selectionnez-traits-lasso-puis = Виберіть штрихи ласо, а потім «Зберегти як наліпку».
web-extras-inserer-autocollant = Вставити наліпку { $name }
web-extras-autocollant-introuvable = Наліпку не знайдено.
web-extras-autocollant = Наліпка { $v0 }
web-extras-enregistre-inserer-autocollants = «{ $name }» збережено (Вставити ▸ Наліпки)
web-extras-selectionnez-abord-traits-ou = Спершу виберіть штрихи або фігури.
web-extras-image-encre = Зображення на чорнило
web-extras-image-illisible-ou-sans = Не вдається прочитати зображення або немає придатних ліній.
web-extras-aucun-trace-trouve-image = На зображенні не знайдено ліній
web-extras-trait-cree-partir-image =
    Створено { $n ->
        [one] { $n } штрих
        [few] { $n } штрихи
        [many] { $n } штрихів
       *[other] { $n } штриха
    } із зображення
web-extras-image-absente-stockage = Зображення немає у сховищі.

# web : find
web-find-aucun-resultat = Немає результатів
web-find-resultat =
    { $n ->
        [one] { $n } результат
        [few] { $n } результати
        [many] { $n } результатів
       *[other] { $n } результату
    }
web-find-precedent = Попередній (⇧⏎)
web-find-occurrence-precedente = Попередній збіг
web-find-suivant = Наступний (⏎)
web-find-occurrence-suivante = Наступний збіг
web-find-respecter-casse = Враховувати регістр
web-find-aa = Aa
web-find-mot-entier = Ціле слово
web-find-mot = Слово
web-find-masquer-remplacement = Сховати заміну
web-find-remplacer = Замінити…
web-find-remplacer-2 = Замінити
web-find-fermer-recherche = Закрити пошук
web-find-remplacer-3 = Замінити на
web-find-tout-remplacer = Замінити все
web-find-lien = Посилання
web-find-adresse = Адреса
web-find-texte = Текст
web-find-retirer-lien = Вилучити посилання
web-find-appliquer = Застосувати
web-find-mise-forme-texte = Форматування тексту
web-find-gras-b = Жирний (⌘B)
web-find-gras = Жирний
web-find-italique-i = Курсив (⌘I)
web-find-italique = Курсив
web-find-souligne-u = Підкреслений (⌘U)
web-find-souligne = Підкреслений
web-find-barre = Закреслений
web-find-liste-puces = Маркований список
web-find-liste-numerotee = Нумерований список
web-find-cases-cocher = Прапорці
web-find-taille-pt = Розмір { $s } pt
web-find-couleur-texte = Колір тексту
web-find-lien-k = Посилання (⌘K)
web-find-rechercher-f = Пошук (⌘F)
web-find-ligne-dessous = Рядок нижче
web-find-colonne-droite = Стовпець праворуч
web-find-supprimer-ligne = Видалити рядок
web-find-supprimer-colonne = Видалити стовпець
web-find-tete = Заголовок
web-find-commandes = Команди
web-find-emojis = Емодзі

# web : library
web-library-encre = Dowze Note
web-library-theme-clair = Світла тема
web-library-theme-sombre = Темна тема
web-library-passer-theme-clair = Перейти на світлу тему
web-library-passer-theme-sombre = Перейти на темну тему
web-library-reglages = Налаштування (⌘,)
web-library-reglages-2 = Налаштування
web-library-collections = Колекції
web-library-dossiers = Папки
web-library-nouveau-dossier = Нова папка
web-library-rangez-notes-dossiers = Упорядковуйте нотатки в папках.
web-library-enregistre-cet-appareil = Збережено на цьому пристрої
web-library-hors-ligne-enregistre-cet = Офлайн — збережено на цьому пристрої
web-library-stockage-persistant = {" "}· постійне сховище
web-library-rechercher-titre = Пошук за назвою
web-library-rechercher-notes-dossiers = Пошук нотаток і папок
web-library-effacer-recherche = Очистити пошук
web-library-recherches-recentes = Нещодавні пошуки
web-library-retirer = Вилучити «{ $r }»
web-library-note-deplacee = Нотатку переміщено.
web-library-deplacement-impossible = Не вдається перемістити
web-library-separateur = Розділювач { $title }
web-library-options-separateur = Параметри розділювача { $title }
web-library-deplacement-refuse-profondeur-maximale = Переміщення відхилено (максимальна глибина або батьківська папка).
web-library-replier = Згорнути
web-library-deplier = Розгорнути
web-library-nom-dossier = Назва папки
web-library-options-dossier = Параметри папки { $title }
web-library-date-creation = Дата створення
web-library-date-modification = Дата зміни
web-library-actions-liste = Дії зі списком
web-library-trier-actuellement = Сортування (зараз: { $sort_label })
web-library-afficher-liste = Показати списком
web-library-afficher-grille = Показати сіткою
web-library-selectionner-notes = Вибрати нотатки
web-library-importer-pdf-images-ntb = Імпорт (PDF, зображення, .ntb, .note)
web-library-importer-fichiers = Імпортувати файли
web-library-nouvelle-note = Нова нотатка
web-library-autres-creations = Інші варіанти створення
web-library-dossiers-trouves = Знайдені папки
web-library-creer-note = Створити нотатку
web-library-importer-pdf = Імпортувати PDF
web-library-supprimee-definitivement-j = { $folder } · остаточне видалення через { $d } дн.
web-library-trouve = Знайдено в: { $source }
web-library-note-recuperee-non-classees = Нотатку відновлено до «Без папки» або до її папки.
web-library-recuperer = Відновити
web-library-options = Параметри «{ $title }»
web-library-notes-selectionnees = Вибрані нотатки
web-library-1-note-selectionnee = Вибрано 1 нотатку
web-library-notes-selectionnees-2 =
    Вибрано { $count ->
        [one] { $count } нотатку
        [few] { $count } нотатки
        [many] { $count } нотаток
       *[other] { $count } нотатки
    }
web-library-tout-selectionner-deselectionner = Вибрати все / скасувати вибір
web-library-favori = Обране
web-library-deplacer = Перемістити
web-library-exporter = Експорт
web-library-decroissant = за спаданням
web-library-trier = Сортувати за
web-library-nouveau-tableau-blanc = Нова дошка
web-library-nouvelle-note-avec-papier = Нова нотатка з папером…
web-library-importer = Імпортувати…
web-library-ouvrir = Відкрити
web-library-retirer-favoris = Вилучити з обраного
web-library-ajouter-favoris = Додати в обране
web-library-deplacer-2 = Перемістити…
web-library-creer = Створити
web-library-dossier = Папка
web-library-sujet = Тема
web-library-separateur-2 = Розділювач
web-library-profondeur-maximale-atteinte-6 = Досягнуто максимальної глибини (6 рівнів).
web-library-nouveau-sous-dossier = Нова вкладена папка
web-library-nouvelle-note-ici = Нова нотатка тут
web-library-modifier-couleur-emoji = Редагувати (колір, емодзі)…
web-library-importer-ici = Імпортувати сюди…

# web : app
web-app-encre-ouverte-autre-onglet = Dowze Note відкрито в іншій вкладці: ця вкладка доступна лише для читання.
web-app-utiliser-ici = Використовувати тут
web-app-enregistrement-impossible = Не вдається зберегти: { $e }
web-app-nouvelle-version-encre-prete = Нова версія Dowze Note готова.
web-app-mettre-jour = Оновити
web-app-bienvenue-encre = Ласкаво просимо до Dowze Note
web-app-prenez-notes-manuscrites-annotez = Робіть рукописні нотатки, анотуйте PDF і знаходьте все навіть офлайн.
web-app-ecriture-fluide-stylet-souris = Плавне письмо стилусом, мишею або пальцем
web-app-import-pdf-images-notes = Імпорт PDF, зображень і нотаток .ntb / .note
web-app-notes-restent-cet-appareil = Ваші нотатки залишаються на цьому пристрої (обліковий запис не потрібен)
web-app-commencer = Почати
web-app-comptes-synchronisation-arriveront-avec = Увійдіть в обліковий запис Dowze Note в Налаштуваннях, щоб синхронізувати нотатки.
web-app-deposez-importer-pdf-images = Перетягніть сюди для імпорту (PDF, зображення, .ntb, .note)

# web : pages
web-pages-vierge = Чистий
web-pages-lignes = У лінійку
web-pages-carreaux = У клітинку
web-pages-points = У крапку
web-pages-lettre-us = US Letter
web-pages-legal-us = US Legal
web-pages-page = Сторінка { $v0 }
web-pages-page-pdf = , сторінка PDF { $p }
web-pages-page-affichee = , показана сторінка
web-pages-pages = Сторінки
web-pages-fermer-gestionnaire-pages = Закрити менеджер сторінок
web-pages-pages-note-alt-fleches = Сторінки нотатки (Alt + стрілки, щоб перемістити)
web-pages-pdf-p = PDF с. { $p }
web-pages-retirer-signet-page = Вилучити закладку зі сторінки { $v0 }
web-pages-ajouter-signet-page = Додати закладку на сторінку { $v0 }
web-pages-faire-pivoter-page = Повернути сторінку { $v0 }
web-pages-inserer-page-apres-page = Вставити сторінку після сторінки { $v0 }
web-pages-inserer-page-apres = Вставити сторінку після
web-pages-dupliquer-page = Дублювати сторінку { $v0 }
web-pages-supprimer-page = Видалити сторінку { $v0 }
web-pages-page-supprimee-z-annuler = Сторінку видалено (⌘Z, щоб скасувати).
web-pages-ajouter-page = Додати сторінку
web-pages-modele = Шаблон…
web-pages-papier = Папір…
web-pages-papier-page = Папір сторінки
web-pages-papier-2 = Папір
web-pages-format = Розмір
web-pages-appliquer-toutes-pages = Застосувати до всіх сторінок
web-pages-utiliser-nouvelles-notes = Використовувати для нових нотаток
web-pages-creer-note = Створити нотатку

# web : settings
web-settings-cours-reunions-venir-note = Найближчі заняття й зустрічі, готова нотатка для кожного, нагадування, імпорт навчальної програми.
web-settings-ouvrir-calendrier = Відкрити календар
web-settings-archive-bibliotheque = Архів бібліотеки
web-settings-toutes-notes-ntb-dossiers = Усі нотатки (.ntb), папки й записи в одному zip-файлі; під час відновлення наявні нотатки зберігаються.
web-settings-exporter-bibliotheque = Експортувати бібліотеку
web-settings-restaurer-archive = Відновити архів…
web-settings-theme = Тема
web-settings-clair = Світла
web-settings-sombre = Темна
web-settings-systeme = Системна
web-settings-papier-nouvelles-notes = Папір для нових нотаток
web-settings-format-pages = Розмір сторінки
web-settings-titre-date = Назва з датою
web-settings-note-13-nov-2026 = «Нотатка від 13 лист. 2026» замість «Нотатка без назви».
web-settings-bibliotheque-cote-note = Бібліотека поруч із нотаткою
web-settings-grand-ecran = На великих екранах.
web-settings-formes-parfaites = Ідеальні фігури
web-settings-tracer-puis-maintenir-forme = Намалюйте й утримуйте: фігуру буде перемальовано.
web-settings-lignes-droites = Прямі лінії
web-settings-tracer-puis-maintenir-redresse = Намалюйте й утримуйте, щоб випрямити штрих.
web-settings-prediction-trait = Передбачення штриха
web-settings-reduit-retard-percu-encre = Зменшує відчутне відставання чорнила від кінчика.
web-settings-ecrire-avec-souris-ou = Писати мишею або пальцем
web-settings-sinon-seul-stylet-ecrit = Інакше пише лише стилус; миша й палець прокручують.
web-settings-stabilisation-defaut = Стабілізація за замовчуванням
web-settings-aucune = Немає
web-settings-faible = Слабка
web-settings-moyenne = Середня
web-settings-forte = Сильна
web-settings-affichage-notes = Вигляд нотаток
web-settings-grille = Сітка
web-settings-liste = Список
web-settings-effacer = Стерти
web-settings-notes-supprimees-restent-30 = Видалені нотатки зберігаються 30 днів у «Нещодавно видалених», а потім стираються.
web-settings-1-note-trouve-actuellement = Зараз там 1 нотатка.
web-settings-notes-trouvent-actuellement =
    { $n ->
        [one] Зараз там { $n } нотатка.
        [few] Зараз там { $n } нотатки.
        [many] Зараз там { $n } нотаток.
       *[other] Зараз там { $n } нотатки.
    }
web-settings-ouvrir-supprimees-recemment = Відкрити «Нещодавно видалені»
web-settings-sections-reglages = Розділи налаштувань
web-settings-fermer-reglages = Закрити налаштування
web-settings-stockage = Сховище
web-settings-utilise-mo-go-disponibles = Використано: { $v0 } МБ з { $v1 } ГБ доступних.
web-settings-stockage-persistant-accorde-navigateur = Постійне сховище надано: браузер не стиратиме його, щоб звільнити місце.
web-settings-stockage-persistant-non-accorde = Постійне сховище не надано: установіть Dowze Note (PWA), щоб запросити знову.
web-settings-hayro-web-worker = hayro у Web Worker
web-settings-encre-web = Dowze Note { $v0 } (веб)
web-settings-coquille-dioxus-web-canevas = Вебоболонка Dioxus, полотно nb-render (wgpu), текст nb-text, PDF nb-pdf ({ $pdf }), сховище nb-store (IndexedDB).
web-settings-mesures-session = Вимірювання сеансу: { $lat }
web-settings-licences = Ліцензії
web-settings-icones-lucide-isc-polices = Значки Lucide (ISC). Шрифти Inter, JetBrains Mono, Noto Sans Arabic і Hebrew (SIL OFL 1.1). Рушії: wgpu, lyon, parley, hayro, krilla (MIT / Apache-2.0).
web-settings-synchronisation-ne-tourne-que = Синхронізація працює лише у вкладці, де Dowze Note відкрито для редагування.
web-settings-statut = Стан
web-settings-op-attente-envoi =
    { $pending_ops ->
        [one] { $pending_ops } операція очікує надсилання
        [few] { $pending_ops } операції очікують надсилання
        [many] { $pending_ops } операцій очікують надсилання
       *[other] { $pending_ops } операції очікують надсилання
    }
web-settings-presents = Наявні:{" "}
web-settings-serveur = Сервер
web-settings-jeton-acces = Токен доступу
web-settings-synchronisation-desactivee = Синхронізацію вимкнено
web-settings-synchronisation-configuree = Синхронізацію налаштовано
web-settings-desactiver = Вимкнути
web-settings-compte-encre = Обліковий запис Dowze Note
web-settings-compte = Обліковий запис
web-settings-apparence = Вигляд
web-settings-editeur-notes = Редактор нотаток
web-settings-ecriture-dessin = Рукописний текст і малювання
web-settings-synchronisation = Синхронізація
web-settings-supprimees-recemment = Нещодавно видалені
web-settings-propos = Про програму
web-settings-serveur-notes-compte-apparaissent = Сервер { $srv } · нотатки облікового запису зʼявляються в бібліотеці й синхронізуються під час відкриття.
web-settings-mode-local = Локальний режим
web-settings-encre-fonctionne-sans-compte = Dowze Note працює без облікового запису: нотатки зберігаються в цьому браузері (IndexedDB) і доступні офлайн.
web-settings-lien-connexion-envoye-adresse = На вашу адресу буде надіслано посилання для входу; відкрийте його в цьому браузері. Після цього синхронізація ввімкнеться сама.
web-settings-envoi-lien-impossible = Не вдається надіслати посилання

# web : study
web-study-cartes-importees = Картки імпортовано
web-study-revision = Повторення
web-study-revision-2 = Повторення · { $deck_name }
web-study-terminer-seance = Завершити сеанс
web-study-revisee-restante = Повторено: { $done } · залишилось: { $remaining }
web-study-seance-terminee-bravo = Сеанс завершено. Чудово!
web-study-afficher-reponse-espace = Показати відповідь (Пробіл)
web-study-difficulte = Складність
web-study-revoir = Ще раз
web-study-difficile = Важко
web-study-correct = Добре
web-study-facile = Легко
web-study-fermer-cartes-etude = Закрити навчальні картки
web-study-cartes-nouvelles-cours-revoir =
    { $cards ->
        [one] { $cards } картка
        [few] { $cards } картки
        [many] { $cards } карток
       *[other] { $cards } картки
    } · нові: { $new } · вивчаються: { $learning } · до повторення: { $review }
web-study-aucun-paquet-note = У цій нотатці немає колод.
web-study-nouveau-paquet = Нова колода
web-study-nom-nouveau-paquet = Назва нової колоди
web-study-retour-paquets = Назад до колод
web-study-reactiver = Відновити
web-study-suspendre = Призупинити
web-study-reactiver-carte = Відновити картку
web-study-suspendre-carte = Призупинити картку
web-study-supprimer-carte = Видалити картку
web-study-recto = Лицьовий бік
web-study-recto-nouvelle-carte = Лицьовий бік нової картки
web-study-verso = Зворотний бік
web-study-verso-nouvelle-carte = Зворотний бік нової картки
web-study-ajouter-carte = Додати картку
web-study-exporter-csv = Експортувати як CSV
web-study-supprimer-paquet = Видалити колоду

# web : toolbox
web-toolbox-boite-outils = Панель інструментів
web-toolbox-annuler-z = Скасувати (⌘Z)
web-toolbox-retablir-z = Повторити (⇧⌘Z)
web-toolbox-retablir = Повторити
web-toolbox-couleur-prise = Вибраний колір: { $to_hex }
web-toolbox-pipette-touchez-couleur-page = Піпетка: торкніться кольору на сторінці.
web-toolbox-touchez-page-creer-zone = Торкніться сторінки, щоб створити текстове поле. Торкніться наявного поля, щоб редагувати його.
web-toolbox-reglages = Налаштування: { $label }
web-toolbox-couleurs = Кольори
web-toolbox-couleurs-recentes = Нещодавні кольори
web-toolbox-palette-compacte = Компактна палітра
web-toolbox-plus-couleurs = Більше кольорів
web-toolbox-palette-etendue = Розширена палітра
web-toolbox-palette = Палітра
web-toolbox-hex = Hex
web-toolbox-code-hexadecimal-invalide-6 = Недійсний шістнадцятковий код (6 символів).
web-toolbox-pipette = Піпетка
web-toolbox-pipette-prendre-couleur = Піпетка: взяти колір
web-toolbox-epaisseur = Товщина
web-toolbox-cran = Крок { $step_label }
web-toolbox-style = Стиль
web-toolbox-style-trait = Стиль штриха
web-toolbox-pression = Натиск
web-toolbox-fixe = Фіксована
web-toolbox-tirets = Штрихи
web-toolbox-stabilisation = Стабілізація
web-toolbox-plateau-styles = Лоток стилів
web-toolbox-plateau = Лоток
web-toolbox-style-deja-present-ou = Стиль уже є або лоток заповнено (8).
web-toolbox-retirer-style = Вилучити стиль { $v0 }
web-toolbox-type-gomme = Тип гумки
web-toolbox-trait-entier = Увесь штрих
web-toolbox-partielle = Часткова
web-toolbox-taille = Розмір
web-toolbox-cran-12 = Крок { $v0 } з 12
web-toolbox-mode-selection = Режим вибору
web-toolbox-main-levee = Довільно
web-toolbox-rectangle = Прямокутник
web-toolbox-entourez-objets-puis-glissez = Обведіть обʼєкти, а потім перетягніть усередині, щоб перемістити їх.
web-toolbox-forme = Фігура
web-toolbox-remplissage = Заливка
web-toolbox-astuce-avec-stylo-tracez = Порада: намалюйте ручкою фігуру й утримуйте, щоб зробити її ідеальною.
web-toolbox-image-ou-pdf = Зображення або PDF…
web-settings-langue = Мова
web-settings-langue-navigateur = Мова браузера

# web : live
web-live-transcription-direct = Транскрибування наживо
web-live-en-direct = Наживо
web-live-connexion = Підключення до транскрибування наживо…
web-live-interrompue = Транскрибування наживо перервано ({ $reason })
web-live-enregistree =
    Транскрипцію наживо збережено ({ $n ->
        [one] { $n } сегмент
        [few] { $n } сегменти
        [many] { $n } сегментів
       *[other] { $n } сегмента
    }).

## Оболонка для компʼютера (apps/dowze-note-desktop), ключі `desktop-<module>-…`; підписка (екран 43).
desktop-billing-per-month = / місяць
desktop-billing-per-year = / рік
desktop-billing-price-at-checkout = Ціну буде показано під час оплати
desktop-billing-link-unknown = Нерозпізнане посилання на оплату.
desktop-billing-browser-opened = Сторінку оплати відкрито в браузері.
desktop-billing-error-other = Покупка не вдалася ({ $code }).
desktop-billing-hidden = Цю функцію вимкнено вашою організацією.
desktop-billing-quota-title = Ліміт вичерпано
desktop-billing-upgrade-body = Виберіть план, який вам підходить: ви оплачуєте в браузері, і план стає активним, щойно ви повернетеся.
desktop-billing-free-desc = Базові функції з редагованими нотатками ({ $limit }), без синхронізації та автоматичного резервного копіювання.
desktop-billing-free-desc-unlimited = Обмежений доступ до розширених функцій.
desktop-billing-opening-checkout = Відкриття сторінки оплати…
desktop-billing-verifying = Перевірка покупки…
desktop-billing-refreshing = Оновлення плану…
desktop-billing-bullets-notes = Необмежені нотатки | Синхронізація й резервне копіювання | Пошук у рукописному тексті
desktop-billing-bullets-study = Усе з плану «Нотатки» | Підсумки, тести й картки ШІ | Транскрибування записів
desktop-billing-bullets-study-max = Усе з плану «Навчання» | Без місячного ліміту ШІ | Транскрибування наживо | Чат з усією бібліотекою
desktop-billing-welcome-notes = Тепер ваші нотатки необмежені, синхронізовані й мають резервні копії.
desktop-billing-welcome-study = Підсумки, тести, картки й транскрипції готові: відкрийте нотатку, щоб почати.
desktop-billing-welcome-study-max = Увесь ШІ Dowze Note без місячного ліміту, зокрема транскрибування наживо.
desktop-billing-welcome-generic = Новий план активний на всіх ваших пристроях.
desktop-billing-cap-generic = Ця функція не входить у ваш поточний план.
desktop-billing-cap-ai-chat = Чат із нотатками входить у плани «Навчання».
desktop-billing-cap-ai-summaries = Підсумки ШІ входять у плани «Навчання».
desktop-billing-cap-ai-study = Тести й картки ШІ входять у плани «Навчання».
desktop-billing-cap-ai-realtime-notes = «Доповнити мої нотатки» входить у плани «Навчання».
desktop-billing-cap-live-transcription = Транскрибування наживо входить у план «Навчання Max».
desktop-billing-cap-youtube-import = Навчання з відео YouTube входить у плани «Навчання».
desktop-billing-cap-link-sharing = Для спільного доступу за посиланням потрібен платний план.
desktop-billing-cap-live-collaboration = Для спільної роботи в реальному часі потрібен платний план.

# web : a11y (доступність, етап 7)
web-a11y-aller-contenu = Перейти до вмісту
web-a11y-editeur-note = Редактор нотатки
web-a11y-plan-note = Структура нотатки
web-a11y-texte-note = Текст нотатки
web-a11y-page = Сторінка { $n }
web-a11y-page-courante = (поточна сторінка)
web-a11y-page-pdf = (сторінка PDF)
web-a11y-page-signet = (у закладках)
web-a11y-aller-page = Показати цю сторінку
web-a11y-traits =
    { $n ->
        [one] { $n } рукописний штрих.
        [few] { $n } рукописні штрихи.
        [many] { $n } рукописних штрихів.
       *[other] { $n } рукописного штриха.
    }
web-a11y-ecriture-reconnue = Розпізнаний рукописний текст:
web-a11y-ecriture-non-reconnue = Рукописний текст ще не розпізнано (Налаштування → Рукописний текст і малювання → Розпізнавання).
web-a11y-ajouter-bloc-texte = Додати текстовий блок
web-a11y-bloc-texte-ajoute = Текстовий блок додано: введіть текст, Esc — завершити.
web-a11y-modifier = Редагувати
web-a11y-modifier-bloc = Редагувати — { $text }
web-a11y-objets-page = Об’єкти на сторінці
web-a11y-objet-texte = Текстовий блок: { $text }
web-a11y-objet-image = Зображення
web-a11y-objet-forme = Фігура
web-a11y-objet-formule = Формула: { $latex }
web-a11y-objet-tableau = Таблиця
web-a11y-objet-enregistrement = Аудіозапис
web-a11y-objet-selectionne = Об’єкт вибрано на полотні.
web-a11y-sans-titre = Без назви
web-a11y-resume-note = Нотатка «{ $title }», { $pages ->
        [one] { $pages } сторінка
        [few] { $pages } сторінки
        [many] { $pages } сторінок
       *[other] { $pages } сторінки
    }, показано сторінку { $page }; { $strokes ->
        [one] { $strokes } штрих
        [few] { $strokes } штрихи
        [many] { $strokes } штрихів
       *[other] { $strokes } штриха
    }, { $objects ->
        [one] { $objects } об’єкт
        [few] { $objects } об’єкти
        [many] { $objects } об’єктів
       *[other] { $objects } об’єкта
    }. Натисніть Tab, щоб перейти до структури нотатки: вона зачитує текст і перелічує об’єкти.
web-a11y-synchronisation = Синхронізація: { $status }
web-a11y-synchronisation-erreur = Помилка синхронізації: { $error }
web-a11y-enregistrement-demarre = Запис розпочато
web-a11y-enregistrement-pause = Запис призупинено
web-a11y-enregistrement-arrete = Запис зупинено
web-a11y-raccourcis-clavier = Клавіатурні скорочення
web-a11y-raccourcis-general = Загальні
web-a11y-raccourcis-editeur = Редактор
web-a11y-raccourcis-audio = Аудіо
web-a11y-raccourcis-lettres-canevas = Однолітерні скорочення (інструменти) працюють, лише коли фокус на полотні.
web-a11y-raccourci-nouvelle-note = Нова нотатка
web-a11y-raccourci-ouvrir-note = Відкрити нотатку
web-a11y-raccourci-rechercher = Пошук (у бібліотеці або нотатці)
web-a11y-raccourci-reglages = Налаштування
web-a11y-raccourci-aide = Цей список скорочень
web-a11y-raccourci-echap = Закрити діалог, меню або зняти виділення
web-a11y-raccourci-tab = Перейти до наступного або попереднього елемента керування
web-a11y-raccourci-fleches-barres = Переміщення панеллю інструментів або меню
web-a11y-raccourci-annuler = Скасувати · повторити
web-a11y-raccourci-tout-selectionner = Вибрати все на сторінці
web-a11y-raccourci-copier = Копіювати · вирізати · вставити
web-a11y-raccourci-dupliquer = Дублювати виділене
web-a11y-raccourci-grouper = Згрупувати · розгрупувати
web-a11y-raccourci-outil-numero = Вибрати інструмент на панелі за його позицією
web-a11y-raccourci-zoom = Збільшити · зменшити · 100 %
web-a11y-raccourci-imprimer = Друк · презентація
web-a11y-raccourci-pages = Попередня · наступна сторінка
web-a11y-raccourci-defiler = Прокрутити нотатку (полотно)
web-a11y-raccourci-supprimer = Видалити виділене
web-a11y-raccourci-espace = Утримуйте, щоб переміщати вигляд
web-a11y-raccourci-lettres = Інструменти: перо, маркер, гумка, текст…
web-a11y-raccourci-enregistrer = Почати · зупинити запис
web-a11y-raccourci-lecture = Відтворити · пауза
web-a11y-raccourci-sauter = Назад · вперед на 10 с
web-a11y-touche-echap = Esc
web-a11y-touche-espace = Пробіл
web-a11y-touche-suppr = Delete
web-a11y-touches-pages = Page Up · Page Down

## Coquille de bureau : reconnaissance, étude, bibliothèque, audio
desktop-recognize-langue-globale = Загальна мова
desktop-recognize-ecriture-reconnaissance = Рукописний текст і розпізнавання
desktop-recognize-reconnaissance-ecriture-n-pas-incluse = Розпізнавання рукописного тексту не входить у цю версію.
desktop-recognize-aucun-moteur-ecriture-telechargez-modele = Немає рушія рукописного тексту: завантажте модель PP-OCRv5 нижче.
desktop-recognize-langue-ecriture = МОВА РУКОПИСНОГО ТЕКСТУ
desktop-recognize-defaut = Типово
desktop-recognize-convertir-formules-latex = Перетворювати формули на LaTeX
desktop-recognize-indexer-ecriture-documents = Індексувати рукописний текст і документи
desktop-recognize-indexation-tourne-repos-rend-ecriture = Індексування працює, коли застосунок неактивний, і робить рукописний текст, скановані PDF і зображення доступними для пошуку.
desktop-recognize-modeles = МОДЕЛІ
desktop-recognize-telecharges-demande-cache-encre-jamais = Завантажуються на вимогу в кеш Dowze Note; ніколи не постачаються разом із застосунком.
desktop-recognize-installe = Встановлено
desktop-recognize-modele-installe = Модель встановлено.
desktop-recognize-nouveau-graphe = Новий графік
desktop-recognize-modifier-graphe = Редагувати графік
desktop-recognize-fonctions = ФУНКЦІЇ
desktop-recognize-bornes = ДІАПАЗОНИ
desktop-recognize-axe-x-automatique = Автоматична вісь x
desktop-recognize-x = x від / до
desktop-recognize-axe-y-automatique = Автоматична вісь y
desktop-recognize-y = y від / до
desktop-recognize-affichage = ВІДОБРАЖЕННЯ
desktop-recognize-courbes-seules-sans-axes = Лише криві (без осей)
desktop-recognize-axe-x = Вісь x
desktop-recognize-etiquette = підпис
desktop-recognize-axe-y = Вісь y
desktop-recognize-apercu = ПОПЕРЕДНІЙ ПЕРЕГЛЯД
desktop-recognize-apercu-graphe = Попередній перегляд графіка
desktop-recognize-points-remarquables = КЛЮЧОВІ ТОЧКИ
desktop-learn-passez-offre-superieure-continuer = Щоб продовжити, перейдіть на вищий план.
desktop-learn-fonction-non-incluse-offre = Не входить у ваш план.
desktop-learn-fermer-etude = Закрити навчання
desktop-learn-fonctions-etude-ia-passent-serveur = Функції навчання з ШІ працюють через сервер Dowze Note. Введіть його адресу в розділі Налаштування › Синхронізація.
desktop-learn-ouvrir-reglages = Відкрити налаштування
desktop-learn-bonne-reponse = , правильна відповідь
desktop-learn-reponse-incorrecte = , неправильна відповідь
desktop-learn-explication-cours = Пояснення…
desktop-learn-explication = ПОЯСНЕННЯ
desktop-learn-precedent = Назад
desktop-learn-continuer = Продовжити
desktop-learn-parfait = Чудово!
desktop-learn-bien-joue = Молодець!
desktop-learn-continuez-reviser = Продовжуйте навчання
desktop-learn-resume-note-ses-points-cles = Підсумок нотатки, ключові моменти й завдання.
desktop-learn-points-cles = КЛЮЧОВІ МОМЕНТИ
desktop-learn-faire = ЗАВДАННЯ
desktop-learn-questions-choix-multiple-vous-tester = Запитання з вибором відповіді для самоперевірки (щонайменше 250 слів).
desktop-learn-fiches-recto-verso-generees-depuis = Двосторонні картки, створені з нотатки й додані до її навчальних карток.
desktop-learn-ouvrir-cartes-etude = Відкрити навчальні картки
desktop-learn-reunit-notes-transcription-enregistrement-notes = Поєднує ваші нотатки й транскрипцію запису в повні нотатки; ваш власний текст залишається жирним.
desktop-learn-completer = Доповнити
desktop-learn-discuter-avec-notes = Чат із нотатками
desktop-learn-posez-question-note-toute-bibliotheque = Поставте запитання про цю нотатку або всю бібліотеку.
desktop-learn-cours = Виконується…
desktop-learn-renvoyer = Надіслати повторно
desktop-learn-discussion = Чат
desktop-learn-conversations = Розмови
desktop-learn-fermer-discussion = Закрити чат
desktop-learn-discussion-passe-serveur-encre-indiquez = Чат працює через сервер Dowze Note. Введіть його адресу в розділі Налаштування › Синхронізація.
desktop-learn-aucune-conversation = Немає розмов.
desktop-learn-supprimer-conversation = Видалити розмову
desktop-learn-posez-question-toute-bibliotheque = Поставте запитання про всю бібліотеку.
desktop-learn-posez-question-note = Поставте запитання про цю нотатку.
desktop-learn-assistant-repond-partir-notes-demande = Асистент відповідає на основі ваших нотаток і просить дозволу, перш ніж щось робити.
desktop-learn-limite-usage-ia-atteinte = Ліміт використання ШІ вичерпано
desktop-learn-quota-discussions-epuise-periode = Ви використали квоту чату на цей період.
desktop-learn-envoi-cours = , вивантаження
desktop-learn-echec = , помилка
desktop-learn-envoi = Надсилання…
desktop-learn-joindre-image-4-plus = Прикріпити зображення (до 4)
desktop-learn-limite-usage-atteinte = Ліміт використання вичерпано
desktop-learn-demandez-notes = Запитайте свої нотатки…
desktop-learn-arreter-reponse = Зупинити відповідь
desktop-library-modifier-dossier = Редагувати папку…
desktop-library-inserer-dossier = Вставити папку
desktop-library-inserer-sujet = Вставити тему
desktop-library-barre-laterale-bibliotheque = Бічна панель бібліотеки
desktop-library-favorite = , вибране
desktop-library-deplacer-vers = Перемістити до…
desktop-library-exporter = Експортувати…
desktop-library-terminer-selection = Завершити вибір
desktop-library-discuter-avec-toute-bibliotheque = Чат з усією бібліотекою
desktop-library-nouvelle-note-avec-enregistrement = Нова нотатка із записом
desktop-library-nouveau = Створити
desktop-library-nouvelle-note-depuis-modele = Нова нотатка із шаблону…
desktop-library-importer-fichier = Імпортувати файл
desktop-library-notes-sont-supprimees-definitivement-apres = Нотатки остаточно видаляються через 30 днів.
desktop-library-vider-corbeille = Очистити кошик
desktop-library-dossiers = ПАПКИ
desktop-library-aucune-note-selectionnee = Не вибрано жодної нотатки
desktop-library-tout-deselectionner = Скасувати весь вибір
desktop-library-ordre-croissant = За зростанням
desktop-library-ordre-decroissant = За спаданням
desktop-audio-extra-niveau-micro = Рівень мікрофона
desktop-audio-extra-niveau-son-ordinateur = Рівень звуку комп’ютера
desktop-audio-extra-enregistrer = ЗАПИС
desktop-audio-extra-micro = Мікрофон
desktop-audio-extra-son-ordinateur = Звук комп’ютера
desktop-audio-extra-visioconference-video = Відеодзвінок, відео
desktop-audio-extra-micro-ordinateur = Мікрофон + комп’ютер
desktop-audio-extra-reunion-voix-celle-autres = Зустріч: ваш голос і голоси інших
desktop-audio-extra-acces-son-ordinateur-refuse = Доступ до звуку комп’ютера заборонено.
desktop-audio-extra-ouvrir-reglages-systeme = Відкрити системні налаштування
desktop-audio-extra-sources = ДЖЕРЕЛА
desktop-audio-extra-ordinateur = Комп’ютер
desktop-audio-extra-gain-micro = Підсилення мікрофона
desktop-audio-extra-gain-ordinateur = Підсилення комп’ютера
desktop-audio-extra-gain-son-ordinateur = Підсилення звуку комп’ютера
desktop-audio-extra-j-utilise-ecouteurs = Я використовую навушники
desktop-audio-extra-voix-n-jamais-attenuee = Ваш голос ніколи не приглушується.
desktop-audio-extra-sans-ecouteurs-micro-attenue-quand = Без навушників мікрофон приглушується, коли комп’ютер відтворює звук (запобігає луні).
desktop-audio-extra-pret = , готово
desktop-audio-extra-equilibre = збалансована
desktop-audio-extra-precis = точна
desktop-audio-extra-pret-utilise = Готово · використовується
desktop-audio-extra-modeles-transcription = Моделі транскрибування
desktop-audio-extra-transcription-se-fait-cet-ordinateur = Транскрибування виконується на цьому комп’ютері. Моделі завантажуються в кеш Dowze Note під час першого використання (нікуди не надсилаються); що більша модель, то вона точніша й повільніша.
desktop-audio-extra-transcrit = Транскрибовано
desktop-audio-extra-transcription-indisponible-version = Транскрибування недоступне в цій версії.
desktop-audio-extra-modeles = Моделі…
desktop-audio-extra-pas-moteur-cet-appareil-transcription = На цьому пристрої немає рушія: транскрибування виконується через сервер.
desktop-audio-extra-direct = НАЖИВО
desktop-audio-extra-transcription-direct-interrompue = Транскрибування наживо зупинено
desktop-audio-extra-aucun-passage-trouve = Фрагментів не знайдено.
desktop-audio-extra-aucun-enregistrement-transcrire-note = У цій нотатці немає записів для транскрибування.
desktop-audio-extra-relancer = Повторити
desktop-settings-language = Мова
desktop-settings-language-hint = Мова інтерфейсу одразу застосовується до всіх вікон.

## Bureau : application, éditeur, calendrier, abonnement
desktop-app-outils-boite = Інструменти панелі
desktop-app-outils-masques = ПРИХОВАНІ ІНСТРУМЕНТИ
desktop-app-titre-dossier = Назва папки
desktop-app-emoji = Емодзі
desktop-app-facultatif-remplace-couleur = (необов’язково, замінює колір)
desktop-app-papier-format = Папір і розмір
desktop-app-page-courante = Поточна сторінка
desktop-app-passer-tableau-blanc = Перейти на дошку?
desktop-app-contenu-suivra-marges-limites-pages = Вміст підлаштується під поля й межі сторінок. Усе, що поза ними, буде приховано, але його можна відновити.
desktop-app-limites-page-disparaissent-contenu-peut = Межі сторінок зникнуть. Вміст може трохи переставитися; нічого не втрачається.
desktop-app-note-devient-surface-infinie = Нотатка стає нескінченним полотном.
desktop-app-glissez-poignee-reordonner-dupliquez-stylo = Перетягніть маркер, щоб змінити порядок. Дублюйте ручку, щоб зберегти два налаштування; приховайте інструменти, якими користуєтеся рідко. ⌘1…⌘9 відповідають цьому порядку.
desktop-app-pdf = PDF
desktop-app-note-encre-notability-ntb = Нотатка Dowze Note / Notability (.ntb)
desktop-app-images-png = Зображення PNG
desktop-app-images-jpeg = Зображення JPEG
desktop-app-texte-note-zones-corps-tableaux = Текст нотатки (поля, основний текст, таблиці, формули)
desktop-app-markdown = Markdown
desktop-app-rtf = RTF
desktop-app-rechercher-note = Шукати нотатку…
desktop-app-ouvrir-ici = Відкрити тут
desktop-app-ajouter-page-depuis-modele = Додати сторінку із шаблону
desktop-app-format-celui-reglages = Розмір: як у налаштуваннях
desktop-app-connexion-reussie = Підключено
desktop-app-demande-refusee = Запит відхилено
desktop-app-application-non-verifiee-n-autorisez = Неперевірений застосунок: дозволяйте, лише якщо довіряєте йому.
desktop-app-creer-notes-accorde = Створювати нотатки (дозволено)
desktop-app-ne-pourra-rien-creer-modifier = Не зможе нічого створювати, змінювати чи видаляти
desktop-app-autoriser-aussi-creation-notes = Також дозволити створювати нотатки
desktop-app-annuler-revenir-arriere = Скасувати й повернутися
desktop-app-signalement-aide-ameliorer-reponses-ia = Ваша скарга допомагає покращити відповіді ШІ. Уривок відповіді буде надіслано на перевірку.
desktop-app-motif = ПРИЧИНА
desktop-app-commentaire-facultatif = Коментар (необов’язково)
desktop-app-importer-video-youtube = Імпортувати відео YouTube
desktop-app-encre-cree-note-avec-transcription = Dowze Note створює нотатку з транскрипцією відео з позначками часу (якщо є субтитри).
desktop-app-https-www-youtube-com-watch = https://www.youtube.com/watch?v=…
desktop-app-importer = Імпортувати
desktop-app-audio-transcription = Аудіо й транскрибування
desktop-app-ia-apps-ia = ШІ та застосунки ШІ
desktop-app-afficher-bibliotheque-cote-editeur = Показувати бібліотеку поруч із редактором
desktop-app-francais = Français
desktop-app-english = English
desktop-app-reconnaissance-formes-tracer-puis-maintenir = Розпізнавання фігур (намалюйте й утримуйте)
desktop-app-ecrire-avec-souris-trackpad-sinon = Писати мишею або трекпедом (інакше: прокручування)
desktop-app-titre-defaut-date = Типова назва з датою
desktop-app-tri = Сортування
desktop-app-archive = Архів
desktop-app-toute-bibliotheque-fichier-zip-notes = Уся ваша бібліотека в одному файлі .zip (нотатки .ntb, папки, записи, повторення), який можна відновити тут або на іншому пристрої. Наявну нотатку буде відновлено як копію.
desktop-app-audio-indisponible-cet-ordinateur = Аудіо недоступне на цьому комп’ютері.
desktop-app-transcription = ТРАНСКРИБУВАННЯ
desktop-app-sous-titres-direct-pendant-enregistrement = Субтитри наживо під час запису
desktop-app-modeles-telecharges-premier-usage-cache = Моделі (завантажуються в кеш Dowze Note під час першого використання)
desktop-app-desactivee-defaut-notes-restent-cet = Типово вимкнено: ваші нотатки залишаються на цьому пристрої, доки не вказано сервер.
desktop-app-adresse-serveur = Адреса сервера
desktop-app-wss-serveur-exemple-v1-sync = wss://server.example/v1/sync (порожньо = вимкнено)
desktop-app-jeton = Токен
desktop-app-presents-note = Зараз у цій нотатці
desktop-app-demarrage = Запуск
desktop-app-ouvrir-encre-ouverture-session = Відкривати Dowze Note під час входу
desktop-app-icone-barre-menus-reunions-enregistrement = Значок у рядку меню (зустрічі, запис)
desktop-app-sans-icone-encre-ne-s = Без значка Dowze Note не відкривається під час входу й завершує роботу разом з останнім вікном.
desktop-app-garder-ordinateur-eveille-pendant-enregistrement = Не давати комп’ютеру засинати під час запису
desktop-app-mises-jour = Оновлення
desktop-app-canal = Канал
desktop-app-stable = Стабільний
desktop-app-beta = Бета
desktop-app-rechercher-mises-jour = Перевірити оновлення
desktop-app-redemarrer-mettre-jour = Перезапустити для оновлення
desktop-app-services-systeme-inactifs-session-captures = Системні служби вимкнено в цьому сеансі (знімки екрана або тести).
desktop-app-ia = ШІ
desktop-app-fonctions-ia-passent-serveur-encre = Функції ШІ працюють через сервер Dowze Note: вкажіть його адресу в розділі Синхронізація.
desktop-app-apps-ia = Застосунки ШІ
desktop-app-apps-ia-peuvent-chercher-lire = Застосунки ШІ можуть шукати й читати ваші нотатки, не змінюючи їх.
desktop-app-revoquer = Відкликати
desktop-app-aucune-app-connectee = Немає підключених застосунків.
desktop-app-autoriser-app-lien-encre-mcp = Дозволити застосунок (посилання dowze-note://mcp-consent…)
desktop-app-encre-mcp-consent-request-id = dowze-note://mcp-consent?request_id=…
desktop-app-afficher-notes-supprimees = Показати видалені нотатки
desktop-app-prise-notes-manuscrites-icones-lucide = Рукописні нотатки. Значки Lucide (ліцензія ISC).
desktop-app-fichier = Файл
desktop-app-imprimer = Друкувати…
desktop-app-exporter-pages-images = Експортувати сторінки як зображення…
desktop-app-importer-video-youtube-2 = Імпортувати відео YouTube…
desktop-app-convertir-document-office-serveur = Перетворити документ Office (сервер)…
desktop-app-reglages = Налаштування…
desktop-app-fermer-fenetre = Закрити вікно
desktop-app-edition = Редагування
desktop-app-taille-reelle = Справжній розмір
desktop-app-etude-ia = Навчання (ШІ)
desktop-app-basculer-clair-sombre = Світла / темна тема
desktop-app-propos-encre = Про Dowze Note
desktop-app-retourner-note = Повернутися до нотатки
desktop-app-enregistrement-cours = Триває запис
desktop-app-enregistrement-sera-arrete-sauvegarde-sa = Перед закриттям вікна запис буде зупинено й збережено в його нотатці.
desktop-app-continuer-enregistrement = Продовжити запис
desktop-app-arreter-fermer = Зупинити й закрити
desktop-editor-retirer-plateau = Прибрати з лотка
desktop-editor-autres-outils = Інші інструменти
desktop-editor-roue-chromatique-teinte-saturation = Колірне коло: відтінок і насиченість
desktop-editor-luminosite = Яскравість
desktop-editor-roue = Коло
desktop-editor-pipette-prendre-couleur-page = Піпетка: взяти колір зі сторінки
desktop-editor-palette-14-teintes-5-nuances = Палітра: 14 відтінків × 5 тонів
desktop-editor-code-hexadecimal = Шістнадцятковий код
desktop-editor-ajouter-plateau = Додати до лотка
desktop-editor-cotes-polygone = Сторони багатокутника
desktop-editor-moins-cotes = Менше сторін
desktop-editor-plus-cotes = Більше сторін
desktop-editor-image-cours-telechargement = Завантаження зображення
desktop-editor-chargement-page = Завантаження сторінки…
desktop-editor-telechargement-image = Завантаження зображення…
desktop-editor-g = Ж
desktop-editor-i = К
desktop-editor-s = П
desktop-editor-b = S̶
desktop-editor-ligne = +рядок
desktop-editor-ajouter-ligne-dessous = Додати рядок нижче
desktop-editor-col = +стовп.
desktop-editor-ajouter-colonne-droite = Додати стовпець праворуч
desktop-editor-ligne-2 = −рядок
desktop-editor-col-2 = −стовп.
desktop-editor-ligne-tete = Рядок заголовка
desktop-editor-avec-signet = , із закладкою
desktop-editor-monter-page = Перемістити сторінку вгору
desktop-editor-descendre-page = Перемістити сторінку вниз
desktop-editor-dupliquer-page = Дублювати сторінку
desktop-editor-pivoter-page = Повернути сторінку
desktop-editor-enregistrement-cours-ecriture = Запис зберігається
desktop-editor-enregistrer-audio-r = Записати аудіо (⌘R)
desktop-editor-mettre-pause-espace = Пауза (Пробіл)
desktop-editor-lire-audio-espace = Відтворити аудіо (Пробіл)
desktop-editor-telechargement-enregistrement = Завантаження запису…
desktop-editor-mettre-pause = Пауза
desktop-editor-lire-audio = Відтворити аудіо
desktop-editor-vitesse = ШВИДКІСТЬ
desktop-editor-0-7 = 0.7×
desktop-editor-normale = Звичайна
desktop-editor-1-25 = 1.25×
desktop-editor-1-5 = 1.5×
desktop-editor-2 = 2×
desktop-editor-reglage-son = ЗВУК
desktop-editor-amplification-voix = Підсилення голосу
desktop-editor-egaliseur-neutre = Рівний еквалайзер
desktop-editor-microphone = МІКРОФОН
desktop-editor-aucun-enregistrement-bouton-enregistrer-barre = Немає записів. Кнопка «Записати» на верхній панелі записує звук, поки ви пишете; ваше чорнило буде синхронізовано із записом.
desktop-editor-monter = Перемістити вгору
desktop-editor-descendre = Перемістити вниз
desktop-editor-modifier-extrait = Редагувати фрагмент
desktop-editor-rogner-faites-glisser-debut-fin = Обрізання: перетягніть початок і кінець.
desktop-editor-debut = Початок
desktop-editor-debut-extrait = Початок фрагмента
desktop-editor-fin = Кінець
desktop-editor-fin-extrait = Кінець фрагмента
desktop-editor-scinder-ici = Розділити тут
desktop-editor-exporter-ogg = Експортувати OGG
desktop-editor-wav = WAV
desktop-editor-m4a = M4A
desktop-editor-fusionner-enregistrements = Об’єднати записи
desktop-editor-enregistrement-commence = Запис почнеться через
desktop-editor-demarrer-maintenant = Почати зараз
desktop-editor-terminee = готово
desktop-editor-seance-terminee-cartes-reviendront-leur = Сеанс завершено. Картки повернуться, коли настане їхній час.
desktop-editor-arreter-seance = Завершити сеанс
desktop-editor-paquets = КОЛОДИ
desktop-editor-aucun-paquet-creez-importez-fichier = Немає колод. Створіть колоду або імпортуйте файл TXT, CSV чи Anki (.apkg).
desktop-editor-exporter-csv = Експортувати CSV…
desktop-editor-reviser-paquet = Повторити цю колоду
desktop-editor-cartes = КАРТКИ
desktop-editor-recto-terme-question = Лицьовий бік (термін, запитання)
desktop-editor-verso-definition-reponse = Зворотний бік (визначення, відповідь)
desktop-editor-barre-superieure-note = Верхня панель нотатки
desktop-editor-local = Локально
desktop-editor-changer-note-k = Змінити нотатку (⌘K)
desktop-editor-vue-partagee-deux-notes = Розділене подання (дві нотатки)
desktop-editor-intervertir-notes = Поміняти нотатки місцями
desktop-editor-mode-concentration = Режим зосередження (⌘.)
desktop-editor-statistiques-rendu = Статистика рендерингу
desktop-editor-partager-bientot-disponible = Поділитися (незабаром)
desktop-editor-lecture-seule-acces-ecriture-note = Лише читання — доступ на запис до цієї нотатки скасовано. Ви можете читати, переглядати й копіювати її.
desktop-editor-separateur-vue-partagee = Розділювач розділеного подання
desktop-editor-navigateur-pages = Навігатор сторінок
desktop-editor-page = Сторінка
desktop-editor-menu-selection = Меню виділення
desktop-editor-convertir-latex = Перетворити на LaTeX
desktop-editor-convertir-graphe = Перетворити на графік
desktop-editor-recolorer = Змінити колір
desktop-editor-https = https://…
desktop-editor-adresse-lien = Адреса посилання
desktop-editor-texte-affiche = Текст для показу
desktop-editor-texte-lien = Текст посилання
desktop-editor-tout = Усі
desktop-editor-nouvelle-formule = Нова формула
desktop-editor-latex-apercu-direct-page = LaTeX (попередній перегляд наживо на сторінці)
desktop-editor-source-latex-formule = Вихідний код LaTeX формули
desktop-editor-moins-lignes = Менше рядків
desktop-editor-plus-lignes = Більше рядків
desktop-editor-colonnes = Стовпці
desktop-editor-moins-colonnes = Менше стовпців
desktop-editor-plus-colonnes = Більше стовпців
desktop-editor-inserer-tableau = Вставити таблицю
desktop-editor-quitter-concentration-echap = Вийти з режиму зосередження (Esc)
desktop-editor-pipette-cliquez-couleur-prendre-echap = Піпетка: клацніть колір, який потрібно взяти (Esc — скасувати)
desktop-editor-document-pdf = Документ PDF…
desktop-editor-image = Зображення…
desktop-editor-graphe = Графік…
desktop-editor-tableau = Таблиця…
desktop-editor-formule = Формула…
desktop-editor-image-encre = Зображення в чорнило…
desktop-editor-page-depuis-modele = Сторінка із шаблону…
desktop-editor-autocollant = Наліпка…
desktop-editor-reinitialiser-0 = Скинути (⌘0)
desktop-editor-langue-ecriture = Мова рукописного тексту…
desktop-editor-disposition = МАКЕТ
desktop-editor-completer-mes-notes-ia = Доповнити мої нотатки (ШІ)
desktop-editor-imprimer-p = Друкувати… (⌘P)
desktop-editor-recopie-note-gauche = Дублювання: ліва нотатка
desktop-editor-recopie-note-droite = Дублювання: права нотатка
desktop-editor-reglages-application = Налаштування застосунку
desktop-calendar-ne-plus-me-prevenir-cet = Не нагадувати про цю подію
desktop-calendar-me-prevenir-avant-cet-evenement = Нагадати перед цією подією
desktop-calendar-options-calendrier = Параметри календаря
desktop-calendar-plus-rien-prevu-aujourd-hui = На сьогодні більше нічого не заплановано.
desktop-calendar-importer-syllabus = Імпортувати навчальну програму
desktop-calendar-mettre-jour-evenements = Оновити події…
desktop-calendar-cours-examens = Курси й іспити…
desktop-calendar-ajouter-evenement = Додати подію…
desktop-calendar-connecter-calendrier = Підключити календар…
desktop-calendar-note-cours-reunion-rappel-moment = Одна нотатка на заняття чи зустріч і нагадування, коли час записувати.
desktop-calendar-microsoft-outlook = Microsoft Outlook
desktop-calendar-google-microsoft-passent-serveur-encre = Google і Microsoft працюють через ваш сервер Dowze Note: вкажіть його в розділі Налаштування ▸ Синхронізація.
desktop-calendar-lien-ics = ПОСИЛАННЯ ICS
desktop-calendar-https-calendrier-ics = https://…/calendar.ics
desktop-calendar-cours-chimie-reunion-equipe = Заняття з хімії, нарада команди…
desktop-calendar-se-repete-chaque-semaine = Повторюється щотижня
desktop-calendar-date-aaaa-mm-jj = Дата (РРРР-ММ-ДД)
desktop-calendar-jours = Дні
desktop-calendar-heure-hh-mm = Час (ГГ:ХХ)
desktop-calendar-duree-minutes = Тривалість (хвилини)
desktop-calendar-mettre-jour-evenements-2 = Оновити події
desktop-calendar-choisissez-evenements-qui-apparaissent-venir = Виберіть, які події показувати в розділі «Найближче» і про які нагадувати.
desktop-calendar-aucun-evenement-instant = Поки немає подій.
desktop-calendar-prevenir = Нагадувати
desktop-calendar-supprimer-evenement = Видалити подію
desktop-calendar-enregistrer-modifications = Зберегти зміни
desktop-calendar-cours-examens-2 = Курси й іспити
desktop-calendar-aucun-cours-ajoutez-importez-syllabus = Немає курсів. Додайте курс або імпортуйте навчальну програму.
desktop-calendar-ouvrir-dossier = Відкрити папку
desktop-calendar-creer-dossier = Створити папку
desktop-calendar-supprimer-cours = Видалити курс
desktop-calendar-ajouter-examen = Додати іспит
desktop-calendar-ajouter-seances = Додати заняття
desktop-calendar-modifier-date = Редагувати дату
desktop-calendar-ajouter-date = Додати дату
desktop-calendar-partiel-rendu-devoir = Проміжний іспит, здача завдання…
desktop-calendar-heure-facultative = Час (необов’язково)
desktop-calendar-hh-mm = ГГ:ХХ
desktop-calendar-modifier-seances = Редагувати заняття
desktop-calendar-cours-magistral-td = Лекція, семінар…
desktop-calendar-debut-hh-mm = Початок (ГГ:ХХ)
desktop-calendar-fin-hh-mm = Кінець (ГГ:ХХ)
desktop-calendar-lieu-facultatif = Місце (необов’язково)
desktop-calendar-verifier-cours = Перевірити курс
desktop-calendar-import-syllabus = Імпорт навчальної програми
desktop-calendar-seances = ЗАНЯТТЯ
desktop-calendar-ajouter-seance = Додати заняття
desktop-calendar-dates = ДАТИ
desktop-calendar-cours-n-pas-pu-etre = Не вдалося додати курс. Спробуйте ще раз.
desktop-calendar-ajout = Додавання…
desktop-calendar-encre-rappel = Dowze Note — нагадування
desktop-calendar-enregistrez-sa-note = Запишіть у відповідну нотатку.
desktop-billing-conseillee = Рекомендовано
desktop-billing-offre = Ваш план
desktop-billing-offre-geree-organisation-contactez-son = Вашим планом керує організація: зверніться до її адміністратора, щоб перейти на вищий план.
desktop-billing-paiement-s-ouvre-navigateur-paiement = Сторінка оплати відкривається в браузері (безпечна оплата). Потім ви автоматично повернетеся до Dowze Note.
desktop-billing-connectez-compte-encre-reglages-synchronisation = Підключіть обліковий запис Dowze Note (Налаштування ▸ Синхронізація), щоб змінити план.
desktop-billing-toujours-cours-paiement-bien-recu = Ще триває: оплату отримано, активація може зайняти хвилину.
desktop-billing-instant-nous-confirmons-paiement = Хвилинку, підтверджуємо оплату.
desktop-billing-abonnement-lie-compte-encre-sans = Підписка прив’язана до вашого облікового запису Dowze Note. Без облікового запису (немає сервера в Налаштування ▸ Синхронізація) Dowze Note працює на цьому пристрої без ліміту нотаток; для функцій ШІ та синхронізації потрібен обліковий запис.
desktop-billing-offre-actuelle = ПОТОЧНИЙ ПЛАН
desktop-billing-abonne = Підписано
desktop-billing-allez-plus-loin-avec-notes = Більше можливостей для ваших нотаток
desktop-billing-notes-illimitees-synchronisation-resumes-quiz = Необмежені нотатки, синхронізація, підсумки, тести й транскрибування — залежно від плану.
desktop-billing-code-essai = КОД АБО ПРОБНИЙ ПЕРІОД
desktop-billing-actualiser-mes-droits = Оновити мій план
desktop-billing-questions-frequentes = ЧАП
desktop-billing-abonnement-suit-compte-encre-connectez = • Підписка прив’язана до облікового запису Dowze Note: увійдіть у той самий обліковий запис на інших пристроях.
desktop-billing-vous-avez-paye-mais-offre = • Оплатили, але план не змінився? Скористайтеся «Оновити мій план»; якщо не допоможе, зверніться до служби підтримки.

## Bureau : textes avec valeurs (Tr.t1 / t2 / t3)
desktop-app-deplacer = Перемістити { $a }
desktop-app-dupliquer = Дублювати { $a }
desktop-app-masquer = Приховати { $a }
desktop-app-ajouter = Додати { $a }
desktop-app-papier = Папір { $a }
desktop-app-exporter = Експортувати «{ $a }»
desktop-app-ouverte = { " " }· відкрито
desktop-app-modele = Шаблон { $a }, { $b }
desktop-app-connecter-encre = Підключити { $a } до Dowze Note
desktop-app-pourra = { $a } ЗМОЖЕ:
desktop-app-autoriser = Дозволити { $a }
desktop-app-retournez-continuer = Поверніться до { $a }, щоб продовжити.
desktop-app-modification = Змінено
desktop-app-creation = Створено
desktop-app-modification-s-attente-envoi = Змін, що очікують надсилання: { $a }
desktop-app-serveur = Сервер: { $a }
desktop-app-usage-mois-ci = Використання цього місяця: { $a }
desktop-app-note-s-recuperables-pendant-30 = Нотаток: { $a }. Їх можна відновити протягом 30 днів, потім вони видаляються остаточно. Відновлена нотатка повертається до своєї папки або до «Без папки».
desktop-app-enregistrement-cours-2 = Триває запис у { $a }
desktop-app-enregistrement-cours-3 = Триває запис у «{ $a }» · { $b }
desktop-audio-extra-source-enregistrement = Джерело запису: { $a }
desktop-audio-extra-autorise = Дозволено
desktop-audio-extra-refuse-autorisez-encre-reglages-systeme = Заборонено: дозвольте Dowze Note в системних налаштуваннях
desktop-audio-extra-pas-encore-demande-systeme-demandera = Ще не запитано: система запитає під час першого запису
desktop-audio-extra-verifie-enregistrement-systeme-ne-permet = Перевіряється під час запису (система не дозволяє застосункам це читати)
desktop-audio-extra-indisponible-cet-ordinateur = Недоступно на цьому комп’ютері
desktop-audio-extra-db = { $a } дБ
desktop-audio-extra-telechargement = , завантаження { $a }%
desktop-audio-extra-telechargement-2 = Завантаження… { $a }%
desktop-audio-extra-telechargement-interrompu-reprise-possible = Завантаження призупинено на { $a }% (можна продовжити)
desktop-audio-extra-supprimer-modele = Видалити модель { $a }
desktop-audio-extra-langue-transcription = Мова транскрибування: { $a }
desktop-audio-extra-telechargement-modele = Завантаження моделі… { $a }%
desktop-audio-extra-transcription = Транскрибування… { $a }%
desktop-audio-extra-modele = Модель: { $a }
desktop-audio-extra-lire-passage = Відтворити з { $a }: { $b }
desktop-audio-extra-sous-titres-direct = Субтитри наживо: { $a }
desktop-billing-mensuel = Щомісяця
desktop-billing-annuel = Щороку
desktop-billing-choisir = Вибрати { $a }
desktop-calendar-connecte = Підключено до { $a }
desktop-calendar-ajoute-vous = { " " }· додано вами
desktop-calendar-supprimer = Видалити «{ $a }»
desktop-calendar-examen = Іспит
desktop-calendar-termine = { " " }· завершено
desktop-calendar-modifier = Редагувати «{ $a }»
desktop-calendar-retirer = Прибрати «{ $a }»
desktop-editor-style-favori = Улюблений стиль { $a }
desktop-editor-couleur-recente = Нещодавній колір { $a }
desktop-editor-teinte-nuance = Відтінок { $a }, тон { $b }
desktop-editor-page-note = Сторінка нотатки { $a }
desktop-editor-taille = Розмір { $a }
desktop-editor-page-2 = Сторінка { $a }
desktop-editor-arreter-enregistrement = Зупинити запис, { $a }
desktop-editor-vitesse-2 = Швидкість { $a }
desktop-editor-pause = Пауза ·{ " " }
desktop-editor-enregistrement = Запис ·{ " " }
desktop-editor-graves = Низькі
desktop-editor-bas-mediums = Нижні середні
desktop-editor-mediums = Середні
desktop-editor-aigus = Високі
desktop-editor-brillance = Присутність
desktop-editor-microphone-2 = Мікрофон { $a }
desktop-editor-enregistrement-commence-2 = Запис почнеться через { $a }
desktop-editor-restante-s = Залишилося: { $a }
desktop-editor-vue-s = Переглянуто: { $a }
desktop-editor-cartes-2 = { $a }, карток: { $b }
desktop-editor-carte-s = Карток: { $a }
desktop-editor-nouvelle-s = Нових: { $a }
desktop-editor-cours-apprentissage = Вивчаються: { $a }
desktop-editor-revoir = До повторення: { $a }
desktop-editor-supprimer-carte = Видалити картку { $a }
desktop-editor-modification-s-attente = , змін в очікуванні: { $a }
desktop-editor-synthese-quiz-fiches = Підсумок, тест, картки
desktop-editor-etude-ia-serveur-non-configure = Навчання з ШІ: сервер не налаштовано
desktop-editor-discussion-serveur-non-configure = Чат: сервер не налаштовано
desktop-editor-fermer-onglet = Закрити вкладку { $a }
desktop-editor-zoom = Масштаб { $a }
desktop-editor-convertir-texte-indisponible-version = Перетворити на текст: недоступно в цій версії
desktop-editor-convertir-latex-indisponible-version = Перетворити на LaTeX: недоступно в цій версії
desktop-editor-convertir-graphe-indisponible-version = Перетворити на графік: недоступно в цій версії
desktop-editor-aucun-autocollant-selectionnez-traits-lasso = Немає наліпок. Виділіть штрихи ласо, а потім виберіть «Зберегти як наліпку».
desktop-editor-autocollant-2 = Наліпка { $a }
desktop-learn-usage-ia = Використання ШІ: { $a }
desktop-learn-question = Запитання { $a } з { $b }
desktop-learn-score = Результат: { $a }%
desktop-learn-juste-s-fausse-s-passee = Правильно: { $a } · неправильно: { $b } · пропущено: { $c }
desktop-learn-courte = Короткий
desktop-learn-longue = Довгий
desktop-learn-synthese = Підсумок { $a }
desktop-learn-questions-pretes = Запитань готово: { $a }
desktop-learn-paquet-fiches-ajoute-note-il = Колоду «{ $a }» (карток: { $b }) додано до нотатки: вона надійде через синхронізацію.
desktop-learn-fiches-generees-note-lecture-seule = Створено карток: { $a } (нотатка лише для читання: не додано).
desktop-learn-inserer-quand-meme = Усе одно вставити
desktop-learn-vous = Ви: { $a }
desktop-learn-image-s-jointe-s = Прикріплено зображень: { $a }
desktop-learn-interrompu = { " " }(зупинено)
desktop-learn-assistant = Асистент: { $a }
desktop-learn-sources-note-s-citee-s = Джерела: процитовано нотаток: { $a }
desktop-learn-toute-bibliotheque = Уся бібліотека
desktop-learn-retirer = Прибрати { $a }
desktop-library-separateur = Розділювач { $a }
desktop-library-dossier-notes = Папка { $a }, нотаток: { $b }
desktop-library-note = Нотатка { $a }, { $b }
desktop-library-supprimee-j-restants = Видалено · залишилося днів: { $a }
desktop-library-pages = Сторінок: { $a }
desktop-library-page = Сторінок: { $a }
desktop-library-menu-note = Меню нотатки { $a }
desktop-library-notes-selectionnees = Вибрано нотаток: { $a }
desktop-library-trier = Сортувати за: { $a }
desktop-recognize-langue-globale-2 = Загальна мова ({ $a })
desktop-recognize-non-reconnue-moteur = { " " }(не підтримується цим рушієм)
desktop-recognize-langue-ecriture-note = Мова рукописного тексту нотатки: { $a }
desktop-recognize-langue-ecriture-2 = Мова рукописного тексту: { $a }
desktop-recognize-moteur-ecriture = Рушій рукописного тексту: { $a }
desktop-recognize-mo = { $a } · { $b } МБ
desktop-recognize-echec = Помилка: { $a }
desktop-recognize-telecharger = Завантажити { $a }
desktop-recognize-taille-mo-enregistre-cache-encre = Розмір: { $a } МБ · зберігається в кеші Dowze Note (використовується повторно, можна видалити в налаштуваннях).
desktop-recognize-telechargement-mo = Завантаження… { $a }% ({ $b } / { $c } МБ)
desktop-recognize-apercu-indisponible = Попередній перегляд недоступний: { $a }
desktop-audio-extra-transcrit-2 = Транскрибовано · { $a }

## Bureau : messages produits par Rust (toasts, erreurs, dialogues)
desktop-audio-enregistrement-exporte = Запис експортовано
desktop-calendar-cours = КУРСИ
desktop-calendar-examens-echeances = ІСПИТИ Й ТЕРМІНИ
desktop-calendar-autres = ІНШЕ
desktop-calendar-min = { $a } · через { $b } хв
desktop-calendar-1-min = { $a } · через 1 хв
desktop-calendar-commence-maintenant = { $a } · починається зараз
desktop-calendar-cours-ajoute-calendrier = Курс додано до календаря.
desktop-engines-copie-arrive = Копія вже в дорозі…
desktop-engines-copies-creees-notes-synchronisees-arrivent = Копії створено; синхронізовані нотатки вже в дорозі…
desktop-engines-importer-cartes = Імпортувати картки
desktop-engines-cartes-txt-csv-anki = Картки (TXT, CSV, Anki)
desktop-engines-exporter-texte = Експортувати текст
desktop-engines-exporter-pages-images = Експортувати сторінки як зображення
desktop-engines-image-s-exportee-s = Експортовано зображень: { $a } до { $b }
desktop-engines-images-ajoutees-pages = Зображення додано як сторінки
desktop-engines-images-importees-page-image = Зображення імпортовано (одна сторінка на зображення)
desktop-engines-import-images-impossible = Не вдалося імпортувати зображення
desktop-engines-export-bibliotheque-impossible = Не вдалося експортувати бібліотеку
desktop-engines-restaurer-archive = Відновити архів
desktop-engines-archive-encre = Архів Dowze Note
desktop-engines-note-s-restauree-s = Відновлено нотаток: { $a }
desktop-engines-ignoree-s = , пропущено: { $a }
desktop-engines-choisissez-abord-paquet = Спочатку виберіть колоду
desktop-engines-exporter-cartes = Експортувати картки
desktop-learn-importee-note-arrive-synchronisation = «{ $a }» імпортовано: нотатка надійде через синхронізацію.
desktop-learn-note-n-pas-encore-cet = цієї нотатки ще немає на цьому пристрої
desktop-learn-ouverture-impossible = Не вдалося відкрити: { $a }
desktop-learn-page-s-ajoutee-s-depuis = Додано сторінок: { $a } з «{ $b }»
desktop-learn-importe-nouvelle-note = «{ $a }» імпортовано як нову нотатку
desktop-learn-creee-serveur-elle-arrive-synchronisation = «{ $a }» створено на сервері: вона надійде через синхронізацію
desktop-learn-ouvrez-abord-note = Спочатку відкрийте нотатку
desktop-learn-texte-transcriptions-reunis-notes-completes = Текст і транскрипції поєднано в повні нотатки
desktop-learn-synthese-inseree-note-z-annuler = Підсумок вставлено в нотатку (⌘Z — скасувати)
desktop-learn-copie-presse-papiers-markdown = Скопійовано в буфер обміну (Markdown)
desktop-learn-joindre-images = Прикріпити зображення
desktop-learn-images = Зображення
desktop-learn-lecture-impossible = Не вдалося прочитати: { $a }
desktop-learn-ouvrez-abord-note-qui-recevra = Спочатку відкрийте нотатку, у яку потрібно додати документ
desktop-learn-convertir-document-office-serveur = Перетворити документ Office (сервер)
desktop-learn-conversion-serveur = Перетворення «{ $a }» на сервері…
desktop-phase2-presentation-note-gauche-recopiee-autre = Презентація: ліва нотатка дублюється на іншому екрані (Esc — зупинити).
desktop-phase2-ouvrez-seconde-note-vue-partagee = Відкрийте другу нотатку (розділене подання), щоб дублювати її.
desktop-phase2-reponse-inattendue = неочікувана відповідь
desktop-phase2-modele-applique = Шаблон «{ $a }» застосовано
desktop-phase2-enregistre-inserer-autocollant = «{ $a }» збережено (Вставити ▸ Наліпка)
desktop-phase2-trait-s-cree-s-partir = Створено штрихів із зображення: { $a }
desktop-phase2-pipette-rien-lire-ici = Піпетка: тут нічого прочитати.
desktop-phase2-import-impossible = Не вдалося імпортувати «{ $a }»
desktop-phase2-fichier-s-importe-s = Імпортовано файлів: { $a }
desktop-phase2-aucune-note = Немає нотатки
desktop-platform-pdf-illisible-impression = Не вдається прочитати цей PDF для друку
desktop-platform-aucune-application-ne-sait-imprimer = Немає застосунку, який може друкувати PDF
desktop-platform-ouverture-code = відкриття { $a }: код { $b }
desktop-platform-ouverture = відкриття { $a }: { $b }
desktop-platform-lien-non-ouvert-schema-non = посилання не відкрито (непідтримувана схема): { $a }
desktop-platform-affichage = показ { $a }: { $b }
desktop-recognize-lecture-pdf-scannes-images-ecriture = Читає скановані PDF і зображення, рукописний текст поза macOS (Apache-2.0).
desktop-recognize-formules-manuscrites-latex-mit = Рукописні формули → LaTeX (MIT).
desktop-recognize-lecture-secours-alphabet-latin-sans = Резервне читання, латиниця без діакритики (MIT / Apache-2.0).
desktop-recognize-pages-ecriture-indexees-attente = Проіндексовано рукописних сторінок: { $a }, в очікуванні: { $b }
desktop-recognize-page-s-document-lire = Сторінок документів для читання: { $a }
desktop-recognize-modele-installe-2 = Модель { $a } встановлено
desktop-recognize-telechargement-impossible = Не вдалося завантажити: { $a }
desktop-recognize-ecriture-convertie-texte = Рукописний текст перетворено на текст
desktop-recognize-formule-convertie-latex = Формулу перетворено на LaTeX
desktop-recognize-graphe-place = Графік розміщено
desktop-recognize-conversion-formules-manuscrites-latex-utilise = Для перетворення рукописних формул на LaTeX використовується модель Pix2Text MFR, яку завантажують один раз. Перетворення продовжиться, щойно її буде встановлено.
desktop-sys-transcription-terminee = Транскрибування завершено
desktop-sys-enregistrement-transcrit = Ваш запис транскрибовано.
desktop-sys-transcrite = «{ $a }» транскрибовано.
desktop-sys-arretez-enregistrement-avant-quitter = Зупиніть запис перед виходом.
desktop-sys-arretez-enregistrement-avant-redemarrer-mettre = Зупиніть запис перед перезапуском для оновлення.
desktop-sys-desactivee-reglages-systeme = Вимкнено в системних налаштуваннях.
desktop-sys-autoriser-reglages-systeme-general-ouverture = Дозвольте в розділі Системні налаштування ▸ Загальні ▸ Об’єкти входу.
desktop-sys-indisponible = Недоступно: { $a }
desktop-sys-mises-jour-gerees-hors-encre = Оновлення керуються поза Dowze Note (збірка для розробки або системний пакет).
desktop-sys-aucun-flux-mises-jour-configure = Канал оновлень не налаштовано.
desktop-sys-pas-encore-verifie = Ще не перевірено.
desktop-sys-recherche-mises-jour = Перевірка оновлень…
desktop-sys-encre-jour = Dowze Note оновлено до останньої версії.
desktop-sys-telechargement-mise-jour = Завантаження оновлення… { $a }%
desktop-sys-version-prete-redemarrer-installer = Версія { $a } готова: перезапустіть, щоб установити її.
desktop-sys-echec-mise-jour = Не вдалося оновити: { $a }
desktop-sys-ouverture-session = Об’єкт входу: { $a }
desktop-text-sur = { $a } з { $b }
desktop-text-resultat-s = Результатів: { $a }
desktop-transcribe-passage-trouve-enregistrement = Фрагмент знайдено в записі на { $a }
desktop-transcribe-aucune-transcription-copier = Немає транскрипції для копіювання
desktop-transcribe-transcription-copiee = Транскрипцію скопійовано
desktop-app-supprimer-definitivement-notes = Остаточно видалити нотатки ({ $a })?
desktop-app-supprimer-note = Видалити цю нотатку?
desktop-app-supprimer-notes = Видалити нотатки ({ $a })?
desktop-app-notes-restent-30-jours-supprimees = Нотатки зберігаються в «Нещодавно видалені» протягом 30 днів.
desktop-app-supprimer = Видалити «{ $a }»?
desktop-app-dossier-ses-sous-dossiers-note = Папку, її підпапки та нотатки ({ $a }) буде переміщено до «Нещодавно видалені».
desktop-app-deplacer-note-vers = Перемістити нотатку до…
desktop-app-deplacer-notes-vers = Перемістити нотатки ({ $a }) до…
desktop-app-toutes-notes-supprimees-seront-effacees = Усі видалені нотатки буде стерто остаточно.
desktop-app-inserer-image = Вставити зображення
desktop-app-aucune-note-ouverte = Немає відкритої нотатки
desktop-app-insertion-impossible = Не вдалося вставити «{ $a }»
desktop-app-importer-encre = Імпортувати в Dowze Note
desktop-app-documents-images = Документи й зображення
desktop-app-inserer-pdf-images-pages = Вставити PDF або зображення як сторінки
desktop-app-pdf-images = PDF і зображення
desktop-app-page-s = Сторінок: { $a }
desktop-app-import-note-compiler-avec-fonction = Імпорт .note: зберіть із функцією legacy-note
desktop-app-conversion-office-compiler-avec-fonction = Перетворення Office: зберіть із функцією office (потрібен LibreOffice)
desktop-app-note-importee = Нотатку імпортовано
desktop-app-disposition-paginee-appliquee = Застосовано макет зі сторінками
desktop-app-disposition-sans-pages-appliquee = Застосовано макет без сторінок
desktop-app-tableau-blanc-applique = Застосовано дошку
desktop-app-six-niveaux-dossiers-plus = Не більше шести рівнів папок.
desktop-app-deplacement-impossible-boucle-plus-six = Неможливо перемістити (цикл або понад шість рівнів).
desktop-app-rien-verrouille-page = На цій сторінці немає заблокованих елементів
desktop-app-element-s-deverrouille-s = Розблоковано елементів: { $a }
desktop-app-verrouille-clic-droit-page-deverrouiller = Заблоковано — клацніть сторінку правою кнопкою, щоб розблокувати
desktop-engines-exporte = Експортовано: { $a }
desktop-engines-ecriture-impossible = Не вдалося записати файл
desktop-audio-exporter-enregistrement = Експортувати запис
desktop-learn-conversion-office = Перетворення Office
desktop-learn-documents = Документи
desktop-phase2-autocollant-numero = Наліпка { $a }
desktop-phase2-couleur-prise = Взято колір: { $a }
desktop-sys-enregistrement-audio-cours = Триває аудіозапис
desktop-sys-lien-non-reconnu = Нерозпізнане посилання Dowze Note.
desktop-text-formule-erreur = Формула: { $a }
desktop-app-conversion-erreur = Перетворення: { $a }
desktop-calendar-kind-course = Курс
desktop-calendar-kind-deadline = Термін

# Compte : e-mail et mot de passe (comptes Supabase)
web-account-intro = Один обліковий запис для сайту й усіх застосунків Dowze Note.
web-account-name = Ім'я (необов'язково)
web-account-password = Пароль
web-account-sign-in = Увійти
web-account-create = Створити обліковий запис
web-account-switch-login = Вже є обліковий запис? Увійти
web-account-switch-register = Немає облікового запису? Створити

# Étiquettes et barre latérale de la bibliothèque
desktop-library-tags = Tags
desktop-library-edit-tags = Edit tags…
desktop-library-tags-hint = Separate tags with commas.
desktop-library-collapse-sidebar = Collapse sidebar
desktop-library-expand-sidebar = Expand sidebar
desktop-library-resize-sidebar = Resize sidebar
