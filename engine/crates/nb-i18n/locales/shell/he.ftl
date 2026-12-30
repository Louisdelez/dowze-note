# MACHINE-TRANSLATED DRAFT: to be reviewed by a native speaker before release.
# Dowze Note — shell texts (Hebrew).

## Common
common-ok = אישור
common-cancel = ביטול
common-close = סגירה
common-later = אחר כך
settings-title = הגדרות

## Sign-in
auth-title = התחברות
auth-intro = כדי לסנכרן את הפתקים ולהשתמש ב־Learn, בצ׳אט וביומן, יש להתחבר.
auth-server = שרת Dowze Note
auth-server-missing = יש להזין קודם את כתובת שרת Dowze Note.
auth-email = כתובת אימייל
auth-send-link = שליחת קישור התחברות באימייל
auth-link-sent = הקישור נשלח אל { $email }: יש לפתוח אותו במכשיר הזה.
auth-apple = המשך עם Apple
auth-or = או
auth-signing-in = מתחבר…
auth-signed-in = מחובר בתור { $email }.
auth-invalid-email = כתובת אימייל לא תקינה.
auth-offline = אין גישה לשרת. יש לבדוק את החיבור ואת כתובת השרת.
auth-sso-required = הארגון שלך דורש התחברות משלו (SSO).
auth-link-expired = תוקף הקישור פג או שכבר נעשה בו שימוש. יש לבקש קישור חדש.
auth-not-supported = השרת הזה עדיין לא תומך בשיטת ההתחברות הזו.
auth-too-many = יותר מדי ניסיונות. כדאי לנסות שוב בעוד כמה דקות.
auth-failed = ההתחברות נכשלה.
auth-apple-failed = ההתחברות עם Apple לא הושלמה.
auth-session-expired = תוקף ההתחברות פג: יש להתחבר מחדש.

## Account (settings)
account-header = חשבון
account-signed-in-as = מחובר: { $email }
account-signed-out = לא מחובר
account-sign-in = התחברות…
account-sign-out = התנתקות
account-sign-out-title = להתנתק?
account-sign-out-message = הפתקים נשארים במכשיר הזה; הסנכרון ייעצר עד להתחברות מחדש.
account-delete = מחיקת החשבון…
account-delete-title = למחוק את החשבון שלך?
account-delete-message = החשבון שלך וכל הנתונים שלך בשרת (פתקים, הקלטות, מינוי מקושר) יימחקו לצמיתות בעוד { $days } ימים. החשבון ינותק בכל המכשירים שלך. במהלך התקופה הזו אפשר לבטל פשוט על ידי התחברות מחדש. מינוי דרך ה־App Store מבטלים בהגדרות המינויים של Apple.
account-delete-confirm = מחיקה
account-delete-scheduled = המחיקה מתוזמנת ל־{ $date }.
account-delete-cancel-hint = כדי לבטל את המחיקה, יש להתחבר מחדש לפני התאריך הזה.
account-delete-cancel = ביטול המחיקה (התחברות)…
account-delete-failed = לא ניתן היה לבקש את המחיקה: { $reason }
account-subscriptions = ניהול המינוי ב־App Store

## AI consent
consent-title-learn = Learn משתמש בבינה מלאכותית
consent-title-chat = הצ׳אט משתמש בבינה מלאכותית
consent-title-syllabus = ניתוח הסילבוס משתמש בבינה מלאכותית
consent-body = כדי לענות, התוכן הרלוונטי (טקסט הפתקים, תמלולים, השאלה שלך, מסמך הסילבוס) נשלח לשרת שלנו ומשם ל־Anthropic, שמעבדת אותו כדי להפיק את התשובה. Anthropic לא משתמשת בו כדי לאמן את המודלים שלה. אפשר לבטל את ההסכמה הזו בכל עת בהגדרות › חשבון.
consent-body-minor = הבינה המלאכותית כבויה כברירת מחדל בחשבון שלך. אם מפעילים אותה, התוכן הרלוונטי יישלח ל־Anthropic לעיבוד.
consent-accept = אני מסכים/ה
consent-enable = הפעלת הבינה המלאכותית
consent-decline = בלי בינה מלאכותית
consent-blocked-minor = תכונות הבינה המלאכותית אינן זמינות לקבוצת הגיל שלך.
consent-blocked-org = בית הספר שלך כיבה את תכונות הבינה המלאכותית.
consent-settings = תכונות בינה מלאכותית (Learn, צ׳אט, סילבוס)
consent-on = ההסכמה ניתנה ב־{ $date }
consent-off = אין הסכמה
consent-withdraw = ביטול ההסכמה
consent-withdrawn = ההסכמה בוטלה: שום תוכן כבר לא נשלח לבינה המלאכותית.
consent-grant = מתן הסכמה…

## Reporting an AI answer
report-button = דיווח על התשובה הזו
report-title = למה ברצונך לדווח על התשובה הזו?
report-reason-inaccurate = לא מדויקת או מטעה
report-reason-harmful = מזיקה
report-reason-offensive = פוגענית
report-reason-sexual = תוכן מיני
report-reason-self-harm = פגיעה עצמית או התאבדות
report-reason-privacy = פגיעה בפרטיות
report-reason-copyright = הפרת זכויות יוצרים
report-reason-other = אחר
report-comment = הוספת פרטים (אופציונלי)
report-send = שליחה
report-thanks = תודה: הדיווח נשלח.
report-queued = הדיווח נשמר: הוא יישלח בהקדם האפשרי.

## Editor and library
editor-assets-loading = { $count ->
    [one] פריט אחד בהורדה…
    [two] שני פריטים בהורדה…
   *[other] { $count } פריטים בהורדה…
}
library-duplicate-remote = העותק יגיע דרך הסנכרון.
transcribe-disk-full = אין מספיק מקום: נדרשים { $needed } MB, זמינים { $free } MB.
billing-restore-none = אין רכישות לשחזור.
billing-restore-failed = לא ניתן היה לשחזר את הרכישות: { $reason }

## Shell interface (migrated strings, keys ios-<screen>-…)
ios-app-defaut = ברירת מחדל
ios-app-import-impossible = הייבוא נכשל
ios-app-ouvrir-note = פתיחת הפתק
ios-app-presentation = מצגת
ios-audio-aucun-enregistrement-cette-note = אין הקלטות בפתק הזה.
ios-audio-avancer-10-secondes = קדימה 10 שניות
ios-audio-exporter-wav = ייצוא (WAV)…
ios-audio-lire = הפעלה
ios-audio-masquer-encre-venir = הסתרת הדיו שיופיע בהמשך
ios-audio-montrer-encre-venir = הצגת הדיו שיופיע בהמשך
ios-audio-passer-decompte = דילוג על הספירה לאחור
ios-audio-pause = השהיה
ios-audio-reculer-10-secondes = אחורה 10 שניות
ios-audio-renommer-enregistrement = שינוי שם ההקלטה
ios-audio-reprendre = המשך
ios-audio-transcriptions = תמלולים…
ios-audio-vitesse = מהירות
ios-audio-vitesse-lecture = מהירות ההשמעה
ios-billing-abonnement = מינוי
ios-billing-abonnement-gere-par-votre-organisation = המינוי מנוהל על ידי הארגון שלך: יש לפנות למנהל המערכת.
ios-billing-abonnement-indisponible = המינוי אינו זמין.
ios-billing-abonnement-votre-organisation-n-est = המינוי של הארגון שלך כבר אינו פעיל.
ios-billing-achat-attente-autorisation = הרכישה ממתינה לאישור.
ios-billing-activation-abonnement = מפעיל את המינוי…
ios-billing-actualiser = רענון
ios-billing-code-offre = קוד הטבה
ios-billing-gere-par-apple = מנוהל על ידי Apple
ios-billing-gerer-abonnement = ניהול המינוי
ios-billing-ne-se-reinitialise-jamais = , לא מתאפס לעולם
ios-billing-offres = תוכניות
ios-billing-ouverture-app-store = פותח את ה־App Store…
ios-billing-plus-tard = אחר כך
ios-billing-restaurer-achats = שחזור רכישות
ios-billing-utiliser-code = מימוש קוד
ios-billing-valider = מימוש
ios-billing-verification-achat = מאמת את הרכישה…
ios-billing-vie = לכל החיים
ios-billing-voir-offres = הצגת התוכניות
ios-calendar-acces-calendrier-expire-reconnectez = הגישה ליומן פגה: יש לחבר אותו מחדש.
ios-calendar-ajout-cours = מוסיף קורס…
ios-calendar-ajouter-cours = הוספת קורס
ios-calendar-ajouter-url-calendrier = הוספת כתובת URL של יומן…
ios-calendar-analyse-syllabus-echoue = ניתוח הסילבוס נכשל.
ios-calendar-aucun-evenement-venir = אין אירועים קרובים.
ios-calendar-calendrier = יומן
ios-calendar-calendrier-indisponible = היומן אינו זמין.
ios-calendar-chargement-evenements = טוען אירועים…
ios-calendar-compte-connecte-ne-donne-pas = החשבון המחובר לא מעניק גישה ליומן שלו: יש לחבר אותו מחדש ולסמן את התיבה של היומן.
ios-calendar-comptes = חשבונות
ios-calendar-connecte = מחובר
ios-calendar-connecter-google-agenda = חיבור Google Calendar
ios-calendar-connecter-outlook-microsoft = חיבור Outlook (Microsoft)
ios-calendar-cours = קורסים
ios-calendar-cours-2 = מתקיים עכשיו
ios-calendar-deconnecter = ניתוק
ios-calendar-deconnecter-ce-calendrier = לנתק את היומן הזה?
ios-calendar-evenements-ce-compte-ne-seront = האירועים מהחשבון הזה כבר לא יוצגו.
ios-calendar-fermer = סגירה
ios-calendar-flux-ics-webcal = פיד ICS או webcal
ios-calendar-ignorer = התעלמות
ios-calendar-importer-syllabus = ייבוא סילבוס…
ios-calendar-impossible-charger-evenements = לא ניתן היה לטעון את האירועים.
ios-calendar-jour-precedent = היום הקודם
ios-calendar-jour-suivant = היום הבא
ios-calendar-nom-cours = שם הקורס
ios-calendar-nom-cours-toucher-modifier = שם הקורס (הקשה לעריכה)
ios-calendar-ouvre-note-lance-enregistrement = פותח את הפתק ומתחיל להקליט
ios-calendar-pdf-plan-cours = PDF של תוכנית הקורס
ios-calendar-pensez-prevenir-participants-avant-enregistrer = חשוב ליידע את המשתתפים לפני ההקלטה.
ios-calendar-reconnecter = נדרש חיבור מחדש
ios-calendar-rejoindre-reunion = הצטרפות לפגישה
ios-calendar-sans-acces-agenda = אין גישה ליומן
ios-calendar-synchronisation = מסנכרן…
ios-calendar-synchroniser = סנכרון
ios-calendar-termine = הסתיים
ios-calendar-toucher-retirer = הקשה להסרה
ios-calendar-toute-journee = כל היום
ios-calendar-url-calendrier = כתובת URL של היומן
ios-canvas-aucun-format-surface = אין פורמט משטח
ios-canvas-ecrivez-avec-apple-pencil-pincez = אפשר לכתוב עם Apple Pencil. צביטה לשינוי גודל התצוגה.
ios-canvas-page-note = עמוד בפתק
ios-canvas-surface-non-prise-charge = המשטח אינו נתמך
ios-common-ajouter = הוספה
ios-common-ajouter-page = הוספת עמוד
ios-common-annuler = ביטול
ios-common-application-non-prete = האפליקציה לא מוכנה
ios-common-arreter-enregistrement = עצירת ההקלטה
ios-common-bibliotheque = ספרייה
ios-common-calendrier = יומן…
ios-common-desactive = כבוי
ios-common-dupliquer = שכפול
ios-common-ecriture = כתיבה
ios-common-enregistrer = הקלטה
ios-common-export-impossible = הייצוא נכשל
ios-common-image = תמונה
ios-common-inserer = הוספה
ios-common-langue = שפה
ios-common-legal-us = Legal (ארה״ב)
ios-common-lettre-us = Letter (ארה״ב)
ios-common-ligne = שורות
ios-common-modeles = תבניות
ios-common-note-fermee = הפתק סגור
ios-common-note-sans-titre = פתק ללא שם
ios-common-ok = אישור
ios-common-ouvrir-nouvelle-fenetre = פתיחה בחלון חדש
ios-common-palette = לוח צבעים
ios-common-papier = נייר
ios-common-pointille = נקודות
ios-common-quadrille = משבצות
ios-common-reessayer = ניסיון חוזר
ios-common-reglages = הגדרות
ios-common-renommer = שינוי שם
ios-common-renommer-2 = שינוי שם…
ios-common-retirer = הסרה
ios-common-supprimer = מחיקה
ios-common-transcriptions = תמלולים
ios-common-uni = ריק
ios-editor-arreter-presentation = עצירת המצגת
ios-editor-aucun-ecran-externe = אין מסך חיצוני
ios-editor-audio-note = שמע של הפתק…
ios-editor-autocollants = מדבקות…
ios-editor-autorisez-encre-utiliser-micro-reglages = יש לאפשר ל־Dowze Note להשתמש במיקרופון בהגדרות › פרטיות.
ios-editor-branchez-ecran-choisissez-recopie-ecran = יש לחבר מסך או לבחור ב"שיקוף מסך" לטלוויזיה עם AirPlay, ולנסות שוב.
ios-editor-cartes-etude = כרטיסיות לימוד…
ios-editor-changer-note = מעבר לפתק אחר…
ios-editor-conversion-impossible = ההמרה נכשלה
ios-editor-disposition = פריסה
ios-editor-enregistrement-impossible = אי אפשר להקליט
ios-editor-enregistrer-fichiers = שמירה בקבצים
ios-editor-formule = נוסחה
ios-editor-gestionnaire-pages = מנהל העמודים
ios-editor-graphique = גרף…
ios-editor-image-depuis-fichiers = תמונה מקבצים…
ios-editor-image-encre-depuis-fichiers = תמונה ← דיו מקבצים…
ios-editor-learn-chat = Learn וצ׳אט…
ios-editor-micro-non-autorise = אין הרשאה למיקרופון
ios-editor-mode-concentration = מצב ריכוז
ios-editor-modele = תבנית…
ios-editor-modeles-page = תבניות עמוד…
ios-editor-ntb-fichiers = .ntb לקבצים…
ios-editor-options-note = אפשרויות הפתק
ios-editor-page-vierge = עמוד ריק
ios-editor-papier-format = נייר וגודל…
ios-editor-partager-exporter = שיתוף וייצוא
ios-editor-pdf-fichiers = PDF לקבצים…
ios-editor-photo = תמונה…
ios-editor-photo-encre = תמונה ← דיו…
ios-editor-photos-pages = תמונות כעמודים…
ios-editor-presenter-ecran-externe = הצגה במסך חיצוני
ios-editor-quitter-mode-concentration = יציאה ממצב ריכוז
ios-editor-rechercher-note = חיפוש בפתק…
ios-editor-retablir = ביצוע מחדש
ios-editor-tableau = טבלה
ios-editor-zone-texte = תיבת טקסט
ios-features-aucun-autocollant-selectionnez-encre-puis = אין מדבקות. יש לבחור דיו ואז "שמירה כמדבקה".
ios-features-autocollant = מדבקה
ios-features-autocollants = מדבקות
ios-features-modele = תבנית
ios-features-nouvel-autocollant = מדבקה חדשה
ios-features-nouvelle-page = עמוד חדש
ios-features-recherche = חיפוש
ios-features-rechercher = חיפוש
ios-features-rechercher-note = חיפוש בפתק
ios-files-creation-impossible = לא ניתן היה ליצור
ios-files-identifiant-invalide = מזהה לא תקין
ios-files-note-introuvable = הפתק לא נמצא
ios-files-notes-note-ne-sont-pas = עדיין אי אפשר לייבא קובצי .note ב־iPad (תכונת פתקים ישנים).
ios-files-url-sans-chemin = כתובת URL ללא נתיב
ios-graph-active = פועל
ios-graph-ajouter-fonction = הוספת פונקציה
ios-graph-axes = צירים
ios-graph-bornes-x = טווח x
ios-graph-bornes-y = טווח y
ios-graph-convertir-aussi-formules = המרה גם של נוסחאות
ios-graph-courbes-seules = עקומות בלבד
ios-graph-ecriture-manuscrite = כתב יד
ios-graph-exemples-x-2-sin-x = דוגמאות: x^2, sin(x), y = 2x + 1, g(x) = ln x.
ios-graph-fonction = פונקציה
ios-graph-fonctions = פונקציות
ios-graph-graduations = שנתות ב־π
ios-graph-graphique = גרף
ios-graph-indexer-ecriture-recherche = יצירת אינדקס לכתב היד לצורך חיפוש
ios-graph-langue-ecriture = שפת כתב היד
ios-graph-modifier-graphique = עריכת הגרף
ios-graph-nouvelle-fonction = פונקציה חדשה
ios-graph-placer = מיקום
ios-graph-points-remarquables = נקודות מיוחדות
ios-graph-quadrillage = רשת
ios-graph-reconnaissance-indisponible-cet-appareil = הזיהוי אינו זמין במכשיר הזה.
ios-graph-reconnaissance-utilise-apple-vision-appareil = הזיהוי משתמש ב־Apple Vision במכשיר. יצירת האינדקס מתבצעת בזמן חוסר פעילות, עמוד אחד בכל פעם.
ios-keys-affichage = תצוגה
ios-learn-actions-mener = משימות לביצוע
ios-learn-ajoute-note = , נוסף לפתק
ios-learn-annule = בוטל
ios-learn-arreter = עצירה
ios-learn-autoriser = אישור
ios-learn-commencer-quiz = התחלת הבוחן
ios-learn-completer-mes-notes = השלמת הפתקים שלי
ios-learn-conversations-precedentes = שיחות קודמות
ios-learn-discuter-cette-note = צ׳אט על הפתק הזה
ios-learn-discuter-toutes-mes-notes = צ׳אט על כל הפתקים שלי
ios-learn-ecrire-message = כתיבת הודעה…
ios-learn-envoyer = שליחה
ios-learn-etudier-cette-note = לימוד הפתק הזה
ios-learn-explique-moi = הסבר
ios-learn-fermer-quiz = סגירת הבוחן
ios-learn-fiches = כרטיסיות
ios-learn-learn-chat-utilisent-serveur-encre = Learn והצ׳אט משתמשים בשרת Dowze Note: יש להתחבר בהגדרות › חשבון.
ios-learn-message = הודעה
ios-learn-nouvelle-conversation = שיחה חדשה
ios-learn-passer = דילוג
ios-learn-points-cles = נקודות מפתח
ios-learn-pret = מוכן
ios-learn-question-precedente = השאלה הקודמת
ios-learn-question-suivante = השאלה הבאה
ios-learn-quota-ia-atteint-cette-periode = הגעת למכסת הבינה המלאכותית לתקופה הזו.
ios-learn-recommencer = התחלה מחדש
ios-learn-refuser = דחייה
ios-learn-synthese = סיכום
ios-learn-textes-trous = השלמת חסרים
ios-learn-vous = את/ה
ios-library-ajouter-aux-favorites = הוספה למועדפים
ios-library-cette-action-est-irreversible = אי אפשר לבטל את הפעולה הזו.
ios-library-corbeille = פח האשפה
ios-library-date-creation = תאריך יצירה
ios-library-date-modification = תאריך שינוי
ios-library-deplacer-vers = העברה אל
ios-library-deplier = הרחבה
ios-library-discuter-mes-notes = צ׳אט על הפתקים שלי…
ios-library-dossiers = תיקיות
ios-library-favorite = מועדף
ios-library-favorites = מועדפים
ios-library-grille = רשת
ios-library-importer = ייבוא…
ios-library-impossible-ouvrir-note = לא ניתן היה לפתוח את הפתק
ios-library-liste = רשימה
ios-library-mettre-corbeille = העברה לפח האשפה
ios-library-non-classees = לא מסווגים
ios-library-notes-seront-supprimees-definitivement = הפתקים יימחקו לצמיתות.
ios-library-nouveau-dossier = תיקייה חדשה
ios-library-nouveau-separateur = מפריד חדש
ios-library-nouveau-sujet = נושא חדש
ios-library-nouveau-sujet-separateur = נושא או מפריד חדש
ios-library-nouvelle-note = פתק חדש
ios-library-ouvrir = פתיחה
ios-library-partager-ntb = שיתוף כ־.ntb…
ios-library-partager-pdf = שיתוף כ־PDF…
ios-library-presentation-tri = תצוגה ומיון
ios-library-recentes = אחרונים
ios-library-rechercher-notes = חיפוש פתקים
ios-library-recuperer = שחזור
ios-library-renommer-dossier = שינוי שם התיקייה
ios-library-renommer-note = שינוי שם הפתק
ios-library-replier = כיווץ
ios-library-retirer-favorites = הסרה מהמועדפים
ios-library-sujets = נושאים
ios-library-supprimees-recemment = נמחקו לאחרונה
ios-library-supprimer = מחיקה…
ios-library-supprimer-definitivement = למחוק לצמיתות?
ios-library-supprimer-definitivement-2 = מחיקה לצמיתות…
ios-library-supprimer-dossier = למחוק את התיקייה?
ios-library-titre = כותרת
ios-library-touchez-deux-fois-ouvrir-actions = הקשה כפולה לפתיחה. פעולות זמינות ברוטור.
ios-library-trier-par = מיון לפי
ios-library-vider = ריקון
ios-library-vider-corbeille = לרוקן את פח האשפה?
ios-library-vider-corbeille-2 = ריקון פח האשפה…
ios-pages-pages = עמודים
ios-pages-pivoter-droite = סיבוב ימינה
ios-pages-pivoter-gauche = סיבוב שמאלה
ios-pages-signet = , מסומן בסימנייה
ios-pages-signet-2 = סימנייה
ios-pages-supprimer-page = מחיקת העמוד
ios-pages-touchez-deux-fois-y-aller = הקשה כפולה למעבר לשם.
ios-paper-cette-page = העמוד הזה
ios-paper-toutes-pages = כל העמודים
ios-photos-aucun-trait-insere = לא נוספו קווים.
ios-photos-aucun-trait-reconnu-image = לא נמצאו קווים בתמונה.
ios-photos-image-illisible = התמונה לא קריאה
ios-photos-photos-indisponibles = התמונות אינן זמינות
ios-photos-selecteur-photos-n-est-pas = בוחר התמונות אינו זמין במכשיר הזה.
ios-services-achats-desactives-cet-appareil = הרכישות מושבתות במכשיר הזה.
ios-services-calendrier-synchronise = היומן סונכרן.
ios-services-connexion-calendrier-impossible = לא ניתן היה לחבר את היומן.
ios-services-deconnexion-impossible = הניתוק נכשל.
ios-services-lien-calendrier-illisible = קישור היומן לא קריא.
ios-services-produit-indisponible-app-store = המוצר אינו זמין ב־App Store.
ios-services-rejoindre = הצטרפות
ios-services-retirez-aussi-acces-encre-votre = יש להסיר גם את הגישה של Dowze Note בחשבון Microsoft שלך.
ios-services-synchronisation-calendrier-echoue = סנכרון היומן נכשל.
ios-settings-abonnement = מינוי…
ios-settings-apercu-pointe-survol = תצוגה מקדימה של החוד בריחוף
ios-settings-apparence = מראה
ios-settings-clair = בהיר
ios-settings-comme-reglages-systeme = כמו בהגדרות המערכת
ios-settings-dessiner-doigt = ציור באצבע
ios-settings-double-tap = הקשה כפולה
ios-settings-exporter-bibliotheque = ייצוא הספרייה…
ios-settings-format = גודל
ios-settings-formes-parfaites-tracer-puis-maintenir = צורות מושלמות (ציור והחזקה)
ios-settings-gestes = מחוות
ios-settings-gomme-temporaire = מחק זמני
ios-settings-importer-notes-pdf-images-cartes = ייבוא (פתקים, PDF, תמונות, כרטיסיות, ארכיון)…
ios-settings-nouvelles-notes = פתקים חדשים
ios-settings-outil-actuel-gomme = הכלי הנוכחי ↔ מחק
ios-settings-outil-actuel-precedent = הכלי הנוכחי ↔ הקודם
ios-settings-outil-precedent = הכלי הקודם
ios-settings-outil-precedent-temporaire = הכלי הקודם באופן זמני
ios-settings-palette-couleurs = לוח צבעים
ios-settings-prediction-trait = חיזוי קו
ios-settings-pression-breve-pencil-pro = לחיצה (Pencil Pro)
ios-settings-pression-maintenue = לחיצה והחזקה
ios-settings-propos = אודות
ios-settings-reconnaissance-ecriture = זיהוי כתב יד…
ios-settings-scribble-zones-texte = כתיבה ביד בתיבות טקסט
ios-settings-sombre = כהה
ios-settings-style-outil = סגנון הכלי
ios-settings-synchronisation = סנכרון
ios-settings-synchroniser-maintenant = סנכרון עכשיו
ios-settings-systeme = מערכת
ios-settings-theme = ערכת נושא
ios-settings-toucher-deux-doigts-annuler = הקשה בשתי אצבעות לביטול פעולה
ios-settings-toucher-trois-doigts-retablir = הקשה בשלוש אצבעות לביצוע מחדש
ios-share-export = ייצוא
ios-share-image-non-inseree = התמונה לא נוספה
ios-share-import-cartes = ייבוא כרטיסיות
ios-share-import-incomplet = הייבוא לא הושלם
ios-share-lecture-impossible = אי אפשר לקרוא את הקובץ
ios-share-rien-exporter = אין מה לייצא.
ios-study-afficher-reponse = הצגת התשובה
ios-study-ajouter-carte = הוספת כרטיסייה…
ios-study-aucun-paquet-cette-note = אין חפיסות בפתק הזה.
ios-study-cartes-etude = כרטיסיות לימוד
ios-study-creer = יצירה
ios-study-exporter-csv = ייצוא כ־CSV…
ios-study-importer-cartes = ייבוא כרטיסיות…
ios-study-nouveau-paquet = חפיסה חדשה
ios-study-nouveau-paquet-2 = חפיסה חדשה…
ios-study-recto = צד קדמי
ios-study-renommer-paquet = שינוי שם החפיסה
ios-study-reviser = חזרה
ios-study-revision = חזרה
ios-study-seance-terminee = הסשן הושלם.
ios-study-suivant = הבא
ios-study-supprimer-paquet = מחיקת החפיסה
ios-study-terminer = סיום
ios-study-toutes-cartes-jour-sont-revues = עברת על כל הכרטיסיות של היום.
ios-study-txt-csv-apkg-3-000 = TXT, CSV או .apkg (עד 3,000 כרטיסיות)
ios-study-verso = צד אחורי
ios-switcher-aucune-note = אין פתקים.
ios-switcher-changer-note = מעבר לפתק אחר
ios-switcher-rechercher-note = חיפוש פתק
ios-toolbox-bas = למטה
ios-toolbox-boite-outils = ארגז כלים
ios-toolbox-droite = ימין
ios-toolbox-gauche = שמאל
ios-toolbox-haut = למעלה
ios-toolbox-position-boite-outils = מיקום ארגז הכלים
ios-tools-autre-couleur = צבע אחר
ios-tools-autre-couleur-2 = צבע אחר…
ios-tools-couleur = צבע
ios-tools-epaisseur = עובי
ios-tools-fixe = קבוע
ios-tools-forme = צורה
ios-tools-formes = צורות
ios-tools-gomme = מחק
ios-tools-lasso-libre = לאסו חופשי
ios-tools-mode = מצב
ios-tools-partielle = חלקי
ios-tools-plume = חוד
ios-tools-points = נקודות
ios-tools-rectangle = מלבן
ios-tools-selection = בחירה
ios-tools-stabilisation = ייצוב
ios-tools-taille = גודל
ios-tools-texte = טקסט
ios-tools-tirets = מקפים
ios-tools-touchez-page-creer-zone-texte = יש להקיש על העמוד כדי ליצור תיבת טקסט, או לכתוב בה עם Pencil (כתיבה ביד).
ios-tools-trait = קו
ios-tools-trait-entier = קו שלם
ios-transcript-actives-pendant-enregistrements = פועלות במהלך הקלטות
ios-transcript-aucun-enregistrement-transcrire = אין הקלטות לתמלול.
ios-transcript-desactives = כבויות
ios-transcript-detection-automatique = זיהוי אוטומטי
ios-transcript-direct = בזמן אמת
ios-transcript-ecoute = מאזין…
ios-transcript-interrompre = השהיה
ios-transcript-langue-parlee = שפת הדיבור
ios-transcript-modeles-sont-telecharges-fois-puis = המודלים מורדים פעם אחת, ואז התמלול מתבצע במכשיר.
ios-transcript-moteur-local-indisponible-transcription-passe = המנוע המקומי אינו זמין: התמלול מתבצע בשרת.
ios-transcript-sous-titres-direct = כתוביות בזמן אמת
ios-transcript-telecharger = הורדה
ios-transcript-transcription-direct-interrompue = התמלול בזמן אמת הופסק.
ios-transcript-transcrire = תמלול
ios-transcript-utiliser-ce-modele = שימוש במודל הזה
ios-billing-prix-indisponible = המחיר אינו זמין
ios-settings-indisponible = לא זמין
ios-learn-interrompu = (הופסק)
ios-learn-recherche-notes = (חיפש בפתקים שלך)

## Messages with arguments
ios-learn-note-created = הפתק "{ $title }" נוצר.
ios-calendar-ics-connected = היומן { $host } נוסף.
ios-files-unsupported = פורמט לא נתמך: { $name }
ios-files-not-a-note = { $name }: אינו פתק
ios-features-preview = תצוגה מקדימה: { $name }
ios-features-find-none = "{ $query }": אין תוצאות.
ios-features-find-count = "{ $query }": { $count ->
    [one] תוצאה אחת
    [two] שתי תוצאות
   *[other] { $count } תוצאות
}. ⌘G לבאה, ⇧⌘G לקודמת.
ios-billing-renews = יתחדש אוטומטית ב־{ $date }
ios-billing-expires = יפוג ב־{ $date }
ios-billing-ends = יסתיים ב־{ $date }
ios-billing-trial-ends = תקופת ניסיון: מסתיימת ב־{ $date } ({ $days } ימים)
ios-billing-payment-issue = יש לעדכן את אמצעי התשלום לפני { $date }
ios-billing-failed = הרכישה נכשלה ({ $error }).
ios-billing-welcome = ברוכים הבאים לתוכנית { $plan }!
ios-billing-plan = תוכנית { $plan }
ios-billing-note-limit = מגבלת פתקים · { $used }/{ $limit } פתקים
ios-billing-resets = , מתאפס ב־{ $date }
ios-billing-ai-usage = שימוש בבינה מלאכותית · { $percent }%{ $reset }
ios-billing-current = { $price } · התוכנית הנוכחית
ios-learn-quota = תוכנית { $plan } · { $badge }
ios-learn-deck = חפיסה "{ $name }": { $count } כרטיסיות{ $added }
ios-learn-insert = הוספת "{ $kind }" לפתק
ios-learn-quiz-progress = בוחן · { $index }/{ $total }
ios-learn-score = ציון: { $percent }% ({ $correct } נכונות, { $incorrect } שגויות, { $skipped } דולגו)
ios-learn-turns = { $count ->
    [one] חילופי דברים אחד
    [two] שני חילופי דברים
   *[other] { $count } חילופי דברים
}
ios-library-folder-count = { $title }, { $count ->
    [one] פתק אחד
    [two] שני פתקים
   *[other] { $count } פתקים
}
ios-library-folder-delete-notes = { $count ->
    [one] פתק אחד יועבר
    [two] שני פתקים יועברו
   *[other] { $count } פתקים יועברו
} אל "נמחקו לאחרונה".
ios-transcript-speaker = דובר { $n }
ios-study-deck-stats = { $cards } כרטיסיות · { $new } חדשות · { $learning } בלמידה · { $review } לחזרה
ios-graph-range-prompt = { $label } (ריק: אוטומטי)
ios-graph-engine = מנוע: { $engine }
ios-calendar-in-minutes = בעוד { $minutes } דק׳
ios-calendar-upcoming = בקרוב · { $day }
ios-calendar-connecting = יש להשלים את החיבור ל־{ $provider } בחלון ההתחברות.
ios-calendar-connect-error = החיבור נכשל ({ $reason }).
ios-calendar-ics-link = קישור ICS · { $host }
ios-calendar-last-update = עדכון אחרון: { $time }
ios-calendar-parsing = מנתח את "{ $name }"…
ios-settings-about = Dowze Note { $version } — מנוע PDF: { $engine }
ios-pages-page = עמוד { $n }
ios-audio-recording-in = מקליט ב"{ $note }"

## Shell logic (dowze-note-ios-core)
ios-a11y-touchez-deux-fois-activer-desactiver = הקשה כפולה להפעלה או לכיבוי.
ios-a11y-outil-actif-touchez-deux-fois = הכלי הפעיל. הקשה כפולה לכוונון הסגנון שלו.
ios-a11y-outil-actif = הכלי הפעיל.
ios-a11y-touchez-deux-fois-choisir-cet = הקשה כפולה לבחירת הכלי הזה.
ios-a11y-note-sans-titre = פתק ללא שם
ios-a11y-encre-noire = שחור דיו
ios-a11y-ardoise = צפחה
ios-a11y-sarcelle = כחול־ירקרק
ios-a11y-bleu = כחול
ios-a11y-violet = סגול
ios-a11y-framboise = פטל
ios-a11y-rouge = אדום
ios-a11y-orange = כתום
ios-a11y-jaune = צהוב
ios-a11y-vert = ירוק
ios-a11y-brun = חום
ios-a11y-blanc = לבן
ios-bar-enregistrement = מקליט
ios-bar-pause = מושהה
ios-bar-ecriture = שומר…
ios-menu-appliquer-rognage = החלת החיתוך
ios-menu-image-entiere = התמונה כולה
ios-menu-annuler = ביטול
ios-menu-coller = הדבקה
ios-menu-deverrouiller-page = ביטול נעילת העמוד
ios-menu-couper = גזירה
ios-menu-copier = העתקה
ios-menu-dupliquer = שכפול
ios-menu-couleur = צבע
ios-menu-grouper = קיבוץ
ios-menu-degrouper = ביטול קיבוץ
ios-menu-ordre = סידור
ios-menu-premier-plan = הבאה לחזית
ios-menu-avancer = הבאה קדימה
ios-menu-reculer = שליחה אחורה
ios-menu-arriere-plan = שליחה לרקע
ios-menu-verrouiller = נעילה
ios-menu-enregistrer-comme-autocollant = שמירה כמדבקה…
ios-menu-modifier-graphique = עריכת הגרף…
ios-menu-convertir = המרה
ios-menu-texte = לטקסט
ios-menu-formule-latex = לנוסחה (LaTeX)
ios-menu-graphique = לגרף
ios-menu-rogner = חיתוך
ios-menu-pivoter-gauche = סיבוב שמאלה
ios-menu-pivoter-droite = סיבוב ימינה
ios-menu-miroir-horizontal = היפוך אופקי
ios-menu-miroir-vertical = היפוך אנכי
ios-menu-supprimer = מחיקה
ios-export-note-encre-ntb = פתק Dowze Note (.ntb)
ios-export-texte-enrichi-rtf = טקסט עשיר (RTF)
ios-export-texte-brut = טקסט פשוט
ios-export-images-png-pages = תמונות PNG (עמודים)
ios-export-images-jpeg-pages = תמונות JPEG (עמודים)
ios-graph-minimum-doit-etre-inferieur-maximum = המינימום חייב להיות קטן מהמקסימום.
ios-graph-automatique = אוטומטי
ios-graph-saisissez-expression-par-exemple-x = יש להזין ביטוי, למשל x^2 או sin(x).
ios-graph-deux-fonctions-plus-par-graphique = שתי פונקציות לכל היותר בכל גרף.
ios-paywall-fonction-offre-superieure = תכונה של תוכנית מתקדמת יותר
ios-paywall-cette-fonction-n-est-pas = התכונה הזו לא כלולה בתוכנית שלך.
ios-paywall-quota-atteint = הגעת למכסה
ios-paywall-vous-avez-utilise-tout-quota = ניצלת את כל המכסה של התקופה הזו.
ios-paywall-contactez-administrateur-votre-organisation = יש לפנות למנהל המערכת בארגון שלך.
ios-reminder-evenement = אירוע
ios-reminder-commence-maintenant-touchez-enregistrer-prendre = מתחיל עכשיו — יש להקיש על "הקלטה" כדי לרשום פתקים.
ios-reminder-commence-1-minute = מתחיל בעוד דקה.
ios-shortcut-nouvelle-note = פתק חדש
ios-shortcut-nouvelle-note-depuis-modele = פתק חדש מתבנית
ios-shortcut-nouvelle-fenetre = חלון חדש
ios-shortcut-reglages = הגדרות
ios-shortcut-afficher-masquer-bibliotheque = הצגה או הסתרה של הספרייה
ios-shortcut-aide = עזרה
ios-shortcut-rechercher = חיפוש
ios-shortcut-resultat-suivant = התוצאה הבאה
ios-shortcut-resultat-precedent = התוצאה הקודמת
ios-shortcut-dupliquer = שכפול
ios-shortcut-mettre-corbeille = העברה לפח האשפה
ios-shortcut-annuler = ביטול פעולה
ios-shortcut-retablir = ביצוע מחדש
ios-shortcut-imprimer = הדפסה
ios-shortcut-partager = שיתוף
ios-shortcut-gestionnaire-pages = מנהל העמודים
ios-shortcut-selecteur-notes = בורר הפתקים
ios-shortcut-mode-concentration = מצב ריכוז
ios-shortcut-mode-nuit = מצב לילה
ios-shortcut-zoom-100 = זום 100%
ios-shortcut-zoom-avant = הגדלת התצוגה
ios-shortcut-zoom-arriere = הקטנת התצוגה
ios-shortcut-page-precedente = העמוד הקודם
ios-shortcut-page-suivante = העמוד הבא
ios-shortcut-vue-suivante = התצוגה הבאה
ios-shortcut-vue-precedente = התצוגה הקודמת
ios-shortcut-zone-texte = תיבת טקסט
ios-shortcut-photo = תמונה
ios-shortcut-maths = מתמטיקה
ios-shortcut-graphe = גרף
ios-shortcut-audio-10-s = שמע −10 שנ׳
ios-shortcut-audio-10-s-2 = שמע +10 שנ׳
ios-shortcut-enregistrer = הקלטה
ios-shortcut-fermer = סגירה
ios-shortcut-copier = העתקה
ios-shortcut-couper = גזירה
ios-shortcut-coller = הדבקה
ios-shortcut-tout-selectionner = בחירת הכול
ios-shortcut-supprimer-selection = מחיקת הבחירה
ios-shortcut-gras = מודגש
ios-shortcut-italique = נטוי
ios-shortcut-souligne = קו תחתון
ios-shortcut-augmenter-retrait = הגדלת הכניסה
ios-shortcut-diminuer-retrait = הקטנת הכניסה
ios-shortcut-terminer-saisie = סיום העריכה
ios-shortcut-supprimer = מחיקה
ios-shortcut-outil-1 = כלי 1
ios-shortcut-outil-2 = כלי 2
ios-shortcut-outil-3 = כלי 3
ios-shortcut-outil-4 = כלי 4
ios-shortcut-outil-5 = כלי 5
ios-shortcut-outil-6 = כלי 6
ios-shortcut-outil-7 = כלי 7
ios-shortcut-outil-8 = כלי 8
ios-shortcut-outil-9 = כלי 9
ios-store-transaction-sans-identifiant = עסקה ללא מזהה
ios-store-achat-refuse-par-app-store = הרכישה נדחתה על ידי ה־App Store
ios-study-revoir = שוב
ios-study-difficile = קשה
ios-study-bien = טוב
ios-study-facile = קל
ios-sync-adresse-doit-commencer-par-ws = הכתובת חייבת להתחיל ב־ws:// או ב־wss://
ios-sync-adresse-incomplete = כתובת חלקית
ios-sync-desactivee-vos-notes-restent-cet = כבוי — הפתקים שלך נשארים במכשיר הזה.
ios-transcript-file-attente = בתור
ios-transcript-chargement-modele = טוען את המודל…
ios-transcript-prete = מוכן
ios-transcript-aucune-parole-detectee = לא זוהה דיבור
ios-transcript-echec = נכשל
ios-transcript-annulee = בוטל
ios-transcript-pas-encore-transcrit = עדיין לא תומלל
ios-transcript-model-ready = מוכן
ios-transcript-model-failed = נכשל
ios-transcript-model-to-download = להורדה

## Shell logic: messages with arguments
ios-paywall-note-limit-title = הגעת למגבלת הפתקים
ios-paywall-note-limit = התוכנית שלך מאפשרת { $limit } פתקים.
ios-paywall-recover-title = אי אפשר לשחזר
ios-paywall-recover = התוכנית שלך מאפשרת { $limit } פתקים: יש לפנות מקום או להחליף תוכנית.
ios-paywall-history-title = היסטוריה מוגבלת
ios-paywall-history = התוכנית שלך שומרת היסטוריה של { $days } ימים.
ios-paywall-cards-title = מגבלת כרטיסיות
ios-paywall-cards = אפשר לייבא עוד { $remaining } כרטיסיות.
ios-reminder-starts-in = מתחיל בעוד { $minutes } דקות.
ios-transcript-downloading-model = מוריד את המודל… { $pct }%
ios-transcript-transcribing = מתמלל… { $pct }%
ios-transcript-failed-reason = נכשל: { $error }
ios-transcript-model-paused = הושהה ב־{ $pct }%
ios-transcript-model-downloading = בהורדה… { $pct }%
ios-transcript-model-line = { $id } — { $size } MB, { $state }
ios-a11y-page-zoom = עמוד { $page } מתוך { $pages }, זום { $zoom }%
ios-a11y-favorite = מועדף
ios-a11y-color-hex = צבע #{ $hex }
ios-sync-pending = { $count ->
    [one] שינוי אחד ממתין
    [two] שני שינויים ממתינים
   *[other] { $count } שינויים ממתינים
}
ios-sync-peers = { $count ->
    [one] מכשיר אחד מחובר
    [two] שני מכשירים מחוברים
   *[other] { $count } מכשירים מחוברים
}
ios-graph-two-numbers = "{ $input }": נדרשים שני מספרים, למשל −10, 10

## Web shell (apps/dowze-note-web), keys `web-<module>-…`; added on 14 November 2026.

# web : account
web-account-connexion-impossible = ההתחברות נכשלה
web-account-lien-ne-correspond-demande = הקישור הזה לא תואם לבקשת התחברות מהדפדפן הזה.
web-account-connecte-bibliotheque-compte-arrive = מחובר אל { $server } ({ $email }): ספריית החשבון שלך תגיע בסנכרון.
web-account-jeton-absent = אסימון חסר
web-account-appareil-non-enregistre = המכשיר לא רשום
web-account-deconnecte-notes-restent-cet = התנתקת: הפתקים שלך נשארים במכשיר הזה.

# web : audio
web-audio-audio-non-disponible-version = שמע לא זמין בגרסה הזו.
web-audio-enregistrement-impossible = ההקלטה נכשלה
web-audio-micro-indisponible = המיקרופון לא זמין: { $e }
web-audio-audio = שמע
web-audio-enregistrement-cours-autre-note = מתבצעת הקלטה בפתק אחר
web-audio-depart = מתחיל בעוד { $countdown }
web-audio-reprendre-enregistrement = המשך ההקלטה
web-audio-mettre-enregistrement-pause = השהיית ההקלטה
web-audio-arreter = עצירה
web-audio-reculer-10-secondes = 10 שניות אחורה
web-audio-pause = השהיה
web-audio-lire = הפעלה
web-audio-avancer-10-secondes = 10 שניות קדימה
web-audio-position-lecture = מיקום ההשמעה
web-audio-vitesse-lecture = מהירות ההשמעה
web-audio-pendant-lecture-encre-ecrite = במהלך ההשמעה, דיו שנכתב מאוחר יותר מעומעם או מוסתר
web-audio-encre-venir-masquee = הדיו הבא מוסתר
web-audio-encre-venir-attenuee = הדיו הבא מעומעם
web-audio-enregistrements = הקלטות
web-audio-nouvel-enregistrement = הקלטה חדשה
web-audio-lire-2 = הפעלת { $name }
web-audio-nom-enregistrement = שם ההקלטה
web-audio-exporter-ogg = ייצוא (Ogg)
web-audio-exporter-ogg-2 = ייצוא { $name } כ־Ogg
web-audio-exporter-wav = ייצוא (WAV)
web-audio-exporter-wav-2 = ייצוא { $name } כ־WAV
web-audio-transcrire = תמלול
web-audio-transcrire-2 = תמלול { $name }
web-audio-supprimer = מחיקת { $name }

# web : billing
web-billing-contactez-administrateur-organisation = יש לפנות למנהל הארגון שלך.
web-billing-fonction-desactivee-organisation = התכונה כובתה על ידי הארגון שלך.
web-billing-limite-notes-atteinte = הגעת למגבלת הפתקים
web-billing-offre-permet-notes-vous =
    התוכנית שלך מאפשרת { $limit ->
        [one] { $limit } פתק
        [two] { $limit } פתקים
       *[other] { $limit } פתקים
    }: אפשר ליצור עוד { $allowed }.
web-billing-offre-permet-notes-passez =
    התוכנית שלך מאפשרת { $limit ->
        [one] { $limit } פתק
        [two] { $limit } פתקים
       *[other] { $limit } פתקים
    }. כדי ליצור עוד, יש לשדרג.
web-billing-restauration-impossible = השחזור נכשל
web-billing-offre-permet-notes =
    התוכנית שלך מאפשרת { $limit ->
        [one] { $limit } פתק
        [two] { $limit } פתקים
       *[other] { $limit } פתקים
    }.
web-billing-fonction-offre-superieure = תכונה של תוכנית מתקדמת יותר
web-billing-chat-avec-notes-fait = צ׳אט עם הפתקים כלול בתוכנית המתקדמת יותר.
web-billing-syntheses-ia-font-partie = סיכומי בינה מלאכותית כלולים בתוכנית המתקדמת יותר.
web-billing-quiz-fiches-ia-font = בחנים וכרטיסיות בבינה מלאכותית כלולים בתוכנית המתקדמת יותר.
web-billing-transcription-fait-partie-offre = התמלול כלול בתוכנית המתקדמת יותר.
web-billing-conversion-maths-fait-partie = המרת מתמטיקה כלולה בתוכנית המתקדמת יותר.
web-billing-fonction-fait-partie-offre = התכונה הזו ({ $c }) כלולה בתוכנית המתקדמת יותר.
web-billing-quota-atteint = הגעת למכסה
web-billing-vous-avez-utilise-tout = ניצלת את כל המכסה של התוכנית החינמית.
web-billing-quota-se-reinitialise = המכסה שלך תתאפס ב־{ $v0 }.
web-billing-quota-epuise-periode = המכסה שלך נוצלה לתקופה הזו.
web-billing-historique-limite = היסטוריה מוגבלת
web-billing-offre-garde-jours-historique =
    התוכנית שלך שומרת היסטוריה של { $unlocked_days ->
        [one] יום אחד
        [two] יומיים
       *[other] { $unlocked_days } ימים
    }.
web-billing-limite-cartes = מגבלת כרטיסיות
web-billing-vous-pouvez-encore-importer =
    אפשר לייבא עוד { $remaining ->
        [one] { $remaining } כרטיסייה
        [two] { $remaining } כרטיסיות
       *[other] { $remaining } כרטיסיות
    }.
web-billing-fermer = סגירה
web-billing-organisation-gere-abonnement-contactez = הארגון שלך מנהל את המינוי שלך: יש לפנות למנהל הארגון.
web-billing-compris = הבנתי
web-billing-passer = שדרוג ל־{ $plan }
web-billing-voir-offres = הצגת התוכניות
web-billing-renouvellement-automatique = מתחדש אוטומטית ב־{ $v0 }
web-billing-expire = יפוג ב־{ $v0 }
web-billing-se-termine = מסתיים ב־{ $v0 }
web-billing-essai-se-termine-j = תקופת ניסיון: מסתיימת ב־{ $v0 } ({ $days_left } ימים)
web-billing-paiement-refuse-mettez-jour = התשלום נדחה: יש לעדכן את אמצעי התשלום לפני { $v0 }
web-billing-ouverture-paiement = פותח את דף התשלום…
web-billing-activation-abonnement = מפעיל את המינוי שלך…
web-billing-paiement-attente = התשלום ממתין
web-billing-achat-impossible = הרכישה נכשלה ({ $error })
web-billing-abonnement-actif-merci = מינוי { $plan } פעיל. תודה!
web-billing-abonnement = מינוי
web-billing-payant = בתשלום
web-billing-gerer-abonnement = ניהול המינוי
web-billing-utilisation-ia = שימוש בבינה מלאכותית · { $percent } %
web-billing-code-cadeau-ou-promotionnel = קוד מתנה או קוד הטבה
web-billing-utiliser = מימוש
web-billing-actualiser = רענון

# web : calendar
web-calendar-calendrier-synchronise = היומן סונכרן.
web-calendar-synchronisation-calendrier-impossible = סנכרון היומן נכשל.
web-calendar-deconnexion-impossible-reessayez = הניתוק נכשל: כדאי לנסות שוב.
web-calendar-lien-calendrier-refuse = קישור היומן נדחה ({ $v0 }).
web-calendar-calendrier-ajoute = היומן { $v0 } נוסף.
web-calendar-connexion-calendrier-impossible = חיבור היומן נכשל.
web-calendar-pensez-aussi-retirer-acces = כדאי גם להסיר את הגישה של Dowze Note בחשבון Microsoft שלך.
web-calendar-min-ouvrez-encre-prendre = בעוד { $minutes_until_start } דק׳ · אפשר לפתוח את Dowze Note כדי לרשום פתקים
web-calendar-maintenant-ouvrez-encre-prendre = עכשיו · אפשר לפתוח את Dowze Note כדי לרשום פתקים
web-calendar-commande-illisible = פקודה לא קריאה: { $e }
web-calendar-toute-journee = כל היום
web-calendar-cours = עכשיו
web-calendar-bientot = בקרוב
web-calendar-termine = הסתיים
web-calendar-ouvrir-note = פתיחת הפתק
web-calendar-enregistrer = הקלטה
web-calendar-prendre-notes = רישום פתקים
web-calendar-rejoindre = הצטרפות
web-calendar-rappel-active = התזכורת פעילה
web-calendar-rappel-desactive = התזכורת כבויה
web-calendar-rappel-avant-evenement = תזכורת לפני האירוע
web-calendar-venir = בהמשך
web-calendar-calendrier = יומן
web-calendar-connectez-calendrier-retrouver-cours = אפשר לחבר את היומן שלך כדי לראות כאן את השיעורים והפגישות, עם פתק מוכן לכל אחד.
web-calendar-connecter-calendrier = חיבור יומן
web-calendar-je-ai-calendrier = אין לי יומן
web-calendar-ajoutez-cours-main-ou = אפשר להוסיף את השיעורים ידנית או לייבא סילבוס מהיומן.
web-calendar-chargement-evenements = טוען אירועים…
web-calendar-encre-acces-agenda-reconnectez = ל־Dowze Note אין גישה ליומן שלך: יש לחבר אותו מחדש ולאשר קריאה.
web-calendar-connexion-calendrier-expire = תוקף החיבור ליומן פג.
web-calendar-reconnecter = חיבור מחדש
web-calendar-evenements-indisponibles = האירועים לא זמינים.
web-calendar-reessayer = ניסיון חוזר
web-calendar-rien-prevu-prochains-jours = אין שום דבר מתוכנן בימים הקרובים.
web-calendar-min = בעוד { $minutes_until_start } דק׳
web-calendar-maintenant = עכשיו
web-calendar-rappel = תזכורת
web-calendar-ignorer-rappel = התעלמות מהתזכורת
web-calendar-demandez-accord-participants-avant = יש לבקש את הסכמת המשתתפים לפני ההקלטה.
web-calendar-ne-plus-prevenir = לא להזכיר לי שוב
web-calendar-recevoir-aussi-notification-systeme = לקבל גם התראת מערכת
web-calendar-synchronisation = מסנכרן…
web-calendar-synchroniser = סנכרון
web-calendar-journee = יום
web-calendar-jour-precedent = היום הקודם
web-calendar-jour-suivant = היום הבא
web-calendar-plus-evenements-aujourd-hui = אין עוד אירועים היום.
web-calendar-aucun-evenement-jour = אין אירועים ביום הזה.
web-calendar-sources-evenements = מקורות ואירועים
web-calendar-sources = מקורות
web-calendar-connectez-vous-compte-encre = כדי לקשר את Google Calendar או את Outlook, יש להתחבר לחשבון Dowze Note (הגדרות ← חשבון).
web-calendar-deconnecter = ניתוק
web-calendar-connexion = מתחבר…
web-calendar-acces-agenda-refuse = הגישה ליומן נדחתה.
web-calendar-connexion-impossible = החיבור נכשל.
web-calendar-google-agenda = Google Calendar
web-calendar-outlook = Outlook
web-calendar-retirer = הסרה
web-calendar-lien-calendrier-ics = קישור ליומן ICS
web-calendar-ajouter = הוספה
web-calendar-ajouter-evenement = הוספת אירוע
web-calendar-nom-cours-reunion = שם (שיעור, פגישה…)
web-calendar-nom-evenement = שם האירוע
web-calendar-date = תאריך
web-calendar-heure = שעה
web-calendar-chaque-semaine = {" "}כל שבוע
web-calendar-syllabus = סילבוס
web-calendar-analyse-syllabus = מנתח את הסילבוס שלך…
web-calendar-ajout-cours = מוסיף את הקורס…
web-calendar-echec-analyse-syllabus = ניתוח הסילבוס נכשל
web-calendar-importez-syllabus-cours-pdf = אפשר לייבא סילבוס של קורס (PDF): Dowze Note יציע שיעורים ומבחנים להוספה.
web-calendar-importer-syllabus = ייבוא סילבוס…
web-calendar-cours-2 = קורסים
web-calendar-exporter-seances-ics = ייצוא השיעורים (ICS)
web-calendar-nom-cours = שם הקורס
web-calendar-ajouter-cours = הוספת הקורס
web-calendar-annuler = ביטול

# web : canvas
web-canvas-surface-non-configurable = לא ניתן להגדיר את המשטח

# web : capture
web-capture-webaudio-indisponible = WebAudio לא זמין

# web : core
web-core-identifiant-invalide = מזהה לא תקין
web-core-ouverture-impossible = לא ניתן לפתוח
web-core-encre-ouverte-ecriture-autre = Dowze Note פתוח לעריכה בכרטיסייה אחרת.
web-core-creation-impossible = לא ניתן ליצור
web-core-note-placee-supprimees-recemment = הפתק הועבר אל "נמחקו לאחרונה".
web-core-notes-placees-supprimees-recemment =
    { $n ->
        [one] { $n } פתק הועבר
        [two] { $n } פתקים הועברו
       *[other] { $n } פתקים הועברו
    } אל "נמחקו לאחרונה".
web-core-suppression-impossible = לא ניתן למחוק

# web : io
web-io-import = מייבא את “{ $name }” ({ $v1 }/{ $n })…
web-io-import-2 = מייבא את “{ $name }”…
web-io-import-incomplet = הייבוא לא הושלם
web-io-importe = יובא: { $v0 }
web-io-fichiers-importes =
    { $len ->
        [one] { $len } קובץ יובא
        [two] { $len } קבצים יובאו
       *[other] { $len } קבצים יובאו
    }.
web-io-documents-ne-peuvent-encore = עדיין אי אפשר להוסיף מסמכים ללוח לבן; יש לייבא אותו לפתק חדש
web-io-pages-ajoutees =
    { $name } ({ $n ->
        [one] נוסף { $n } עמוד
        [two] נוספו { $n } עמודים
       *[other] נוספו { $n } עמודים
    })
web-io-note-ios-illisible = פתק iOS לא קריא: { $e }
web-io-image-illisible-png-jpeg = תמונה לא קריאה (PNG, JPEG, GIF או WebP)
web-io-aucune-note-ouverte = אין פתק פתוח
web-io-format-non-pris-charge = פורמט לא נתמך (PDF, תמונות, .ntb, .note)
web-io-files = קבצים
web-io-note = פתק
web-io-format-non-pris-charge-2 = פורמט לא נתמך
web-io-export = מייצא…
web-io-exporte = יוצא: { $v0 }
web-io-fichiers-exportes =
    { $n ->
        [one] { $n } קובץ יוצא
        [two] { $n } קבצים יוצאו
       *[other] { $n } קבצים יוצאו
    }
web-io-export-impossible = הייצוא נכשל
web-io-note-exportee = הפתק יוצא.
web-io-notes-exportees =
    { $len ->
        [one] { $len } פתק יוצא
        [two] { $len } פתקים יוצאו
       *[other] { $len } פתקים יוצאו
    }.
web-io-export-incomplet = הייצוא לא הושלם
web-io-impression-impossible = לא ניתן להדפיס
web-io-archive-bibliotheque = ארכיון הספרייה…
web-io-archive-exportee-ko = הארכיון יוצא ({ $v0 } KB)
web-io-archive-impossible = יצירת הארכיון נכשלה
web-io-restauration = משחזר…
web-io-bibliotheque-restauree-note-deja =
    הספרייה שוחזרה: { $restored ->
        [one] { $restored } פתק
        [two] { $restored } פתקים
       *[other] { $restored } פתקים
    }, { $skipped ->
        [one] { $skipped } כבר קיים
        [two] { $skipped } כבר קיימים
       *[other] { $skipped } כבר קיימים
    }

# web : learn
web-learn-note-ouverte = הפתק נפתח
web-learn-note-inconnue = פתק לא מוכר
web-learn-enregistrement-demarre = ההקלטה התחילה
web-learn-learn-ouvert = Learn נפתח
web-learn-outil-indisponible-web = הכלי { $other } לא זמין באינטרנט
web-learn-note-creee-elle-arrive = הפתק “{ $title }” נוצר: הוא יגיע בסנכרון.
web-learn-aucun-resultat-inserer = אין תוצאה להוספה.
web-learn-note-change-depuis-demande = הפתק השתנה מאז הבקשה: יש להפעיל שוב את “השלמת הפתקים שלי”.
web-learn-regenerer = יצירה מחדש
web-learn-generer = יצירה
web-learn-ajoute-note = נוסף לפתק.
web-learn-inserer-note = הוספה לפתק
web-learn-bonnes-reponses-erreurs-passees =
    { $correct ->
        [one] { $correct } נכונה
        [two] { $correct } נכונות
       *[other] { $correct } נכונות
    }, { $incorrect ->
        [one] { $incorrect } שגויה
        [two] { $incorrect } שגויות
       *[other] { $incorrect } שגויות
    }, { $skipped ->
        [one] { $skipped } דולגה
        [two] { $skipped } דולגו
       *[other] { $skipped } דולגו
    }.
web-learn-recommencer = התחלה מחדש
web-learn-question = שאלה { $v0 } מתוך { $total }
web-learn-precedente = הקודמת
web-learn-passer = דילוג
web-learn-explication = מסביר…
web-learn-terminer = סיום
web-learn-suivante = הבאה
web-learn-quiz-choix-multiples-contenu = בוחן אמריקאי על תוכן הפתק.
web-learn-nouveau-quiz = בוחן חדש
web-learn-creer-quiz = יצירת בוחן
web-learn-commencer-questions =
    התחלה ({ $n ->
        [one] { $n } שאלה
        [two] { $n } שאלות
       *[other] { $n } שאלות
    })
web-learn-portee-discussion = היקף השיחה
web-learn-note = הפתק הזה
web-learn-toutes-notes = כל הפתקים
web-learn-discussions-precedentes = שיחות קודמות
web-learn-discussions = שיחות…
web-learn-historique = היסטוריה
web-learn-posez-question-notes-assistant = אפשר לשאול שאלה על הפתקים שלך: העוזר מצטט את הפתקים שבהם הוא משתמש ומבקש את אישורך לפני כל פעולה.
web-learn-recherche-notes = מחפש בפתקים שלך
web-learn-autoriser = אישור
web-learn-refuser = דחייה
web-learn-note-citee = פתק מצוטט
web-learn-quota-messages-atteint = הגעת למכסת ההודעות
web-learn-question-2 = השאלה שלך…
web-learn-message = הודעה
web-learn-envoyer = שליחה
web-learn-learn = Learn
web-learn-utilisation-ia = שימוש בבינה מלאכותית
web-learn-fermer-learn = סגירת Learn
web-learn-chargement-learn = טוען את Learn…
web-learn-learn-chat-passent-serveur = Learn והצ׳אט עוברים דרך שרת Dowze Note: יש להתחבר (הגדרות ← חשבון).
web-learn-se-connecter = התחברות
web-learn-synthese = סיכום
web-learn-quiz = בוחן
web-learn-fiches = כרטיסיות
web-learn-chat = צ׳אט
web-learn-points-cles = נקודות מפתח
web-learn-actions = משימות
web-learn-completer-mes-notes = השלמת הפתקים שלי
web-learn-fiches-question-reponse-tirees = כרטיסיות שאלה / תשובה מתוך הפתק, שנוספות לכרטיסיות הלימוד שלו.
web-learn-fiches-2 =
    { $card_count ->
        [one] { $card_count } כרטיסייה
        [two] { $card_count } כרטיסיות
       *[other] { $card_count } כרטיסיות
    } ב־“{ $deck_name }”
web-learn-cours-synchronisation = {" "}(מסנכרן)
web-learn-reviser = חזרה
web-learn-creer-fiches = יצירת כרטיסיות

# web : pdfimport
web-pdfimport-pdf-illisible = PDF לא קריא: { $e }
web-pdfimport-pdf-illisible-aucune-page = PDF לא קריא: אין עמודים
web-pdfimport-modele-inconnu = תבנית לא מוכרת
web-pdfimport-modele-vide = תבנית ריקה
web-pdfimport-page-inconnue = עמוד לא מוכר
web-pdfimport-pages-ajoutees =
    { $n ->
        [one] נוסף { $n } עמוד
        [two] נוספו { $n } עמודים
       *[other] נוספו { $n } עמודים
    } ({ $file_name }).
web-pdfimport-insertion-impossible = ההוספה נכשלה: { $e }

# web : pdfworker
web-pdfworker-worker-pdf-indisponible = ה־worker של PDF לא זמין
web-pdfworker-worker-pdf-interrompu = ה־worker של PDF נקטע
web-pdfworker-apercu-vide = תצוגה מקדימה ריקה
web-pdfworker-stockage-indisponible = האחסון לא זמין
web-pdfworker-document-pdf-absent = מסמך ה־PDF חסר
web-pdfworker-page-vide = עמוד ריק

# web : persist
web-persist-echec-requete-indexeddb = בקשת IndexedDB נכשלה
web-persist-transaction-indexeddb-echec = טרנזקציית IndexedDB נכשלה
web-persist-transaction-indexeddb-annulee-quota = טרנזקציית IndexedDB בוטלה (מכסה?)
web-persist-indexeddb-indisponible = IndexedDB לא זמין

# web : present
web-present-presentation-impossible = לא ניתן להציג
web-present-navigateur-bloque-fenetre-presentation = הדפדפן חסם את חלון המצגת (חלונות קופצים).
web-present-presentation-deplacez-fenetre-autre = מצגת: יש להעביר את החלון למסך השני (Esc לעצירה).
web-present-presentation-autre-ecran-echap = מציג במסך השני (Esc לעצירה).
web-present-presentation-seul-ecran-detecte = מצגת: זוהה מסך אחד בלבד; החלון נשאר כאן.
web-present-document = אין מסמך
web-present-encre-presentation = Dowze Note — מצגת
web-present-body = אין body

# web : recognize
web-recognize-worker-reconnaissance-indisponible = ה־worker של הזיהוי לא זמין
web-recognize-worker-interrompu = ה־worker נקטע
web-recognize-formule-non-lue = הנוסחה לא נקראה
web-recognize-selection-ne-contient-ecriture = הבחירה לא מכילה כתב יד
web-recognize-conversion-maths-serveur-connectez = המרת מתמטיקה בשרת: יש להתחבר (הגדרות ← חשבון), או להפעיל את המודל המקומי (הגדרות ← כתב יד וציור).
web-recognize-conversion-impossible = ההמרה נכשלה
web-recognize-rien-ete-reconnu = לא זוהה דבר
web-recognize-ecriture-convertie-texte = כתב היד הומר לטקסט.
web-recognize-formule-convertie-latex-modifiable = הנוסחה הומרה (LaTeX ניתן לעריכה).
web-recognize-graphique-cree = הגרף נוצר.
web-recognize-texte-reconnu-page-il =
    זוהה טקסט ב־{ $n ->
        [one] { $n } עמוד
        [two] { $n } עמודים
       *[other] { $n } עמודים
    }: עכשיו אפשר לחפש בו.
web-recognize-image-absente = התמונה חסרה
web-recognize-reconnaissance-ecriture = זיהוי כתב יד
web-recognize-convertir-ecriture-texte-chercher = המרת כתב יד לטקסט, חיפוש בכתב יד ובקובצי PDF סרוקים. מודלי PP-OCRv5 פתוחים פועלים בדפדפן (≈ 21 MB, הורדה חד־פעמית).
web-recognize-langue-ecriture = שפת כתב היד
web-recognize-recherche-ecriture = חיפוש בכתב יד
web-recognize-pages-reconnues-repos-fois = עמודים מזוהים בזמן סרק, אחד בכל פעם.
web-recognize-modeles-presents-cet-appareil = המודלים קיימים במכשיר הזה.
web-recognize-modele-ecriture-present-detecteur = מודל כתב היד קיים; את הגלאי (OCR) עדיין צריך להוריד.
web-recognize-modeles-non-telecharges = המודלים לא הורדו.
web-recognize-telechargement-mo-fichiers =
    מוריד… { $v0 } MB ({ $files ->
        [one] { $files } קובץ
        [two] { $files } קבצים
       *[other] { $files } קבצים
    })
web-recognize-telechargement-impossible = ההורדה נכשלה: { $e }
web-recognize-telecharger-21-mo = הורדה (≈ 21 MB)
web-recognize-conversion-maths-appareil = המרת מתמטיקה במכשיר
web-recognize-modele-pix2text-120-mo = מודל Pix2Text (≈ 120 MB). אחרת הנוסחה נקראת על ידי שרת Dowze Note (נדרש חשבון).
web-recognize-modele-maths-indisponible = מודל המתמטיקה לא זמין: { $e }
web-recognize-telechargement-modele-reconnaissance-mo = מוריד את מודל הזיהוי… { $v0 } MB
web-recognize-reconnaissance = מזהה…
web-recognize-bornes-ecrivez-min-max = גבולות “{ $s }”: יש לכתוב “min ; max”
web-recognize-ecrivez-moins-fonction-exemple = יש לכתוב לפחות פונקציה אחת (למשל “x^2” או “y = sin x”).
web-recognize-deux-fonctions-plus = שתי פונקציות לכל היותר.
web-recognize-modifier-graphique = עריכת הגרף
web-recognize-graphique = גרף
web-recognize-fonction = פונקציה
web-recognize-seconde-fonction-facultative = פונקציה שנייה (אופציונלי)
web-recognize-g-x-sin-x = g(x) = sin x
web-recognize-quadrillage = {" "}רשת
web-recognize-points-remarquables = {" "}נקודות מפתח
web-recognize-graduations = {" "}שנתות π
web-recognize-placer = מיקום

# web : services
web-services-services-indisponibles-module-non = השירותים לא זמינים (המודול לא נטען).
web-services-module-services-non-charge = מודול השירותים לא נטען

# web : text
web-text-occupe = תפוס
web-text-lien-non-pris-charge = הקישור לא נתמך.

# web : transcribe
web-transcribe-aucune-parole-detectee = לא זוהה דיבור
web-transcribe-audio-illisible-serveur = השרת לא הצליח לקרוא את השמע
web-transcribe-quota-transcription-epuise = מכסת התמלול נוצלה
web-transcribe-serveur-pu-transcrire-cet = השרת לא הצליח לתמלל את ההקלטה הזו
web-transcribe-serveur-occupe-reessayez-plus = השרת עמוס: כדאי לנסות שוב מאוחר יותר
web-transcribe-echec-transcription = התמלול נכשל
web-transcribe-echec-transcription-2 = התמלול נכשל ({ $c })
web-transcribe-serveur-injoignable = אין גישה לשרת
web-transcribe-note-absente-serveur-attendez = הפתק עדיין לא בשרת: יש להמתין לסיום הסנכרון
web-transcribe-erreur-serveur = שגיאת שרת ({ $status })
web-transcribe-connectez-vous-compte-encre = כדי לתמלל בשרת, יש להתחבר לחשבון Dowze Note (הגדרות ← חשבון).
web-transcribe-audio-enregistrement-introuvable-cet = השמע של ההקלטה לא נמצא במכשיר הזה.
web-transcribe-compte-deconnecte = החשבון מנותק
web-transcribe-reponse-serveur-illisible = תגובת השרת לא קריאה
web-transcribe-delai-depasse = הזמן הקצוב חלף
web-transcribe-transcription-terminee-aucune-parole = התמלול הסתיים: לא זוהה דיבור.
web-transcribe-transcription-terminee-segments =
    התמלול הסתיים ({ $n ->
        [one] { $n } קטע
        [two] { $n } קטעים
       *[other] { $n } קטעים
    }).
web-transcribe-transcription-copiee = התמליל הועתק.
web-transcribe-transcriptions = תמלילים
web-transcribe-transcription = תמליל
web-transcribe-langue-transcription = שפת התמלול
web-transcribe-copier-toute-transcription = העתקת התמליל כולו
web-transcribe-rechercher-transcription = חיפוש בתמליל
web-transcribe-resultats = תוצאות
web-transcribe-aucun-passage-trouve = לא נמצא קטע
web-transcribe-file-serveur = בתור בשרת…
web-transcribe-transcription-cours = מתמלל…
web-transcribe-lire-partir = הפעלה מ־{ $time_label }

# web : dialogs
web-dialogs-supprimer-definitivement-note = למחוק את הפתק הזה לצמיתות?
web-dialogs-supprimer-definitivement-notes =
    למחוק { $len ->
        [one] { $len } פתק
        [two] { $len } פתקים
       *[other] { $len } פתקים
    } לצמיתות?
web-dialogs-action-definitive-note-fichiers = אי אפשר לבטל את הפעולה: הפתק והקבצים שלו יימחקו מהמכשיר הזה.
web-dialogs-supprimer-definitivement = מחיקה לצמיתות
web-dialogs-supprimee-definitivement = נמחק לצמיתות.
web-dialogs-supprimer = למחוק את “{ $title }”?
web-dialogs-sous-dossiers-sont-supprimes =
    תיקיות המשנה שלה יימחקו, ו־{ $n ->
        [one] { $n } פתק יעבור
        [two] { $n } פתקים יעברו
       *[other] { $n } פתקים יעברו
    } אל "נמחקו לאחרונה" (30 יום).
web-dialogs-dossier-sous-dossiers-sont = התיקייה ותיקיות המשנה שלה יימחקו.
web-dialogs-supprimer-2 = מחיקה
web-dialogs-vider-supprimees-recemment = לרוקן את "נמחקו לאחרונה"?
web-dialogs-toutes-notes-corbeille-seront = כל הפתקים באשפה יימחקו לצמיתות מהמכשיר הזה.
web-dialogs-vider = ריקון
web-dialogs-corbeille-videe = האשפה רוקנה.
web-dialogs-passer-disposition-paginee = לעבור לפריסה עם עמודים?
web-dialogs-contenu-suit-marges-limites = התוכן יתאים לשוליים ולגבולות העמוד. מה שמחוץ להם יוסתר, אבל שום דבר לא יאבד.
web-dialogs-continuer-paginee = המשך עם עמודים
web-dialogs-disposition-paginee-appliquee = הוחלה פריסה עם עמודים.
web-dialogs-passer-disposition-sans-pages = לעבור לפריסה ללא עמודים?
web-dialogs-plus-limites-page-contenu = לא יהיו עוד גבולות עמוד: התוכן עשוי להשתנות מעט, בלי לאבד דבר.
web-dialogs-continuer-sans-pages = המשך ללא עמודים
web-dialogs-disposition-sans-pages-appliquee = הוחלה פריסה ללא עמודים.
web-dialogs-renommer-note = שינוי שם הפתק
web-dialogs-titre = כותרת
web-dialogs-renommer = שינוי שם
web-dialogs-modifier-dossier = עריכת התיקייה
web-dialogs-nom = שם
web-dialogs-couleur = צבע
web-dialogs-aucune-couleur = ללא צבע
web-dialogs-emoji-facultatif = אימוג׳י (אופציונלי)
web-dialogs-modification-impossible = העריכה נכשלה
web-dialogs-deplacer-note = העברת הפתק
web-dialogs-deplacer-notes =
    העברת { $n ->
        [one] { $n } פתק
        [two] { $n } פתקים
       *[other] { $n } פתקים
    }
web-dialogs-destination = יעד
web-dialogs-deplacee-non-classees = הועבר אל "לא מתויקים".
web-dialogs-non-classees = לא מתויקים
web-dialogs-deplacee = הועבר אל “{ $t }”.
web-dialogs-ouvrez-note-personnaliser-boite = כדי להתאים אישית את ארגז הכלים, יש לפתוח פתק.
web-dialogs-personnaliser-boite-outils = התאמה אישית של ארגז הכלים
web-dialogs-position = מיקום
web-dialogs-position-boite-outils = מיקום ארגז הכלים
web-dialogs-haut = למעלה
web-dialogs-bas = למטה
web-dialogs-outils-affiches = כלים מוצגים
web-dialogs-monter = הזזת { $label } למעלה
web-dialogs-descendre = הזזת { $label } למטה
web-dialogs-dupliquer = שכפול { $label }
web-dialogs-masquer = הסתרת { $label }
web-dialogs-outils-masques = כלים מוסתרים
web-dialogs-afficher = הצגת { $label }

# web : editor
web-editor-sans-titre = ללא שם
web-editor-element-deverrouille =
    { $value ->
        [one] { $value } פריט שוחרר מנעילה
        [two] { $value } פריטים שוחררו מנעילה
       *[other] { $value } פריטים שוחררו מנעילה
    }
web-editor-canevas-ecriture = משטח כתיבה
web-editor-pages-note-ecrivez-stylet = עמודי הפתק. אפשר לכתוב בעט דיגיטלי, בעכבר או באצבע; גלגלת לגלילה, ⌘ + גלגלת לשינוי מרחק התצוגה.
web-editor-saisie-texte-zone-selectionnee = הזנת טקסט לתיבה שנבחרה
web-editor-notes-ouvertes = פתקים פתוחים
web-editor-fermer-onglet = סגירת הכרטיסייה { $title }
web-editor-ouvrir-note-k = פתיחת פתק (⌘K)
web-editor-ouvrir-note = פתיחת פתק
web-editor-panneau-droite-actif = החלונית הימנית פעילה
web-editor-panneau-gauche-actif = החלונית השמאלית פעילה
web-editor-echanger-panneaux = החלפת החלוניות
web-editor-echanger-deux-notes-vue = החלפה בין שני הפתקים בתצוגה המפוצלת
web-editor-echanger = החלפה
web-editor-fermer-vue-partagee = סגירת התצוגה המפוצלת
web-editor-vue-simple = תצוגה יחידה
web-editor-barre-note = סרגל הפתק
web-editor-bibliotheque = ספרייה
web-editor-retour-bibliotheque = חזרה לספרייה
web-editor-masquer-bibliotheque = הסתרת הספרייה
web-editor-afficher-bibliotheque = הצגת הספרייה
web-editor-titre-note = כותרת הפתק
web-editor-lecture-seule = קריאה בלבד
web-editor-paginee = עם עמודים
web-editor-sans-pages = ללא עמודים
web-editor-tableau-blanc = לוח לבן
web-editor-pages-p = עמודים (⌥⌘P)
web-editor-gestionnaire-pages = ניהול עמודים
web-editor-inserer = הוספה
web-editor-learn-chat = Learn וצ׳אט
web-editor-rechercher-note-f = חיפוש בפתק (⌘F)
web-editor-rechercher-note = חיפוש בפתק
web-editor-vue-partagee-ouvrir-autre = תצוגה מפוצלת: פתיחת פתק נוסף מימין
web-editor-vue-partagee = תצוגה מפוצלת
web-editor-mode-concentration = מצב ריכוז
web-editor-arreter-presentation = עצירת המצגת
web-editor-presenter-autre-ecran = הצגה במסך אחר
web-editor-presentation = מצגת
web-editor-options-note = אפשרויות הפתק
web-editor-plus-options = אפשרויות נוספות
web-editor-affichage = תצוגה
web-editor-disposition = פריסה
web-editor-tableau-blanc-infini = לוח לבן אינסופי
web-editor-niveaux-zoom = רמות זום
web-editor-reinitialiser-zoom = איפוס הזום
web-editor-exporter-pdf = ייצוא כ־PDF
web-editor-exporter-ntb = ייצוא כ־.ntb
web-editor-exporter-texte-markdown = ייצוא טקסט (Markdown)
web-editor-exporter-texte-rtf = ייצוא טקסט (RTF)
web-editor-exporter-texte-txt = ייצוא טקסט (TXT)
web-editor-exporter-pages-png = ייצוא העמודים כ־PNG
web-editor-exporter-pages-jpeg = ייצוא העמודים כ־JPEG
web-editor-impression-impossible-tableau-blanc = אי אפשר להדפיס לוח לבן: יש לייצא כ־PDF.
web-editor-imprimer = הדפסה
web-editor-papier-page = נייר העמוד…
web-editor-inserer-page-modele = הוספת עמוד מתבנית…
web-editor-cartes-etude = כרטיסיות לימוד
web-editor-personnaliser-boite-outils = התאמה אישית של ארגז הכלים…
web-editor-copie-ouverte = העותק נפתח.
web-editor-dupliquer = שכפול
web-editor-reglages-encre = הגדרות Dowze Note
web-editor-canevas-ne-peut-afficher = לא ניתן להציג את משטח הציור
web-editor-navigateur-ni-webgpu-ni = לדפדפן הזה אין WebGPU או WebGL 2 שמישים (האצת החומרה כבויה?).
web-editor-recharger-note = טעינה מחדש של הפתק
web-editor-quitter-mode-concentration-echap = יציאה ממצב ריכוז (Esc)
web-editor-quitter-concentration = יציאה מריכוז
web-editor-telechargement-cours = { $label }: מוריד
web-editor-passer-sans-pages = מעבר לפריסה ללא עמודים
web-editor-navigation-pages = ניווט בין העמודים
web-editor-page-courante = העמוד הנוכחי, מתוך { $pages }
web-editor-zoom = זום
web-editor-zoom-arriere = הקטנת התצוגה
web-editor-zoom-reinitialiser-100 = זום { $zoom } %: איפוס ל־100 %
web-editor-zoom-avant = הגדלת התצוגה
web-editor-selection-objets =
    בחירה: { $count ->
        [one] { $count } אובייקט
        [two] { $count } אובייקטים
       *[other] { $count } אובייקטים
    }
web-editor-couper = גזירה
web-editor-copier = העתקה
web-editor-copie = הועתק.
web-editor-coller = הדבקה
web-editor-grouper = קיבוץ
web-editor-degrouper = ביטול קיבוץ
web-editor-premier-plan = הבאה לחזית
web-editor-avancer = הבאה קדימה
web-editor-avancer-plan = הבאה שכבה אחת קדימה
web-editor-reculer = שליחה אחורה
web-editor-reculer-plan = שליחה שכבה אחת אחורה
web-editor-arriere-plan = שליחה לרקע
web-editor-verrouiller = נעילה
web-editor-verrouiller-clic-droit-page = נעילה (לחיצה ימנית על העמוד לשחרור)
web-editor-verrouille-clic-droit-page = נעול — לחיצה ימנית על העמוד לשחרור.
web-editor-epaisseur-pt = עובי { $w } pt
web-editor-rogner = חיתוך
web-editor-rogner-image = חיתוך התמונה
web-editor-pivoter = סיבוב
web-editor-pivoter-quart-tour = סיבוב ברבע סיבוב
web-editor-miroir-horizontal = היפוך אופקי
web-editor-miroir-vertical = היפוך אנכי
web-editor-convertir-encre = המרה לדיו
web-editor-convertir-image-encre = המרת התמונה לדיו
web-editor-enregistrer-comme-autocollant = שמירה כמדבקה
web-editor-convertir-ecriture = המרת כתב יד
web-editor-convertir-texte = המרה לטקסט
web-editor-convertir-ecriture-texte = המרת כתב יד לטקסט
web-editor-convertir-formule-latex = המרה לנוסחה (LaTeX)
web-editor-convertir-ecriture-formule = המרת כתב יד לנוסחה
web-editor-convertir-graphique = המרה לגרף
web-editor-convertir-fonction-ecrite-graphique = המרת הפונקציה הכתובה לגרף
web-editor-couleur-selection = צבע הבחירה
web-editor-rognage-image = חיתוך תמונה
web-editor-tirez-poignees-rogner = יש לגרור את הידיות כדי לחתוך
web-editor-reinitialiser = איפוס

# web : extras
web-extras-ouvrir-droite-vue-partagee = פתיחה מימין (תצוגה מפוצלת)
web-extras-titre-ou-contenu = כותרת או תוכן…
web-extras-rechercher-note = חיפוש פתק
web-extras-ouvrir-ouvrir-droite-vue = ⏎ פתיחה · ⌥⏎ פתיחה מימין (תצוגה מפוצלת)
web-extras-notes = פתקים
web-extras-ouverte = פתוח
web-extras-ouvrir-droite = פתיחה מימין
web-extras-ouvrir-droite-2 = פתיחת { $title } מימין
web-extras-modeles-page-appliquent-notes = תבניות עמוד חלות על פתקים עם עמודים.
web-extras-modele = תבנית
web-extras-modele-applique = התבנית “{ $name }” הוחלה
web-extras-modele-impossible = החלת התבנית נכשלה
web-extras-nouvelle-note-partir-modele = פתק חדש מתבנית
web-extras-inserer-page-modele = הוספת עמוד מתבנית
web-extras-orientation = כיוון
web-extras-portrait = לאורך
web-extras-paysage = לרוחב
web-extras-modele-2 = תבנית { $name }
web-extras-pdf-ou-image = PDF או תמונה…
web-extras-image-convertie-encre = תמונה מומרת לדיו…
web-extras-tableau-3-3 = טבלה (3 × 3)
web-extras-graphique = גרף…
web-extras-page-modele = עמוד מתבנית…
web-extras-autocollants = מדבקות
web-extras-selectionnez-traits-lasso-puis = יש לבחור קווים בלאסו, ואז “שמירה כמדבקה”.
web-extras-inserer-autocollant = הוספת המדבקה { $name }
web-extras-autocollant-introuvable = המדבקה לא נמצאה.
web-extras-autocollant = מדבקה { $v0 }
web-extras-enregistre-inserer-autocollants = “{ $name }” נשמרה (הוספה ▸ מדבקות)
web-extras-selectionnez-abord-traits-ou = יש לבחור קודם קווים או צורות.
web-extras-image-encre = תמונה לדיו
web-extras-image-illisible-ou-sans = תמונה לא קריאה או ללא קווים שמישים.
web-extras-aucun-trace-trouve-image = לא נמצאו קווים בתמונה
web-extras-trait-cree-partir-image =
    { $n ->
        [one] { $n } קו נוצר
        [two] { $n } קווים נוצרו
       *[other] { $n } קווים נוצרו
    } מהתמונה
web-extras-image-absente-stockage = התמונה חסרה באחסון.

# web : find
web-find-aucun-resultat = אין תוצאות
web-find-resultat =
    { $n ->
        [one] { $n } תוצאה
        [two] { $n } תוצאות
       *[other] { $n } תוצאות
    }
web-find-precedent = הקודם (⇧⏎)
web-find-occurrence-precedente = ההתאמה הקודמת
web-find-suivant = הבא (⏎)
web-find-occurrence-suivante = ההתאמה הבאה
web-find-respecter-casse = התאמת רישיות
web-find-aa = Aa
web-find-mot-entier = מילה שלמה
web-find-mot = מילה
web-find-masquer-remplacement = הסתרת ההחלפה
web-find-remplacer = החלפה…
web-find-remplacer-2 = החלפה
web-find-fermer-recherche = סגירת החיפוש
web-find-remplacer-3 = החלפה ב־
web-find-tout-remplacer = החלפת הכול
web-find-lien = קישור
web-find-adresse = כתובת
web-find-texte = טקסט
web-find-retirer-lien = הסרת הקישור
web-find-appliquer = החלה
web-find-mise-forme-texte = עיצוב טקסט
web-find-gras-b = מודגש (⌘B)
web-find-gras = מודגש
web-find-italique-i = נטוי (⌘I)
web-find-italique = נטוי
web-find-souligne-u = קו תחתון (⌘U)
web-find-souligne = קו תחתון
web-find-barre = קו חוצה
web-find-liste-puces = רשימת תבליטים
web-find-liste-numerotee = רשימה ממוספרת
web-find-cases-cocher = תיבות סימון
web-find-taille-pt = גודל { $s } pt
web-find-couleur-texte = צבע הטקסט
web-find-lien-k = קישור (⌘K)
web-find-rechercher-f = חיפוש (⌘F)
web-find-ligne-dessous = שורה מתחת
web-find-colonne-droite = עמודה מימין
web-find-supprimer-ligne = מחיקת השורה
web-find-supprimer-colonne = מחיקת העמודה
web-find-tete = כותרת
web-find-commandes = פקודות
web-find-emojis = אימוג׳י

# web : library
web-library-encre = Dowze Note
web-library-theme-clair = ערכת נושא בהירה
web-library-theme-sombre = ערכת נושא כהה
web-library-passer-theme-clair = מעבר לערכת נושא בהירה
web-library-passer-theme-sombre = מעבר לערכת נושא כהה
web-library-reglages = הגדרות (⌘,)
web-library-reglages-2 = הגדרות
web-library-collections = אוספים
web-library-dossiers = תיקיות
web-library-nouveau-dossier = תיקייה חדשה
web-library-rangez-notes-dossiers = אפשר לסדר את הפתקים שלך בתיקיות.
web-library-enregistre-cet-appareil = נשמר במכשיר הזה
web-library-hors-ligne-enregistre-cet = לא מקוון — נשמר במכשיר הזה
web-library-stockage-persistant = {" "}· אחסון קבוע
web-library-rechercher-titre = חיפוש לפי כותרת
web-library-rechercher-notes-dossiers = חיפוש פתקים ותיקיות
web-library-effacer-recherche = ניקוי החיפוש
web-library-recherches-recentes = חיפושים אחרונים
web-library-retirer = הסרת “{ $r }”
web-library-note-deplacee = הפתק הועבר.
web-library-deplacement-impossible = לא ניתן להעביר
web-library-separateur = מפריד { $title }
web-library-options-separateur = אפשרויות המפריד { $title }
web-library-deplacement-refuse-profondeur-maximale = ההעברה נדחתה (עומק מרבי או תיקיית אב).
web-library-replier = כיווץ
web-library-deplier = הרחבה
web-library-nom-dossier = שם התיקייה
web-library-options-dossier = אפשרויות התיקייה { $title }
web-library-date-creation = תאריך יצירה
web-library-date-modification = תאריך שינוי
web-library-actions-liste = פעולות על הרשימה
web-library-trier-actuellement = מיון (כרגע: { $sort_label })
web-library-afficher-liste = הצגה כרשימה
web-library-afficher-grille = הצגה כרשת
web-library-selectionner-notes = בחירת פתקים
web-library-importer-pdf-images-ntb = ייבוא (PDF, תמונות, .ntb, .note)
web-library-importer-fichiers = ייבוא קבצים
web-library-nouvelle-note = פתק חדש
web-library-autres-creations = אפשרויות יצירה נוספות
web-library-dossiers-trouves = תיקיות שנמצאו
web-library-creer-note = יצירת פתק
web-library-importer-pdf = ייבוא PDF
web-library-supprimee-definitivement-j = { $folder } · יימחק לצמיתות בעוד { $d } ימים
web-library-trouve = נמצא ב: { $source }
web-library-note-recuperee-non-classees = הפתק שוחזר אל "לא מתויקים" או אל התיקייה שלו.
web-library-recuperer = שחזור
web-library-options = אפשרויות עבור “{ $title }”
web-library-notes-selectionnees = פתקים נבחרים
web-library-1-note-selectionnee = נבחר פתק אחד
web-library-notes-selectionnees-2 =
    { $count ->
        [one] { $count } פתק נבחר
        [two] { $count } פתקים נבחרו
       *[other] { $count } פתקים נבחרו
    }
web-library-tout-selectionner-deselectionner = בחירת הכול / ביטול הבחירה
web-library-favori = מועדף
web-library-deplacer = העברה
web-library-exporter = ייצוא
web-library-decroissant = בסדר יורד
web-library-trier = מיון לפי
web-library-nouveau-tableau-blanc = לוח לבן חדש
web-library-nouvelle-note-avec-papier = פתק חדש עם נייר…
web-library-importer = ייבוא…
web-library-ouvrir = פתיחה
web-library-retirer-favoris = הסרה מהמועדפים
web-library-ajouter-favoris = הוספה למועדפים
web-library-deplacer-2 = העברה…
web-library-creer = יצירה
web-library-dossier = תיקייה
web-library-sujet = נושא
web-library-separateur-2 = מפריד
web-library-profondeur-maximale-atteinte-6 = הגעת לעומק המרבי (6 רמות).
web-library-nouveau-sous-dossier = תיקיית משנה חדשה
web-library-nouvelle-note-ici = פתק חדש כאן
web-library-modifier-couleur-emoji = עריכה (צבע, אימוג׳י)…
web-library-importer-ici = ייבוא לכאן…

# web : app
web-app-encre-ouverte-autre-onglet = Dowze Note פתוח בכרטיסייה אחרת: הכרטיסייה הזו לקריאה בלבד.
web-app-utiliser-ici = שימוש כאן
web-app-enregistrement-impossible = לא ניתן לשמור: { $e }
web-app-nouvelle-version-encre-prete = גרסה חדשה של Dowze Note מוכנה.
web-app-mettre-jour = עדכון
web-app-bienvenue-encre = ברוכים הבאים ל־Dowze Note
web-app-prenez-notes-manuscrites-annotez = אפשר לרשום פתקים בכתב יד, להוסיף הערות לקובצי PDF ולמצוא הכול, גם במצב לא מקוון.
web-app-ecriture-fluide-stylet-souris = כתיבה חלקה בעט דיגיטלי, בעכבר או באצבע
web-app-import-pdf-images-notes = ייבוא קובצי PDF, תמונות ופתקים מסוג .ntb / .note
web-app-notes-restent-cet-appareil = הפתקים שלך נשארים במכשיר הזה (לא נדרש חשבון)
web-app-commencer = התחלה
web-app-comptes-synchronisation-arriveront-avec = כדי לסנכרן את הפתקים, יש להתחבר לחשבון Dowze Note מההגדרות.
web-app-deposez-importer-pdf-images = שחרור לייבוא (PDF, תמונות, .ntb, .note)

# web : pages
web-pages-vierge = ריק
web-pages-lignes = שורות
web-pages-carreaux = משבצות
web-pages-points = נקודות
web-pages-lettre-us = US Letter
web-pages-legal-us = US Legal
web-pages-page = עמוד { $v0 }
web-pages-page-pdf = , עמוד PDF { $p }
web-pages-page-affichee = , העמוד המוצג
web-pages-pages = עמודים
web-pages-fermer-gestionnaire-pages = סגירת ניהול העמודים
web-pages-pages-note-alt-fleches = עמודי הפתק (Alt + חיצים להזזה)
web-pages-pdf-p = PDF עמ׳ { $p }
web-pages-retirer-signet-page = הסרת הסימנייה מעמוד { $v0 }
web-pages-ajouter-signet-page = הוספת סימנייה לעמוד { $v0 }
web-pages-faire-pivoter-page = סיבוב עמוד { $v0 }
web-pages-inserer-page-apres-page = הוספת עמוד אחרי עמוד { $v0 }
web-pages-inserer-page-apres = הוספת עמוד אחרי
web-pages-dupliquer-page = שכפול עמוד { $v0 }
web-pages-supprimer-page = מחיקת עמוד { $v0 }
web-pages-page-supprimee-z-annuler = העמוד נמחק (⌘Z לביטול).
web-pages-ajouter-page = הוספת עמוד
web-pages-modele = תבנית…
web-pages-papier = נייר…
web-pages-papier-page = נייר העמוד
web-pages-papier-2 = נייר
web-pages-format = גודל
web-pages-appliquer-toutes-pages = החלה על כל העמודים
web-pages-utiliser-nouvelles-notes = שימוש בפתקים חדשים
web-pages-creer-note = יצירת פתק

# web : settings
web-settings-cours-reunions-venir-note = שיעורים ופגישות קרובים, פתק מוכן לכל אחד, תזכורות, ייבוא סילבוס.
web-settings-ouvrir-calendrier = פתיחת היומן
web-settings-archive-bibliotheque = ארכיון הספרייה
web-settings-toutes-notes-ntb-dossiers = כל הפתקים (.ntb), התיקיות וההקלטות בקובץ zip אחד; השחזור משאיר את הפתקים שכבר קיימים.
web-settings-exporter-bibliotheque = ייצוא הספרייה
web-settings-restaurer-archive = שחזור מארכיון…
web-settings-theme = ערכת נושא
web-settings-clair = בהירה
web-settings-sombre = כהה
web-settings-systeme = מערכת
web-settings-papier-nouvelles-notes = נייר לפתקים חדשים
web-settings-format-pages = גודל העמוד
web-settings-titre-date = כותרת עם תאריך
web-settings-note-13-nov-2026 = “פתק מ־13 בנוב׳ 2026” במקום “פתק ללא שם”.
web-settings-bibliotheque-cote-note = הספרייה לצד הפתק
web-settings-grand-ecran = במסכים גדולים.
web-settings-formes-parfaites = צורות מושלמות
web-settings-tracer-puis-maintenir-forme = ציור ואז החזקה: הצורה מצוירת מחדש.
web-settings-lignes-droites = קווים ישרים
web-settings-tracer-puis-maintenir-redresse = ציור ואז החזקה כדי ליישר את הקו.
web-settings-prediction-trait = חיזוי קו
web-settings-reduit-retard-percu-encre = מקטין את העיכוב הנראה של הדיו אחרי החוד.
web-settings-ecrire-avec-souris-ou = כתיבה בעכבר או באצבע
web-settings-sinon-seul-stylet-ecrit = אחרת רק העט הדיגיטלי כותב; העכבר והאצבע גוללים.
web-settings-stabilisation-defaut = ייצוב ברירת מחדל
web-settings-aucune = ללא
web-settings-faible = חלש
web-settings-moyenne = בינוני
web-settings-forte = חזק
web-settings-affichage-notes = תצוגת הפתקים
web-settings-grille = רשת
web-settings-liste = רשימה
web-settings-effacer = מחיקה
web-settings-notes-supprimees-restent-30 = פתקים שנמחקו נשארים 30 יום ב"נמחקו לאחרונה", ואז נמחקים.
web-settings-1-note-trouve-actuellement = יש שם כרגע פתק אחד.
web-settings-notes-trouvent-actuellement =
    { $n ->
        [one] יש שם כרגע { $n } פתק.
        [two] יש שם כרגע { $n } פתקים.
       *[other] יש שם כרגע { $n } פתקים.
    }
web-settings-ouvrir-supprimees-recemment = פתיחת "נמחקו לאחרונה"
web-settings-sections-reglages = מקטעי ההגדרות
web-settings-fermer-reglages = סגירת ההגדרות
web-settings-stockage = אחסון
web-settings-utilise-mo-go-disponibles = בשימוש: { $v0 } MB מתוך { $v1 } GB זמינים.
web-settings-stockage-persistant-accorde-navigateur = ניתן אחסון קבוע: הדפדפן לא ימחק אותו כדי לפנות מקום.
web-settings-stockage-persistant-non-accorde = לא ניתן אחסון קבוע: אפשר להתקין את Dowze Note (PWA) כדי לבקש שוב.
web-settings-hayro-web-worker = hayro, ב־Web Worker
web-settings-encre-web = Dowze Note { $v0 } (Web)
web-settings-coquille-dioxus-web-canevas = מעטפת Dioxus web, משטח nb-render (wgpu), טקסט nb-text, PDF nb-pdf ({ $pdf }), אחסון nb-store (IndexedDB).
web-settings-mesures-session = מדידות הסשן: { $lat }
web-settings-licences = רישיונות
web-settings-icones-lucide-isc-polices = סמלי Lucide (ISC). הגופנים Inter, JetBrains Mono, Noto Sans Arabic ו־Hebrew (SIL OFL 1.1). מנועים: wgpu, lyon, parley, hayro, krilla (MIT / Apache-2.0).
web-settings-synchronisation-ne-tourne-que = הסנכרון פועל רק בכרטיסייה שבה Dowze Note פתוח לעריכה.
web-settings-statut = מצב
web-settings-op-attente-envoi =
    { $pending_ops ->
        [one] { $pending_ops } פעולה ממתינה לשליחה
        [two] { $pending_ops } פעולות ממתינות לשליחה
       *[other] { $pending_ops } פעולות ממתינות לשליחה
    }
web-settings-presents = קיימים:{" "}
web-settings-serveur = שרת
web-settings-jeton-acces = אסימון גישה
web-settings-synchronisation-desactivee = הסנכרון כבוי
web-settings-synchronisation-configuree = הסנכרון מוגדר
web-settings-desactiver = כיבוי
web-settings-compte-encre = חשבון Dowze Note
web-settings-compte = חשבון
web-settings-apparence = מראה
web-settings-editeur-notes = עורך הפתקים
web-settings-ecriture-dessin = כתב יד וציור
web-settings-synchronisation = סנכרון
web-settings-supprimees-recemment = נמחקו לאחרונה
web-settings-propos = אודות
web-settings-serveur-notes-compte-apparaissent = שרת { $srv } · פתקי החשבון מופיעים בספרייה ומסתנכרנים כשפותחים אותם.
web-settings-mode-local = מצב מקומי
web-settings-encre-fonctionne-sans-compte = Dowze Note פועל בלי חשבון: הפתקים שלך נשמרים בדפדפן הזה (IndexedDB) ונשארים זמינים גם במצב לא מקוון.
web-settings-lien-connexion-envoye-adresse = קישור התחברות נשלח לכתובת שלך; יש לפתוח אותו בדפדפן הזה. הסנכרון יופעל אז מעצמו.
web-settings-envoi-lien-impossible = לא ניתן לשלוח את הקישור

# web : study
web-study-cartes-importees = הכרטיסיות יובאו
web-study-revision = חזרה
web-study-revision-2 = חזרה · { $deck_name }
web-study-terminer-seance = סיום הסשן
web-study-revisee-restante =
    { $done ->
        [one] { $done } נסקרה
        [two] { $done } נסקרו
       *[other] { $done } נסקרו
    } · { $remaining ->
        [one] { $remaining } נותרה
        [two] { $remaining } נותרו
       *[other] { $remaining } נותרו
    }
web-study-seance-terminee-bravo = הסשן הסתיים. כל הכבוד!
web-study-afficher-reponse-espace = הצגת התשובה (רווח)
web-study-difficulte = רמת קושי
web-study-revoir = שוב
web-study-difficile = קשה
web-study-correct = טוב
web-study-facile = קל
web-study-fermer-cartes-etude = סגירת כרטיסיות הלימוד
web-study-cartes-nouvelles-cours-revoir =
    { $cards ->
        [one] { $cards } כרטיסייה
        [two] { $cards } כרטיסיות
       *[other] { $cards } כרטיסיות
    } · { $new ->
        [one] { $new } חדשה
        [two] { $new } חדשות
       *[other] { $new } חדשות
    } · { $learning } בלמידה · { $review } לחזרה
web-study-aucun-paquet-note = אין חפיסה בפתק הזה.
web-study-nouveau-paquet = חפיסה חדשה
web-study-nom-nouveau-paquet = שם החפיסה החדשה
web-study-retour-paquets = חזרה לחפיסות
web-study-reactiver = הפעלה מחדש
web-study-suspendre = השעיה
web-study-reactiver-carte = הפעלה מחדש של הכרטיסייה
web-study-suspendre-carte = השעיית הכרטיסייה
web-study-supprimer-carte = מחיקת הכרטיסייה
web-study-recto = צד קדמי
web-study-recto-nouvelle-carte = הצד הקדמי של הכרטיסייה החדשה
web-study-verso = צד אחורי
web-study-verso-nouvelle-carte = הצד האחורי של הכרטיסייה החדשה
web-study-ajouter-carte = הוספת כרטיסייה
web-study-exporter-csv = ייצוא כ־CSV
web-study-supprimer-paquet = מחיקת החפיסה

# web : toolbox
web-toolbox-boite-outils = ארגז כלים
web-toolbox-annuler-z = ביטול (⌘Z)
web-toolbox-retablir-z = ביצוע מחדש (⇧⌘Z)
web-toolbox-retablir = ביצוע מחדש
web-toolbox-couleur-prise = הצבע שנדגם: { $to_hex }
web-toolbox-pipette-touchez-couleur-page = טפטפת: יש להקיש על צבע בעמוד.
web-toolbox-touchez-page-creer-zone = הקשה על העמוד יוצרת תיבת טקסט. הקשה על תיבה קיימת פותחת אותה לעריכה.
web-toolbox-reglages = הגדרות: { $label }
web-toolbox-couleurs = צבעים
web-toolbox-couleurs-recentes = צבעים אחרונים
web-toolbox-palette-compacte = פלטה מצומצמת
web-toolbox-plus-couleurs = צבעים נוספים
web-toolbox-palette-etendue = פלטה מורחבת
web-toolbox-palette = פלטה
web-toolbox-hex = Hex
web-toolbox-code-hexadecimal-invalide-6 = קוד הקסדצימלי לא תקין (6 תווים).
web-toolbox-pipette = טפטפת
web-toolbox-pipette-prendre-couleur = טפטפת: דגימת צבע
web-toolbox-epaisseur = עובי
web-toolbox-cran = דרגה { $step_label }
web-toolbox-style = סגנון
web-toolbox-style-trait = סגנון הקו
web-toolbox-pression = לחץ
web-toolbox-fixe = קבוע
web-toolbox-tirets = מקפים
web-toolbox-stabilisation = ייצוב
web-toolbox-plateau-styles = מגש הסגנונות
web-toolbox-plateau = מגש
web-toolbox-style-deja-present-ou = הסגנון כבר קיים או שהמגש מלא (8).
web-toolbox-retirer-style = הסרת הסגנון { $v0 }
web-toolbox-type-gomme = סוג המחק
web-toolbox-trait-entier = קו שלם
web-toolbox-partielle = חלקי
web-toolbox-taille = גודל
web-toolbox-cran-12 = דרגה { $v0 } מתוך 12
web-toolbox-mode-selection = מצב בחירה
web-toolbox-main-levee = יד חופשית
web-toolbox-rectangle = מלבן
web-toolbox-entourez-objets-puis-glissez = יש להקיף אובייקטים, ואז לגרור את הפנים כדי להזיז אותם.
web-toolbox-forme = צורה
web-toolbox-remplissage = מילוי
web-toolbox-astuce-avec-stylo-tracez = טיפ: עם העט, ציור צורה והחזקה הופכים אותה למושלמת.
web-toolbox-image-ou-pdf = תמונה או PDF…
web-settings-langue = שפה
web-settings-langue-navigateur = שפת הדפדפן

# web : live
web-live-transcription-direct = תמלול חי
web-live-en-direct = חי
web-live-connexion = מתחבר לתמלול החי…
web-live-interrompue = התמלול החי נקטע ({ $reason })
web-live-enregistree =
    התמליל החי נשמר ({ $n ->
        [one] { $n } קטע
        [two] { $n } קטעים
       *[other] { $n } קטעים
    }).

## Desktop shell (apps/dowze-note-desktop), keys `desktop-<module>-…`; subscription (screen 43).
desktop-billing-per-month = / חודש
desktop-billing-per-year = / שנה
desktop-billing-price-at-checkout = המחיר מוצג בדף התשלום
desktop-billing-link-unknown = קישור תשלום לא מזוהה.
desktop-billing-browser-opened = דף התשלום נפתח בדפדפן שלך.
desktop-billing-error-other = הרכישה נכשלה ({ $code }).
desktop-billing-hidden = התכונה הזו כובתה על ידי הארגון שלך.
desktop-billing-quota-title = הגעת למגבלה
desktop-billing-upgrade-body = אפשר לבחור את התוכנית שמתאימה לך: התשלום מתבצע בדפדפן והתוכנית פעילה מיד כשחוזרים.
desktop-billing-free-desc = תכונות בסיסיות עם { $limit } פתקים הניתנים לעריכה, בלי סנכרון או גיבוי אוטומטי.
desktop-billing-free-desc-unlimited = גישה מוגבלת לתכונות מתקדמות.
desktop-billing-opening-checkout = פותח את דף התשלום…
desktop-billing-verifying = מאמת את הרכישה שלך…
desktop-billing-refreshing = מרענן את התוכנית שלך…
desktop-billing-bullets-notes = פתקים ללא הגבלה | סנכרון וגיבוי | חיפוש בכתב יד
desktop-billing-bullets-study = כל מה שבתוכנית פתקים | סיכומים, בחנים וכרטיסיות בבינה מלאכותית | תמלול הקלטות
desktop-billing-bullets-study-max = כל מה שבתוכנית לימודים | ללא תקרת בינה מלאכותית חודשית | תמלול חי | צ׳אט עם כל הספרייה שלך
desktop-billing-welcome-notes = הפתקים שלך עכשיו ללא הגבלה, מסונכרנים ומגובים.
desktop-billing-welcome-study = סיכומים, בחנים, כרטיסיות ותמלילים מוכנים: אפשר לפתוח פתק כדי להתחיל.
desktop-billing-welcome-study-max = כל הבינה המלאכותית של Dowze Note ללא תקרה חודשית, כולל תמלול חי.
desktop-billing-welcome-generic = התוכנית החדשה שלך פעילה בכל המכשירים שלך.
desktop-billing-cap-generic = התכונה הזו לא כלולה בתוכנית הנוכחית שלך.
desktop-billing-cap-ai-chat = צ׳אט עם הפתקים כלול בתוכניות לימודים.
desktop-billing-cap-ai-summaries = סיכומי בינה מלאכותית כלולים בתוכניות לימודים.
desktop-billing-cap-ai-study = בחנים וכרטיסיות בבינה מלאכותית כלולים בתוכניות לימודים.
desktop-billing-cap-ai-realtime-notes = "השלמת הפתקים שלי" כלולה בתוכניות לימודים.
desktop-billing-cap-live-transcription = תמלול חי כלול בתוכנית לימודים Max.
desktop-billing-cap-youtube-import = למידה מסרטוני YouTube כלולה בתוכניות לימודים.
desktop-billing-cap-link-sharing = שיתוף בקישור דורש תוכנית בתשלום.
desktop-billing-cap-live-collaboration = שיתוף פעולה בזמן אמת דורש תוכנית בתשלום.

# web : a11y (accessibility, phase 7)
web-a11y-aller-contenu = דילוג לתוכן
web-a11y-editeur-note = עורך הפתקים
web-a11y-plan-note = מתאר הפתק
web-a11y-texte-note = טקסט הפתק
web-a11y-page = עמוד { $n }
web-a11y-page-courante = (העמוד הנוכחי)
web-a11y-page-pdf = (עמוד PDF)
web-a11y-page-signet = (מסומן בסימנייה)
web-a11y-aller-page = הצגת העמוד הזה
web-a11y-traits =
    { $n ->
        [one] קו אחד בכתב יד.
        [two] שני קווים בכתב יד.
       *[other] { $n } קווים בכתב יד.
    }
web-a11y-ecriture-reconnue = כתב יד שזוהה:
web-a11y-ecriture-non-reconnue = כתב היד עדיין לא זוהה (הגדרות ← כתב יד וציור ← זיהוי).
web-a11y-ajouter-bloc-texte = הוספת תיבת טקסט
web-a11y-bloc-texte-ajoute = תיבת טקסט נוספה: יש להקליד את הטקסט, Esc לסיום.
web-a11y-modifier = עריכה
web-a11y-modifier-bloc = עריכה — { $text }
web-a11y-objets-page = אובייקטים בעמוד
web-a11y-objet-texte = תיבת טקסט: { $text }
web-a11y-objet-image = תמונה
web-a11y-objet-forme = צורה
web-a11y-objet-formule = נוסחה: { $latex }
web-a11y-objet-tableau = טבלה
web-a11y-objet-enregistrement = הקלטת שמע
web-a11y-objet-selectionne = אובייקט נבחר במשטח הכתיבה.
web-a11y-sans-titre = ללא שם
web-a11y-resume-note = פתק „{ $title }”, { $pages ->
        [one] עמוד אחד
        [two] שני עמודים
       *[other] { $pages } עמודים
    }, מוצג עמוד { $page }; { $strokes ->
        [one] קו אחד
        [two] שני קווים
       *[other] { $strokes } קווים
    }, { $objects ->
        [one] אובייקט אחד
        [two] שני אובייקטים
       *[other] { $objects } אובייקטים
    }. מקש Tab מעביר למתאר הפתק, שמקריא את הטקסט ומציג את רשימת האובייקטים.
web-a11y-synchronisation = סנכרון: { $status }
web-a11y-synchronisation-erreur = שגיאת סנכרון: { $error }
web-a11y-enregistrement-demarre = ההקלטה התחילה
web-a11y-enregistrement-pause = ההקלטה הושהתה
web-a11y-enregistrement-arrete = ההקלטה נעצרה
web-a11y-raccourcis-clavier = קיצורי מקלדת
web-a11y-raccourcis-general = כללי
web-a11y-raccourcis-editeur = עורך
web-a11y-raccourcis-audio = שמע
web-a11y-raccourcis-lettres-canevas = קיצורים של אות אחת (כלים) פועלים רק כשהמיקוד נמצא במשטח הכתיבה.
web-a11y-raccourci-nouvelle-note = פתק חדש
web-a11y-raccourci-ouvrir-note = פתיחת פתק
web-a11y-raccourci-rechercher = חיפוש (ספרייה או פתק)
web-a11y-raccourci-reglages = הגדרות
web-a11y-raccourci-aide = רשימת הקיצורים הזו
web-a11y-raccourci-echap = סגירת תיבת הדו־שיח, התפריט או הבחירה
web-a11y-raccourci-tab = מעבר לפקד הבא או הקודם
web-a11y-raccourci-fleches-barres = תנועה בתוך סרגל כלים או תפריט
web-a11y-raccourci-annuler = ביטול פעולה · ביצוע מחדש
web-a11y-raccourci-tout-selectionner = בחירת הכול בעמוד
web-a11y-raccourci-copier = העתקה · גזירה · הדבקה
web-a11y-raccourci-dupliquer = שכפול הבחירה
web-a11y-raccourci-grouper = קיבוץ · ביטול קיבוץ
web-a11y-raccourci-outil-numero = בחירת כלי מארגז הכלים לפי מיקומו
web-a11y-raccourci-zoom = הגדלה · הקטנה · 100%
web-a11y-raccourci-imprimer = הדפסה · הצגה
web-a11y-raccourci-pages = העמוד הקודם · הבא
web-a11y-raccourci-defiler = גלילת הפתק (משטח הכתיבה)
web-a11y-raccourci-supprimer = מחיקת הבחירה
web-a11y-raccourci-espace = החזקה להזזת התצוגה
web-a11y-raccourci-lettres = כלים: עט, מרקר, מחק, טקסט…
web-a11y-raccourci-enregistrer = התחלה · עצירה של הקלטה
web-a11y-raccourci-lecture = הפעלה · השהיה
web-a11y-raccourci-sauter = אחורה · קדימה 10 שנ׳
web-a11y-touche-echap = Esc
web-a11y-touche-espace = רווח
web-a11y-touche-suppr = Delete
web-a11y-touches-pages = Page Up · Page Down

## Coquille de bureau : reconnaissance, étude, bibliothèque, audio
desktop-recognize-langue-globale = שפה כללית
desktop-recognize-ecriture-reconnaissance = כתב יד וזיהוי
desktop-recognize-reconnaissance-ecriture-n-pas-incluse = זיהוי כתב יד אינו כלול בגרסה הזו.
desktop-recognize-aucun-moteur-ecriture-telechargez-modele = אין מנוע כתב יד: יש להוריד את מודל PP-OCRv5 שלמטה.
desktop-recognize-langue-ecriture = שפת כתב היד
desktop-recognize-defaut = ברירת מחדל
desktop-recognize-convertir-formules-latex = המרת נוסחאות ל־LaTeX
desktop-recognize-indexer-ecriture-documents = אינדוקס כתב יד ומסמכים
desktop-recognize-indexation-tourne-repos-rend-ecriture = האינדוקס פועל כשהאפליקציה במנוחה, ומאפשר לחפש בכתב יד, בקובצי PDF סרוקים ובתמונות.
desktop-recognize-modeles = מודלים
desktop-recognize-telecharges-demande-cache-encre-jamais = מורדים לפי דרישה למטמון של Dowze Note; לעולם אינם נכללים באפליקציה.
desktop-recognize-installe = מותקן
desktop-recognize-modele-installe = המודל הותקן.
desktop-recognize-nouveau-graphe = גרף חדש
desktop-recognize-modifier-graphe = עריכת הגרף
desktop-recognize-fonctions = פונקציות
desktop-recognize-bornes = טווחים
desktop-recognize-axe-x-automatique = ציר x אוטומטי
desktop-recognize-x = x מ־ / עד
desktop-recognize-axe-y-automatique = ציר y אוטומטי
desktop-recognize-y = y מ־ / עד
desktop-recognize-affichage = תצוגה
desktop-recognize-courbes-seules-sans-axes = עקומות בלבד (בלי צירים)
desktop-recognize-axe-x = ציר x
desktop-recognize-etiquette = תווית
desktop-recognize-axe-y = ציר y
desktop-recognize-apercu = תצוגה מקדימה
desktop-recognize-apercu-graphe = תצוגה מקדימה של הגרף
desktop-recognize-points-remarquables = נקודות מפתח
desktop-learn-passez-offre-superieure-continuer = יש לשדרג את התוכנית כדי להמשיך.
desktop-learn-fonction-non-incluse-offre = לא כלול בתוכנית שלך.
desktop-learn-fermer-etude = סגירת הלימוד
desktop-learn-fonctions-etude-ia-passent-serveur = תכונות הלימוד בבינה מלאכותית עוברות דרך שרת Dowze Note. יש להזין את הכתובת שלו בהגדרות › סנכרון.
desktop-learn-ouvrir-reglages = פתיחת ההגדרות
desktop-learn-bonne-reponse = , תשובה נכונה
desktop-learn-reponse-incorrecte = , תשובה שגויה
desktop-learn-explication-cours = מסביר…
desktop-learn-explication = הסבר
desktop-learn-precedent = הקודם
desktop-learn-continuer = המשך
desktop-learn-parfait = מושלם!
desktop-learn-bien-joue = כל הכבוד!
desktop-learn-continuez-reviser = ממשיכים ללמוד
desktop-learn-resume-note-ses-points-cles = סיכום של הפתק, נקודות המפתח שלו והמשימות לביצוע.
desktop-learn-points-cles = נקודות מפתח
desktop-learn-faire = לביצוע
desktop-learn-questions-choix-multiple-vous-tester = שאלות רב־ברירה לבחינה עצמית (לפחות 250 מילים).
desktop-learn-fiches-recto-verso-generees-depuis = כרטיסיות דו־צדדיות שנוצרו מהפתק ונוספו לכרטיסיות הלימוד שלו.
desktop-learn-ouvrir-cartes-etude = פתיחת כרטיסיות הלימוד
desktop-learn-reunit-notes-transcription-enregistrement-notes = משלב את הרשימות שלך ואת תמליל ההקלטה לרשימות מלאות; הטקסט שלך נשאר מודגש.
desktop-learn-completer = השלמה
desktop-learn-discuter-avec-notes = צ׳אט עם הפתקים שלך
desktop-learn-posez-question-note-toute-bibliotheque = אפשר לשאול שאלה על הפתק הזה או על כל הספרייה שלך.
desktop-learn-cours = בתהליך…
desktop-learn-renvoyer = שליחה מחדש
desktop-learn-discussion = צ׳אט
desktop-learn-conversations = שיחות
desktop-learn-fermer-discussion = סגירת הצ׳אט
desktop-learn-discussion-passe-serveur-encre-indiquez = הצ׳אט עובר דרך שרת Dowze Note. יש להזין את הכתובת שלו בהגדרות › סנכרון.
desktop-learn-aucune-conversation = אין שיחות.
desktop-learn-supprimer-conversation = מחיקת השיחה
desktop-learn-posez-question-toute-bibliotheque = אפשר לשאול שאלה על כל הספרייה שלך.
desktop-learn-posez-question-note = אפשר לשאול שאלה על הפתק הזה.
desktop-learn-assistant-repond-partir-notes-demande = העוזר עונה על סמך הפתקים שלך ומבקש את רשותך לפני שהוא פועל.
desktop-learn-limite-usage-ia-atteinte = הגעת למגבלת השימוש בבינה מלאכותית
desktop-learn-quota-discussions-epuise-periode = ניצלת את מכסת הצ׳אט שלך לתקופה הזו.
desktop-learn-envoi-cours = , מעלה
desktop-learn-echec = , נכשל
desktop-learn-envoi = שולח…
desktop-learn-joindre-image-4-plus = צירוף תמונה (עד 4)
desktop-learn-limite-usage-atteinte = הגעת למגבלת השימוש
desktop-learn-demandez-notes = לשאול את הפתקים שלך…
desktop-learn-arreter-reponse = עצירת התשובה
desktop-library-modifier-dossier = עריכת התיקייה…
desktop-library-inserer-dossier = הוספת תיקייה
desktop-library-inserer-sujet = הוספת נושא
desktop-library-barre-laterale-bibliotheque = סרגל הצד של הספרייה
desktop-library-favorite = , מועדף
desktop-library-deplacer-vers = העברה אל…
desktop-library-exporter = ייצוא…
desktop-library-terminer-selection = סיום הבחירה
desktop-library-discuter-avec-toute-bibliotheque = צ׳אט עם כל הספרייה שלך
desktop-library-nouvelle-note-avec-enregistrement = פתק חדש עם הקלטה
desktop-library-nouveau = חדש
desktop-library-nouvelle-note-depuis-modele = פתק חדש מתבנית…
desktop-library-importer-fichier = ייבוא קובץ
desktop-library-notes-sont-supprimees-definitivement-apres = הפתקים נמחקים לצמיתות אחרי 30 יום.
desktop-library-vider-corbeille = ריקון פח האשפה
desktop-library-dossiers = תיקיות
desktop-library-aucune-note-selectionnee = לא נבחרו פתקים
desktop-library-tout-deselectionner = ביטול בחירת הכול
desktop-library-ordre-croissant = סדר עולה
desktop-library-ordre-decroissant = סדר יורד
desktop-audio-extra-niveau-micro = עוצמת המיקרופון
desktop-audio-extra-niveau-son-ordinateur = עוצמת השמע של המחשב
desktop-audio-extra-enregistrer = הקלטה
desktop-audio-extra-micro = מיקרופון
desktop-audio-extra-son-ordinateur = שמע המחשב
desktop-audio-extra-visioconference-video = שיחת וידאו, וידאו
desktop-audio-extra-micro-ordinateur = מיקרופון + מחשב
desktop-audio-extra-reunion-voix-celle-autres = פגישה: הקול שלך והקולות של כל השאר
desktop-audio-extra-acces-son-ordinateur-refuse = הגישה לשמע המחשב נדחתה.
desktop-audio-extra-ouvrir-reglages-systeme = פתיחת הגדרות המערכת
desktop-audio-extra-sources = מקורות
desktop-audio-extra-ordinateur = מחשב
desktop-audio-extra-gain-micro = הגבר המיקרופון
desktop-audio-extra-gain-ordinateur = הגבר המחשב
desktop-audio-extra-gain-son-ordinateur = הגבר שמע המחשב
desktop-audio-extra-j-utilise-ecouteurs = אני משתמש באוזניות
desktop-audio-extra-voix-n-jamais-attenuee = הקול שלך לעולם אינו מונמך.
desktop-audio-extra-sans-ecouteurs-micro-attenue-quand = בלי אוזניות, המיקרופון מונמך כשהמחשב משמיע צליל (מונע הד).
desktop-audio-extra-pret = , מוכן
desktop-audio-extra-equilibre = מאוזן
desktop-audio-extra-precis = מדויק
desktop-audio-extra-pret-utilise = מוכן · בשימוש
desktop-audio-extra-modeles-transcription = מודלי תמלול
desktop-audio-extra-transcription-se-fait-cet-ordinateur = התמלול מתבצע במחשב הזה. המודלים מורדים בשימוש הראשון למטמון של Dowze Note (ולעולם אינם נשלחים לשום מקום); ככל שהמודל גדול יותר, הוא מדויק ואיטי יותר.
desktop-audio-extra-transcrit = תומלל
desktop-audio-extra-transcription-indisponible-version = התמלול אינו זמין בגרסה הזו.
desktop-audio-extra-modeles = מודלים…
desktop-audio-extra-pas-moteur-cet-appareil-transcription = אין מנוע במכשיר הזה: התמלול עובר דרך השרת.
desktop-audio-extra-direct = בשידור חי
desktop-audio-extra-transcription-direct-interrompue = התמלול החי נעצר
desktop-audio-extra-aucun-passage-trouve = לא נמצאו קטעים.
desktop-audio-extra-aucun-enregistrement-transcrire-note = אין הקלטות לתמלול בפתק הזה.
desktop-audio-extra-relancer = ניסיון חוזר
desktop-settings-language = שפה
desktop-settings-language-hint = שפת הממשק חלה מיד על כל החלונות.

## Bureau : application, éditeur, calendrier, abonnement
desktop-app-outils-boite = כלים בארגז הכלים
desktop-app-outils-masques = כלים מוסתרים
desktop-app-titre-dossier = שם התיקייה
desktop-app-emoji = אמוג׳י
desktop-app-facultatif-remplace-couleur = (אופציונלי, מחליף את הצבע)
desktop-app-papier-format = נייר וגודל
desktop-app-page-courante = העמוד הנוכחי
desktop-app-passer-tableau-blanc = לעבור ללוח לבן?
desktop-app-contenu-suivra-marges-limites-pages = התוכן יתאים לשוליים ולגבולות העמודים. מה שמחוץ להם יוסתר, אך יהיה אפשר לשחזר אותו.
desktop-app-limites-page-disparaissent-contenu-peut = גבולות העמודים נעלמים. ייתכן שהתוכן יסודר מעט מחדש; שום דבר לא הולך לאיבוד.
desktop-app-note-devient-surface-infinie = הפתק הופך לקנבס אינסופי.
desktop-app-glissez-poignee-reordonner-dupliquez-stylo = גוררים את הידית כדי לשנות את הסדר. אפשר לשכפל עט כדי לשמור שתי הגדרות, ולהסתיר כלים שבהם משתמשים לעיתים רחוקות. ⌘1…⌘9 פועלים לפי הסדר הזה.
desktop-app-pdf = PDF
desktop-app-note-encre-notability-ntb = פתק Dowze Note / Notability ‏(.ntb)
desktop-app-images-png = תמונות PNG
desktop-app-images-jpeg = תמונות JPEG
desktop-app-texte-note-zones-corps-tableaux = טקסט הפתק (תיבות, גוף, טבלאות, נוסחאות)
desktop-app-markdown = Markdown
desktop-app-rtf = RTF
desktop-app-rechercher-note = חיפוש פתק…
desktop-app-ouvrir-ici = פתיחה כאן
desktop-app-ajouter-page-depuis-modele = הוספת עמוד מתבנית
desktop-app-format-celui-reglages = גודל: זה שבהגדרות
desktop-app-connexion-reussie = מחובר
desktop-app-demande-refusee = הבקשה נדחתה
desktop-app-application-non-verifiee-n-autorisez = אפליקציה לא מאומתת: יש לאשר אותה רק אם היא מהימנה בעיניך.
desktop-app-creer-notes-accorde = יצירת פתקים (אושר)
desktop-app-ne-pourra-rien-creer-modifier = לא תוכל ליצור, לערוך או למחוק דבר
desktop-app-autoriser-aussi-creation-notes = לאשר גם יצירת פתקים
desktop-app-annuler-revenir-arriere = ביטול וחזרה
desktop-app-signalement-aide-ameliorer-reponses-ia = הדיווח שלך עוזר לשפר את תשובות הבינה המלאכותית. קטע מהתשובה נשלח לבדיקה.
desktop-app-motif = סיבה
desktop-app-commentaire-facultatif = הערה (אופציונלי)
desktop-app-importer-video-youtube = ייבוא סרטון YouTube
desktop-app-encre-cree-note-avec-transcription = Dowze Note יוצרת פתק עם תמליל הסרטון כולל חותמות זמן (כשיש כתוביות).
desktop-app-https-www-youtube-com-watch = https://www.youtube.com/watch?v=…
desktop-app-importer = ייבוא
desktop-app-audio-transcription = שמע ותמלול
desktop-app-ia-apps-ia = בינה מלאכותית ואפליקציות AI
desktop-app-afficher-bibliotheque-cote-editeur = הצגת הספרייה לצד העורך
desktop-app-francais = Français
desktop-app-english = English
desktop-app-reconnaissance-formes-tracer-puis-maintenir = זיהוי צורות (לצייר ואז להחזיק)
desktop-app-ecrire-avec-souris-trackpad-sinon = כתיבה בעכבר או במשטח המגע (אחרת: גלילה)
desktop-app-titre-defaut-date = כותרת ברירת מחדל עם תאריך
desktop-app-tri = מיון
desktop-app-archive = ארכיון
desktop-app-toute-bibliotheque-fichier-zip-notes = כל הספרייה שלך בקובץ ‎.zip אחד (פתקי ‎.ntb, תיקיות, הקלטות, חזרות), שאפשר לשחזר כאן או במכשיר אחר. פתק שכבר קיים משוחזר כעותק.
desktop-app-audio-indisponible-cet-ordinateur = השמע אינו זמין במחשב הזה.
desktop-app-transcription = תמלול
desktop-app-sous-titres-direct-pendant-enregistrement = כתוביות חיות בזמן ההקלטה
desktop-app-modeles-telecharges-premier-usage-cache = מודלים (מורדים בשימוש הראשון למטמון של Dowze Note)
desktop-app-desactivee-defaut-notes-restent-cet = כבוי כברירת מחדל: הפתקים שלך נשארים במכשיר הזה עד שמוגדר שרת.
desktop-app-adresse-serveur = כתובת השרת
desktop-app-wss-serveur-exemple-v1-sync = wss://server.example/v1/sync (ריק = כבוי)
desktop-app-jeton = אסימון
desktop-app-presents-note = בפתק הזה כעת
desktop-app-demarrage = הפעלה
desktop-app-ouvrir-encre-ouverture-session = פתיחת Dowze Note בכניסה למערכת
desktop-app-icone-barre-menus-reunions-enregistrement = סמל בשורת התפריטים (פגישות, הקלטה)
desktop-app-sans-icone-encre-ne-s = בלי הסמל, Dowze Note לא נפתחת בכניסה למערכת ונסגרת עם החלון האחרון שלה.
desktop-app-garder-ordinateur-eveille-pendant-enregistrement = השארת המחשב ער במהלך ההקלטה
desktop-app-mises-jour = עדכונים
desktop-app-canal = ערוץ
desktop-app-stable = יציב
desktop-app-beta = בטא
desktop-app-rechercher-mises-jour = חיפוש עדכונים
desktop-app-redemarrer-mettre-jour = הפעלה מחדש לעדכון
desktop-app-services-systeme-inactifs-session-captures = שירותי המערכת כבויים בהפעלה הזו (צילומי מסך או בדיקות).
desktop-app-ia = בינה מלאכותית
desktop-app-fonctions-ia-passent-serveur-encre = תכונות הבינה המלאכותית עוברות דרך שרת Dowze Note: יש להגדיר את הכתובת שלו בסנכרון.
desktop-app-apps-ia = אפליקציות AI
desktop-app-apps-ia-peuvent-chercher-lire = אפליקציות AI יכולות לחפש ולקרוא את הפתקים שלך, בלי לשנות אותם.
desktop-app-revoquer = ביטול הרשאה
desktop-app-aucune-app-connectee = אין אפליקציות מחוברות.
desktop-app-autoriser-app-lien-encre-mcp = אישור אפליקציה (קישור dowze-note://mcp-consent…)
desktop-app-encre-mcp-consent-request-id = dowze-note://mcp-consent?request_id=…
desktop-app-afficher-notes-supprimees = הצגת פתקים שנמחקו
desktop-app-prise-notes-manuscrites-icones-lucide = רישום פתקים בכתב יד. סמלי Lucide (רישיון ISC).
desktop-app-fichier = קובץ
desktop-app-imprimer = הדפסה…
desktop-app-exporter-pages-images = ייצוא עמודים כתמונות…
desktop-app-importer-video-youtube-2 = ייבוא סרטון YouTube…
desktop-app-convertir-document-office-serveur = המרת מסמך Office (שרת)…
desktop-app-reglages = הגדרות…
desktop-app-fermer-fenetre = סגירת החלון
desktop-app-edition = עריכה
desktop-app-taille-reelle = גודל אמיתי
desktop-app-etude-ia = לימוד (בינה מלאכותית)
desktop-app-basculer-clair-sombre = מעבר בין בהיר לכהה
desktop-app-propos-encre = אודות Dowze Note
desktop-app-retourner-note = חזרה לפתק
desktop-app-enregistrement-cours = הקלטה מתבצעת כעת
desktop-app-enregistrement-sera-arrete-sauvegarde-sa = ההקלטה תיעצר ותישמר בפתק שלה לפני שהחלון ייסגר.
desktop-app-continuer-enregistrement = להמשיך להקליט
desktop-app-arreter-fermer = עצירה וסגירה
desktop-editor-retirer-plateau = הסרה מהמגש
desktop-editor-autres-outils = כלים נוספים
desktop-editor-roue-chromatique-teinte-saturation = גלגל צבעים: גוון ורוויה
desktop-editor-luminosite = בהירות
desktop-editor-roue = גלגל
desktop-editor-pipette-prendre-couleur-page = טפטפת: בחירת צבע מהעמוד
desktop-editor-palette-14-teintes-5-nuances = פלטה: 14 גוונים × 5 דרגות
desktop-editor-code-hexadecimal = קוד הקסדצימלי
desktop-editor-ajouter-plateau = הוספה למגש
desktop-editor-cotes-polygone = צלעות המצולע
desktop-editor-moins-cotes = פחות צלעות
desktop-editor-plus-cotes = יותר צלעות
desktop-editor-image-cours-telechargement = התמונה בהורדה
desktop-editor-chargement-page = טוען עמוד…
desktop-editor-telechargement-image = מוריד תמונה…
desktop-editor-g = מ
desktop-editor-i = נ
desktop-editor-s = ק
desktop-editor-b = S̶
desktop-editor-ligne = +שורה
desktop-editor-ajouter-ligne-dessous = הוספת שורה מתחת
desktop-editor-col = +עמודה
desktop-editor-ajouter-colonne-droite = הוספת עמודה מימין
desktop-editor-ligne-2 = −שורה
desktop-editor-col-2 = −עמודה
desktop-editor-ligne-tete = שורת כותרת
desktop-editor-avec-signet = , מסומן בסימנייה
desktop-editor-monter-page = הזזת העמוד למעלה
desktop-editor-descendre-page = הזזת העמוד למטה
desktop-editor-dupliquer-page = שכפול העמוד
desktop-editor-pivoter-page = סיבוב העמוד
desktop-editor-enregistrement-cours-ecriture = ההקלטה נשמרת
desktop-editor-enregistrer-audio-r = הקלטת שמע (⌘R)
desktop-editor-mettre-pause-espace = השהיה (רווח)
desktop-editor-lire-audio-espace = השמעת השמע (רווח)
desktop-editor-telechargement-enregistrement = מוריד הקלטה…
desktop-editor-mettre-pause = השהיה
desktop-editor-lire-audio = השמעת השמע
desktop-editor-vitesse = מהירות
desktop-editor-0-7 = 0.7×
desktop-editor-normale = רגילה
desktop-editor-1-25 = 1.25×
desktop-editor-1-5 = 1.5×
desktop-editor-2 = 2×
desktop-editor-reglage-son = צליל
desktop-editor-amplification-voix = הגברת קול
desktop-editor-egaliseur-neutre = אקולייזר שטוח
desktop-editor-microphone = מיקרופון
desktop-editor-aucun-enregistrement-bouton-enregistrer-barre = אין הקלטות. כפתור ההקלטה בסרגל העליון מקליט צליל בזמן שכותבים; הדיו שלך יסונכרן איתו.
desktop-editor-monter = הזזה למעלה
desktop-editor-descendre = הזזה למטה
desktop-editor-modifier-extrait = עריכת הקטע
desktop-editor-rogner-faites-glisser-debut-fin = חיתוך: גוררים את ההתחלה והסוף.
desktop-editor-debut = התחלה
desktop-editor-debut-extrait = תחילת הקטע
desktop-editor-fin = סוף
desktop-editor-fin-extrait = סוף הקטע
desktop-editor-scinder-ici = פיצול כאן
desktop-editor-exporter-ogg = ייצוא OGG
desktop-editor-wav = WAV
desktop-editor-m4a = M4A
desktop-editor-fusionner-enregistrements = מיזוג הקלטות
desktop-editor-enregistrement-commence = ההקלטה מתחילה בעוד
desktop-editor-demarrer-maintenant = להתחיל עכשיו
desktop-editor-terminee = הושלם
desktop-editor-seance-terminee-cartes-reviendront-leur = הסשן הסתיים. הכרטיסיות יחזרו כשיגיע מועדן.
desktop-editor-arreter-seance = סיום הסשן
desktop-editor-paquets = חפיסות
desktop-editor-aucun-paquet-creez-importez-fichier = אין חפיסות. אפשר ליצור חפיסה או לייבא קובץ TXT,‏ CSV או Anki ‏(.apkg).
desktop-editor-exporter-csv = ייצוא CSV…
desktop-editor-reviser-paquet = חזרה על החפיסה הזו
desktop-editor-cartes = כרטיסיות
desktop-editor-recto-terme-question = צד קדמי (מונח, שאלה)
desktop-editor-verso-definition-reponse = צד אחורי (הגדרה, תשובה)
desktop-editor-barre-superieure-note = הסרגל העליון של הפתק
desktop-editor-local = מקומי
desktop-editor-changer-note-k = החלפת פתק (⌘K)
desktop-editor-vue-partagee-deux-notes = תצוגה מפוצלת (שני פתקים)
desktop-editor-intervertir-notes = החלפת מקום בין הפתקים
desktop-editor-mode-concentration = מצב ריכוז (⌘.)
desktop-editor-statistiques-rendu = נתוני רינדור
desktop-editor-partager-bientot-disponible = שיתוף (בקרוב)
desktop-editor-lecture-seule-acces-ecriture-note = קריאה בלבד — הרשאת הכתיבה לפתק הזה הוסרה. אפשר לקרוא, לדפדף ולהעתיק אותו.
desktop-editor-separateur-vue-partagee = מפריד התצוגה המפוצלת
desktop-editor-navigateur-pages = ניווט בין עמודים
desktop-editor-page = עמוד
desktop-editor-menu-selection = תפריט הבחירה
desktop-editor-convertir-latex = המרה ל־LaTeX
desktop-editor-convertir-graphe = המרה לגרף
desktop-editor-recolorer = צביעה מחדש
desktop-editor-https = https://…
desktop-editor-adresse-lien = כתובת הקישור
desktop-editor-texte-affiche = טקסט מוצג
desktop-editor-texte-lien = טקסט הקישור
desktop-editor-tout = הכול
desktop-editor-nouvelle-formule = נוסחה חדשה
desktop-editor-latex-apercu-direct-page = LaTeX (תצוגה מקדימה חיה בעמוד)
desktop-editor-source-latex-formule = קוד LaTeX של הנוסחה
desktop-editor-moins-lignes = פחות שורות
desktop-editor-plus-lignes = יותר שורות
desktop-editor-colonnes = עמודות
desktop-editor-moins-colonnes = פחות עמודות
desktop-editor-plus-colonnes = יותר עמודות
desktop-editor-inserer-tableau = הוספת טבלה
desktop-editor-quitter-concentration-echap = יציאה ממצב ריכוז (Esc)
desktop-editor-pipette-cliquez-couleur-prendre-echap = טפטפת: יש ללחוץ על הצבע הרצוי (Esc לביטול)
desktop-editor-document-pdf = מסמך PDF…
desktop-editor-image = תמונה…
desktop-editor-graphe = גרף…
desktop-editor-tableau = טבלה…
desktop-editor-formule = נוסחה…
desktop-editor-image-encre = תמונה לדיו…
desktop-editor-page-depuis-modele = עמוד מתבנית…
desktop-editor-autocollant = מדבקה…
desktop-editor-reinitialiser-0 = איפוס (⌘0)
desktop-editor-langue-ecriture = שפת כתב היד…
desktop-editor-disposition = פריסה
desktop-editor-completer-mes-notes-ia = השלמת הרשימות שלי (בינה מלאכותית)
desktop-editor-imprimer-p = הדפסה… (⌘P)
desktop-editor-recopie-note-gauche = שיקוף: הפתק השמאלי
desktop-editor-recopie-note-droite = שיקוף: הפתק הימני
desktop-editor-reglages-application = הגדרות האפליקציה
desktop-calendar-ne-plus-me-prevenir-cet = לא להזכיר לי על האירוע הזה
desktop-calendar-me-prevenir-avant-cet-evenement = להזכיר לי לפני האירוע הזה
desktop-calendar-options-calendrier = אפשרויות לוח השנה
desktop-calendar-plus-rien-prevu-aujourd-hui = אין עוד דבר מתוכנן להיום.
desktop-calendar-importer-syllabus = ייבוא סילבוס
desktop-calendar-mettre-jour-evenements = עדכון אירועים…
desktop-calendar-cours-examens = קורסים ומבחנים…
desktop-calendar-ajouter-evenement = הוספת אירוע…
desktop-calendar-connecter-calendrier = חיבור לוח שנה…
desktop-calendar-note-cours-reunion-rappel-moment = פתק אחד לכל שיעור או פגישה, ותזכורת כשהגיע הזמן להקליט.
desktop-calendar-microsoft-outlook = Microsoft Outlook
desktop-calendar-google-microsoft-passent-serveur-encre = Google ו־Microsoft עוברים דרך שרת Dowze Note שלך: יש להגדיר אותו בהגדרות ▸ סנכרון.
desktop-calendar-lien-ics = קישור ICS
desktop-calendar-https-calendrier-ics = https://…/calendar.ics
desktop-calendar-cours-chimie-reunion-equipe = שיעור כימיה, ישיבת צוות…
desktop-calendar-se-repete-chaque-semaine = חוזר כל שבוע
desktop-calendar-date-aaaa-mm-jj = תאריך (YYYY-MM-DD)
desktop-calendar-jours = ימים
desktop-calendar-heure-hh-mm = שעה (HH:MM)
desktop-calendar-duree-minutes = משך (דקות)
desktop-calendar-mettre-jour-evenements-2 = עדכון אירועים
desktop-calendar-choisissez-evenements-qui-apparaissent-venir = אפשר לבחור אילו אירועים יופיעו ב„בקרוב” ועל אילו תקבל תזכורת.
desktop-calendar-aucun-evenement-instant = עדיין אין אירועים.
desktop-calendar-prevenir = תזכורת
desktop-calendar-supprimer-evenement = מחיקת האירוע
desktop-calendar-enregistrer-modifications = שמירת השינויים
desktop-calendar-cours-examens-2 = קורסים ומבחנים
desktop-calendar-aucun-cours-ajoutez-importez-syllabus = אין קורסים. אפשר להוסיף קורס או לייבא סילבוס.
desktop-calendar-ouvrir-dossier = פתיחת התיקייה
desktop-calendar-creer-dossier = יצירת תיקייה
desktop-calendar-supprimer-cours = מחיקת הקורס
desktop-calendar-ajouter-examen = הוספת מבחן
desktop-calendar-ajouter-seances = הוספת מפגשים
desktop-calendar-modifier-date = עריכת התאריך
desktop-calendar-ajouter-date = הוספת תאריך
desktop-calendar-partiel-rendu-devoir = מבחן אמצע, הגשת עבודה…
desktop-calendar-heure-facultative = שעה (אופציונלי)
desktop-calendar-hh-mm = HH:MM
desktop-calendar-modifier-seances = עריכת המפגשים
desktop-calendar-cours-magistral-td = הרצאה, תרגול…
desktop-calendar-debut-hh-mm = התחלה (HH:MM)
desktop-calendar-fin-hh-mm = סיום (HH:MM)
desktop-calendar-lieu-facultatif = מיקום (אופציונלי)
desktop-calendar-verifier-cours = בדיקת הקורס
desktop-calendar-import-syllabus = ייבוא סילבוס
desktop-calendar-seances = מפגשים
desktop-calendar-ajouter-seance = הוספת מפגש
desktop-calendar-dates = תאריכים
desktop-calendar-cours-n-pas-pu-etre = לא ניתן היה להוסיף את הקורס. נסו שוב.
desktop-calendar-ajout = מוסיף…
desktop-calendar-encre-rappel = Dowze Note — תזכורת
desktop-calendar-enregistrez-sa-note = אפשר להקליט אותו בפתק שלו.
desktop-billing-conseillee = מומלץ
desktop-billing-offre = התוכנית שלך
desktop-billing-offre-geree-organisation-contactez-son = התוכנית שלך מנוהלת על ידי הארגון: לשדרוג יש לפנות למנהל המערכת שלו.
desktop-billing-paiement-s-ouvre-navigateur-paiement = דף התשלום נפתח בדפדפן שלך (תשלום מאובטח). לאחר מכן חוזרים ל־Dowze Note באופן אוטומטי.
desktop-billing-connectez-compte-encre-reglages-synchronisation = כדי להחליף תוכנית יש לחבר את חשבון Dowze Note שלך (הגדרות ▸ סנכרון).
desktop-billing-toujours-cours-paiement-bien-recu = עדיין בתהליך: התשלום שלך התקבל, וההפעלה עשויה להימשך דקה.
desktop-billing-instant-nous-confirmons-paiement = רגע אחד, אנחנו מאמתים את התשלום שלך.
desktop-billing-abonnement-lie-compte-encre-sans = המינוי שלך משויך לחשבון Dowze Note שלך. בלי חשבון (אין שרת בהגדרות ▸ סנכרון), Dowze Note פועלת במכשיר הזה בלי מגבלת פתקים; תכונות הבינה המלאכותית והסנכרון דורשות חשבון.
desktop-billing-offre-actuelle = התוכנית הנוכחית
desktop-billing-abonne = מנוי פעיל
desktop-billing-allez-plus-loin-avec-notes = יותר אפשרויות עם הפתקים שלך
desktop-billing-notes-illimitees-synchronisation-resumes-quiz = פתקים ללא הגבלה, סנכרון, סיכומים, בחנים ותמלול, בהתאם לתוכנית.
desktop-billing-code-essai = קוד או תקופת ניסיון
desktop-billing-actualiser-mes-droits = רענון התוכנית שלי
desktop-billing-questions-frequentes = שאלות נפוצות
desktop-billing-abonnement-suit-compte-encre-connectez = • המינוי שלך צמוד לחשבון Dowze Note: יש להתחבר עם אותו חשבון במכשירים האחרים שלך.
desktop-billing-vous-avez-paye-mais-offre = • שילמת והתוכנית לא השתנתה? יש להשתמש ב„רענון התוכנית שלי”; אחרת, לפנות לתמיכה.

## Bureau : textes avec valeurs (Tr.t1 / t2 / t3)
desktop-app-deplacer = העברת { $a }
desktop-app-dupliquer = שכפול { $a }
desktop-app-masquer = הסתרת { $a }
desktop-app-ajouter = הוספת { $a }
desktop-app-papier = נייר { $a }
desktop-app-exporter = ייצוא „{ $a }”
desktop-app-ouverte = { " " }· פתוח
desktop-app-modele = תבנית { $a }, { $b }
desktop-app-connecter-encre = חיבור { $a } ל־Dowze Note
desktop-app-pourra = { $a } יוכל:
desktop-app-autoriser = אישור { $a }
desktop-app-retournez-continuer = יש לחזור אל { $a } כדי להמשיך.
desktop-app-modification = שונה
desktop-app-creation = נוצר
desktop-app-modification-s-attente-envoi = { $a } שינויים ממתינים לשליחה
desktop-app-serveur = שרת: { $a }
desktop-app-usage-mois-ci = שימוש החודש: { $a }
desktop-app-note-s-recuperables-pendant-30 = { $a } פתקים. ניתנים לשחזור במשך 30 יום, ולאחר מכן נמחקים לצמיתות. פתק משוחזר חוזר לתיקייה שלו, או אל „לא מסווגים”.
desktop-app-enregistrement-cours-2 = הקלטה מתבצעת ב־{ $a }
desktop-app-enregistrement-cours-3 = הקלטה מתבצעת ב„{ $a }” · { $b }
desktop-audio-extra-source-enregistrement = מקור ההקלטה: { $a }
desktop-audio-extra-autorise = מותר
desktop-audio-extra-refuse-autorisez-encre-reglages-systeme = נדחה: יש לאשר את Dowze Note בהגדרות המערכת
desktop-audio-extra-pas-encore-demande-systeme-demandera = עדיין לא התבקש: המערכת תבקש בהקלטה הראשונה
desktop-audio-extra-verifie-enregistrement-systeme-ne-permet = נבדק בזמן ההקלטה (המערכת אינה מאפשרת לאפליקציות לקרוא זאת)
desktop-audio-extra-indisponible-cet-ordinateur = לא זמין במחשב הזה
desktop-audio-extra-db = { $a } dB
desktop-audio-extra-telechargement = , מוריד { $a }%
desktop-audio-extra-telechargement-2 = מוריד… { $a }%
desktop-audio-extra-telechargement-interrompu-reprise-possible = ההורדה הושהתה ב־{ $a }% (אפשר להמשיך)
desktop-audio-extra-supprimer-modele = מחיקת המודל { $a }
desktop-audio-extra-langue-transcription = שפת התמלול: { $a }
desktop-audio-extra-telechargement-modele = מוריד מודל… { $a }%
desktop-audio-extra-transcription = מתמלל… { $a }%
desktop-audio-extra-modele = מודל: { $a }
desktop-audio-extra-lire-passage = השמעה מ־{ $a }: { $b }
desktop-audio-extra-sous-titres-direct = כתוביות חיות: { $a }
desktop-billing-mensuel = חודשי
desktop-billing-annuel = שנתי
desktop-billing-choisir = בחירה ב־{ $a }
desktop-calendar-connecte = מחובר ל־{ $a }
desktop-calendar-ajoute-vous = { " " }· נוסף על ידך
desktop-calendar-supprimer = מחיקת „{ $a }”
desktop-calendar-examen = מבחן
desktop-calendar-termine = { " " }· הסתיים
desktop-calendar-modifier = עריכת „{ $a }”
desktop-calendar-retirer = הסרת „{ $a }”
desktop-editor-style-favori = סגנון מועדף { $a }
desktop-editor-couleur-recente = צבע אחרון { $a }
desktop-editor-teinte-nuance = גוון { $a }, דרגה { $b }
desktop-editor-page-note = עמוד { $a } בפתק
desktop-editor-taille = גודל { $a }
desktop-editor-page-2 = עמוד { $a }
desktop-editor-arreter-enregistrement = עצירת ההקלטה, { $a }
desktop-editor-vitesse-2 = מהירות { $a }
desktop-editor-pause = מושהה ·{ " " }
desktop-editor-enregistrement = מקליט ·{ " " }
desktop-editor-graves = באסים
desktop-editor-bas-mediums = אמצע נמוך
desktop-editor-mediums = אמצע
desktop-editor-aigus = טרבל
desktop-editor-brillance = נוכחות
desktop-editor-microphone-2 = מיקרופון { $a }
desktop-editor-enregistrement-commence-2 = ההקלטה מתחילה בעוד { $a }
desktop-editor-restante-s = נותרו { $a }
desktop-editor-vue-s = { $a } נצפו
desktop-editor-cartes-2 = { $a }, { $b } כרטיסיות
desktop-editor-carte-s = { $a } כרטיסיות
desktop-editor-nouvelle-s = { $a } חדשות
desktop-editor-cours-apprentissage = { $a } בלמידה
desktop-editor-revoir = { $a } לחזרה
desktop-editor-supprimer-carte = מחיקת הכרטיסייה { $a }
desktop-editor-modification-s-attente = , { $a } שינויים ממתינים
desktop-editor-synthese-quiz-fiches = סיכום, בוחן, כרטיסיות
desktop-editor-etude-ia-serveur-non-configure = לימוד בבינה מלאכותית: לא הוגדר שרת
desktop-editor-discussion-serveur-non-configure = צ׳אט: לא הוגדר שרת
desktop-editor-fermer-onglet = סגירת הכרטיסייה { $a }
desktop-editor-zoom = זום { $a }
desktop-editor-convertir-texte-indisponible-version = המרה לטקסט: לא זמין בגרסה הזו
desktop-editor-convertir-latex-indisponible-version = המרה ל־LaTeX: לא זמין בגרסה הזו
desktop-editor-convertir-graphe-indisponible-version = המרה לגרף: לא זמין בגרסה הזו
desktop-editor-aucun-autocollant-selectionnez-traits-lasso = אין מדבקות. יש לסמן קווים בלאסו ואז לבחור „שמירה כמדבקה”.
desktop-editor-autocollant-2 = מדבקה { $a }
desktop-learn-usage-ia = שימוש בבינה מלאכותית: { $a }
desktop-learn-question = שאלה { $a } מתוך { $b }
desktop-learn-score = ציון: { $a }%
desktop-learn-juste-s-fausse-s-passee = { $a } נכונות · { $b } שגויות · { $c } דולגו
desktop-learn-courte = קצר
desktop-learn-longue = ארוך
desktop-learn-synthese = סיכום { $a }
desktop-learn-questions-pretes = { $a } שאלות מוכנות
desktop-learn-paquet-fiches-ajoute-note-il = החפיסה „{ $a }” ({ $b } כרטיסיות) נוספה לפתק: היא תגיע דרך הסנכרון.
desktop-learn-fiches-generees-note-lecture-seule = נוצרו { $a } כרטיסיות (פתק לקריאה בלבד: לא נוספו).
desktop-learn-inserer-quand-meme = להוסיף בכל זאת
desktop-learn-vous = את/ה: { $a }
desktop-learn-image-s-jointe-s = { $a } תמונות מצורפות
desktop-learn-interrompu = { " " }(נעצר)
desktop-learn-assistant = עוזר: { $a }
desktop-learn-sources-note-s-citee-s = מקורות: צוטטו { $a } פתקים
desktop-learn-toute-bibliotheque = כל הספרייה
desktop-learn-retirer = הסרת { $a }
desktop-library-separateur = מפריד { $a }
desktop-library-dossier-notes = תיקייה { $a }, { $b } פתקים
desktop-library-note = פתק { $a }, { $b }
desktop-library-supprimee-j-restants = נמחק · נותרו { $a } ימים
desktop-library-pages = { $a } עמודים
desktop-library-page = עמוד { $a }
desktop-library-menu-note = תפריט הפתק { $a }
desktop-library-notes-selectionnees = { $a } פתקים נבחרו
desktop-library-trier = מיון לפי { $a }
desktop-recognize-langue-globale-2 = שפה כללית ({ $a })
desktop-recognize-non-reconnue-moteur = { " " }(לא נתמך במנוע הזה)
desktop-recognize-langue-ecriture-note = שפת כתב היד של הפתק: { $a }
desktop-recognize-langue-ecriture-2 = שפת כתב היד: { $a }
desktop-recognize-moteur-ecriture = מנוע כתב היד: { $a }
desktop-recognize-mo = { $a } · { $b } MB
desktop-recognize-echec = נכשל: { $a }
desktop-recognize-telecharger = הורדת { $a }
desktop-recognize-taille-mo-enregistre-cache-encre = גודל: { $a } MB · נשמר במטמון של Dowze Note (נעשה בו שימוש חוזר, ואפשר להסיר אותו בהגדרות).
desktop-recognize-telechargement-mo = מוריד… { $a }% ({ $b } / { $c } MB)
desktop-recognize-apercu-indisponible = התצוגה המקדימה אינה זמינה: { $a }
desktop-audio-extra-transcrit-2 = תומלל · { $a }

## Bureau : messages produits par Rust (toasts, erreurs, dialogues)
desktop-audio-enregistrement-exporte = ההקלטה יוצאה
desktop-calendar-cours = קורסים
desktop-calendar-examens-echeances = מבחנים ומועדי הגשה
desktop-calendar-autres = אחרים
desktop-calendar-min = { $a } · בעוד { $b } דק׳
desktop-calendar-1-min = { $a } · בעוד דקה
desktop-calendar-commence-maintenant = { $a } · מתחיל עכשיו
desktop-calendar-cours-ajoute-calendrier = הקורס נוסף ללוח השנה.
desktop-engines-copie-arrive = העותק בדרך…
desktop-engines-copies-creees-notes-synchronisees-arrivent = העותקים נוצרו; הפתקים המסונכרנים בדרך…
desktop-engines-importer-cartes = ייבוא כרטיסיות
desktop-engines-cartes-txt-csv-anki = כרטיסיות (TXT,‏ CSV,‏ Anki)
desktop-engines-exporter-texte = ייצוא טקסט
desktop-engines-exporter-pages-images = ייצוא עמודים כתמונות
desktop-engines-image-s-exportee-s = { $a } תמונות יוצאו אל { $b }
desktop-engines-images-ajoutees-pages = התמונות נוספו כעמודים
desktop-engines-images-importees-page-image = התמונות יובאו (עמוד לכל תמונה)
desktop-engines-import-images-impossible = לא ניתן היה לייבא את התמונות
desktop-engines-export-bibliotheque-impossible = לא ניתן היה לייצא את הספרייה
desktop-engines-restaurer-archive = שחזור ארכיון
desktop-engines-archive-encre = ארכיון Dowze Note
desktop-engines-note-s-restauree-s = { $a } פתקים שוחזרו
desktop-engines-ignoree-s = , { $a } דולגו
desktop-engines-choisissez-abord-paquet = יש לבחור קודם חפיסה
desktop-engines-exporter-cartes = ייצוא כרטיסיות
desktop-learn-importee-note-arrive-synchronisation = „{ $a }” יובא: הפתק יגיע דרך הסנכרון.
desktop-learn-note-n-pas-encore-cet = הפתק הזה עדיין לא נמצא במכשיר הזה
desktop-learn-ouverture-impossible = לא ניתן היה לפתוח: { $a }
desktop-learn-page-s-ajoutee-s-depuis = { $a } עמודים נוספו מתוך „{ $b }”
desktop-learn-importe-nouvelle-note = „{ $a }” יובא כפתק חדש
desktop-learn-creee-serveur-elle-arrive-synchronisation = „{ $a }” נוצר בשרת: הוא יגיע דרך הסנכרון
desktop-learn-ouvrez-abord-note = יש לפתוח קודם פתק
desktop-learn-texte-transcriptions-reunis-notes-completes = הטקסט והתמלילים שולבו לרשימות מלאות
desktop-learn-synthese-inseree-note-z-annuler = הסיכום הוכנס לפתק (⌘Z לביטול)
desktop-learn-copie-presse-papiers-markdown = הועתק ללוח (Markdown)
desktop-learn-joindre-images = צירוף תמונות
desktop-learn-images = תמונות
desktop-learn-lecture-impossible = לא ניתן היה לקרוא: { $a }
desktop-learn-ouvrez-abord-note-qui-recevra = יש לפתוח קודם את הפתק שיקבל את המסמך
desktop-learn-convertir-document-office-serveur = המרת מסמך Office (שרת)
desktop-learn-conversion-serveur = ממיר את „{ $a }” בשרת…
desktop-phase2-presentation-note-gauche-recopiee-autre = מצגת: הפתק השמאלי משוקף במסך השני (Esc לעצירה).
desktop-phase2-ouvrez-seconde-note-vue-partagee = יש לפתוח פתק שני (תצוגה מפוצלת) כדי לשקף אותו.
desktop-phase2-reponse-inattendue = תגובה לא צפויה
desktop-phase2-modele-applique = התבנית „{ $a }” הוחלה
desktop-phase2-enregistre-inserer-autocollant = „{ $a }” נשמר (הוספה ▸ מדבקה)
desktop-phase2-trait-s-cree-s-partir = { $a } קווים נוצרו מהתמונה
desktop-phase2-pipette-rien-lire-ici = טפטפת: אין כאן מה לקרוא.
desktop-phase2-import-impossible = לא ניתן היה לייבא את „{ $a }”
desktop-phase2-fichier-s-importe-s = { $a } קבצים יובאו
desktop-phase2-aucune-note = אין פתק
desktop-platform-pdf-illisible-impression = לא ניתן לקרוא את קובץ ה־PDF הזה לצורך הדפסה
desktop-platform-aucune-application-ne-sait-imprimer = אין אפליקציה שיכולה להדפיס קובצי PDF
desktop-platform-ouverture-code = פתיחת { $a }: קוד { $b }
desktop-platform-ouverture = פתיחת { $a }: { $b }
desktop-platform-lien-non-ouvert-schema-non = הקישור לא נפתח (סכמה לא נתמכת): { $a }
desktop-platform-affichage = הצגת { $a }: { $b }
desktop-recognize-lecture-pdf-scannes-images-ecriture = קורא קובצי PDF סרוקים ותמונות, וכתב יד מחוץ ל־macOS ‏(Apache-2.0).
desktop-recognize-formules-manuscrites-latex-mit = נוסחאות בכתב יד ← LaTeX ‏(MIT).
desktop-recognize-lecture-secours-alphabet-latin-sans = קורא חלופי, אלפבית לטיני ללא סימנים דיאקריטיים (MIT / Apache-2.0).
desktop-recognize-pages-ecriture-indexees-attente = עמודי כתב יד שאונדקסו: { $a }, בהמתנה: { $b }
desktop-recognize-page-s-document-lire = { $a } עמודי מסמך לקריאה
desktop-recognize-modele-installe-2 = המודל { $a } הותקן
desktop-recognize-telechargement-impossible = ההורדה נכשלה: { $a }
desktop-recognize-ecriture-convertie-texte = כתב היד הומר לטקסט
desktop-recognize-formule-convertie-latex = הנוסחה הומרה ל־LaTeX
desktop-recognize-graphe-place = הגרף מוקם
desktop-recognize-conversion-formules-manuscrites-latex-utilise = המרת נוסחאות בכתב יד ל־LaTeX משתמשת במודל Pix2Text MFR, שמורד פעם אחת. ההמרה תימשך מיד לאחר ההתקנה.
desktop-sys-transcription-terminee = התמלול הסתיים
desktop-sys-enregistrement-transcrit = ההקלטה שלך תומללה.
desktop-sys-transcrite = „{ $a }” תומלל.
desktop-sys-arretez-enregistrement-avant-quitter = יש לעצור את ההקלטה לפני היציאה.
desktop-sys-arretez-enregistrement-avant-redemarrer-mettre = יש לעצור את ההקלטה לפני ההפעלה מחדש לעדכון.
desktop-sys-desactivee-reglages-systeme = כובה בהגדרות המערכת.
desktop-sys-autoriser-reglages-systeme-general-ouverture = יש לאשר זאת בהגדרות המערכת ▸ כללי ▸ פריטי התחברות.
desktop-sys-indisponible = לא זמין: { $a }
desktop-sys-mises-jour-gerees-hors-encre = העדכונים מנוהלים מחוץ ל־Dowze Note (גרסת פיתוח או חבילת מערכת).
desktop-sys-aucun-flux-mises-jour-configure = לא הוגדר ערוץ עדכונים.
desktop-sys-pas-encore-verifie = עדיין לא נבדק.
desktop-sys-recherche-mises-jour = מחפש עדכונים…
desktop-sys-encre-jour = Dowze Note מעודכנת.
desktop-sys-telechargement-mise-jour = מוריד את העדכון… { $a }%
desktop-sys-version-prete-redemarrer-installer = גרסה { $a } מוכנה: יש להפעיל מחדש כדי להתקין אותה.
desktop-sys-echec-mise-jour = העדכון נכשל: { $a }
desktop-sys-ouverture-session = פריט התחברות: { $a }
desktop-text-sur = { $a } מתוך { $b }
desktop-text-resultat-s = { $a } תוצאות
desktop-transcribe-passage-trouve-enregistrement = נמצא קטע בהקלטה ב־{ $a }
desktop-transcribe-aucune-transcription-copier = אין תמליל להעתקה
desktop-transcribe-transcription-copiee = התמליל הועתק
desktop-app-supprimer-definitivement-notes = למחוק לצמיתות { $a } פתקים?
desktop-app-supprimer-note = למחוק את הפתק הזה?
desktop-app-supprimer-notes = למחוק { $a } פתקים?
desktop-app-notes-restent-30-jours-supprimees = הפתקים נשארים ב„נמחקו לאחרונה” במשך 30 יום.
desktop-app-supprimer = למחוק את „{ $a }”?
desktop-app-dossier-ses-sous-dossiers-note = התיקייה, תתי־התיקיות שלה ו־{ $a } פתקים יועברו אל „נמחקו לאחרונה”.
desktop-app-deplacer-note-vers = העברת הפתק אל…
desktop-app-deplacer-notes-vers = העברת { $a } פתקים אל…
desktop-app-toutes-notes-supprimees-seront-effacees = כל הפתקים שנמחקו יימחקו לצמיתות.
desktop-app-inserer-image = הוספת תמונה
desktop-app-aucune-note-ouverte = אין פתק פתוח
desktop-app-insertion-impossible = לא ניתן היה להוסיף את „{ $a }”
desktop-app-importer-encre = ייבוא ל־Dowze Note
desktop-app-documents-images = מסמכים ותמונות
desktop-app-inserer-pdf-images-pages = הוספת PDF או תמונות כעמודים
desktop-app-pdf-images = PDF ותמונות
desktop-app-page-s = { $a } עמודים
desktop-app-import-note-compiler-avec-fonction = ייבוא ‎.note: יש לבנות עם התכונה legacy-note
desktop-app-conversion-office-compiler-avec-fonction = המרת Office: יש לבנות עם התכונה office (נדרש LibreOffice)
desktop-app-note-importee = הפתק יובא
desktop-app-disposition-paginee-appliquee = הוחלה פריסה עם עמודים
desktop-app-disposition-sans-pages-appliquee = הוחלה פריסה ללא עמודים
desktop-app-tableau-blanc-applique = הוחל לוח לבן
desktop-app-six-niveaux-dossiers-plus = שש רמות תיקיות לכל היותר.
desktop-app-deplacement-impossible-boucle-plus-six = לא ניתן להעביר (לולאה או יותר משש רמות).
desktop-app-rien-verrouille-page = אין שום דבר נעול בעמוד הזה
desktop-app-element-s-deverrouille-s = { $a } פריטים שוחררו מנעילה
desktop-app-verrouille-clic-droit-page-deverrouiller = נעול — לחיצה ימנית על העמוד כדי לבטל את הנעילה
desktop-engines-exporte = יוצא: { $a }
desktop-engines-ecriture-impossible = לא ניתן היה לכתוב את הקובץ
desktop-audio-exporter-enregistrement = ייצוא ההקלטה
desktop-learn-conversion-office = המרת Office
desktop-learn-documents = מסמכים
desktop-phase2-autocollant-numero = מדבקה { $a }
desktop-phase2-couleur-prise = הצבע שנבחר: { $a }
desktop-sys-enregistrement-audio-cours = הקלטת שמע מתבצעת
desktop-sys-lien-non-reconnu = קישור Dowze Note לא מזוהה.
desktop-text-formule-erreur = נוסחה: { $a }
desktop-app-conversion-erreur = המרה: { $a }
desktop-calendar-kind-course = קורס
desktop-calendar-kind-deadline = מועד הגשה

# Compte : e-mail et mot de passe (comptes Supabase)
web-account-intro = חשבון אחד לאתר ולכל אפליקציות Dowze Note.
web-account-name = שם (לא חובה)
web-account-password = סיסמה
web-account-sign-in = התחברות
web-account-create = יצירת חשבון
web-account-switch-login = כבר יש לך חשבון? התחברות
web-account-switch-register = אין לך חשבון? צור חשבון

# Étiquettes et barre latérale de la bibliothèque
desktop-library-tags = Tags
desktop-library-edit-tags = Edit tags…
desktop-library-tags-hint = Separate tags with commas.
desktop-library-collapse-sidebar = Collapse sidebar
desktop-library-expand-sidebar = Expand sidebar
desktop-library-resize-sidebar = Resize sidebar
