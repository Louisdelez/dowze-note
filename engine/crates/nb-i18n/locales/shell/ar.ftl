# MACHINE-TRANSLATED DRAFT: to be reviewed by a native speaker before release.
# Dowze Note — shell texts (Arabic).

## Common
common-ok = حسنًا
common-cancel = إلغاء
common-close = إغلاق
common-later = لاحقًا
settings-title = الإعدادات

## Sign-in
auth-title = تسجيل الدخول
auth-intro = سجّل الدخول لمزامنة ملاحظاتك واستخدام Learn والمحادثة والتقويم.
auth-server = خادم Dowze Note
auth-server-missing = أدخل عنوان خادم Dowze Note أولًا.
auth-email = عنوان البريد الإلكتروني
auth-send-link = أرسل لي رابط تسجيل الدخول بالبريد الإلكتروني
auth-link-sent = تم إرسال الرابط إلى { $email }: افتحه على هذا الجهاز.
auth-apple = المتابعة باستخدام Apple
auth-or = أو
auth-signing-in = جارٍ تسجيل الدخول…
auth-signed-in = تم تسجيل الدخول باسم { $email }.
auth-invalid-email = عنوان بريد إلكتروني غير صالح.
auth-offline = يتعذر الوصول إلى الخادم. تحقق من اتصالك ومن عنوان الخادم.
auth-sso-required = تتطلب مؤسستك تسجيل الدخول الخاص بها (SSO).
auth-link-expired = انتهت صلاحية هذا الرابط أو سبق استخدامه. اطلب رابطًا جديدًا.
auth-not-supported = لا يدعم هذا الخادم طريقة تسجيل الدخول هذه بعد.
auth-too-many = محاولات كثيرة جدًا. حاول مرة أخرى بعد بضع دقائق.
auth-failed = فشل تسجيل الدخول.
auth-apple-failed = لم يكتمل تسجيل الدخول باستخدام Apple.
auth-session-expired = انتهت صلاحية جلستك: يُرجى تسجيل الدخول مرة أخرى.

## Account (settings)
account-header = الحساب
account-signed-in-as = تم تسجيل الدخول: { $email }
account-signed-out = لم يتم تسجيل الدخول
account-sign-in = تسجيل الدخول…
account-sign-out = تسجيل الخروج
account-sign-out-title = هل تريد تسجيل الخروج؟
account-sign-out-message = تبقى ملاحظاتك على هذا الجهاز؛ وتتوقف المزامنة إلى أن تسجّل الدخول مرة أخرى.
account-delete = حذف الحساب…
account-delete-title = هل تريد حذف حسابك؟
account-delete-message = سيتم مسح حسابك وجميع بياناتك على الخادم (الملاحظات، التسجيلات، الاشتراك المرتبط) نهائيًا بعد { $days } يومًا. سيتم تسجيل خروجك من جميع أجهزتك. خلال هذه المدة، يكفي أن تسجّل الدخول مرة أخرى لإلغاء الحذف. يُلغى اشتراك App Store من إعدادات الاشتراكات في Apple.
account-delete-confirm = حذف
account-delete-scheduled = الحذف مجدول في { $date }.
account-delete-cancel-hint = سجّل الدخول مرة أخرى قبل هذا التاريخ لإلغاء الحذف.
account-delete-cancel = إلغاء الحذف (تسجيل الدخول)…
account-delete-failed = تعذر طلب الحذف: { $reason }
account-subscriptions = إدارة اشتراك App Store

## AI consent
consent-title-learn = يستخدم Learn الذكاء الاصطناعي
consent-title-chat = تستخدم المحادثة الذكاء الاصطناعي
consent-title-syllabus = يستخدم تحليل خطة المقرر الذكاء الاصطناعي
consent-body = للإجابة، يُرسل المحتوى المعني (نص الملاحظة، النصوص المنسوخة، سؤالك، مستند خطة المقرر) إلى خادمنا ثم إلى Anthropic التي تعالجه لإعداد الإجابة. لا تستخدم Anthropic هذا المحتوى لتدريب نماذجها. يمكنك سحب هذه الموافقة في أي وقت من الإعدادات › الحساب.
consent-body-minor = الذكاء الاصطناعي متوقف افتراضيًا في حسابك. إذا شغّلته، فسيُرسل المحتوى المعني إلى Anthropic لمعالجته.
consent-accept = أوافق
consent-enable = تشغيل الذكاء الاصطناعي
consent-decline = عدم استخدام الذكاء الاصطناعي
consent-blocked-minor = ميزات الذكاء الاصطناعي غير متاحة لفئتك العمرية.
consent-blocked-org = أوقفت مدرستك ميزات الذكاء الاصطناعي.
consent-settings = ميزات الذكاء الاصطناعي (Learn، المحادثة، خطة المقرر)
consent-on = تم منح الموافقة في { $date }
consent-off = لا توجد موافقة
consent-withdraw = سحب الموافقة
consent-withdrawn = تم سحب الموافقة: لم يعد يُرسل أي محتوى إلى الذكاء الاصطناعي.
consent-grant = منح الموافقة…

## Reporting an AI answer
report-button = الإبلاغ عن هذه الإجابة
report-title = لماذا تبلغ عن هذه الإجابة؟
report-reason-inaccurate = غير دقيقة أو مضللة
report-reason-harmful = ضارة
report-reason-offensive = مسيئة
report-reason-sexual = محتوى جنسي
report-reason-self-harm = إيذاء النفس أو الانتحار
report-reason-privacy = انتهاك الخصوصية
report-reason-copyright = انتهاك حقوق النشر
report-reason-other = سبب آخر
report-comment = أضف تفاصيل (اختياري)
report-send = إرسال
report-thanks = شكرًا لك: تم إرسال البلاغ.
report-queued = تم حفظ البلاغ: سيُرسل في أقرب وقت ممكن.

## Editor and library
editor-assets-loading = { $count ->
    [zero] جارٍ تنزيل { $count } عنصر…
    [one] جارٍ تنزيل عنصر واحد…
    [two] جارٍ تنزيل عنصرين…
    [few] جارٍ تنزيل { $count } عناصر…
    [many] جارٍ تنزيل { $count } عنصرًا…
   *[other] جارٍ تنزيل { $count } عنصر…
}
library-duplicate-remote = ستصل النسخة عبر المزامنة.
transcribe-disk-full = المساحة غير كافية: يلزم { $needed } ميغابايت، والمتاح { $free } ميغابايت.
billing-restore-none = لا توجد مشتريات لاستعادتها.
billing-restore-failed = تعذرت استعادة المشتريات: { $reason }

## Shell interface (migrated strings, keys ios-<screen>-…)
ios-app-defaut = افتراضي
ios-app-import-impossible = فشل الاستيراد
ios-app-ouvrir-note = فتح الملاحظة
ios-app-presentation = عرض تقديمي
ios-audio-aucun-enregistrement-cette-note = لا توجد تسجيلات في هذه الملاحظة.
ios-audio-avancer-10-secondes = تقديم 10 ثوانٍ
ios-audio-exporter-wav = تصدير (WAV)…
ios-audio-lire = تشغيل
ios-audio-masquer-encre-venir = إخفاء الحبر القادم
ios-audio-montrer-encre-venir = إظهار الحبر القادم
ios-audio-passer-decompte = تخطي العد التنازلي
ios-audio-pause = إيقاف مؤقت
ios-audio-reculer-10-secondes = إرجاع 10 ثوانٍ
ios-audio-renommer-enregistrement = إعادة تسمية التسجيل
ios-audio-reprendre = استئناف
ios-audio-transcriptions = النصوص المنسوخة…
ios-audio-vitesse = السرعة
ios-audio-vitesse-lecture = سرعة التشغيل
ios-billing-abonnement = الاشتراك
ios-billing-abonnement-gere-par-votre-organisation = تدير مؤسستك هذا الاشتراك: تواصل مع المسؤول.
ios-billing-abonnement-indisponible = الاشتراك غير متاح.
ios-billing-abonnement-votre-organisation-n-est = لم يعد اشتراك مؤسستك نشطًا.
ios-billing-achat-attente-autorisation = عملية الشراء بانتظار الموافقة.
ios-billing-activation-abonnement = جارٍ تفعيل الاشتراك…
ios-billing-actualiser = تحديث
ios-billing-code-offre = رمز العرض
ios-billing-gere-par-apple = تديره Apple
ios-billing-gerer-abonnement = إدارة الاشتراك
ios-billing-ne-se-reinitialise-jamais = ، لا يُعاد ضبطه أبدًا
ios-billing-offres = الخطط
ios-billing-ouverture-app-store = جارٍ فتح App Store…
ios-billing-plus-tard = لاحقًا
ios-billing-restaurer-achats = استعادة المشتريات
ios-billing-utiliser-code = استرداد رمز
ios-billing-valider = استرداد
ios-billing-verification-achat = جارٍ التحقق من عملية الشراء…
ios-billing-vie = مدى الحياة
ios-billing-voir-offres = عرض الخطط
ios-calendar-acces-calendrier-expire-reconnectez = انتهت صلاحية الوصول إلى التقويم: أعد ربطه.
ios-calendar-ajout-cours = جارٍ إضافة المقرر…
ios-calendar-ajouter-cours = إضافة مقرر
ios-calendar-ajouter-url-calendrier = إضافة عنوان URL لتقويم…
ios-calendar-analyse-syllabus-echoue = فشل تحليل خطة المقرر.
ios-calendar-aucun-evenement-venir = لا توجد أحداث قادمة.
ios-calendar-calendrier = التقويم
ios-calendar-calendrier-indisponible = التقويم غير متاح.
ios-calendar-chargement-evenements = جارٍ تحميل الأحداث…
ios-calendar-compte-connecte-ne-donne-pas = لا يتيح الحساب المرتبط الوصول إلى تقويمه: أعد ربطه وحدد خانة التقويم.
ios-calendar-comptes = الحسابات
ios-calendar-connecte = مرتبط
ios-calendar-connecter-google-agenda = ربط تقويم Google
ios-calendar-connecter-outlook-microsoft = ربط Outlook (Microsoft)
ios-calendar-cours = المقررات
ios-calendar-cours-2 = جارٍ الآن
ios-calendar-deconnecter = فصل
ios-calendar-deconnecter-ce-calendrier = هل تريد فصل هذا التقويم؟
ios-calendar-evenements-ce-compte-ne-seront = لن تُعرض أحداث هذا الحساب بعد الآن.
ios-calendar-fermer = إغلاق
ios-calendar-flux-ics-webcal = موجز ICS أو webcal
ios-calendar-ignorer = تجاهل
ios-calendar-importer-syllabus = استيراد خطة مقرر…
ios-calendar-impossible-charger-evenements = تعذر تحميل الأحداث.
ios-calendar-jour-precedent = اليوم السابق
ios-calendar-jour-suivant = اليوم التالي
ios-calendar-nom-cours = اسم المقرر
ios-calendar-nom-cours-toucher-modifier = اسم المقرر (اضغط للتعديل)
ios-calendar-ouvre-note-lance-enregistrement = يفتح الملاحظة ويبدأ التسجيل
ios-calendar-pdf-plan-cours = ملف PDF لخطة المقرر
ios-calendar-pensez-prevenir-participants-avant-enregistrer = تذكّر إبلاغ المشاركين قبل التسجيل.
ios-calendar-reconnecter = يلزم إعادة الربط
ios-calendar-rejoindre-reunion = الانضمام إلى الاجتماع
ios-calendar-sans-acces-agenda = لا يوجد وصول إلى التقويم
ios-calendar-synchronisation = جارٍ المزامنة…
ios-calendar-synchroniser = مزامنة
ios-calendar-termine = انتهى
ios-calendar-toucher-retirer = اضغط للإزالة
ios-calendar-toute-journee = طوال اليوم
ios-calendar-url-calendrier = عنوان URL للتقويم
ios-canvas-aucun-format-surface = لا يوجد تنسيق للسطح
ios-canvas-ecrivez-avec-apple-pencil-pincez = اكتب باستخدام Apple Pencil. قرّب إصبعيك أو باعدهما للتكبير.
ios-canvas-page-note = صفحة الملاحظة
ios-canvas-surface-non-prise-charge = السطح غير مدعوم
ios-common-ajouter = إضافة
ios-common-ajouter-page = إضافة صفحة
ios-common-annuler = إلغاء
ios-common-application-non-prete = التطبيق غير جاهز
ios-common-arreter-enregistrement = إيقاف التسجيل
ios-common-bibliotheque = المكتبة
ios-common-calendrier = التقويم…
ios-common-desactive = متوقف
ios-common-dupliquer = تكرار
ios-common-ecriture = الكتابة
ios-common-enregistrer = تسجيل
ios-common-export-impossible = فشل التصدير
ios-common-image = صورة
ios-common-inserer = إدراج
ios-common-langue = اللغة
ios-common-legal-us = US Legal
ios-common-lettre-us = US Letter
ios-common-ligne = مسطّر
ios-common-modeles = القوالب
ios-common-note-fermee = الملاحظة مغلقة
ios-common-note-sans-titre = ملاحظة بلا عنوان
ios-common-ok = حسنًا
ios-common-ouvrir-nouvelle-fenetre = فتح في نافذة جديدة
ios-common-palette = اللوحة
ios-common-papier = الورق
ios-common-pointille = منقّط
ios-common-quadrille = مربّعات
ios-common-reessayer = حاول مرة أخرى
ios-common-reglages = الإعدادات
ios-common-renommer = إعادة تسمية
ios-common-renommer-2 = إعادة تسمية…
ios-common-retirer = إزالة
ios-common-supprimer = حذف
ios-common-transcriptions = النصوص المنسوخة
ios-common-uni = فارغ
ios-editor-arreter-presentation = إيقاف العرض
ios-editor-aucun-ecran-externe = لا توجد شاشة خارجية
ios-editor-audio-note = صوت الملاحظة…
ios-editor-autocollants = الملصقات…
ios-editor-autorisez-encre-utiliser-micro-reglages = اسمح لـ Dowze Note باستخدام الميكروفون من الإعدادات › الخصوصية.
ios-editor-branchez-ecran-choisissez-recopie-ecran = وصّل شاشة أو اختر «انعكاس الشاشة» إلى تلفاز AirPlay، ثم حاول مرة أخرى.
ios-editor-cartes-etude = البطاقات التعليمية…
ios-editor-changer-note = تبديل الملاحظة…
ios-editor-conversion-impossible = فشل التحويل
ios-editor-disposition = التخطيط
ios-editor-enregistrement-impossible = يتعذر التسجيل
ios-editor-enregistrer-fichiers = حفظ في الملفات
ios-editor-formule = معادلة
ios-editor-gestionnaire-pages = مدير الصفحات
ios-editor-graphique = رسم بياني…
ios-editor-image-depuis-fichiers = صورة من الملفات…
ios-editor-image-encre-depuis-fichiers = صورة ← حبر من الملفات…
ios-editor-learn-chat = Learn والمحادثة…
ios-editor-micro-non-autorise = الميكروفون غير مسموح به
ios-editor-mode-concentration = وضع التركيز
ios-editor-modele = القالب…
ios-editor-modeles-page = قوالب الصفحات…
ios-editor-ntb-fichiers = .ntb إلى الملفات…
ios-editor-options-note = خيارات الملاحظة
ios-editor-page-vierge = صفحة فارغة
ios-editor-papier-format = الورق والمقاس…
ios-editor-partager-exporter = المشاركة والتصدير
ios-editor-pdf-fichiers = PDF إلى الملفات…
ios-editor-photo = صورة فوتوغرافية…
ios-editor-photo-encre = صورة فوتوغرافية ← حبر…
ios-editor-photos-pages = الصور كصفحات…
ios-editor-presenter-ecran-externe = العرض على شاشة خارجية
ios-editor-quitter-mode-concentration = الخروج من وضع التركيز
ios-editor-rechercher-note = البحث في الملاحظة…
ios-editor-retablir = إعادة
ios-editor-tableau = جدول
ios-editor-zone-texte = مربع نص
ios-features-aucun-autocollant-selectionnez-encre-puis = لا توجد ملصقات. حدد بعض الحبر، ثم «حفظ كملصق».
ios-features-autocollant = ملصق
ios-features-autocollants = الملصقات
ios-features-modele = قالب
ios-features-nouvel-autocollant = ملصق جديد
ios-features-nouvelle-page = صفحة جديدة
ios-features-recherche = البحث
ios-features-rechercher = بحث
ios-features-rechercher-note = البحث في الملاحظة
ios-files-creation-impossible = تعذر الإنشاء
ios-files-identifiant-invalide = معرّف غير صالح
ios-files-note-introuvable = لم يتم العثور على الملاحظة
ios-files-notes-note-ne-sont-pas = لا يمكن استيراد ملفات .note على iPad بعد (ميزة الملاحظات القديمة).
ios-files-url-sans-chemin = عنوان URL بلا مسار
ios-graph-active = مشغّل
ios-graph-ajouter-fonction = إضافة دالة
ios-graph-axes = المحاور
ios-graph-bornes-x = نطاق x
ios-graph-bornes-y = نطاق y
ios-graph-convertir-aussi-formules = تحويل المعادلات أيضًا
ios-graph-courbes-seules = المنحنيات فقط
ios-graph-ecriture-manuscrite = الكتابة اليدوية
ios-graph-exemples-x-2-sin-x = أمثلة: x^2، sin(x)، y = 2x + 1، g(x) = ln x.
ios-graph-fonction = دالة
ios-graph-fonctions = الدوال
ios-graph-graduations = تدريج بمضاعفات π
ios-graph-graphique = رسم بياني
ios-graph-indexer-ecriture-recherche = فهرسة الكتابة اليدوية للبحث
ios-graph-langue-ecriture = لغة الكتابة اليدوية
ios-graph-modifier-graphique = تعديل الرسم البياني
ios-graph-nouvelle-fonction = دالة جديدة
ios-graph-placer = وضع
ios-graph-points-remarquables = النقاط المميزة
ios-graph-quadrillage = الشبكة
ios-graph-reconnaissance-indisponible-cet-appareil = التعرّف غير متاح على هذا الجهاز.
ios-graph-reconnaissance-utilise-apple-vision-appareil = يستخدم التعرّف Apple Vision على الجهاز. تتم الفهرسة عندما يكون الجهاز في وضع الخمول، صفحة تلو الأخرى.
ios-keys-affichage = العرض
ios-learn-actions-mener = المهام المطلوبة
ios-learn-ajoute-note = ، أُضيف إلى الملاحظة
ios-learn-annule = تم الإلغاء
ios-learn-arreter = إيقاف
ios-learn-autoriser = سماح
ios-learn-commencer-quiz = بدء الاختبار
ios-learn-completer-mes-notes = إكمال ملاحظاتي
ios-learn-conversations-precedentes = المحادثات السابقة
ios-learn-discuter-cette-note = الدردشة حول هذه الملاحظة
ios-learn-discuter-toutes-mes-notes = الدردشة حول كل ملاحظاتي
ios-learn-ecrire-message = اكتب رسالة…
ios-learn-envoyer = إرسال
ios-learn-etudier-cette-note = دراسة هذه الملاحظة
ios-learn-explique-moi = اشرح لي
ios-learn-fermer-quiz = إغلاق الاختبار
ios-learn-fiches = البطاقات التعليمية
ios-learn-learn-chat-utilisent-serveur-encre = يستخدم Learn والمحادثة خادم Dowze Note: سجّل الدخول من الإعدادات › الحساب.
ios-learn-message = رسالة
ios-learn-nouvelle-conversation = محادثة جديدة
ios-learn-passer = تخطٍّ
ios-learn-points-cles = النقاط الرئيسية
ios-learn-pret = جاهز
ios-learn-question-precedente = السؤال السابق
ios-learn-question-suivante = السؤال التالي
ios-learn-quota-ia-atteint-cette-periode = تم بلوغ حصة الذكاء الاصطناعي لهذه الفترة.
ios-learn-recommencer = البدء من جديد
ios-learn-refuser = رفض
ios-learn-synthese = الملخص
ios-learn-textes-trous = ملء الفراغات
ios-learn-vous = أنت
ios-library-ajouter-aux-favorites = إضافة إلى المفضلة
ios-library-cette-action-est-irreversible = لا يمكن التراجع عن هذا الإجراء.
ios-library-corbeille = سلة المهملات
ios-library-date-creation = تاريخ الإنشاء
ios-library-date-modification = تاريخ التعديل
ios-library-deplacer-vers = نقل إلى
ios-library-deplier = توسيع
ios-library-discuter-mes-notes = الدردشة حول ملاحظاتي…
ios-library-dossiers = المجلدات
ios-library-favorite = مفضلة
ios-library-favorites = المفضلة
ios-library-grille = شبكة
ios-library-importer = استيراد…
ios-library-impossible-ouvrir-note = تعذر فتح الملاحظة
ios-library-liste = قائمة
ios-library-mettre-corbeille = نقل إلى سلة المهملات
ios-library-non-classees = غير مصنفة
ios-library-notes-seront-supprimees-definitivement = سيتم حذف الملاحظات نهائيًا.
ios-library-nouveau-dossier = مجلد جديد
ios-library-nouveau-separateur = فاصل جديد
ios-library-nouveau-sujet = موضوع جديد
ios-library-nouveau-sujet-separateur = موضوع أو فاصل جديد
ios-library-nouvelle-note = ملاحظة جديدة
ios-library-ouvrir = فتح
ios-library-partager-ntb = مشاركة بصيغة .ntb…
ios-library-partager-pdf = مشاركة بصيغة PDF…
ios-library-presentation-tri = العرض والفرز
ios-library-recentes = الأخيرة
ios-library-rechercher-notes = البحث في الملاحظات
ios-library-recuperer = استعادة
ios-library-renommer-dossier = إعادة تسمية المجلد
ios-library-renommer-note = إعادة تسمية الملاحظة
ios-library-replier = طي
ios-library-retirer-favorites = إزالة من المفضلة
ios-library-sujets = المواضيع
ios-library-supprimees-recemment = المحذوفة مؤخرًا
ios-library-supprimer = حذف…
ios-library-supprimer-definitivement = هل تريد الحذف نهائيًا؟
ios-library-supprimer-definitivement-2 = حذف نهائي…
ios-library-supprimer-dossier = هل تريد حذف المجلد؟
ios-library-titre = العنوان
ios-library-touchez-deux-fois-ouvrir-actions = اضغط مرتين للفتح. الإجراءات متاحة في الدوّار.
ios-library-trier-par = الفرز حسب
ios-library-vider = إفراغ
ios-library-vider-corbeille = هل تريد إفراغ سلة المهملات؟
ios-library-vider-corbeille-2 = إفراغ سلة المهملات…
ios-pages-pages = الصفحات
ios-pages-pivoter-droite = تدوير لليمين
ios-pages-pivoter-gauche = تدوير لليسار
ios-pages-signet = ، عليها إشارة مرجعية
ios-pages-signet-2 = إشارة مرجعية
ios-pages-supprimer-page = حذف الصفحة
ios-pages-touchez-deux-fois-y-aller = اضغط مرتين للانتقال إليها.
ios-paper-cette-page = هذه الصفحة
ios-paper-toutes-pages = كل الصفحات
ios-photos-aucun-trait-insere = لم يتم إدراج أي خطوط.
ios-photos-aucun-trait-reconnu-image = لم يتم العثور على أي خطوط في الصورة.
ios-photos-image-illisible = صورة غير مقروءة
ios-photos-photos-indisponibles = الصور غير متاحة
ios-photos-selecteur-photos-n-est-pas = منتقي الصور غير متاح على هذا الجهاز.
ios-services-achats-desactives-cet-appareil = عمليات الشراء معطّلة على هذا الجهاز.
ios-services-calendrier-synchronise = تمت مزامنة التقويم.
ios-services-connexion-calendrier-impossible = تعذر ربط التقويم.
ios-services-deconnexion-impossible = تعذر الفصل.
ios-services-lien-calendrier-illisible = رابط التقويم غير مقروء.
ios-services-produit-indisponible-app-store = المنتج غير متاح في App Store.
ios-services-rejoindre = انضمام
ios-services-retirez-aussi-acces-encre-votre = أزل أيضًا وصول Dowze Note من حساب Microsoft الخاص بك.
ios-services-synchronisation-calendrier-echoue = فشلت مزامنة التقويم.
ios-settings-abonnement = الاشتراك…
ios-settings-apercu-pointe-survol = معاينة الطرف عند التمرير فوق الشاشة
ios-settings-apparence = المظهر
ios-settings-clair = فاتح
ios-settings-comme-reglages-systeme = مثل إعدادات النظام
ios-settings-dessiner-doigt = الرسم بالإصبع
ios-settings-double-tap = الضغط مرتين
ios-settings-exporter-bibliotheque = تصدير المكتبة…
ios-settings-format = المقاس
ios-settings-formes-parfaites-tracer-puis-maintenir = أشكال مثالية (ارسم ثم اضغط مطولًا)
ios-settings-gestes = الإيماءات
ios-settings-gomme-temporaire = ممحاة مؤقتة
ios-settings-importer-notes-pdf-images-cartes = استيراد (ملاحظات، PDF، صور، بطاقات، أرشيف)…
ios-settings-nouvelles-notes = الملاحظات الجديدة
ios-settings-outil-actuel-gomme = الأداة الحالية ↔ الممحاة
ios-settings-outil-actuel-precedent = الأداة الحالية ↔ السابقة
ios-settings-outil-precedent = الأداة السابقة
ios-settings-outil-precedent-temporaire = الأداة السابقة مؤقتًا
ios-settings-palette-couleurs = لوحة الألوان
ios-settings-prediction-trait = توقّع الخط
ios-settings-pression-breve-pencil-pro = الضغط (Pencil Pro)
ios-settings-pression-maintenue = الضغط المطوّل
ios-settings-propos = حول
ios-settings-reconnaissance-ecriture = التعرّف على الكتابة اليدوية…
ios-settings-scribble-zones-texte = الخربشة في مربعات النص
ios-settings-sombre = داكن
ios-settings-style-outil = نمط الأداة
ios-settings-synchronisation = المزامنة
ios-settings-synchroniser-maintenant = المزامنة الآن
ios-settings-systeme = النظام
ios-settings-theme = السمة
ios-settings-toucher-deux-doigts-annuler = الضغط بإصبعين للتراجع
ios-settings-toucher-trois-doigts-retablir = الضغط بثلاثة أصابع للإعادة
ios-share-export = التصدير
ios-share-image-non-inseree = لم يتم إدراج الصورة
ios-share-import-cartes = استيراد البطاقات
ios-share-import-incomplet = الاستيراد غير مكتمل
ios-share-lecture-impossible = تتعذر قراءة الملف
ios-share-rien-exporter = لا يوجد ما يمكن تصديره.
ios-study-afficher-reponse = إظهار الإجابة
ios-study-ajouter-carte = إضافة بطاقة…
ios-study-aucun-paquet-cette-note = لا توجد مجموعات في هذه الملاحظة.
ios-study-cartes-etude = البطاقات التعليمية
ios-study-creer = إنشاء
ios-study-exporter-csv = تصدير بصيغة CSV…
ios-study-importer-cartes = استيراد بطاقات…
ios-study-nouveau-paquet = مجموعة جديدة
ios-study-nouveau-paquet-2 = مجموعة جديدة…
ios-study-recto = الوجه
ios-study-renommer-paquet = إعادة تسمية المجموعة
ios-study-reviser = مراجعة
ios-study-revision = المراجعة
ios-study-seance-terminee = انتهت الجلسة.
ios-study-suivant = التالي
ios-study-supprimer-paquet = حذف المجموعة
ios-study-terminer = تم
ios-study-toutes-cartes-jour-sont-revues = تمت مراجعة كل بطاقات اليوم.
ios-study-txt-csv-apkg-3-000 = TXT أو CSV أو .apkg (حتى 3000 بطاقة)
ios-study-verso = الظهر
ios-switcher-aucune-note = لا توجد ملاحظات.
ios-switcher-changer-note = تبديل الملاحظة
ios-switcher-rechercher-note = البحث عن ملاحظة
ios-toolbox-bas = أسفل
ios-toolbox-boite-outils = صندوق الأدوات
ios-toolbox-droite = يمين
ios-toolbox-gauche = يسار
ios-toolbox-haut = أعلى
ios-toolbox-position-boite-outils = موضع صندوق الأدوات
ios-tools-autre-couleur = لون آخر
ios-tools-autre-couleur-2 = لون آخر…
ios-tools-couleur = اللون
ios-tools-epaisseur = السُمك
ios-tools-fixe = ثابت
ios-tools-forme = الشكل
ios-tools-formes = الأشكال
ios-tools-gomme = الممحاة
ios-tools-lasso-libre = لاسو حر
ios-tools-mode = الوضع
ios-tools-partielle = جزئية
ios-tools-plume = الريشة
ios-tools-points = نقاط
ios-tools-rectangle = مستطيل
ios-tools-selection = التحديد
ios-tools-stabilisation = التثبيت
ios-tools-taille = الحجم
ios-tools-texte = نص
ios-tools-tirets = شرطات
ios-tools-touchez-page-creer-zone-texte = اضغط على الصفحة لإنشاء مربع نص، أو اكتب فيه باستخدام Pencil (الخربشة).
ios-tools-trait = خط
ios-tools-trait-entier = الخط كاملًا
ios-transcript-actives-pendant-enregistrements = مشغّلة أثناء التسجيلات
ios-transcript-aucun-enregistrement-transcrire = لا توجد تسجيلات لنسخها.
ios-transcript-desactives = متوقفة
ios-transcript-detection-automatique = اكتشاف تلقائي
ios-transcript-direct = مباشر
ios-transcript-ecoute = جارٍ الاستماع…
ios-transcript-interrompre = إيقاف مؤقت
ios-transcript-langue-parlee = اللغة المنطوقة
ios-transcript-modeles-sont-telecharges-fois-puis = تُنزَّل النماذج مرة واحدة، ثم يتم النسخ على الجهاز.
ios-transcript-moteur-local-indisponible-transcription-passe = المحرك المحلي غير متاح: يتم النسخ عبر الخادم.
ios-transcript-sous-titres-direct = ترجمة نصية مباشرة
ios-transcript-telecharger = تنزيل
ios-transcript-transcription-direct-interrompue = توقف النسخ المباشر.
ios-transcript-transcrire = نسخ
ios-transcript-utiliser-ce-modele = استخدام هذا النموذج
ios-billing-prix-indisponible = السعر غير متاح
ios-settings-indisponible = غير متاح
ios-learn-interrompu = (متوقف)
ios-learn-recherche-notes = (تم البحث في ملاحظاتك)

## Messages with arguments
ios-learn-note-created = تم إنشاء الملاحظة «{ $title }».
ios-calendar-ics-connected = تمت إضافة التقويم { $host }.
ios-files-unsupported = تنسيق غير مدعوم: { $name }
ios-files-not-a-note = { $name }: ليست ملاحظة
ios-features-preview = معاينة: { $name }
ios-features-find-none = «{ $query }»: لا توجد نتائج.
ios-features-find-count = «{ $query }»: { $count ->
    [zero] لا توجد نتائج
    [one] نتيجة واحدة
    [two] نتيجتان
    [few] { $count } نتائج
    [many] { $count } نتيجة
   *[other] { $count } نتيجة
}. ⌘G للتالي، ⇧⌘G للسابق.
ios-billing-renews = يتجدد تلقائيًا في { $date }
ios-billing-expires = ينتهي في { $date }
ios-billing-ends = ينتهي في { $date }
ios-billing-trial-ends = الفترة التجريبية: تنتهي في { $date } ({ $days } يوم)
ios-billing-payment-issue = حدّث طريقة الدفع قبل { $date }
ios-billing-failed = فشلت عملية الشراء ({ $error }).
ios-billing-welcome = مرحبًا بك في خطة { $plan }!
ios-billing-plan = خطة { $plan }
ios-billing-note-limit = حد الملاحظات · { $used }/{ $limit } ملاحظة
ios-billing-resets = ، يُعاد ضبطه في { $date }
ios-billing-ai-usage = استخدام الذكاء الاصطناعي · { $percent }%{ $reset }
ios-billing-current = { $price } · الخطة الحالية
ios-learn-quota = خطة { $plan } · { $badge }
ios-learn-deck = المجموعة «{ $name }»: { $count } بطاقة{ $added }
ios-learn-insert = إدراج «{ $kind }» في الملاحظة
ios-learn-quiz-progress = الاختبار · { $index }/{ $total }
ios-learn-score = النتيجة: { $percent }% ({ $correct } صحيحة، { $incorrect } خاطئة، { $skipped } متخطاة)
ios-learn-turns = { $count ->
    [zero] { $count } تبادل
    [one] تبادل واحد
    [two] تبادلان
    [few] { $count } تبادلات
    [many] { $count } تبادلًا
   *[other] { $count } تبادل
}
ios-library-folder-count = { $title }، { $count ->
    [zero] لا توجد ملاحظات
    [one] ملاحظة واحدة
    [two] ملاحظتان
    [few] { $count } ملاحظات
    [many] { $count } ملاحظة
   *[other] { $count } ملاحظة
}
ios-library-folder-delete-notes = { $count ->
    [zero] ستُنقل { $count } ملاحظة
    [one] ستُنقل ملاحظة واحدة
    [two] ستُنقل ملاحظتان
    [few] ستُنقل { $count } ملاحظات
    [many] ستُنقل { $count } ملاحظة
   *[other] ستُنقل { $count } ملاحظة
} إلى «المحذوفة مؤخرًا».
ios-transcript-speaker = المتحدث { $n }
ios-study-deck-stats = { $cards } بطاقة · { $new } جديدة · { $learning } قيد التعلّم · { $review } للمراجعة
ios-graph-range-prompt = { $label } (فارغ: تلقائي)
ios-graph-engine = المحرك: { $engine }
ios-calendar-in-minutes = بعد { $minutes } د
ios-calendar-upcoming = قريبًا · { $day }
ios-calendar-connecting = أكمل ربط { $provider } في نافذة تسجيل الدخول.
ios-calendar-connect-error = تعذر الربط ({ $reason }).
ios-calendar-ics-link = رابط ICS · { $host }
ios-calendar-last-update = آخر تحديث: { $time }
ios-calendar-parsing = جارٍ تحليل «{ $name }»…
ios-settings-about = Dowze Note { $version } — محرك PDF: { $engine }
ios-pages-page = الصفحة { $n }
ios-audio-recording-in = جارٍ التسجيل في «{ $note }»

## Shell logic (dowze-note-ios-core)
ios-a11y-touchez-deux-fois-activer-desactiver = اضغط مرتين للتشغيل أو الإيقاف.
ios-a11y-outil-actif-touchez-deux-fois = الأداة النشطة. اضغط مرتين لضبط نمطها.
ios-a11y-outil-actif = الأداة النشطة.
ios-a11y-touchez-deux-fois-choisir-cet = اضغط مرتين لاختيار هذه الأداة.
ios-a11y-note-sans-titre = ملاحظة بلا عنوان
ios-a11y-encre-noire = أسود الحبر
ios-a11y-ardoise = أردوازي
ios-a11y-sarcelle = أزرق مخضر
ios-a11y-bleu = أزرق
ios-a11y-violet = بنفسجي
ios-a11y-framboise = توتي
ios-a11y-rouge = أحمر
ios-a11y-orange = برتقالي
ios-a11y-jaune = أصفر
ios-a11y-vert = أخضر
ios-a11y-brun = بني
ios-a11y-blanc = أبيض
ios-bar-enregistrement = جارٍ التسجيل
ios-bar-pause = متوقف مؤقتًا
ios-bar-ecriture = جارٍ الحفظ…
ios-menu-appliquer-rognage = تطبيق القص
ios-menu-image-entiere = الصورة كاملة
ios-menu-annuler = إلغاء
ios-menu-coller = لصق
ios-menu-deverrouiller-page = إلغاء قفل الصفحة
ios-menu-couper = قص
ios-menu-copier = نسخ
ios-menu-dupliquer = تكرار
ios-menu-couleur = اللون
ios-menu-grouper = تجميع
ios-menu-degrouper = إلغاء التجميع
ios-menu-ordre = الترتيب
ios-menu-premier-plan = إحضار إلى الأمام
ios-menu-avancer = تقديم للأمام
ios-menu-reculer = إرجاع للخلف
ios-menu-arriere-plan = إرسال إلى الخلف
ios-menu-verrouiller = قفل
ios-menu-enregistrer-comme-autocollant = حفظ كملصق…
ios-menu-modifier-graphique = تعديل الرسم البياني…
ios-menu-convertir = تحويل
ios-menu-texte = إلى نص
ios-menu-formule-latex = إلى معادلة (LaTeX)
ios-menu-graphique = إلى رسم بياني
ios-menu-rogner = قص
ios-menu-pivoter-gauche = تدوير لليسار
ios-menu-pivoter-droite = تدوير لليمين
ios-menu-miroir-horizontal = قلب أفقي
ios-menu-miroir-vertical = قلب رأسي
ios-menu-supprimer = حذف
ios-export-note-encre-ntb = ملاحظة Dowze Note (.ntb)
ios-export-texte-enrichi-rtf = نص منسق (RTF)
ios-export-texte-brut = نص عادي
ios-export-images-png-pages = صور PNG (الصفحات)
ios-export-images-jpeg-pages = صور JPEG (الصفحات)
ios-graph-minimum-doit-etre-inferieur-maximum = يجب أن يكون الحد الأدنى أصغر من الحد الأقصى.
ios-graph-automatique = تلقائي
ios-graph-saisissez-expression-par-exemple-x = أدخل تعبيرًا، مثل x^2 أو sin(x).
ios-graph-deux-fonctions-plus-par-graphique = دالتان على الأكثر لكل رسم بياني.
ios-paywall-fonction-offre-superieure = ميزة في خطة أعلى
ios-paywall-cette-fonction-n-est-pas = هذه الميزة غير مضمّنة في خطتك.
ios-paywall-quota-atteint = تم بلوغ الحصة
ios-paywall-vous-avez-utilise-tout-quota = لقد استخدمت كامل حصة هذه الفترة.
ios-paywall-contactez-administrateur-votre-organisation = تواصل مع مسؤول مؤسستك.
ios-reminder-evenement = حدث
ios-reminder-commence-maintenant-touchez-enregistrer-prendre = يبدأ الآن — اضغط «تسجيل» لتدوين الملاحظات.
ios-reminder-commence-1-minute = يبدأ بعد دقيقة واحدة.
ios-shortcut-nouvelle-note = ملاحظة جديدة
ios-shortcut-nouvelle-note-depuis-modele = ملاحظة جديدة من قالب
ios-shortcut-nouvelle-fenetre = نافذة جديدة
ios-shortcut-reglages = الإعدادات
ios-shortcut-afficher-masquer-bibliotheque = إظهار المكتبة أو إخفاؤها
ios-shortcut-aide = المساعدة
ios-shortcut-rechercher = بحث
ios-shortcut-resultat-suivant = النتيجة التالية
ios-shortcut-resultat-precedent = النتيجة السابقة
ios-shortcut-dupliquer = تكرار
ios-shortcut-mettre-corbeille = نقل إلى سلة المهملات
ios-shortcut-annuler = تراجع
ios-shortcut-retablir = إعادة
ios-shortcut-imprimer = طباعة
ios-shortcut-partager = مشاركة
ios-shortcut-gestionnaire-pages = مدير الصفحات
ios-shortcut-selecteur-notes = مبدّل الملاحظات
ios-shortcut-mode-concentration = وضع التركيز
ios-shortcut-mode-nuit = الوضع الليلي
ios-shortcut-zoom-100 = تكبير 100%
ios-shortcut-zoom-avant = تكبير
ios-shortcut-zoom-arriere = تصغير
ios-shortcut-page-precedente = الصفحة السابقة
ios-shortcut-page-suivante = الصفحة التالية
ios-shortcut-vue-suivante = العرض التالي
ios-shortcut-vue-precedente = العرض السابق
ios-shortcut-zone-texte = مربع نص
ios-shortcut-photo = صورة فوتوغرافية
ios-shortcut-maths = رياضيات
ios-shortcut-graphe = رسم بياني
ios-shortcut-audio-10-s = الصوت −10 ث
ios-shortcut-audio-10-s-2 = الصوت +10 ث
ios-shortcut-enregistrer = تسجيل
ios-shortcut-fermer = إغلاق
ios-shortcut-copier = نسخ
ios-shortcut-couper = قص
ios-shortcut-coller = لصق
ios-shortcut-tout-selectionner = تحديد الكل
ios-shortcut-supprimer-selection = حذف التحديد
ios-shortcut-gras = غامق
ios-shortcut-italique = مائل
ios-shortcut-souligne = تسطير
ios-shortcut-augmenter-retrait = زيادة المسافة البادئة
ios-shortcut-diminuer-retrait = تقليل المسافة البادئة
ios-shortcut-terminer-saisie = إنهاء التحرير
ios-shortcut-supprimer = حذف
ios-shortcut-outil-1 = الأداة 1
ios-shortcut-outil-2 = الأداة 2
ios-shortcut-outil-3 = الأداة 3
ios-shortcut-outil-4 = الأداة 4
ios-shortcut-outil-5 = الأداة 5
ios-shortcut-outil-6 = الأداة 6
ios-shortcut-outil-7 = الأداة 7
ios-shortcut-outil-8 = الأداة 8
ios-shortcut-outil-9 = الأداة 9
ios-store-transaction-sans-identifiant = معاملة بلا معرّف
ios-store-achat-refuse-par-app-store = رفض App Store عملية الشراء
ios-study-revoir = مجددًا
ios-study-difficile = صعب
ios-study-bien = جيد
ios-study-facile = سهل
ios-sync-adresse-doit-commencer-par-ws = يجب أن يبدأ العنوان بـ ws:// أو wss://
ios-sync-adresse-incomplete = عنوان غير مكتمل
ios-sync-desactivee-vos-notes-restent-cet = متوقفة — تبقى ملاحظاتك على هذا الجهاز.
ios-transcript-file-attente = في قائمة الانتظار
ios-transcript-chargement-modele = جارٍ تحميل النموذج…
ios-transcript-prete = جاهز
ios-transcript-aucune-parole-detectee = لم يُكتشف أي كلام
ios-transcript-echec = فشل
ios-transcript-annulee = تم الإلغاء
ios-transcript-pas-encore-transcrit = لم يُنسخ بعد
ios-transcript-model-ready = جاهز
ios-transcript-model-failed = فشل
ios-transcript-model-to-download = للتنزيل

## Shell logic: messages with arguments
ios-paywall-note-limit-title = تم بلوغ حد الملاحظات
ios-paywall-note-limit = تسمح خطتك بـ { $limit } ملاحظة.
ios-paywall-recover-title = تتعذر الاستعادة
ios-paywall-recover = تسمح خطتك بـ { $limit } ملاحظة: أفرغ بعض المساحة أو غيّر خطتك.
ios-paywall-history-title = سجل محدود
ios-paywall-history = تحتفظ خطتك بسجل { $days } يومًا.
ios-paywall-cards-title = حد البطاقات
ios-paywall-cards = يمكنك استيراد { $remaining } بطاقة إضافية.
ios-reminder-starts-in = يبدأ بعد { $minutes } دقيقة.
ios-transcript-downloading-model = جارٍ تنزيل النموذج… { $pct }%
ios-transcript-transcribing = جارٍ النسخ… { $pct }%
ios-transcript-failed-reason = فشل: { $error }
ios-transcript-model-paused = متوقف مؤقتًا عند { $pct }%
ios-transcript-model-downloading = جارٍ التنزيل… { $pct }%
ios-transcript-model-line = { $id } — { $size } ميغابايت، { $state }
ios-a11y-page-zoom = الصفحة { $page } من { $pages }، التكبير { $zoom }%
ios-a11y-favorite = مفضلة
ios-a11y-color-hex = اللون #{ $hex }
ios-sync-pending = { $count ->
    [zero] لا توجد تغييرات معلّقة
    [one] تغيير واحد معلّق
    [two] تغييران معلّقان
    [few] { $count } تغييرات معلّقة
    [many] { $count } تغييرًا معلّقًا
   *[other] { $count } تغيير معلّق
}
ios-sync-peers = { $count ->
    [zero] لا توجد أجهزة متصلة
    [one] جهاز واحد متصل
    [two] جهازان متصلان
    [few] { $count } أجهزة متصلة
    [many] { $count } جهازًا متصلًا
   *[other] { $count } جهاز متصل
}
ios-graph-two-numbers = «{ $input }»: يُتوقع رقمان، مثل −10، 10

## واجهة الويب (apps/dowze-note-web)، مفاتيح `web-<module>-…`؛ أُضيفت في 14 نوفمبر 2026.

# web : account
web-account-connexion-impossible = فشل تسجيل الدخول
web-account-lien-ne-correspond-demande = لا يطابق هذا الرابط طلب تسجيل دخول من هذا المتصفح.
web-account-connecte-bibliotheque-compte-arrive = تم تسجيل الدخول إلى { $server } ({ $email }): تصل مكتبة حسابك عبر المزامنة.
web-account-jeton-absent = الرمز المميز مفقود
web-account-appareil-non-enregistre = الجهاز غير مسجّل
web-account-deconnecte-notes-restent-cet = تم تسجيل الخروج: تبقى ملاحظاتك على هذا الجهاز.

# web : audio
web-audio-audio-non-disponible-version = الصوت غير متاح في هذا الإصدار.
web-audio-enregistrement-impossible = فشل التسجيل
web-audio-micro-indisponible = الميكروفون غير متاح: { $e }
web-audio-audio = الصوت
web-audio-enregistrement-cours-autre-note = هناك تسجيل قيد التقدم في ملاحظة أخرى
web-audio-depart = يبدأ خلال { $countdown }
web-audio-reprendre-enregistrement = استئناف التسجيل
web-audio-mettre-enregistrement-pause = إيقاف التسجيل مؤقتًا
web-audio-arreter = إيقاف
web-audio-reculer-10-secondes = رجوع 10 ثوانٍ
web-audio-pause = إيقاف مؤقت
web-audio-lire = تشغيل
web-audio-avancer-10-secondes = تقديم 10 ثوانٍ
web-audio-position-lecture = موضع التشغيل
web-audio-vitesse-lecture = سرعة التشغيل
web-audio-pendant-lecture-encre-ecrite = أثناء التشغيل، يُعتَّم الحبر المكتوب لاحقًا أو يُخفى
web-audio-encre-venir-masquee = الحبر القادم مخفي
web-audio-encre-venir-attenuee = الحبر القادم معتَّم
web-audio-enregistrements = التسجيلات
web-audio-nouvel-enregistrement = تسجيل جديد
web-audio-lire-2 = تشغيل { $name }
web-audio-nom-enregistrement = اسم التسجيل
web-audio-exporter-ogg = تصدير (Ogg)
web-audio-exporter-ogg-2 = تصدير { $name } بصيغة Ogg
web-audio-exporter-wav = تصدير (WAV)
web-audio-exporter-wav-2 = تصدير { $name } بصيغة WAV
web-audio-transcrire = نسخ
web-audio-transcrire-2 = نسخ { $name }
web-audio-supprimer = حذف { $name }

# web : billing
web-billing-contactez-administrateur-organisation = تواصل مع مسؤول مؤسستك.
web-billing-fonction-desactivee-organisation = عطّلت مؤسستك هذه الميزة.
web-billing-limite-notes-atteinte = تم بلوغ حد الملاحظات
web-billing-offre-permet-notes-vous =
    تتيح خطتك { $limit ->
        [zero] { $limit } ملاحظة
        [one] ملاحظة واحدة
        [two] ملاحظتين
        [few] { $limit } ملاحظات
        [many] { $limit } ملاحظة
       *[other] { $limit } ملاحظة
    }: لا يزال بإمكانك إنشاء { $allowed }.
web-billing-offre-permet-notes-passez =
    تتيح خطتك { $limit ->
        [zero] { $limit } ملاحظة
        [one] ملاحظة واحدة
        [two] ملاحظتين
        [few] { $limit } ملاحظات
        [many] { $limit } ملاحظة
       *[other] { $limit } ملاحظة
    }. قم بالترقية لإنشاء المزيد.
web-billing-restauration-impossible = فشلت الاستعادة
web-billing-offre-permet-notes =
    تتيح خطتك { $limit ->
        [zero] { $limit } ملاحظة
        [one] ملاحظة واحدة
        [two] ملاحظتين
        [few] { $limit } ملاحظات
        [many] { $limit } ملاحظة
       *[other] { $limit } ملاحظة
    }.
web-billing-fonction-offre-superieure = ميزة في خطة أعلى
web-billing-chat-avec-notes-fait = الدردشة مع ملاحظاتك جزء من الخطة الأعلى.
web-billing-syntheses-ia-font-partie = ملخصات الذكاء الاصطناعي جزء من الخطة الأعلى.
web-billing-quiz-fiches-ia-font = الاختبارات والبطاقات التعليمية بالذكاء الاصطناعي جزء من الخطة الأعلى.
web-billing-transcription-fait-partie-offre = النسخ جزء من الخطة الأعلى.
web-billing-conversion-maths-fait-partie = تحويل الرياضيات جزء من الخطة الأعلى.
web-billing-fonction-fait-partie-offre = هذه الميزة ({ $c }) جزء من الخطة الأعلى.
web-billing-quota-atteint = تم بلوغ الحصة
web-billing-vous-avez-utilise-tout = لقد استهلكت كامل حصة الخطة المجانية.
web-billing-quota-se-reinitialise = تتجدد حصتك في { $v0 }.
web-billing-quota-epuise-periode = استُنفدت حصتك لهذه الفترة.
web-billing-historique-limite = سجل محدود
web-billing-offre-garde-jours-historique =
    تحتفظ خطتك بالسجل لمدة { $unlocked_days ->
        [zero] { $unlocked_days } يوم
        [one] يوم واحد
        [two] يومين
        [few] { $unlocked_days } أيام
        [many] { $unlocked_days } يومًا
       *[other] { $unlocked_days } يوم
    }.
web-billing-limite-cartes = حد البطاقات
web-billing-vous-pouvez-encore-importer =
    لا يزال بإمكانك استيراد { $remaining ->
        [zero] { $remaining } بطاقة
        [one] بطاقة واحدة
        [two] بطاقتين
        [few] { $remaining } بطاقات
        [many] { $remaining } بطاقة
       *[other] { $remaining } بطاقة
    }.
web-billing-fermer = إغلاق
web-billing-organisation-gere-abonnement-contactez = تدير مؤسستك اشتراكك: تواصل مع مسؤولها.
web-billing-compris = فهمت
web-billing-passer = الترقية إلى { $plan }
web-billing-voir-offres = عرض الخطط
web-billing-renouvellement-automatique = تتجدد تلقائيًا في { $v0 }
web-billing-expire = تنتهي صلاحيتها في { $v0 }
web-billing-se-termine = تنتهي في { $v0 }
web-billing-essai-se-termine-j = الفترة التجريبية: تنتهي في { $v0 } ({ $days_left } ي)
web-billing-paiement-refuse-mettez-jour = تم رفض الدفع: حدّث طريقة الدفع قبل { $v0 }
web-billing-ouverture-paiement = جارٍ فتح صفحة الدفع…
web-billing-activation-abonnement = جارٍ تفعيل اشتراكك…
web-billing-paiement-attente = الدفع قيد الانتظار
web-billing-achat-impossible = فشل الشراء ({ $error })
web-billing-abonnement-actif-merci = اشتراك { $plan } نشط. شكرًا لك!
web-billing-abonnement = الاشتراك
web-billing-payant = مدفوع
web-billing-gerer-abonnement = إدارة الاشتراك
web-billing-utilisation-ia = استخدام الذكاء الاصطناعي · { $percent } %
web-billing-code-cadeau-ou-promotionnel = رمز هدية أو رمز ترويجي
web-billing-utiliser = استرداد
web-billing-actualiser = تحديث

# web : calendar
web-calendar-calendrier-synchronise = تمت مزامنة التقويم.
web-calendar-synchronisation-calendrier-impossible = فشلت مزامنة التقويم.
web-calendar-deconnexion-impossible-reessayez = فشل قطع الاتصال: حاول مرة أخرى.
web-calendar-lien-calendrier-refuse = تم رفض رابط التقويم ({ $v0 }).
web-calendar-calendrier-ajoute = تمت إضافة التقويم { $v0 }.
web-calendar-connexion-calendrier-impossible = فشل ربط التقويم.
web-calendar-pensez-aussi-retirer-acces = تذكّر أيضًا إزالة وصول Dowze Note من حساب Microsoft الخاص بك.
web-calendar-min-ouvrez-encre-prendre = خلال { $minutes_until_start } د · افتح Dowze Note لتدوين الملاحظات
web-calendar-maintenant-ouvrez-encre-prendre = الآن · افتح Dowze Note لتدوين الملاحظات
web-calendar-commande-illisible = أمر غير مقروء: { $e }
web-calendar-toute-journee = طوال اليوم
web-calendar-cours = جارٍ الآن
web-calendar-bientot = قريبًا
web-calendar-termine = انتهى
web-calendar-ouvrir-note = فتح الملاحظة
web-calendar-enregistrer = تسجيل
web-calendar-prendre-notes = تدوين الملاحظات
web-calendar-rejoindre = انضمام
web-calendar-rappel-active = التذكير مفعّل
web-calendar-rappel-desactive = التذكير متوقف
web-calendar-rappel-avant-evenement = تذكير قبل الحدث
web-calendar-venir = القادمة
web-calendar-calendrier = التقويم
web-calendar-connectez-calendrier-retrouver-cours = اربط تقويمك لترى مقرراتك واجتماعاتك هنا، مع ملاحظة جاهزة لكل منها.
web-calendar-connecter-calendrier = ربط تقويم
web-calendar-je-ai-calendrier = ليس لدي تقويم
web-calendar-ajoutez-cours-main-ou = أضف مقرراتك يدويًا أو استورد خطة مقرر من التقويم.
web-calendar-chargement-evenements = جارٍ تحميل الأحداث…
web-calendar-encre-acces-agenda-reconnectez = لا يمكن لـ Dowze Note الوصول إلى تقويمك: أعد ربطه واسمح بالقراءة.
web-calendar-connexion-calendrier-expire = انتهت صلاحية ربط التقويم.
web-calendar-reconnecter = إعادة الربط
web-calendar-evenements-indisponibles = الأحداث غير متاحة.
web-calendar-reessayer = حاول مرة أخرى
web-calendar-rien-prevu-prochains-jours = لا شيء مخطط في الأيام القليلة القادمة.
web-calendar-min = خلال { $minutes_until_start } د
web-calendar-maintenant = الآن
web-calendar-rappel = تذكير
web-calendar-ignorer-rappel = تجاهل التذكير
web-calendar-demandez-accord-participants-avant = اطلب موافقة المشاركين قبل التسجيل.
web-calendar-ne-plus-prevenir = لا تذكّرني مرة أخرى
web-calendar-recevoir-aussi-notification-systeme = تلقي إشعار نظام أيضًا
web-calendar-synchronisation = جارٍ المزامنة…
web-calendar-synchroniser = مزامنة
web-calendar-journee = اليوم
web-calendar-jour-precedent = اليوم السابق
web-calendar-jour-suivant = اليوم التالي
web-calendar-plus-evenements-aujourd-hui = لا مزيد من الأحداث اليوم.
web-calendar-aucun-evenement-jour = لا توجد أحداث في ذلك اليوم.
web-calendar-sources-evenements = المصادر والأحداث
web-calendar-sources = المصادر
web-calendar-connectez-vous-compte-encre = سجّل الدخول إلى حساب Dowze Note (الإعدادات ← الحساب) لربط تقويم Google أو Outlook.
web-calendar-deconnecter = فصل
web-calendar-connexion = جارٍ الاتصال…
web-calendar-acces-agenda-refuse = تم رفض الوصول إلى التقويم.
web-calendar-connexion-impossible = فشل الاتصال.
web-calendar-google-agenda = تقويم Google
web-calendar-outlook = Outlook
web-calendar-retirer = إزالة
web-calendar-lien-calendrier-ics = رابط تقويم ICS
web-calendar-ajouter = إضافة
web-calendar-ajouter-evenement = إضافة حدث
web-calendar-nom-cours-reunion = الاسم (مقرر، اجتماع…)
web-calendar-nom-evenement = اسم الحدث
web-calendar-date = التاريخ
web-calendar-heure = الوقت
web-calendar-chaque-semaine = {" "}كل أسبوع
web-calendar-syllabus = خطة المقرر
web-calendar-analyse-syllabus = جارٍ تحليل خطة المقرر…
web-calendar-ajout-cours = جارٍ إضافة المقرر…
web-calendar-echec-analyse-syllabus = فشل تحليل خطة المقرر
web-calendar-importez-syllabus-cours-pdf = استورد خطة مقرر (PDF): يقترح Dowze Note الحصص والامتحانات لإضافتها.
web-calendar-importer-syllabus = استيراد خطة مقرر…
web-calendar-cours-2 = المقررات
web-calendar-exporter-seances-ics = تصدير الحصص (ICS)
web-calendar-nom-cours = اسم المقرر
web-calendar-ajouter-cours = إضافة المقرر
web-calendar-annuler = إلغاء

# web : canvas
web-canvas-surface-non-configurable = تتعذر تهيئة السطح

# web : capture
web-capture-webaudio-indisponible = WebAudio غير متاح

# web : core
web-core-identifiant-invalide = معرّف غير صالح
web-core-ouverture-impossible = يتعذر الفتح
web-core-encre-ouverte-ecriture-autre = Dowze Note مفتوح للتحرير في علامة تبويب أخرى.
web-core-creation-impossible = يتعذر الإنشاء
web-core-note-placee-supprimees-recemment = نُقلت الملاحظة إلى المحذوفة مؤخرًا.
web-core-notes-placees-supprimees-recemment =
    نُقلت { $n ->
        [zero] { $n } ملاحظة
        [one] ملاحظة واحدة
        [two] ملاحظتان
        [few] { $n } ملاحظات
        [many] { $n } ملاحظة
       *[other] { $n } ملاحظة
    } إلى المحذوفة مؤخرًا.
web-core-suppression-impossible = يتعذر الحذف

# web : io
web-io-import = جارٍ استيراد «{ $name }» ({ $v1 }/{ $n })…
web-io-import-2 = جارٍ استيراد «{ $name }»…
web-io-import-incomplet = الاستيراد غير مكتمل
web-io-importe = تم الاستيراد: { $v0 }
web-io-fichiers-importes =
    تم استيراد { $len ->
        [zero] { $len } ملف
        [one] ملف واحد
        [two] ملفين
        [few] { $len } ملفات
        [many] { $len } ملفًا
       *[other] { $len } ملف
    }.
web-io-documents-ne-peuvent-encore = لا يمكن وضع المستندات على سبورة بيضاء بعد؛ استوردها في ملاحظة جديدة
web-io-pages-ajoutees =
    { $name } (تمت إضافة { $n ->
        [zero] { $n } صفحة
        [one] صفحة واحدة
        [two] صفحتين
        [few] { $n } صفحات
        [many] { $n } صفحة
       *[other] { $n } صفحة
    })
web-io-note-ios-illisible = ملاحظة iOS غير مقروءة: { $e }
web-io-image-illisible-png-jpeg = صورة غير مقروءة (PNG أو JPEG أو GIF أو WebP)
web-io-aucune-note-ouverte = لا توجد ملاحظة مفتوحة
web-io-format-non-pris-charge = تنسيق غير مدعوم (PDF، صور، ‎.ntb، ‎.note)
web-io-files = الملفات
web-io-note = ملاحظة
web-io-format-non-pris-charge-2 = تنسيق غير مدعوم
web-io-export = جارٍ التصدير…
web-io-exporte = تم التصدير: { $v0 }
web-io-fichiers-exportes =
    تم تصدير { $n ->
        [zero] { $n } ملف
        [one] ملف واحد
        [two] ملفين
        [few] { $n } ملفات
        [many] { $n } ملفًا
       *[other] { $n } ملف
    }
web-io-export-impossible = فشل التصدير
web-io-note-exportee = تم تصدير الملاحظة.
web-io-notes-exportees =
    تم تصدير { $len ->
        [zero] { $len } ملاحظة
        [one] ملاحظة واحدة
        [two] ملاحظتين
        [few] { $len } ملاحظات
        [many] { $len } ملاحظة
       *[other] { $len } ملاحظة
    }.
web-io-export-incomplet = التصدير غير مكتمل
web-io-impression-impossible = تتعذر الطباعة
web-io-archive-bibliotheque = أرشيف المكتبة…
web-io-archive-exportee-ko = تم تصدير الأرشيف ({ $v0 } ك.ب)
web-io-archive-impossible = فشل الأرشفة
web-io-restauration = جارٍ الاستعادة…
web-io-bibliotheque-restauree-note-deja =
    تمت استعادة المكتبة: { $restored ->
        [zero] { $restored } ملاحظة
        [one] ملاحظة واحدة
        [two] ملاحظتان
        [few] { $restored } ملاحظات
        [many] { $restored } ملاحظة
       *[other] { $restored } ملاحظة
    }، و{ $skipped } موجودة مسبقًا

# web : learn
web-learn-note-ouverte = تم فتح الملاحظة
web-learn-note-inconnue = ملاحظة غير معروفة
web-learn-enregistrement-demarre = بدأ التسجيل
web-learn-learn-ouvert = تم فتح Learn
web-learn-outil-indisponible-web = الأداة { $other } غير متاحة على الويب
web-learn-note-creee-elle-arrive = تم إنشاء الملاحظة «{ $title }»: ستصل عبر المزامنة.
web-learn-aucun-resultat-inserer = لا توجد نتيجة لإدراجها.
web-learn-note-change-depuis-demande = تغيّرت الملاحظة منذ الطلب: شغّل «أكمل ملاحظاتي» مرة أخرى.
web-learn-regenerer = إعادة الإنشاء
web-learn-generer = إنشاء
web-learn-ajoute-note = تمت الإضافة إلى الملاحظة.
web-learn-inserer-note = إدراج في الملاحظة
web-learn-bonnes-reponses-erreurs-passees = { $correct } صحيحة، { $incorrect } خاطئة، { $skipped } متخطاة.
web-learn-recommencer = البدء من جديد
web-learn-question = السؤال { $v0 } من { $total }
web-learn-precedente = السابق
web-learn-passer = تخطٍ
web-learn-explication = جارٍ الشرح…
web-learn-terminer = إنهاء
web-learn-suivante = التالي
web-learn-quiz-choix-multiples-contenu = اختبار متعدد الخيارات حول محتوى الملاحظة.
web-learn-nouveau-quiz = اختبار جديد
web-learn-creer-quiz = إنشاء اختبار
web-learn-commencer-questions =
    ابدأ ({ $n ->
        [zero] { $n } سؤال
        [one] سؤال واحد
        [two] سؤالان
        [few] { $n } أسئلة
        [many] { $n } سؤالًا
       *[other] { $n } سؤال
    })
web-learn-portee-discussion = نطاق المحادثة
web-learn-note = هذه الملاحظة
web-learn-toutes-notes = كل الملاحظات
web-learn-discussions-precedentes = المحادثات السابقة
web-learn-discussions = المحادثات…
web-learn-historique = السجل
web-learn-posez-question-notes-assistant = اطرح سؤالًا عن ملاحظاتك: يستشهد المساعد بالملاحظات التي يستخدمها ويطلب موافقتك قبل أي إجراء.
web-learn-recherche-notes = جارٍ البحث في ملاحظاتك
web-learn-autoriser = السماح
web-learn-refuser = رفض
web-learn-note-citee = ملاحظة مستشهد بها
web-learn-quota-messages-atteint = تم بلوغ حصة الرسائل
web-learn-question-2 = سؤالك…
web-learn-message = الرسالة
web-learn-envoyer = إرسال
web-learn-learn = Learn
web-learn-utilisation-ia = استخدام الذكاء الاصطناعي
web-learn-fermer-learn = إغلاق Learn
web-learn-chargement-learn = جارٍ تحميل Learn…
web-learn-learn-chat-passent-serveur = يمر Learn والمحادثة عبر خادم Dowze Note: سجّل الدخول (الإعدادات ← الحساب).
web-learn-se-connecter = تسجيل الدخول
web-learn-synthese = الملخص
web-learn-quiz = اختبار
web-learn-fiches = البطاقات التعليمية
web-learn-chat = المحادثة
web-learn-points-cles = النقاط الرئيسية
web-learn-actions = المهام المطلوبة
web-learn-completer-mes-notes = أكمل ملاحظاتي
web-learn-fiches-question-reponse-tirees = بطاقات سؤال / جواب مستخلصة من الملاحظة، تُضاف إلى بطاقاتها التعليمية.
web-learn-fiches-2 =
    { $card_count ->
        [zero] { $card_count } بطاقة تعليمية
        [one] بطاقة تعليمية واحدة
        [two] بطاقتان تعليميتان
        [few] { $card_count } بطاقات تعليمية
        [many] { $card_count } بطاقة تعليمية
       *[other] { $card_count } بطاقة تعليمية
    } في «{ $deck_name }»
web-learn-cours-synchronisation = {" "}(جارٍ المزامنة)
web-learn-reviser = مراجعة
web-learn-creer-fiches = إنشاء بطاقات تعليمية

# web : pdfimport
web-pdfimport-pdf-illisible = ملف PDF غير مقروء: { $e }
web-pdfimport-pdf-illisible-aucune-page = ملف PDF غير مقروء: لا توجد صفحات
web-pdfimport-modele-inconnu = قالب غير معروف
web-pdfimport-modele-vide = قالب فارغ
web-pdfimport-page-inconnue = صفحة غير معروفة
web-pdfimport-pages-ajoutees =
    تمت إضافة { $n ->
        [zero] { $n } صفحة
        [one] صفحة واحدة
        [two] صفحتين
        [few] { $n } صفحات
        [many] { $n } صفحة
       *[other] { $n } صفحة
    } ({ $file_name }).
web-pdfimport-insertion-impossible = فشل الإدراج: { $e }

# web : pdfworker
web-pdfworker-worker-pdf-indisponible = عامل PDF غير متاح
web-pdfworker-worker-pdf-interrompu = توقف عامل PDF
web-pdfworker-apercu-vide = معاينة فارغة
web-pdfworker-stockage-indisponible = التخزين غير متاح
web-pdfworker-document-pdf-absent = مستند PDF مفقود
web-pdfworker-page-vide = صفحة فارغة

# web : persist
web-persist-echec-requete-indexeddb = فشل طلب IndexedDB
web-persist-transaction-indexeddb-echec = فشلت معاملة IndexedDB
web-persist-transaction-indexeddb-annulee-quota = أُلغيت معاملة IndexedDB (الحصة؟)
web-persist-indexeddb-indisponible = IndexedDB غير متاح

# web : present
web-present-presentation-impossible = يتعذر العرض
web-present-navigateur-bloque-fenetre-presentation = حظر المتصفح نافذة العرض (النوافذ المنبثقة).
web-present-presentation-deplacez-fenetre-autre = العرض: انقل النافذة إلى الشاشة الأخرى (Esc للإيقاف).
web-present-presentation-autre-ecran-echap = جارٍ العرض على الشاشة الأخرى (Esc للإيقاف).
web-present-presentation-seul-ecran-detecte = العرض: تم اكتشاف شاشة واحدة فقط؛ تبقى النافذة هنا.
web-present-document = لا يوجد مستند
web-present-encre-presentation = Dowze Note — عرض تقديمي
web-present-body = لا يوجد body

# web : recognize
web-recognize-worker-reconnaissance-indisponible = عامل التعرّف غير متاح
web-recognize-worker-interrompu = توقف العامل
web-recognize-formule-non-lue = لم تُقرأ المعادلة
web-recognize-selection-ne-contient-ecriture = لا يحتوي التحديد على كتابة يدوية
web-recognize-conversion-maths-serveur-connectez = تحويل الرياضيات عبر الخادم: سجّل الدخول (الإعدادات ← الحساب)، أو فعّل النموذج المحلي (الإعدادات ← الكتابة اليدوية والرسم).
web-recognize-conversion-impossible = فشل التحويل
web-recognize-rien-ete-reconnu = لم يتم التعرّف على أي شيء
web-recognize-ecriture-convertie-texte = تم تحويل الكتابة اليدوية إلى نص.
web-recognize-formule-convertie-latex-modifiable = تم تحويل المعادلة (LaTeX قابل للتعديل).
web-recognize-graphique-cree = تم إنشاء الرسم البياني.
web-recognize-texte-reconnu-page-il =
    تم التعرّف على النص في { $n ->
        [zero] { $n } صفحة
        [one] صفحة واحدة
        [two] صفحتين
        [few] { $n } صفحات
        [many] { $n } صفحة
       *[other] { $n } صفحة
    }: أصبح الآن قابلًا للبحث.
web-recognize-image-absente = الصورة مفقودة
web-recognize-reconnaissance-ecriture = التعرّف على الكتابة اليدوية
web-recognize-convertir-ecriture-texte-chercher = حوّل الكتابة اليدوية إلى نص، وابحث في الكتابة اليدوية وملفات PDF الممسوحة ضوئيًا. تعمل نماذج PP-OCRv5 المفتوحة في المتصفح (≈ 21 م.ب، تُنزَّل مرة واحدة).
web-recognize-langue-ecriture = لغة الكتابة اليدوية
web-recognize-recherche-ecriture = البحث في الكتابة اليدوية
web-recognize-pages-reconnues-repos-fois = يتم التعرّف على الصفحات عند الخمول، واحدة تلو الأخرى.
web-recognize-modeles-presents-cet-appareil = النماذج موجودة على هذا الجهاز.
web-recognize-modele-ecriture-present-detecteur = نموذج الكتابة اليدوية موجود؛ لا يزال الكاشف (OCR) بحاجة إلى التنزيل.
web-recognize-modeles-non-telecharges = لم يتم تنزيل النماذج.
web-recognize-telechargement-mo-fichiers =
    جارٍ التنزيل… { $v0 } م.ب ({ $files ->
        [zero] { $files } ملف
        [one] ملف واحد
        [two] ملفان
        [few] { $files } ملفات
        [many] { $files } ملفًا
       *[other] { $files } ملف
    })
web-recognize-telechargement-impossible = فشل التنزيل: { $e }
web-recognize-telecharger-21-mo = تنزيل (≈ 21 م.ب)
web-recognize-conversion-maths-appareil = تحويل الرياضيات على الجهاز
web-recognize-modele-pix2text-120-mo = نموذج Pix2Text (≈ 120 م.ب). وإلا فسيقرأ خادم Dowze Note المعادلة (يلزم حساب).
web-recognize-modele-maths-indisponible = نموذج الرياضيات غير متاح: { $e }
web-recognize-telechargement-modele-reconnaissance-mo = جارٍ تنزيل نموذج التعرّف… { $v0 } م.ب
web-recognize-reconnaissance = جارٍ التعرّف…
web-recognize-bornes-ecrivez-min-max = الحدود «{ $s }»: اكتب «min ; max»
web-recognize-ecrivez-moins-fonction-exemple = اكتب دالة واحدة على الأقل (مثل «x^2» أو «y = sin x»).
web-recognize-deux-fonctions-plus = دالتان كحد أقصى.
web-recognize-modifier-graphique = تعديل الرسم البياني
web-recognize-graphique = رسم بياني
web-recognize-fonction = الدالة
web-recognize-seconde-fonction-facultative = الدالة الثانية (اختيارية)
web-recognize-g-x-sin-x = g(x) = sin x
web-recognize-quadrillage = {" "}الشبكة
web-recognize-points-remarquables = {" "}النقاط الرئيسية
web-recognize-graduations = {" "}تدريجات π
web-recognize-placer = وضع

# web : services
web-services-services-indisponibles-module-non = الخدمات غير متاحة (لم يتم تحميل الوحدة).
web-services-module-services-non-charge = لم يتم تحميل وحدة الخدمات

# web : text
web-text-occupe = مشغول
web-text-lien-non-pris-charge = الرابط غير مدعوم.

# web : transcribe
web-transcribe-aucune-parole-detectee = لم يتم اكتشاف أي كلام
web-transcribe-audio-illisible-serveur = الصوت غير مقروء من قبل الخادم
web-transcribe-quota-transcription-epuise = استُنفدت حصة النسخ
web-transcribe-serveur-pu-transcrire-cet = تعذر على الخادم نسخ هذا التسجيل
web-transcribe-serveur-occupe-reessayez-plus = الخادم مشغول: حاول مرة أخرى لاحقًا
web-transcribe-echec-transcription = فشل النسخ
web-transcribe-echec-transcription-2 = فشل النسخ ({ $c })
web-transcribe-serveur-injoignable = يتعذر الوصول إلى الخادم
web-transcribe-note-absente-serveur-attendez = الملاحظة ليست على الخادم بعد: انتظر حتى تنتهي المزامنة
web-transcribe-erreur-serveur = خطأ في الخادم ({ $status })
web-transcribe-connectez-vous-compte-encre = سجّل الدخول إلى حساب Dowze Note (الإعدادات ← الحساب) للنسخ عبر الخادم.
web-transcribe-audio-enregistrement-introuvable-cet = لم يتم العثور على صوت التسجيل على هذا الجهاز.
web-transcribe-compte-deconnecte = تم تسجيل الخروج من الحساب
web-transcribe-reponse-serveur-illisible = استجابة خادم غير مقروءة
web-transcribe-delai-depasse = انتهت المهلة
web-transcribe-transcription-terminee-aucune-parole = انتهى النسخ: لم يتم اكتشاف أي كلام.
web-transcribe-transcription-terminee-segments =
    انتهى النسخ ({ $n ->
        [zero] { $n } مقطع
        [one] مقطع واحد
        [two] مقطعان
        [few] { $n } مقاطع
        [many] { $n } مقطعًا
       *[other] { $n } مقطع
    }).
web-transcribe-transcription-copiee = تم نسخ النص المنسوخ.
web-transcribe-transcriptions = النصوص المنسوخة
web-transcribe-transcription = النص المنسوخ
web-transcribe-langue-transcription = لغة النسخ
web-transcribe-copier-toute-transcription = نسخ النص المنسوخ بالكامل
web-transcribe-rechercher-transcription = البحث في النص المنسوخ
web-transcribe-resultats = النتائج
web-transcribe-aucun-passage-trouve = لم يتم العثور على أي مقطع
web-transcribe-file-serveur = في قائمة الانتظار على الخادم…
web-transcribe-transcription-cours = جارٍ النسخ…
web-transcribe-lire-partir = التشغيل من { $time_label }

# web : dialogs
web-dialogs-supprimer-definitivement-note = هل تريد حذف هذه الملاحظة نهائيًا؟
web-dialogs-supprimer-definitivement-notes =
    هل تريد حذف { $len ->
        [zero] { $len } ملاحظة
        [one] ملاحظة واحدة
        [two] ملاحظتين
        [few] { $len } ملاحظات
        [many] { $len } ملاحظة
       *[other] { $len } ملاحظة
    } نهائيًا؟
web-dialogs-action-definitive-note-fichiers = لا يمكن التراجع عن ذلك: ستُمحى الملاحظة وملفاتها من هذا الجهاز.
web-dialogs-supprimer-definitivement = حذف نهائيًا
web-dialogs-supprimee-definitivement = تم الحذف نهائيًا.
web-dialogs-supprimer = هل تريد حذف «{ $title }»؟
web-dialogs-sous-dossiers-sont-supprimes =
    ستُحذف مجلداته الفرعية وستنتقل { $n ->
        [zero] { $n } ملاحظة
        [one] ملاحظة واحدة
        [two] ملاحظتان
        [few] { $n } ملاحظات
        [many] { $n } ملاحظة
       *[other] { $n } ملاحظة
    } إلى المحذوفة مؤخرًا (30 يومًا).
web-dialogs-dossier-sous-dossiers-sont = سيُحذف المجلد ومجلداته الفرعية.
web-dialogs-supprimer-2 = حذف
web-dialogs-vider-supprimees-recemment = هل تريد إفراغ المحذوفة مؤخرًا؟
web-dialogs-toutes-notes-corbeille-seront = ستُمحى كل الملاحظات في سلة المهملات نهائيًا من هذا الجهاز.
web-dialogs-vider = إفراغ
web-dialogs-corbeille-videe = تم إفراغ سلة المهملات.
web-dialogs-passer-disposition-paginee = هل تريد التبديل إلى التخطيط بصفحات؟
web-dialogs-contenu-suit-marges-limites = يتبع المحتوى هوامش الصفحات وحدودها. يُخفى ما يقع خارجها، لكن لا يضيع شيء.
web-dialogs-continuer-paginee = المتابعة بصفحات
web-dialogs-disposition-paginee-appliquee = تم تطبيق التخطيط بصفحات.
web-dialogs-passer-disposition-sans-pages = هل تريد التبديل إلى التخطيط بلا صفحات؟
web-dialogs-plus-limites-page-contenu = لا مزيد من حدود الصفحات: قد يُعاد ترتيب المحتوى قليلًا، دون فقدان أي شيء.
web-dialogs-continuer-sans-pages = المتابعة بلا صفحات
web-dialogs-disposition-sans-pages-appliquee = تم تطبيق التخطيط بلا صفحات.
web-dialogs-renommer-note = إعادة تسمية الملاحظة
web-dialogs-titre = العنوان
web-dialogs-renommer = إعادة تسمية
web-dialogs-modifier-dossier = تعديل المجلد
web-dialogs-nom = الاسم
web-dialogs-couleur = اللون
web-dialogs-aucune-couleur = بلا لون
web-dialogs-emoji-facultatif = رمز تعبيري (اختياري)
web-dialogs-modification-impossible = فشل التعديل
web-dialogs-deplacer-note = نقل الملاحظة
web-dialogs-deplacer-notes =
    نقل { $n ->
        [zero] { $n } ملاحظة
        [one] ملاحظة واحدة
        [two] ملاحظتين
        [few] { $n } ملاحظات
        [many] { $n } ملاحظة
       *[other] { $n } ملاحظة
    }
web-dialogs-destination = الوجهة
web-dialogs-deplacee-non-classees = نُقلت إلى غير المصنفة.
web-dialogs-non-classees = غير مصنفة
web-dialogs-deplacee = نُقلت إلى «{ $t }».
web-dialogs-ouvrez-note-personnaliser-boite = افتح ملاحظة لتخصيص صندوق الأدوات.
web-dialogs-personnaliser-boite-outils = تخصيص صندوق الأدوات
web-dialogs-position = الموضع
web-dialogs-position-boite-outils = موضع صندوق الأدوات
web-dialogs-haut = أعلى
web-dialogs-bas = أسفل
web-dialogs-outils-affiches = الأدوات المعروضة
web-dialogs-monter = تحريك { $label } لأعلى
web-dialogs-descendre = تحريك { $label } لأسفل
web-dialogs-dupliquer = تكرار { $label }
web-dialogs-masquer = إخفاء { $label }
web-dialogs-outils-masques = الأدوات المخفية
web-dialogs-afficher = إظهار { $label }

# web : editor
web-editor-sans-titre = بلا عنوان
web-editor-element-deverrouille =
    تم إلغاء قفل { $value ->
        [zero] { $value } عنصر
        [one] عنصر واحد
        [two] عنصرين
        [few] { $value } عناصر
        [many] { $value } عنصرًا
       *[other] { $value } عنصر
    }
web-editor-canevas-ecriture = لوحة الكتابة اليدوية
web-editor-pages-note-ecrivez-stylet = صفحات الملاحظة. اكتب بالقلم أو الماوس أو الإصبع؛ عجلة الماوس للتمرير، و⌘ + العجلة للتكبير.
web-editor-saisie-texte-zone-selectionnee = إدخال النص للمربع المحدد
web-editor-notes-ouvertes = الملاحظات المفتوحة
web-editor-fermer-onglet = إغلاق علامة التبويب { $title }
web-editor-ouvrir-note-k = فتح ملاحظة (⌘K)
web-editor-ouvrir-note = فتح ملاحظة
web-editor-panneau-droite-actif = اللوحة اليمنى نشطة
web-editor-panneau-gauche-actif = اللوحة اليسرى نشطة
web-editor-echanger-panneaux = تبديل اللوحتين
web-editor-echanger-deux-notes-vue = تبديل الملاحظتين في العرض المقسّم
web-editor-echanger = تبديل
web-editor-fermer-vue-partagee = إغلاق العرض المقسّم
web-editor-vue-simple = عرض فردي
web-editor-barre-note = شريط الملاحظة
web-editor-bibliotheque = المكتبة
web-editor-retour-bibliotheque = العودة إلى المكتبة
web-editor-masquer-bibliotheque = إخفاء المكتبة
web-editor-afficher-bibliotheque = إظهار المكتبة
web-editor-titre-note = عنوان الملاحظة
web-editor-lecture-seule = للقراءة فقط
web-editor-paginee = بصفحات
web-editor-sans-pages = بلا صفحات
web-editor-tableau-blanc = سبورة بيضاء
web-editor-pages-p = الصفحات (⌥⌘P)
web-editor-gestionnaire-pages = مدير الصفحات
web-editor-inserer = إدراج
web-editor-learn-chat = Learn والمحادثة
web-editor-rechercher-note-f = البحث في الملاحظة (⌘F)
web-editor-rechercher-note = البحث في الملاحظة
web-editor-vue-partagee-ouvrir-autre = العرض المقسّم: افتح ملاحظة أخرى على اليمين
web-editor-vue-partagee = العرض المقسّم
web-editor-mode-concentration = وضع التركيز
web-editor-arreter-presentation = إيقاف العرض
web-editor-presenter-autre-ecran = العرض على شاشة أخرى
web-editor-presentation = العرض التقديمي
web-editor-options-note = خيارات الملاحظة
web-editor-plus-options = المزيد من الخيارات
web-editor-affichage = العرض
web-editor-disposition = التخطيط
web-editor-tableau-blanc-infini = سبورة بيضاء لا نهائية
web-editor-niveaux-zoom = مستويات التكبير
web-editor-reinitialiser-zoom = إعادة تعيين التكبير
web-editor-exporter-pdf = تصدير بصيغة PDF
web-editor-exporter-ntb = تصدير بصيغة ‎.ntb
web-editor-exporter-texte-markdown = تصدير النص (Markdown)
web-editor-exporter-texte-rtf = تصدير النص (RTF)
web-editor-exporter-texte-txt = تصدير النص (TXT)
web-editor-exporter-pages-png = تصدير الصفحات بصيغة PNG
web-editor-exporter-pages-jpeg = تصدير الصفحات بصيغة JPEG
web-editor-impression-impossible-tableau-blanc = لا يمكن طباعة سبورة بيضاء: صدّرها بصيغة PDF.
web-editor-imprimer = طباعة
web-editor-papier-page = ورق الصفحة…
web-editor-inserer-page-modele = إدراج صفحة من قالب…
web-editor-cartes-etude = البطاقات التعليمية
web-editor-personnaliser-boite-outils = تخصيص صندوق الأدوات…
web-editor-copie-ouverte = تم فتح النسخة.
web-editor-dupliquer = تكرار
web-editor-reglages-encre = إعدادات Dowze Note
web-editor-canevas-ne-peut-afficher = يتعذر عرض لوحة الرسم
web-editor-navigateur-ni-webgpu-ni = لا يتوفر في هذا المتصفح WebGPU ولا WebGL 2 قابلان للاستخدام (هل تسريع الأجهزة متوقف؟).
web-editor-recharger-note = إعادة تحميل الملاحظة
web-editor-quitter-mode-concentration-echap = الخروج من وضع التركيز (Esc)
web-editor-quitter-concentration = الخروج من التركيز
web-editor-telechargement-cours = { $label }: جارٍ التنزيل
web-editor-passer-sans-pages = التبديل إلى بلا صفحات
web-editor-navigation-pages = التنقل بين الصفحات
web-editor-page-courante = الصفحة الحالية، من { $pages }
web-editor-zoom = التكبير
web-editor-zoom-arriere = تصغير
web-editor-zoom-reinitialiser-100 = التكبير { $zoom } %: إعادة التعيين إلى 100 %
web-editor-zoom-avant = تكبير
web-editor-selection-objets =
    التحديد: { $count ->
        [zero] { $count } عنصر
        [one] عنصر واحد
        [two] عنصران
        [few] { $count } عناصر
        [many] { $count } عنصرًا
       *[other] { $count } عنصر
    }
web-editor-couper = قص
web-editor-copier = نسخ
web-editor-copie = تم النسخ.
web-editor-coller = لصق
web-editor-grouper = تجميع
web-editor-degrouper = فك التجميع
web-editor-premier-plan = إحضار إلى المقدمة
web-editor-avancer = تقديم
web-editor-avancer-plan = تقديم طبقة واحدة
web-editor-reculer = إرجاع
web-editor-reculer-plan = إرجاع طبقة واحدة
web-editor-arriere-plan = إرسال إلى الخلف
web-editor-verrouiller = قفل
web-editor-verrouiller-clic-droit-page = قفل (انقر بزر الماوس الأيمن على الصفحة لإلغاء القفل)
web-editor-verrouille-clic-droit-page = مقفل — انقر بزر الماوس الأيمن على الصفحة لإلغاء القفل.
web-editor-epaisseur-pt = السُمك { $w } نقطة
web-editor-rogner = قص
web-editor-rogner-image = قص الصورة
web-editor-pivoter = تدوير
web-editor-pivoter-quart-tour = تدوير ربع دورة
web-editor-miroir-horizontal = قلب أفقي
web-editor-miroir-vertical = قلب رأسي
web-editor-convertir-encre = تحويل إلى حبر
web-editor-convertir-image-encre = تحويل الصورة إلى حبر
web-editor-enregistrer-comme-autocollant = حفظ كملصق
web-editor-convertir-ecriture = تحويل الكتابة اليدوية
web-editor-convertir-texte = تحويل إلى نص
web-editor-convertir-ecriture-texte = تحويل الكتابة اليدوية إلى نص
web-editor-convertir-formule-latex = تحويل إلى معادلة (LaTeX)
web-editor-convertir-ecriture-formule = تحويل الكتابة اليدوية إلى معادلة
web-editor-convertir-graphique = تحويل إلى رسم بياني
web-editor-convertir-fonction-ecrite-graphique = تحويل الدالة المكتوبة إلى رسم بياني
web-editor-couleur-selection = لون التحديد
web-editor-rognage-image = قص الصورة
web-editor-tirez-poignees-rogner = اسحب المقابض للقص
web-editor-reinitialiser = إعادة تعيين

# web : extras
web-extras-ouvrir-droite-vue-partagee = فتح على اليمين (عرض مقسّم)
web-extras-titre-ou-contenu = العنوان أو المحتوى…
web-extras-rechercher-note = البحث عن ملاحظة
web-extras-ouvrir-ouvrir-droite-vue = ⏎ فتح · ⌥⏎ فتح على اليمين (عرض مقسّم)
web-extras-notes = الملاحظات
web-extras-ouverte = مفتوحة
web-extras-ouvrir-droite = فتح على اليمين
web-extras-ouvrir-droite-2 = فتح { $title } على اليمين
web-extras-modeles-page-appliquent-notes = تنطبق قوالب الصفحات على الملاحظات ذات الصفحات.
web-extras-modele = القالب
web-extras-modele-applique = تم تطبيق القالب «{ $name }»
web-extras-modele-impossible = فشل تطبيق القالب
web-extras-nouvelle-note-partir-modele = ملاحظة جديدة من قالب
web-extras-inserer-page-modele = إدراج صفحة من قالب
web-extras-orientation = الاتجاه
web-extras-portrait = عمودي
web-extras-paysage = أفقي
web-extras-modele-2 = القالب { $name }
web-extras-pdf-ou-image = PDF أو صورة…
web-extras-image-convertie-encre = صورة محوّلة إلى حبر…
web-extras-tableau-3-3 = جدول (3 × 3)
web-extras-graphique = رسم بياني…
web-extras-page-modele = صفحة من قالب…
web-extras-autocollants = الملصقات
web-extras-selectionnez-traits-lasso-puis = حدد الخطوط باللاسو، ثم «حفظ كملصق».
web-extras-inserer-autocollant = إدراج الملصق { $name }
web-extras-autocollant-introuvable = لم يتم العثور على الملصق.
web-extras-autocollant = الملصق { $v0 }
web-extras-enregistre-inserer-autocollants = تم حفظ «{ $name }» (إدراج ▸ الملصقات)
web-extras-selectionnez-abord-traits-ou = حدد خطوطًا أو أشكالًا أولًا.
web-extras-image-encre = صورة إلى حبر
web-extras-image-illisible-ou-sans = صورة غير مقروءة أو بلا خطوط قابلة للاستخدام.
web-extras-aucun-trace-trouve-image = لم يتم العثور على خطوط في الصورة
web-extras-trait-cree-partir-image =
    تم إنشاء { $n ->
        [zero] { $n } خط
        [one] خط واحد
        [two] خطين
        [few] { $n } خطوط
        [many] { $n } خطًا
       *[other] { $n } خط
    } من الصورة
web-extras-image-absente-stockage = الصورة مفقودة من التخزين.

# web : find
web-find-aucun-resultat = لا توجد نتائج
web-find-resultat =
    { $n ->
        [zero] { $n } نتيجة
        [one] نتيجة واحدة
        [two] نتيجتان
        [few] { $n } نتائج
        [many] { $n } نتيجة
       *[other] { $n } نتيجة
    }
web-find-precedent = السابق (⇧⏎)
web-find-occurrence-precedente = التطابق السابق
web-find-suivant = التالي (⏎)
web-find-occurrence-suivante = التطابق التالي
web-find-respecter-casse = مطابقة حالة الأحرف
web-find-aa = Aa
web-find-mot-entier = الكلمة كاملة
web-find-mot = كلمة
web-find-masquer-remplacement = إخفاء الاستبدال
web-find-remplacer = استبدال…
web-find-remplacer-2 = استبدال
web-find-fermer-recherche = إغلاق البحث
web-find-remplacer-3 = استبدال بـ
web-find-tout-remplacer = استبدال الكل
web-find-lien = رابط
web-find-adresse = العنوان
web-find-texte = النص
web-find-retirer-lien = إزالة الرابط
web-find-appliquer = تطبيق
web-find-mise-forme-texte = تنسيق النص
web-find-gras-b = غامق (⌘B)
web-find-gras = غامق
web-find-italique-i = مائل (⌘I)
web-find-italique = مائل
web-find-souligne-u = تسطير (⌘U)
web-find-souligne = تسطير
web-find-barre = يتوسطه خط
web-find-liste-puces = قائمة نقطية
web-find-liste-numerotee = قائمة مرقّمة
web-find-cases-cocher = خانات اختيار
web-find-taille-pt = الحجم { $s } نقطة
web-find-couleur-texte = لون النص
web-find-lien-k = رابط (⌘K)
web-find-rechercher-f = بحث (⌘F)
web-find-ligne-dessous = صف أدناه
web-find-colonne-droite = عمود إلى اليمين
web-find-supprimer-ligne = حذف الصف
web-find-supprimer-colonne = حذف العمود
web-find-tete = الترويسة
web-find-commandes = الأوامر
web-find-emojis = الرموز التعبيرية

# web : library
web-library-encre = Dowze Note
web-library-theme-clair = السمة الفاتحة
web-library-theme-sombre = السمة الداكنة
web-library-passer-theme-clair = التبديل إلى السمة الفاتحة
web-library-passer-theme-sombre = التبديل إلى السمة الداكنة
web-library-reglages = الإعدادات (⌘,)
web-library-reglages-2 = الإعدادات
web-library-collections = المجموعات
web-library-dossiers = المجلدات
web-library-nouveau-dossier = مجلد جديد
web-library-rangez-notes-dossiers = نظّم ملاحظاتك في مجلدات.
web-library-enregistre-cet-appareil = محفوظ على هذا الجهاز
web-library-hors-ligne-enregistre-cet = غير متصل — محفوظ على هذا الجهاز
web-library-stockage-persistant = {" "}· تخزين دائم
web-library-rechercher-titre = البحث حسب العنوان
web-library-rechercher-notes-dossiers = البحث في الملاحظات والمجلدات
web-library-effacer-recherche = مسح البحث
web-library-recherches-recentes = عمليات البحث الأخيرة
web-library-retirer = إزالة «{ $r }»
web-library-note-deplacee = تم نقل الملاحظة.
web-library-deplacement-impossible = يتعذر النقل
web-library-separateur = الفاصل { $title }
web-library-options-separateur = خيارات الفاصل { $title }
web-library-deplacement-refuse-profondeur-maximale = تم رفض النقل (الحد الأقصى للعمق أو المجلد الأصل).
web-library-replier = طي
web-library-deplier = توسيع
web-library-nom-dossier = اسم المجلد
web-library-options-dossier = خيارات المجلد { $title }
web-library-date-creation = تاريخ الإنشاء
web-library-date-modification = تاريخ التعديل
web-library-actions-liste = إجراءات القائمة
web-library-trier-actuellement = الفرز (حاليًا: { $sort_label })
web-library-afficher-liste = العرض كقائمة
web-library-afficher-grille = العرض كشبكة
web-library-selectionner-notes = تحديد الملاحظات
web-library-importer-pdf-images-ntb = استيراد (PDF، صور، ‎.ntb، ‎.note)
web-library-importer-fichiers = استيراد ملفات
web-library-nouvelle-note = ملاحظة جديدة
web-library-autres-creations = المزيد من خيارات الإنشاء
web-library-dossiers-trouves = المجلدات التي تم العثور عليها
web-library-creer-note = إنشاء ملاحظة
web-library-importer-pdf = استيراد ملف PDF
web-library-supprimee-definitivement-j = { $folder } · تُحذف نهائيًا خلال { $d } ي
web-library-trouve = تم العثور عليها في: { $source }
web-library-note-recuperee-non-classees = تمت استعادة الملاحظة إلى غير المصنفة أو إلى مجلدها.
web-library-recuperer = استعادة
web-library-options = خيارات «{ $title }»
web-library-notes-selectionnees = الملاحظات المحددة
web-library-1-note-selectionnee = تم تحديد ملاحظة واحدة
web-library-notes-selectionnees-2 =
    تم تحديد { $count ->
        [zero] { $count } ملاحظة
        [one] ملاحظة واحدة
        [two] ملاحظتين
        [few] { $count } ملاحظات
        [many] { $count } ملاحظة
       *[other] { $count } ملاحظة
    }
web-library-tout-selectionner-deselectionner = تحديد الكل / إلغاء تحديد الكل
web-library-favori = مفضلة
web-library-deplacer = نقل
web-library-exporter = تصدير
web-library-decroissant = تنازلي
web-library-trier = الفرز حسب
web-library-nouveau-tableau-blanc = سبورة بيضاء جديدة
web-library-nouvelle-note-avec-papier = ملاحظة جديدة بورق…
web-library-importer = استيراد…
web-library-ouvrir = فتح
web-library-retirer-favoris = إزالة من المفضلة
web-library-ajouter-favoris = إضافة إلى المفضلة
web-library-deplacer-2 = نقل…
web-library-creer = إنشاء
web-library-dossier = مجلد
web-library-sujet = موضوع
web-library-separateur-2 = فاصل
web-library-profondeur-maximale-atteinte-6 = تم بلوغ الحد الأقصى للعمق (6 مستويات).
web-library-nouveau-sous-dossier = مجلد فرعي جديد
web-library-nouvelle-note-ici = ملاحظة جديدة هنا
web-library-modifier-couleur-emoji = تعديل (اللون، الرمز التعبيري)…
web-library-importer-ici = استيراد هنا…

# web : app
web-app-encre-ouverte-autre-onglet = Dowze Note مفتوح في علامة تبويب أخرى: علامة التبويب هذه للقراءة فقط.
web-app-utiliser-ici = الاستخدام هنا
web-app-enregistrement-impossible = يتعذر الحفظ: { $e }
web-app-nouvelle-version-encre-prete = إصدار جديد من Dowze Note جاهز.
web-app-mettre-jour = تحديث
web-app-bienvenue-encre = مرحبًا بك في Dowze Note
web-app-prenez-notes-manuscrites-annotez = دوّن ملاحظات بخط اليد، وأضف تعليقات توضيحية إلى ملفات PDF، واعثر على كل شيء، حتى دون اتصال.
web-app-ecriture-fluide-stylet-souris = كتابة سلسة بالقلم أو الماوس أو الإصبع
web-app-import-pdf-images-notes = استيراد ملفات PDF والصور وملاحظات ‎.ntb / ‎.note
web-app-notes-restent-cet-appareil = تبقى ملاحظاتك على هذا الجهاز (دون الحاجة إلى حساب)
web-app-commencer = البدء
web-app-comptes-synchronisation-arriveront-avec = سجّل الدخول إلى حساب Dowze Note من الإعدادات لمزامنة ملاحظاتك.
web-app-deposez-importer-pdf-images = أفلت للاستيراد (PDF، صور، ‎.ntb، ‎.note)

# web : pages
web-pages-vierge = فارغة
web-pages-lignes = مسطرة
web-pages-carreaux = شبكة
web-pages-points = منقطة
web-pages-lettre-us = US Letter
web-pages-legal-us = US Legal
web-pages-page = الصفحة { $v0 }
web-pages-page-pdf = ، صفحة PDF رقم { $p }
web-pages-page-affichee = ، الصفحة المعروضة
web-pages-pages = الصفحات
web-pages-fermer-gestionnaire-pages = إغلاق مدير الصفحات
web-pages-pages-note-alt-fleches = صفحات الملاحظة (Alt + الأسهم للنقل)
web-pages-pdf-p = PDF ص. { $p }
web-pages-retirer-signet-page = إزالة الإشارة المرجعية من الصفحة { $v0 }
web-pages-ajouter-signet-page = إضافة إشارة مرجعية إلى الصفحة { $v0 }
web-pages-faire-pivoter-page = تدوير الصفحة { $v0 }
web-pages-inserer-page-apres-page = إدراج صفحة بعد الصفحة { $v0 }
web-pages-inserer-page-apres = إدراج صفحة بعدها
web-pages-dupliquer-page = تكرار الصفحة { $v0 }
web-pages-supprimer-page = حذف الصفحة { $v0 }
web-pages-page-supprimee-z-annuler = تم حذف الصفحة (⌘Z للتراجع).
web-pages-ajouter-page = إضافة صفحة
web-pages-modele = القالب…
web-pages-papier = الورق…
web-pages-papier-page = ورق الصفحة
web-pages-papier-2 = الورق
web-pages-format = المقاس
web-pages-appliquer-toutes-pages = تطبيق على كل الصفحات
web-pages-utiliser-nouvelles-notes = الاستخدام للملاحظات الجديدة
web-pages-creer-note = إنشاء الملاحظة

# web : settings
web-settings-cours-reunions-venir-note = المقررات والاجتماعات القادمة، مع ملاحظة جاهزة لكل منها، وتذكيرات، واستيراد خطة المقرر.
web-settings-ouvrir-calendrier = فتح التقويم
web-settings-archive-bibliotheque = أرشيف المكتبة
web-settings-toutes-notes-ntb-dossiers = كل الملاحظات (‎.ntb) والمجلدات والتسجيلات في ملف zip واحد؛ تحتفظ الاستعادة بالملاحظات الموجودة مسبقًا.
web-settings-exporter-bibliotheque = تصدير المكتبة
web-settings-restaurer-archive = استعادة أرشيف…
web-settings-theme = السمة
web-settings-clair = فاتحة
web-settings-sombre = داكنة
web-settings-systeme = النظام
web-settings-papier-nouvelles-notes = ورق الملاحظات الجديدة
web-settings-format-pages = مقاس الصفحة
web-settings-titre-date = عنوان مؤرخ
web-settings-note-13-nov-2026 = «ملاحظة 13 نوفمبر 2026» بدلًا من «ملاحظة بلا عنوان».
web-settings-bibliotheque-cote-note = المكتبة بجوار الملاحظة
web-settings-grand-ecran = على الشاشات الكبيرة.
web-settings-formes-parfaites = أشكال مثالية
web-settings-tracer-puis-maintenir-forme = ارسم ثم اضغط مطولًا: يُعاد رسم الشكل.
web-settings-lignes-droites = خطوط مستقيمة
web-settings-tracer-puis-maintenir-redresse = ارسم ثم اضغط مطولًا لتقويم الخط.
web-settings-prediction-trait = توقع الخط
web-settings-reduit-retard-percu-encre = يقلل التأخر الملحوظ للحبر خلف رأس القلم.
web-settings-ecrire-avec-souris-ou = الكتابة بالماوس أو الإصبع
web-settings-sinon-seul-stylet-ecrit = وإلا فالقلم وحده يكتب؛ ويقوم الماوس والإصبع بالتمرير.
web-settings-stabilisation-defaut = التثبيت الافتراضي
web-settings-aucune = بلا
web-settings-faible = منخفض
web-settings-moyenne = متوسط
web-settings-forte = مرتفع
web-settings-affichage-notes = عرض الملاحظات
web-settings-grille = شبكة
web-settings-liste = قائمة
web-settings-effacer = مسح
web-settings-notes-supprimees-restent-30 = تبقى الملاحظات المحذوفة 30 يومًا في المحذوفة مؤخرًا، ثم تُمحى.
web-settings-1-note-trouve-actuellement = توجد ملاحظة واحدة هناك حاليًا.
web-settings-notes-trouvent-actuellement =
    توجد { $n ->
        [zero] { $n } ملاحظة
        [one] ملاحظة واحدة
        [two] ملاحظتان
        [few] { $n } ملاحظات
        [many] { $n } ملاحظة
       *[other] { $n } ملاحظة
    } هناك حاليًا.
web-settings-ouvrir-supprimees-recemment = فتح المحذوفة مؤخرًا
web-settings-sections-reglages = أقسام الإعدادات
web-settings-fermer-reglages = إغلاق الإعدادات
web-settings-stockage = التخزين
web-settings-utilise-mo-go-disponibles = المستخدم: { $v0 } م.ب من { $v1 } ج.ب المتاحة.
web-settings-stockage-persistant-accorde-navigateur = تم منح التخزين الدائم: لن يمحوه المتصفح لتحرير مساحة.
web-settings-stockage-persistant-non-accorde = لم يُمنح التخزين الدائم: ثبّت Dowze Note (PWA) لطلبه مرة أخرى.
web-settings-hayro-web-worker = hayro، في Web Worker
web-settings-encre-web = Dowze Note { $v0 } (الويب)
web-settings-coquille-dioxus-web-canevas = واجهة Dioxus للويب، ولوحة nb-render (wgpu)، والنص nb-text، وPDF عبر nb-pdf ({ $pdf })، والتخزين nb-store (IndexedDB).
web-settings-mesures-session = قياسات الجلسة: { $lat }
web-settings-licences = التراخيص
web-settings-icones-lucide-isc-polices = أيقونات Lucide (ISC). خطوط Inter وJetBrains Mono وNoto Sans Arabic وHebrew (SIL OFL 1.1). المحركات: wgpu وlyon وparley وhayro وkrilla (MIT / Apache-2.0).
web-settings-synchronisation-ne-tourne-que = لا تعمل المزامنة إلا في علامة التبويب التي يكون فيها Dowze Note مفتوحًا للتحرير.
web-settings-statut = الحالة
web-settings-op-attente-envoi =
    { $pending_ops ->
        [zero] { $pending_ops } عملية
        [one] عملية واحدة
        [two] عمليتان
        [few] { $pending_ops } عمليات
        [many] { $pending_ops } عملية
       *[other] { $pending_ops } عملية
    } بانتظار الإرسال
web-settings-presents = موجودون:{" "}
web-settings-serveur = الخادم
web-settings-jeton-acces = رمز الوصول
web-settings-synchronisation-desactivee = المزامنة متوقفة
web-settings-synchronisation-configuree = تمت تهيئة المزامنة
web-settings-desactiver = إيقاف
web-settings-compte-encre = حساب Dowze Note
web-settings-compte = الحساب
web-settings-apparence = المظهر
web-settings-editeur-notes = محرر الملاحظات
web-settings-ecriture-dessin = الكتابة اليدوية والرسم
web-settings-synchronisation = المزامنة
web-settings-supprimees-recemment = المحذوفة مؤخرًا
web-settings-propos = حول
web-settings-serveur-notes-compte-apparaissent = الخادم { $srv } · تظهر ملاحظات الحساب في المكتبة وتتم مزامنتها عند فتحها.
web-settings-mode-local = الوضع المحلي
web-settings-encre-fonctionne-sans-compte = يعمل Dowze Note دون حساب: تُحفظ ملاحظاتك في هذا المتصفح (IndexedDB) وتبقى متاحة دون اتصال.
web-settings-lien-connexion-envoye-adresse = يُرسل رابط تسجيل الدخول إلى عنوانك؛ افتحه في هذا المتصفح. ثم تبدأ المزامنة تلقائيًا.
web-settings-envoi-lien-impossible = يتعذر إرسال الرابط

# web : study
web-study-cartes-importees = البطاقات المستوردة
web-study-revision = المراجعة
web-study-revision-2 = المراجعة · { $deck_name }
web-study-terminer-seance = إنهاء الجلسة
web-study-revisee-restante = { $done } تمت مراجعتها · { $remaining } متبقية
web-study-seance-terminee-bravo = انتهت الجلسة. أحسنت!
web-study-afficher-reponse-espace = إظهار الإجابة (مسافة)
web-study-difficulte = الصعوبة
web-study-revoir = مرة أخرى
web-study-difficile = صعب
web-study-correct = جيد
web-study-facile = سهل
web-study-fermer-cartes-etude = إغلاق البطاقات التعليمية
web-study-cartes-nouvelles-cours-revoir =
    { $cards ->
        [zero] { $cards } بطاقة
        [one] بطاقة واحدة
        [two] بطاقتان
        [few] { $cards } بطاقات
        [many] { $cards } بطاقة
       *[other] { $cards } بطاقة
    } · { $new } جديدة · { $learning } قيد التعلّم · { $review } للمراجعة
web-study-aucun-paquet-note = لا توجد مجموعة بطاقات في هذه الملاحظة.
web-study-nouveau-paquet = مجموعة جديدة
web-study-nom-nouveau-paquet = اسم المجموعة الجديدة
web-study-retour-paquets = العودة إلى المجموعات
web-study-reactiver = إعادة التفعيل
web-study-suspendre = تعليق
web-study-reactiver-carte = إعادة تفعيل البطاقة
web-study-suspendre-carte = تعليق البطاقة
web-study-supprimer-carte = حذف البطاقة
web-study-recto = الوجه
web-study-recto-nouvelle-carte = وجه البطاقة الجديدة
web-study-verso = الظهر
web-study-verso-nouvelle-carte = ظهر البطاقة الجديدة
web-study-ajouter-carte = إضافة بطاقة
web-study-exporter-csv = تصدير بصيغة CSV
web-study-supprimer-paquet = حذف المجموعة

# web : toolbox
web-toolbox-boite-outils = صندوق الأدوات
web-toolbox-annuler-z = تراجع (⌘Z)
web-toolbox-retablir-z = إعادة (⇧⌘Z)
web-toolbox-retablir = إعادة
web-toolbox-couleur-prise = اللون المأخوذ: { $to_hex }
web-toolbox-pipette-touchez-couleur-page = القطارة: اضغط على لون في الصفحة.
web-toolbox-touchez-page-creer-zone = اضغط على الصفحة لإنشاء مربع نص. اضغط على مربع موجود لتعديله.
web-toolbox-reglages = الإعدادات: { $label }
web-toolbox-couleurs = الألوان
web-toolbox-couleurs-recentes = الألوان الأخيرة
web-toolbox-palette-compacte = لوحة ألوان مضغوطة
web-toolbox-plus-couleurs = المزيد من الألوان
web-toolbox-palette-etendue = لوحة ألوان موسّعة
web-toolbox-palette = لوحة الألوان
web-toolbox-hex = Hex
web-toolbox-code-hexadecimal-invalide-6 = رمز سداسي عشري غير صالح (6 أحرف).
web-toolbox-pipette = القطارة
web-toolbox-pipette-prendre-couleur = القطارة: التقط لونًا
web-toolbox-epaisseur = السُمك
web-toolbox-cran = الدرجة { $step_label }
web-toolbox-style = النمط
web-toolbox-style-trait = نمط الخط
web-toolbox-pression = الضغط
web-toolbox-fixe = ثابت
web-toolbox-tirets = متقطع
web-toolbox-stabilisation = التثبيت
web-toolbox-plateau-styles = درج الأنماط
web-toolbox-plateau = الدرج
web-toolbox-style-deja-present-ou = النمط موجود بالفعل أو الدرج ممتلئ (8).
web-toolbox-retirer-style = إزالة النمط { $v0 }
web-toolbox-type-gomme = نوع الممحاة
web-toolbox-trait-entier = الخط بأكمله
web-toolbox-partielle = جزئية
web-toolbox-taille = الحجم
web-toolbox-cran-12 = الدرجة { $v0 } من 12
web-toolbox-mode-selection = وضع التحديد
web-toolbox-main-levee = يدوي حر
web-toolbox-rectangle = مستطيل
web-toolbox-entourez-objets-puis-glissez = أحِط العناصر، ثم اسحب من الداخل لنقلها.
web-toolbox-forme = الشكل
web-toolbox-remplissage = التعبئة
web-toolbox-astuce-avec-stylo-tracez = تلميح: بالقلم، ارسم شكلًا ثم اضغط مطولًا لجعله مثاليًا.
web-toolbox-image-ou-pdf = صورة أو PDF…
web-settings-langue = اللغة
web-settings-langue-navigateur = لغة المتصفح

# web : live
web-live-transcription-direct = النسخ المباشر
web-live-en-direct = مباشر
web-live-connexion = جارٍ الاتصال بالنسخ المباشر…
web-live-interrompue = توقف النسخ المباشر ({ $reason })
web-live-enregistree =
    تم حفظ النص المنسوخ المباشر ({ $n ->
        [zero] { $n } مقطع
        [one] مقطع واحد
        [two] مقطعان
        [few] { $n } مقاطع
        [many] { $n } مقطعًا
       *[other] { $n } مقطع
    }).

## واجهة سطح المكتب (apps/dowze-note-desktop)، مفاتيح `desktop-<module>-…`؛ الاشتراك (الشاشة 43).
desktop-billing-per-month = / شهريًا
desktop-billing-per-year = / سنويًا
desktop-billing-price-at-checkout = يُعرض السعر عند الدفع
desktop-billing-link-unknown = رابط دفع غير معروف.
desktop-billing-browser-opened = تم فتح صفحة الدفع في متصفحك.
desktop-billing-error-other = فشل الشراء ({ $code }).
desktop-billing-hidden = عطّلت مؤسستك هذه الميزة.
desktop-billing-quota-title = تم بلوغ الحد
desktop-billing-upgrade-body = اختر الخطة التي تناسبك: تدفع في متصفحك وتصبح الخطة نشطة فور عودتك.
desktop-billing-free-desc = الميزات الأساسية مع { $limit } ملاحظة قابلة للتعديل، دون مزامنة أو نسخ احتياطي تلقائي.
desktop-billing-free-desc-unlimited = وصول محدود إلى الميزات المتقدمة.
desktop-billing-opening-checkout = جارٍ فتح صفحة الدفع…
desktop-billing-verifying = جارٍ التحقق من عملية الشراء…
desktop-billing-refreshing = جارٍ تحديث خطتك…
desktop-billing-bullets-notes = ملاحظات غير محدودة | مزامنة ونسخ احتياطي | البحث في الكتابة اليدوية
desktop-billing-bullets-study = كل ما في Notes | ملخصات واختبارات وبطاقات بالذكاء الاصطناعي | نسخ التسجيلات
desktop-billing-bullets-study-max = كل ما في الدراسة | بلا حد شهري للذكاء الاصطناعي | النسخ المباشر | الدردشة مع مكتبتك بالكامل
desktop-billing-welcome-notes = أصبحت ملاحظاتك الآن غير محدودة ومتزامنة ومحفوظة احتياطيًا.
desktop-billing-welcome-study = الملخصات والاختبارات والبطاقات والنصوص المنسوخة جاهزة: افتح ملاحظة للبدء.
desktop-billing-welcome-study-max = كل ميزات الذكاء الاصطناعي في Dowze Note بلا حد شهري، بما في ذلك النسخ المباشر.
desktop-billing-welcome-generic = خطتك الجديدة نشطة على كل أجهزتك.
desktop-billing-cap-generic = هذه الميزة غير مضمّنة في خطتك الحالية.
desktop-billing-cap-ai-chat = الدردشة مع ملاحظاتك مضمّنة في خطط الدراسة.
desktop-billing-cap-ai-summaries = ملخصات الذكاء الاصطناعي مضمّنة في خطط الدراسة.
desktop-billing-cap-ai-study = الاختبارات والبطاقات بالذكاء الاصطناعي مضمّنة في خطط الدراسة.
desktop-billing-cap-ai-realtime-notes = «أكمل ملاحظاتي» مضمّنة في خطط الدراسة.
desktop-billing-cap-live-transcription = النسخ المباشر مضمّن في خطة الدراسة Max.
desktop-billing-cap-youtube-import = التعلّم من مقاطع فيديو YouTube مضمّن في خطط الدراسة.
desktop-billing-cap-link-sharing = تتطلب المشاركة عبر رابط خطة مدفوعة.
desktop-billing-cap-live-collaboration = يتطلب التعاون المباشر خطة مدفوعة.

# web : a11y (accessibility, phase 7)
web-a11y-aller-contenu = الانتقال إلى المحتوى
web-a11y-editeur-note = محرر الملاحظات
web-a11y-plan-note = مخطط الملاحظة
web-a11y-texte-note = نص الملاحظة
web-a11y-page = الصفحة { $n }
web-a11y-page-courante = (الصفحة الحالية)
web-a11y-page-pdf = (صفحة PDF)
web-a11y-page-signet = (عليها إشارة مرجعية)
web-a11y-aller-page = عرض هذه الصفحة
web-a11y-traits =
    { $n ->
        [zero] { $n } خط مكتوب يدويًا.
        [one] خط واحد مكتوب يدويًا.
        [two] خطان مكتوبان يدويًا.
        [few] { $n } خطوط مكتوبة يدويًا.
        [many] { $n } خطًا مكتوبًا يدويًا.
       *[other] { $n } خط مكتوب يدويًا.
    }
web-a11y-ecriture-reconnue = الكتابة اليدوية المتعرَّف عليها:
web-a11y-ecriture-non-reconnue = لم يتم التعرّف على الكتابة اليدوية بعد (الإعدادات ← الكتابة اليدوية والرسم ← التعرّف).
web-a11y-ajouter-bloc-texte = إضافة مربع نص
web-a11y-bloc-texte-ajoute = تمت إضافة مربع نص: اكتب نصك، ثم Esc للإنهاء.
web-a11y-modifier = تعديل
web-a11y-modifier-bloc = تعديل — { $text }
web-a11y-objets-page = العناصر في الصفحة
web-a11y-objet-texte = مربع نص: { $text }
web-a11y-objet-image = صورة
web-a11y-objet-forme = شكل
web-a11y-objet-formule = معادلة: { $latex }
web-a11y-objet-tableau = جدول
web-a11y-objet-enregistrement = تسجيل صوتي
web-a11y-objet-selectionne = تم تحديد عنصر على لوحة الكتابة.
web-a11y-sans-titre = بلا عنوان
web-a11y-resume-note = الملاحظة «{ $title }»، { $pages ->
        [zero] { $pages } صفحة
        [one] صفحة واحدة
        [two] صفحتان
        [few] { $pages } صفحات
        [many] { $pages } صفحة
       *[other] { $pages } صفحة
    }، والصفحة { $page } معروضة؛ { $strokes ->
        [zero] { $strokes } خط
        [one] خط واحد
        [two] خطان
        [few] { $strokes } خطوط
        [many] { $strokes } خطًا
       *[other] { $strokes } خط
    }، { $objects ->
        [zero] { $objects } عنصر
        [one] عنصر واحد
        [two] عنصران
        [few] { $objects } عناصر
        [many] { $objects } عنصرًا
       *[other] { $objects } عنصر
    }. اضغط Tab للوصول إلى مخطط الملاحظة، الذي يقرأ النص ويسرد العناصر.
web-a11y-synchronisation = المزامنة: { $status }
web-a11y-synchronisation-erreur = خطأ في المزامنة: { $error }
web-a11y-enregistrement-demarre = بدأ التسجيل
web-a11y-enregistrement-pause = تم إيقاف التسجيل مؤقتًا
web-a11y-enregistrement-arrete = توقف التسجيل
web-a11y-raccourcis-clavier = اختصارات لوحة المفاتيح
web-a11y-raccourcis-general = عام
web-a11y-raccourcis-editeur = المحرر
web-a11y-raccourcis-audio = الصوت
web-a11y-raccourcis-lettres-canevas = لا تعمل الاختصارات ذات الحرف الواحد (الأدوات) إلا عندما يكون التركيز على لوحة الكتابة.
web-a11y-raccourci-nouvelle-note = ملاحظة جديدة
web-a11y-raccourci-ouvrir-note = فتح ملاحظة
web-a11y-raccourci-rechercher = البحث (المكتبة أو الملاحظة)
web-a11y-raccourci-reglages = الإعدادات
web-a11y-raccourci-aide = قائمة الاختصارات هذه
web-a11y-raccourci-echap = إغلاق مربع الحوار أو القائمة أو التحديد
web-a11y-raccourci-tab = الانتقال إلى عنصر التحكم التالي أو السابق
web-a11y-raccourci-fleches-barres = التنقل داخل شريط أدوات أو قائمة
web-a11y-raccourci-annuler = تراجع · إعادة
web-a11y-raccourci-tout-selectionner = تحديد كل ما في الصفحة
web-a11y-raccourci-copier = نسخ · قص · لصق
web-a11y-raccourci-dupliquer = تكرار التحديد
web-a11y-raccourci-grouper = تجميع · إلغاء التجميع
web-a11y-raccourci-outil-numero = اختيار أداة من صندوق الأدوات حسب موضعها
web-a11y-raccourci-zoom = تكبير · تصغير · 100%
web-a11y-raccourci-imprimer = طباعة · عرض تقديمي
web-a11y-raccourci-pages = الصفحة السابقة · التالية
web-a11y-raccourci-defiler = تمرير الملاحظة (لوحة الكتابة)
web-a11y-raccourci-supprimer = حذف التحديد
web-a11y-raccourci-espace = اضغط مطولًا لتحريك العرض
web-a11y-raccourci-lettres = الأدوات: القلم، قلم التمييز، الممحاة، النص…
web-a11y-raccourci-enregistrer = بدء التسجيل · إيقافه
web-a11y-raccourci-lecture = تشغيل · إيقاف مؤقت
web-a11y-raccourci-sauter = رجوع · تقدّم 10 ث
web-a11y-touche-echap = Esc
web-a11y-touche-espace = مسافة
web-a11y-touche-suppr = Delete
web-a11y-touches-pages = Page Up · Page Down

## Coquille de bureau : reconnaissance, étude, bibliothèque, audio
desktop-recognize-langue-globale = اللغة العامة
desktop-recognize-ecriture-reconnaissance = الكتابة اليدوية والتعرّف عليها
desktop-recognize-reconnaissance-ecriture-n-pas-incluse = التعرّف على الكتابة اليدوية غير مضمّن في هذا الإصدار.
desktop-recognize-aucun-moteur-ecriture-telechargez-modele = لا يوجد محرك للكتابة اليدوية: نزّل نموذج PP-OCRv5 أدناه.
desktop-recognize-langue-ecriture = لغة الكتابة اليدوية
desktop-recognize-defaut = الافتراضي
desktop-recognize-convertir-formules-latex = تحويل الصيغ إلى LaTeX
desktop-recognize-indexer-ecriture-documents = فهرسة الكتابة اليدوية والمستندات
desktop-recognize-indexation-tourne-repos-rend-ecriture = تعمل الفهرسة عندما يكون التطبيق خاملًا، وتجعل الكتابة اليدوية وملفات PDF الممسوحة ضوئيًا والصور قابلة للبحث.
desktop-recognize-modeles = النماذج
desktop-recognize-telecharges-demande-cache-encre-jamais = تُنزَّل عند الطلب في ذاكرة Dowze Note المؤقتة؛ ولا تُضمَّن أبدًا في التطبيق.
desktop-recognize-installe = مثبّت
desktop-recognize-modele-installe = تم تثبيت النموذج.
desktop-recognize-nouveau-graphe = رسم بياني جديد
desktop-recognize-modifier-graphe = تعديل الرسم البياني
desktop-recognize-fonctions = الدوال
desktop-recognize-bornes = النطاقات
desktop-recognize-axe-x-automatique = محور x تلقائي
desktop-recognize-x = x من / إلى
desktop-recognize-axe-y-automatique = محور y تلقائي
desktop-recognize-y = y من / إلى
desktop-recognize-affichage = العرض
desktop-recognize-courbes-seules-sans-axes = المنحنيات فقط (بلا محاور)
desktop-recognize-axe-x = محور x
desktop-recognize-etiquette = التسمية
desktop-recognize-axe-y = محور y
desktop-recognize-apercu = معاينة
desktop-recognize-apercu-graphe = معاينة الرسم البياني
desktop-recognize-points-remarquables = النقاط الرئيسية
desktop-learn-passez-offre-superieure-continuer = رقِّ خطتك للمتابعة.
desktop-learn-fonction-non-incluse-offre = غير مضمّنة في خطتك.
desktop-learn-fermer-etude = إغلاق الدراسة
desktop-learn-fonctions-etude-ia-passent-serveur = تمر ميزات الدراسة بالذكاء الاصطناعي عبر خادم Dowze Note. أدخل عنوانه في الإعدادات › المزامنة.
desktop-learn-ouvrir-reglages = فتح الإعدادات
desktop-learn-bonne-reponse = ، إجابة صحيحة
desktop-learn-reponse-incorrecte = ، إجابة خاطئة
desktop-learn-explication-cours = جارٍ الشرح…
desktop-learn-explication = الشرح
desktop-learn-precedent = السابق
desktop-learn-continuer = متابعة
desktop-learn-parfait = ممتاز!
desktop-learn-bien-joue = أحسنت!
desktop-learn-continuez-reviser = واصل المذاكرة
desktop-learn-resume-note-ses-points-cles = ملخص للملاحظة ونقاطها الرئيسية والمهام المطلوبة.
desktop-learn-points-cles = النقاط الرئيسية
desktop-learn-faire = المهام
desktop-learn-questions-choix-multiple-vous-tester = أسئلة اختيار من متعدد لاختبار نفسك (250 كلمة على الأقل).
desktop-learn-fiches-recto-verso-generees-depuis = بطاقات تعليمية ذات وجهين تُنشأ من الملاحظة وتُضاف إلى بطاقاتها التعليمية.
desktop-learn-ouvrir-cartes-etude = فتح البطاقات التعليمية
desktop-learn-reunit-notes-transcription-enregistrement-notes = يدمج ملاحظاتك والنص المنسوخ للتسجيل في ملاحظات كاملة؛ ويبقى نصك بالخط العريض.
desktop-learn-completer = إكمال
desktop-learn-discuter-avec-notes = الدردشة مع ملاحظاتك
desktop-learn-posez-question-note-toute-bibliotheque = اطرح سؤالًا عن هذه الملاحظة أو عن مكتبتك بالكامل.
desktop-learn-cours = قيد التنفيذ…
desktop-learn-renvoyer = إعادة الإرسال
desktop-learn-discussion = الدردشة
desktop-learn-conversations = المحادثات
desktop-learn-fermer-discussion = إغلاق الدردشة
desktop-learn-discussion-passe-serveur-encre-indiquez = تمر الدردشة عبر خادم Dowze Note. أدخل عنوانه في الإعدادات › المزامنة.
desktop-learn-aucune-conversation = لا توجد محادثات.
desktop-learn-supprimer-conversation = حذف المحادثة
desktop-learn-posez-question-toute-bibliotheque = اطرح سؤالًا عن مكتبتك بالكامل.
desktop-learn-posez-question-note = اطرح سؤالًا عن هذه الملاحظة.
desktop-learn-assistant-repond-partir-notes-demande = يجيب المساعد انطلاقًا من ملاحظاتك ويطلب إذنك قبل أي إجراء.
desktop-learn-limite-usage-ia-atteinte = تم بلوغ حد استخدام الذكاء الاصطناعي
desktop-learn-quota-discussions-epuise-periode = استنفدت حصة الدردشة لهذه الفترة.
desktop-learn-envoi-cours = ، جارٍ الرفع
desktop-learn-echec = ، فشل
desktop-learn-envoi = جارٍ الإرسال…
desktop-learn-joindre-image-4-plus = إرفاق صورة (حتى 4)
desktop-learn-limite-usage-atteinte = تم بلوغ حد الاستخدام
desktop-learn-demandez-notes = اسأل ملاحظاتك…
desktop-learn-arreter-reponse = إيقاف الإجابة
desktop-library-modifier-dossier = تعديل المجلد…
desktop-library-inserer-dossier = إدراج مجلد
desktop-library-inserer-sujet = إدراج موضوع
desktop-library-barre-laterale-bibliotheque = الشريط الجانبي للمكتبة
desktop-library-favorite = ، مفضّلة
desktop-library-deplacer-vers = نقل إلى…
desktop-library-exporter = تصدير…
desktop-library-terminer-selection = إنهاء التحديد
desktop-library-discuter-avec-toute-bibliotheque = الدردشة مع مكتبتك بالكامل
desktop-library-nouvelle-note-avec-enregistrement = ملاحظة جديدة مع تسجيل
desktop-library-nouveau = جديد
desktop-library-nouvelle-note-depuis-modele = ملاحظة جديدة من قالب…
desktop-library-importer-fichier = استيراد ملف
desktop-library-notes-sont-supprimees-definitivement-apres = تُحذف الملاحظات نهائيًا بعد 30 يومًا.
desktop-library-vider-corbeille = إفراغ سلة المهملات
desktop-library-dossiers = المجلدات
desktop-library-aucune-note-selectionnee = لم تُحدَّد أي ملاحظة
desktop-library-tout-deselectionner = إلغاء تحديد الكل
desktop-library-ordre-croissant = تصاعدي
desktop-library-ordre-decroissant = تنازلي
desktop-audio-extra-niveau-micro = مستوى الميكروفون
desktop-audio-extra-niveau-son-ordinateur = مستوى صوت الكمبيوتر
desktop-audio-extra-enregistrer = التسجيل
desktop-audio-extra-micro = الميكروفون
desktop-audio-extra-son-ordinateur = صوت الكمبيوتر
desktop-audio-extra-visioconference-video = مكالمة فيديو، فيديو
desktop-audio-extra-micro-ordinateur = الميكروفون + الكمبيوتر
desktop-audio-extra-reunion-voix-celle-autres = اجتماع: صوتك وأصوات الآخرين
desktop-audio-extra-acces-son-ordinateur-refuse = تم رفض الوصول إلى صوت الكمبيوتر.
desktop-audio-extra-ouvrir-reglages-systeme = فتح إعدادات النظام
desktop-audio-extra-sources = المصادر
desktop-audio-extra-ordinateur = الكمبيوتر
desktop-audio-extra-gain-micro = كسب الميكروفون
desktop-audio-extra-gain-ordinateur = كسب الكمبيوتر
desktop-audio-extra-gain-son-ordinateur = كسب صوت الكمبيوتر
desktop-audio-extra-j-utilise-ecouteurs = أستخدم سماعات الرأس
desktop-audio-extra-voix-n-jamais-attenuee = لا يُخفَض صوتك أبدًا.
desktop-audio-extra-sans-ecouteurs-micro-attenue-quand = بدون سماعات، يُخفَض الميكروفون أثناء تشغيل الكمبيوتر للصوت (لمنع الصدى).
desktop-audio-extra-pret = ، جاهز
desktop-audio-extra-equilibre = متوازن
desktop-audio-extra-precis = دقيق
desktop-audio-extra-pret-utilise = جاهز · قيد الاستخدام
desktop-audio-extra-modeles-transcription = نماذج النسخ
desktop-audio-extra-transcription-se-fait-cet-ordinateur = يتم النسخ على هذا الكمبيوتر. تُنزَّل النماذج عند أول استخدام في ذاكرة Dowze Note المؤقتة (ولا تُرسل إلى أي مكان)؛ كلما كبر النموذج زادت دقته وقلّت سرعته.
desktop-audio-extra-transcrit = تم النسخ
desktop-audio-extra-transcription-indisponible-version = النسخ غير متاح في هذا الإصدار.
desktop-audio-extra-modeles = النماذج…
desktop-audio-extra-pas-moteur-cet-appareil-transcription = لا يوجد محرك على هذا الجهاز: يمر النسخ عبر الخادم.
desktop-audio-extra-direct = مباشر
desktop-audio-extra-transcription-direct-interrompue = توقف النسخ المباشر
desktop-audio-extra-aucun-passage-trouve = لم يُعثر على أي مقطع.
desktop-audio-extra-aucun-enregistrement-transcrire-note = لا توجد تسجيلات لنسخها في هذه الملاحظة.
desktop-audio-extra-relancer = إعادة المحاولة
desktop-settings-language = اللغة
desktop-settings-language-hint = تُطبَّق لغة الواجهة فورًا على كل النوافذ.

## Bureau : application, éditeur, calendrier, abonnement
desktop-app-outils-boite = أدوات صندوق الأدوات
desktop-app-outils-masques = الأدوات المخفية
desktop-app-titre-dossier = عنوان المجلد
desktop-app-emoji = رمز تعبيري
desktop-app-facultatif-remplace-couleur = (اختياري، يحل محل اللون)
desktop-app-papier-format = الورق والحجم
desktop-app-page-courante = الصفحة الحالية
desktop-app-passer-tableau-blanc = هل تريد التبديل إلى السبورة البيضاء؟
desktop-app-contenu-suivra-marges-limites-pages = سيتبع المحتوى هوامش الصفحات وحدودها. ما يقع خارجها سيُخفى، لكن يمكن استعادته.
desktop-app-limites-page-disparaissent-contenu-peut = تختفي حدود الصفحات. قد يُعاد ترتيب المحتوى قليلًا؛ ولن يُفقد شيء.
desktop-app-note-devient-surface-infinie = تصبح الملاحظة مساحة لا نهائية.
desktop-app-glissez-poignee-reordonner-dupliquez-stylo = اسحب المقبض لإعادة الترتيب. كرّر قلمًا للاحتفاظ بإعدادين؛ وأخفِ الأدوات التي نادرًا ما تستخدمها. يتبع ⌘1…⌘9 هذا الترتيب.
desktop-app-pdf = PDF
desktop-app-note-encre-notability-ntb = ملاحظة Dowze Note / Notability ‏(.ntb)
desktop-app-images-png = صور PNG
desktop-app-images-jpeg = صور JPEG
desktop-app-texte-note-zones-corps-tableaux = نص الملاحظة (المربعات، المتن، الجداول، الصيغ)
desktop-app-markdown = Markdown
desktop-app-rtf = RTF
desktop-app-rechercher-note = البحث عن ملاحظة…
desktop-app-ouvrir-ici = فتح هنا
desktop-app-ajouter-page-depuis-modele = إضافة صفحة من قالب
desktop-app-format-celui-reglages = الحجم: المحدد في الإعدادات
desktop-app-connexion-reussie = تم الاتصال
desktop-app-demande-refusee = تم رفض الطلب
desktop-app-application-non-verifiee-n-autorisez = تطبيق غير موثَّق: لا تسمح به إلا إذا كنت تثق به.
desktop-app-creer-notes-accorde = إنشاء ملاحظات (ممنوح)
desktop-app-ne-pourra-rien-creer-modifier = لن يتمكن من إنشاء أي شيء أو تعديله أو حذفه
desktop-app-autoriser-aussi-creation-notes = السماح أيضًا بإنشاء الملاحظات
desktop-app-annuler-revenir-arriere = الإلغاء والرجوع
desktop-app-signalement-aide-ameliorer-reponses-ia = يساعد بلاغك في تحسين إجابات الذكاء الاصطناعي. يُرسل مقتطف من الإجابة للمراجعة.
desktop-app-motif = السبب
desktop-app-commentaire-facultatif = تعليق (اختياري)
desktop-app-importer-video-youtube = استيراد فيديو YouTube
desktop-app-encre-cree-note-avec-transcription = ينشئ Dowze Note ملاحظة تتضمن النص المنسوخ للفيديو مع الطوابع الزمنية (عند توفر الترجمة).
desktop-app-https-www-youtube-com-watch = https://www.youtube.com/watch?v=…
desktop-app-importer = استيراد
desktop-app-audio-transcription = الصوت والنسخ
desktop-app-ia-apps-ia = الذكاء الاصطناعي وتطبيقاته
desktop-app-afficher-bibliotheque-cote-editeur = عرض المكتبة بجانب المحرر
desktop-app-francais = Français
desktop-app-english = English
desktop-app-reconnaissance-formes-tracer-puis-maintenir = التعرّف على الأشكال (ارسم ثم اضغط مطولًا)
desktop-app-ecrire-avec-souris-trackpad-sinon = الكتابة بالماوس أو لوحة التتبع (وإلا: التمرير)
desktop-app-titre-defaut-date = عنوان افتراضي مؤرَّخ
desktop-app-tri = الفرز
desktop-app-archive = الأرشيف
desktop-app-toute-bibliotheque-fichier-zip-notes = مكتبتك بالكامل في ملف ‎.zip واحد (ملاحظات ‎.ntb، المجلدات، التسجيلات، المراجعات)، قابل للاستعادة هنا أو على جهاز آخر. تُستعاد الملاحظة الموجودة مسبقًا كنسخة.
desktop-app-audio-indisponible-cet-ordinateur = الصوت غير متاح على هذا الكمبيوتر.
desktop-app-transcription = النسخ
desktop-app-sous-titres-direct-pendant-enregistrement = ترجمة مباشرة أثناء التسجيل
desktop-app-modeles-telecharges-premier-usage-cache = النماذج (تُنزَّل عند أول استخدام في ذاكرة Dowze Note المؤقتة)
desktop-app-desactivee-defaut-notes-restent-cet = معطّلة افتراضيًا: تبقى ملاحظاتك على هذا الجهاز إلى أن يُحدَّد خادم.
desktop-app-adresse-serveur = عنوان الخادم
desktop-app-wss-serveur-exemple-v1-sync = wss://server.example/v1/sync (فارغ = معطّل)
desktop-app-jeton = الرمز المميز
desktop-app-presents-note = موجودون في هذه الملاحظة الآن
desktop-app-demarrage = بدء التشغيل
desktop-app-ouvrir-encre-ouverture-session = فتح Dowze Note عند تسجيل الدخول
desktop-app-icone-barre-menus-reunions-enregistrement = أيقونة شريط القوائم (الاجتماعات، التسجيل)
desktop-app-sans-icone-encre-ne-s = بدون الأيقونة، لا يُفتح Dowze Note عند تسجيل الدخول ويُغلق مع آخر نافذة.
desktop-app-garder-ordinateur-eveille-pendant-enregistrement = إبقاء الكمبيوتر نشطًا أثناء التسجيل
desktop-app-mises-jour = التحديثات
desktop-app-canal = القناة
desktop-app-stable = مستقرة
desktop-app-beta = تجريبية
desktop-app-rechercher-mises-jour = البحث عن تحديثات
desktop-app-redemarrer-mettre-jour = إعادة التشغيل للتحديث
desktop-app-services-systeme-inactifs-session-captures = خدمات النظام معطّلة في هذه الجلسة (لقطات أو اختبارات).
desktop-app-ia = الذكاء الاصطناعي
desktop-app-fonctions-ia-passent-serveur-encre = تمر ميزات الذكاء الاصطناعي عبر خادم Dowze Note: حدّد عنوانه في المزامنة.
desktop-app-apps-ia = تطبيقات الذكاء الاصطناعي
desktop-app-apps-ia-peuvent-chercher-lire = يمكن لتطبيقات الذكاء الاصطناعي البحث في ملاحظاتك وقراءتها دون تغييرها.
desktop-app-revoquer = إبطال
desktop-app-aucune-app-connectee = لا توجد تطبيقات متصلة.
desktop-app-autoriser-app-lien-encre-mcp = السماح لتطبيق (رابط dowze-note://mcp-consent…)
desktop-app-encre-mcp-consent-request-id = dowze-note://mcp-consent?request_id=…
desktop-app-afficher-notes-supprimees = عرض الملاحظات المحذوفة
desktop-app-prise-notes-manuscrites-icones-lucide = تدوين الملاحظات بخط اليد. أيقونات Lucide (ترخيص ISC).
desktop-app-fichier = ملف
desktop-app-imprimer = طباعة…
desktop-app-exporter-pages-images = تصدير الصفحات كصور…
desktop-app-importer-video-youtube-2 = استيراد فيديو YouTube…
desktop-app-convertir-document-office-serveur = تحويل مستند Office (الخادم)…
desktop-app-reglages = الإعدادات…
desktop-app-fermer-fenetre = إغلاق النافذة
desktop-app-edition = تحرير
desktop-app-taille-reelle = الحجم الفعلي
desktop-app-etude-ia = الدراسة (الذكاء الاصطناعي)
desktop-app-basculer-clair-sombre = التبديل بين الفاتح / الداكن
desktop-app-propos-encre = حول Dowze Note
desktop-app-retourner-note = العودة إلى الملاحظة
desktop-app-enregistrement-cours = يوجد تسجيل قيد التنفيذ
desktop-app-enregistrement-sera-arrete-sauvegarde-sa = سيتوقف التسجيل ويُحفظ في ملاحظته قبل إغلاق النافذة.
desktop-app-continuer-enregistrement = متابعة التسجيل
desktop-app-arreter-fermer = إيقاف وإغلاق
desktop-editor-retirer-plateau = إزالة من الدرج
desktop-editor-autres-outils = أدوات أخرى
desktop-editor-roue-chromatique-teinte-saturation = عجلة الألوان: الصبغة والتشبع
desktop-editor-luminosite = السطوع
desktop-editor-roue = العجلة
desktop-editor-pipette-prendre-couleur-page = القطّارة: التقاط لون من الصفحة
desktop-editor-palette-14-teintes-5-nuances = اللوحة: 14 صبغة × 5 درجات
desktop-editor-code-hexadecimal = الرمز السداسي العشري
desktop-editor-ajouter-plateau = إضافة إلى الدرج
desktop-editor-cotes-polygone = أضلاع المضلع
desktop-editor-moins-cotes = أضلاع أقل
desktop-editor-plus-cotes = أضلاع أكثر
desktop-editor-image-cours-telechargement = جارٍ تنزيل الصورة
desktop-editor-chargement-page = جارٍ تحميل الصفحة…
desktop-editor-telechargement-image = جارٍ تنزيل الصورة…
desktop-editor-g = B
desktop-editor-i = I
desktop-editor-s = U
desktop-editor-b = S̶
desktop-editor-ligne = +صف
desktop-editor-ajouter-ligne-dessous = إضافة صف أسفله
desktop-editor-col = +عمود
desktop-editor-ajouter-colonne-droite = إضافة عمود إلى اليمين
desktop-editor-ligne-2 = −صف
desktop-editor-col-2 = −عمود
desktop-editor-ligne-tete = صف العناوين
desktop-editor-avec-signet = ، بإشارة مرجعية
desktop-editor-monter-page = نقل الصفحة لأعلى
desktop-editor-descendre-page = نقل الصفحة لأسفل
desktop-editor-dupliquer-page = تكرار الصفحة
desktop-editor-pivoter-page = تدوير الصفحة
desktop-editor-enregistrement-cours-ecriture = جارٍ حفظ التسجيل
desktop-editor-enregistrer-audio-r = تسجيل الصوت (⌘R)
desktop-editor-mettre-pause-espace = إيقاف مؤقت (مسافة)
desktop-editor-lire-audio-espace = تشغيل الصوت (مسافة)
desktop-editor-telechargement-enregistrement = جارٍ تنزيل التسجيل…
desktop-editor-mettre-pause = إيقاف مؤقت
desktop-editor-lire-audio = تشغيل الصوت
desktop-editor-vitesse = السرعة
desktop-editor-0-7 = 0.7×
desktop-editor-normale = عادية
desktop-editor-1-25 = 1.25×
desktop-editor-1-5 = 1.5×
desktop-editor-2 = 2×
desktop-editor-reglage-son = الصوت
desktop-editor-amplification-voix = تعزيز الصوت البشري
desktop-editor-egaliseur-neutre = معادل محايد
desktop-editor-microphone = الميكروفون
desktop-editor-aucun-enregistrement-bouton-enregistrer-barre = لا توجد تسجيلات. يلتقط زر التسجيل في الشريط العلوي الصوت أثناء كتابتك؛ وسيُزامَن حبرك معه.
desktop-editor-monter = نقل لأعلى
desktop-editor-descendre = نقل لأسفل
desktop-editor-modifier-extrait = تعديل المقطع
desktop-editor-rogner-faites-glisser-debut-fin = القص: اسحب البداية والنهاية.
desktop-editor-debut = البداية
desktop-editor-debut-extrait = بداية المقطع
desktop-editor-fin = النهاية
desktop-editor-fin-extrait = نهاية المقطع
desktop-editor-scinder-ici = التقسيم هنا
desktop-editor-exporter-ogg = تصدير OGG
desktop-editor-wav = WAV
desktop-editor-m4a = M4A
desktop-editor-fusionner-enregistrements = دمج التسجيلات
desktop-editor-enregistrement-commence = يبدأ التسجيل خلال
desktop-editor-demarrer-maintenant = البدء الآن
desktop-editor-terminee = منتهية
desktop-editor-seance-terminee-cartes-reviendront-leur = اكتملت الجلسة. ستعود البطاقات عند حلول موعدها.
desktop-editor-arreter-seance = إنهاء الجلسة
desktop-editor-paquets = المجموعات
desktop-editor-aucun-paquet-creez-importez-fichier = لا توجد مجموعات. أنشئ واحدة أو استورد ملف TXT أو CSV أو Anki ‏(.apkg).
desktop-editor-exporter-csv = تصدير CSV…
desktop-editor-reviser-paquet = مراجعة هذه المجموعة
desktop-editor-cartes = البطاقات
desktop-editor-recto-terme-question = الوجه الأمامي (المصطلح، السؤال)
desktop-editor-verso-definition-reponse = الوجه الخلفي (التعريف، الإجابة)
desktop-editor-barre-superieure-note = الشريط العلوي للملاحظة
desktop-editor-local = محلي
desktop-editor-changer-note-k = تبديل الملاحظة (⌘K)
desktop-editor-vue-partagee-deux-notes = العرض المنقسم (ملاحظتان)
desktop-editor-intervertir-notes = تبديل موضعي الملاحظتين
desktop-editor-mode-concentration = وضع التركيز (⌘.)
desktop-editor-statistiques-rendu = إحصاءات العرض
desktop-editor-partager-bientot-disponible = المشاركة (قريبًا)
desktop-editor-lecture-seule-acces-ecriture-note = للقراءة فقط — أُزيل إذن الكتابة في هذه الملاحظة. يمكنك قراءتها وتصفحها ونسخها.
desktop-editor-separateur-vue-partagee = فاصل العرض المنقسم
desktop-editor-navigateur-pages = متصفح الصفحات
desktop-editor-page = الصفحة
desktop-editor-menu-selection = قائمة التحديد
desktop-editor-convertir-latex = تحويل إلى LaTeX
desktop-editor-convertir-graphe = تحويل إلى رسم بياني
desktop-editor-recolorer = إعادة التلوين
desktop-editor-https = https://…
desktop-editor-adresse-lien = عنوان الرابط
desktop-editor-texte-affiche = النص المعروض
desktop-editor-texte-lien = نص الرابط
desktop-editor-tout = الكل
desktop-editor-nouvelle-formule = صيغة جديدة
desktop-editor-latex-apercu-direct-page = LaTeX (معاينة مباشرة على الصفحة)
desktop-editor-source-latex-formule = مصدر LaTeX للصيغة
desktop-editor-moins-lignes = صفوف أقل
desktop-editor-plus-lignes = صفوف أكثر
desktop-editor-colonnes = الأعمدة
desktop-editor-moins-colonnes = أعمدة أقل
desktop-editor-plus-colonnes = أعمدة أكثر
desktop-editor-inserer-tableau = إدراج جدول
desktop-editor-quitter-concentration-echap = الخروج من وضع التركيز (Esc)
desktop-editor-pipette-cliquez-couleur-prendre-echap = القطّارة: انقر على اللون لالتقاطه (Esc للإلغاء)
desktop-editor-document-pdf = مستند PDF…
desktop-editor-image = صورة…
desktop-editor-graphe = رسم بياني…
desktop-editor-tableau = جدول…
desktop-editor-formule = صيغة…
desktop-editor-image-encre = صورة إلى حبر…
desktop-editor-page-depuis-modele = صفحة من قالب…
desktop-editor-autocollant = ملصق…
desktop-editor-reinitialiser-0 = إعادة الضبط (⌘0)
desktop-editor-langue-ecriture = لغة الكتابة اليدوية…
desktop-editor-disposition = التخطيط
desktop-editor-completer-mes-notes-ia = أكمل ملاحظاتي (الذكاء الاصطناعي)
desktop-editor-imprimer-p = طباعة… (⌘P)
desktop-editor-recopie-note-gauche = النسخ المطابق: الملاحظة اليسرى
desktop-editor-recopie-note-droite = النسخ المطابق: الملاحظة اليمنى
desktop-editor-reglages-application = إعدادات التطبيق
desktop-calendar-ne-plus-me-prevenir-cet = لا تذكّرني بهذا الحدث
desktop-calendar-me-prevenir-avant-cet-evenement = ذكّرني قبل هذا الحدث
desktop-calendar-options-calendrier = خيارات التقويم
desktop-calendar-plus-rien-prevu-aujourd-hui = لا شيء آخر مُخطط له اليوم.
desktop-calendar-importer-syllabus = استيراد خطة مقرر
desktop-calendar-mettre-jour-evenements = تحديث الأحداث…
desktop-calendar-cours-examens = المقررات والامتحانات…
desktop-calendar-ajouter-evenement = إضافة حدث…
desktop-calendar-connecter-calendrier = ربط تقويم…
desktop-calendar-note-cours-reunion-rappel-moment = ملاحظة لكل محاضرة أو اجتماع، وتذكير عندما يحين وقت التسجيل.
desktop-calendar-microsoft-outlook = Microsoft Outlook
desktop-calendar-google-microsoft-passent-serveur-encre = يمر Google وMicrosoft عبر خادم Dowze Note الخاص بك: حدّده في الإعدادات ▸ المزامنة.
desktop-calendar-lien-ics = رابط ICS
desktop-calendar-https-calendrier-ics = https://…/calendar.ics
desktop-calendar-cours-chimie-reunion-equipe = محاضرة الكيمياء، اجتماع الفريق…
desktop-calendar-se-repete-chaque-semaine = يتكرر كل أسبوع
desktop-calendar-date-aaaa-mm-jj = التاريخ (YYYY-MM-DD)
desktop-calendar-jours = الأيام
desktop-calendar-heure-hh-mm = الوقت (HH:MM)
desktop-calendar-duree-minutes = المدة (بالدقائق)
desktop-calendar-mettre-jour-evenements-2 = تحديث الأحداث
desktop-calendar-choisissez-evenements-qui-apparaissent-venir = اختر الأحداث التي تظهر في «القادم» والأحداث التي تذكّرك.
desktop-calendar-aucun-evenement-instant = لا توجد أحداث حتى الآن.
desktop-calendar-prevenir = تذكير
desktop-calendar-supprimer-evenement = حذف الحدث
desktop-calendar-enregistrer-modifications = حفظ التغييرات
desktop-calendar-cours-examens-2 = المقررات والامتحانات
desktop-calendar-aucun-cours-ajoutez-importez-syllabus = لا توجد مقررات. أضف مقررًا أو استورد خطة مقرر.
desktop-calendar-ouvrir-dossier = فتح المجلد
desktop-calendar-creer-dossier = إنشاء مجلد
desktop-calendar-supprimer-cours = حذف المقرر
desktop-calendar-ajouter-examen = إضافة امتحان
desktop-calendar-ajouter-seances = إضافة حصص
desktop-calendar-modifier-date = تعديل التاريخ
desktop-calendar-ajouter-date = إضافة تاريخ
desktop-calendar-partiel-rendu-devoir = امتحان منتصف الفصل، تسليم واجب…
desktop-calendar-heure-facultative = الوقت (اختياري)
desktop-calendar-hh-mm = HH:MM
desktop-calendar-modifier-seances = تعديل الحصص
desktop-calendar-cours-magistral-td = محاضرة، حصة تطبيقية…
desktop-calendar-debut-hh-mm = البداية (HH:MM)
desktop-calendar-fin-hh-mm = النهاية (HH:MM)
desktop-calendar-lieu-facultatif = المكان (اختياري)
desktop-calendar-verifier-cours = مراجعة المقرر
desktop-calendar-import-syllabus = استيراد خطة المقرر
desktop-calendar-seances = الحصص
desktop-calendar-ajouter-seance = إضافة حصة
desktop-calendar-dates = التواريخ
desktop-calendar-cours-n-pas-pu-etre = تعذرت إضافة المقرر. أعد المحاولة.
desktop-calendar-ajout = جارٍ الإضافة…
desktop-calendar-encre-rappel = Dowze Note — تذكير
desktop-calendar-enregistrez-sa-note = سجّله في ملاحظته.
desktop-billing-conseillee = موصى بها
desktop-billing-offre = خطتك
desktop-billing-offre-geree-organisation-contactez-son = تدير مؤسستك خطتك: تواصل مع مسؤولها للترقية.
desktop-billing-paiement-s-ouvre-navigateur-paiement = تُفتح صفحة الدفع في متصفحك (دفع آمن). ثم تعود إلى Dowze Note تلقائيًا.
desktop-billing-connectez-compte-encre-reglages-synchronisation = اربط حساب Dowze Note الخاص بك (الإعدادات ▸ المزامنة) لتغيير الخطة.
desktop-billing-toujours-cours-paiement-bien-recu = لا يزال قيد التنفيذ: تم استلام دفعتك، وقد يستغرق التفعيل دقيقة.
desktop-billing-instant-nous-confirmons-paiement = لحظة، نؤكد دفعتك.
desktop-billing-abonnement-lie-compte-encre-sans = اشتراكك مرتبط بحساب Dowze Note الخاص بك. بدون حساب (لا خادم في الإعدادات ▸ المزامنة)، يعمل Dowze Note على هذا الجهاز بلا حد للملاحظات؛ أما ميزات الذكاء الاصطناعي والمزامنة فتتطلب حسابًا.
desktop-billing-offre-actuelle = الخطة الحالية
desktop-billing-abonne = مشترك
desktop-billing-allez-plus-loin-avec-notes = افعل المزيد بملاحظاتك
desktop-billing-notes-illimitees-synchronisation-resumes-quiz = ملاحظات غير محدودة، ومزامنة، وملخصات، واختبارات، ونسخ، حسب الخطة.
desktop-billing-code-essai = رمز أو فترة تجريبية
desktop-billing-actualiser-mes-droits = تحديث خطتي
desktop-billing-questions-frequentes = الأسئلة الشائعة
desktop-billing-abonnement-suit-compte-encre-connectez = • يتبع اشتراكك حساب Dowze Note الخاص بك: سجّل الدخول بالحساب نفسه على أجهزتك الأخرى.
desktop-billing-vous-avez-paye-mais-offre = • دفعت ولم تتغير خطتك؟ استخدم «تحديث خطتي»؛ وإلا فتواصل مع الدعم.

## Bureau : textes avec valeurs (Tr.t1 / t2 / t3)
desktop-app-deplacer = نقل { $a }
desktop-app-dupliquer = تكرار { $a }
desktop-app-masquer = إخفاء { $a }
desktop-app-ajouter = إضافة { $a }
desktop-app-papier = الورق { $a }
desktop-app-exporter = تصدير «{ $a }»
desktop-app-ouverte = { " " }· مفتوحة
desktop-app-modele = القالب { $a }، { $b }
desktop-app-connecter-encre = ربط { $a } بـ Dowze Note
desktop-app-pourra = سيتمكن { $a } من:
desktop-app-autoriser = السماح لـ { $a }
desktop-app-retournez-continuer = عُد إلى { $a } للمتابعة.
desktop-app-modification = تاريخ التعديل
desktop-app-creation = تاريخ الإنشاء
desktop-app-modification-s-attente-envoi = تغييرات بانتظار الإرسال: { $a }
desktop-app-serveur = الخادم: { $a }
desktop-app-usage-mois-ci = الاستخدام هذا الشهر: { $a }
desktop-app-note-s-recuperables-pendant-30 = عدد الملاحظات: { $a }. قابلة للاستعادة لمدة 30 يومًا، ثم تُحذف نهائيًا. تعود الملاحظة المستعادة إلى مجلدها، أو إلى «غير مصنفة».
desktop-app-enregistrement-cours-2 = تسجيل قيد التنفيذ في { $a }
desktop-app-enregistrement-cours-3 = تسجيل قيد التنفيذ في «{ $a }» · { $b }
desktop-audio-extra-source-enregistrement = مصدر التسجيل: { $a }
desktop-audio-extra-autorise = مسموح
desktop-audio-extra-refuse-autorisez-encre-reglages-systeme = مرفوض: اسمح لـ Dowze Note في إعدادات النظام
desktop-audio-extra-pas-encore-demande-systeme-demandera = لم يُطلب بعد: سيطلبه النظام عند أول تسجيل
desktop-audio-extra-verifie-enregistrement-systeme-ne-permet = يُتحقق منه عند التسجيل (لا يسمح النظام للتطبيقات بقراءته)
desktop-audio-extra-indisponible-cet-ordinateur = غير متاح على هذا الكمبيوتر
desktop-audio-extra-db = { $a } dB
desktop-audio-extra-telechargement = ، جارٍ التنزيل { $a }%
desktop-audio-extra-telechargement-2 = جارٍ التنزيل… { $a }%
desktop-audio-extra-telechargement-interrompu-reprise-possible = توقف التنزيل مؤقتًا عند { $a }% (يمكن استئنافه)
desktop-audio-extra-supprimer-modele = حذف النموذج { $a }
desktop-audio-extra-langue-transcription = لغة النسخ: { $a }
desktop-audio-extra-telechargement-modele = جارٍ تنزيل النموذج… { $a }%
desktop-audio-extra-transcription = جارٍ النسخ… { $a }%
desktop-audio-extra-modele = النموذج: { $a }
desktop-audio-extra-lire-passage = التشغيل من { $a }: { $b }
desktop-audio-extra-sous-titres-direct = الترجمة المباشرة: { $a }
desktop-billing-mensuel = شهري
desktop-billing-annuel = سنوي
desktop-billing-choisir = اختيار { $a }
desktop-calendar-connecte = متصل بـ { $a }
desktop-calendar-ajoute-vous = { " " }· أضفته أنت
desktop-calendar-supprimer = حذف «{ $a }»
desktop-calendar-examen = امتحان
desktop-calendar-termine = { " " }· انتهى
desktop-calendar-modifier = تعديل «{ $a }»
desktop-calendar-retirer = إزالة «{ $a }»
desktop-editor-style-favori = النمط المفضّل { $a }
desktop-editor-couleur-recente = لون حديث { $a }
desktop-editor-teinte-nuance = الصبغة { $a }، الدرجة { $b }
desktop-editor-page-note = صفحة الملاحظة { $a }
desktop-editor-taille = الحجم { $a }
desktop-editor-page-2 = الصفحة { $a }
desktop-editor-arreter-enregistrement = إيقاف التسجيل، { $a }
desktop-editor-vitesse-2 = السرعة { $a }
desktop-editor-pause = متوقف مؤقتًا ·{ " " }
desktop-editor-enregistrement = جارٍ التسجيل ·{ " " }
desktop-editor-graves = الترددات المنخفضة
desktop-editor-bas-mediums = المتوسطة المنخفضة
desktop-editor-mediums = المتوسطة
desktop-editor-aigus = الترددات العالية
desktop-editor-brillance = الحضور
desktop-editor-microphone-2 = الميكروفون { $a }
desktop-editor-enregistrement-commence-2 = يبدأ التسجيل خلال { $a }
desktop-editor-restante-s = المتبقي: { $a }
desktop-editor-vue-s = تمت رؤيتها: { $a }
desktop-editor-cartes-2 = { $a }، عدد البطاقات: { $b }
desktop-editor-carte-s = عدد البطاقات: { $a }
desktop-editor-nouvelle-s = جديدة: { $a }
desktop-editor-cours-apprentissage = قيد التعلّم: { $a }
desktop-editor-revoir = للمراجعة: { $a }
desktop-editor-supprimer-carte = حذف البطاقة { $a }
desktop-editor-modification-s-attente = ، تغييرات معلّقة: { $a }
desktop-editor-synthese-quiz-fiches = الملخص، الاختبار، البطاقات التعليمية
desktop-editor-etude-ia-serveur-non-configure = الدراسة بالذكاء الاصطناعي: الخادم غير مُعدّ
desktop-editor-discussion-serveur-non-configure = الدردشة: الخادم غير مُعدّ
desktop-editor-fermer-onglet = إغلاق علامة التبويب { $a }
desktop-editor-zoom = التكبير { $a }
desktop-editor-convertir-texte-indisponible-version = تحويل إلى نص: غير متاح في هذا الإصدار
desktop-editor-convertir-latex-indisponible-version = تحويل إلى LaTeX: غير متاح في هذا الإصدار
desktop-editor-convertir-graphe-indisponible-version = تحويل إلى رسم بياني: غير متاح في هذا الإصدار
desktop-editor-aucun-autocollant-selectionnez-traits-lasso = لا توجد ملصقات. حدد بعض الخطوط باللاسو، ثم اختر «حفظ كملصق».
desktop-editor-autocollant-2 = الملصق { $a }
desktop-learn-usage-ia = استخدام الذكاء الاصطناعي: { $a }
desktop-learn-question = السؤال { $a } من { $b }
desktop-learn-score = النتيجة: { $a }%
desktop-learn-juste-s-fausse-s-passee = صحيحة: { $a } · خاطئة: { $b } · متخطاة: { $c }
desktop-learn-courte = قصير
desktop-learn-longue = طويل
desktop-learn-synthese = الملخص { $a }
desktop-learn-questions-pretes = الأسئلة الجاهزة: { $a }
desktop-learn-paquet-fiches-ajoute-note-il = أُضيفت المجموعة «{ $a }» (عدد البطاقات: { $b }) إلى الملاحظة: ستصل عبر المزامنة.
desktop-learn-fiches-generees-note-lecture-seule = البطاقات المُنشأة: { $a } (الملاحظة للقراءة فقط: لم تُضف).
desktop-learn-inserer-quand-meme = الإدراج على أي حال
desktop-learn-vous = أنت: { $a }
desktop-learn-image-s-jointe-s = الصور المرفقة: { $a }
desktop-learn-interrompu = { " " }(متوقف)
desktop-learn-assistant = المساعد: { $a }
desktop-learn-sources-note-s-citee-s = المصادر: الملاحظات المذكورة: { $a }
desktop-learn-toute-bibliotheque = المكتبة بالكامل
desktop-learn-retirer = إزالة { $a }
desktop-library-separateur = الفاصل { $a }
desktop-library-dossier-notes = المجلد { $a }، عدد الملاحظات: { $b }
desktop-library-note = الملاحظة { $a }، { $b }
desktop-library-supprimee-j-restants = محذوفة · الأيام المتبقية: { $a }
desktop-library-pages = عدد الصفحات: { $a }
desktop-library-page = عدد الصفحات: { $a }
desktop-library-menu-note = قائمة الملاحظة { $a }
desktop-library-notes-selectionnees = الملاحظات المحددة: { $a }
desktop-library-trier = الفرز حسب { $a }
desktop-recognize-langue-globale-2 = اللغة العامة ({ $a })
desktop-recognize-non-reconnue-moteur = { " " }(غير مدعومة في هذا المحرك)
desktop-recognize-langue-ecriture-note = لغة الكتابة اليدوية للملاحظة: { $a }
desktop-recognize-langue-ecriture-2 = لغة الكتابة اليدوية: { $a }
desktop-recognize-moteur-ecriture = محرك الكتابة اليدوية: { $a }
desktop-recognize-mo = { $a } · { $b } م.ب
desktop-recognize-echec = فشل: { $a }
desktop-recognize-telecharger = تنزيل { $a }
desktop-recognize-taille-mo-enregistre-cache-encre = الحجم: { $a } م.ب · يُحفظ في ذاكرة Dowze Note المؤقتة (يُعاد استخدامه لاحقًا، ويمكن إزالته من الإعدادات).
desktop-recognize-telechargement-mo = جارٍ التنزيل… { $a }% ({ $b } / { $c } م.ب)
desktop-recognize-apercu-indisponible = المعاينة غير متاحة: { $a }
desktop-audio-extra-transcrit-2 = تم النسخ · { $a }

## Bureau : messages produits par Rust (toasts, erreurs, dialogues)
desktop-audio-enregistrement-exporte = تم تصدير التسجيل
desktop-calendar-cours = المقررات
desktop-calendar-examens-echeances = الامتحانات والمواعيد النهائية
desktop-calendar-autres = أخرى
desktop-calendar-min = { $a } · خلال { $b } دقيقة
desktop-calendar-1-min = { $a } · خلال دقيقة واحدة
desktop-calendar-commence-maintenant = { $a } · يبدأ الآن
desktop-calendar-cours-ajoute-calendrier = تمت إضافة المقرر إلى التقويم.
desktop-engines-copie-arrive = النسخة في الطريق…
desktop-engines-copies-creees-notes-synchronisees-arrivent = تم إنشاء النسخ؛ والملاحظات المتزامنة في الطريق…
desktop-engines-importer-cartes = استيراد البطاقات
desktop-engines-cartes-txt-csv-anki = البطاقات (TXT، CSV، Anki)
desktop-engines-exporter-texte = تصدير النص
desktop-engines-exporter-pages-images = تصدير الصفحات كصور
desktop-engines-image-s-exportee-s = الصور المُصدَّرة: { $a } إلى { $b }
desktop-engines-images-ajoutees-pages = أُضيفت الصور كصفحات
desktop-engines-images-importees-page-image = تم استيراد الصور (صفحة لكل صورة)
desktop-engines-import-images-impossible = تعذر استيراد الصور
desktop-engines-export-bibliotheque-impossible = تعذر تصدير المكتبة
desktop-engines-restaurer-archive = استعادة أرشيف
desktop-engines-archive-encre = أرشيف Dowze Note
desktop-engines-note-s-restauree-s = الملاحظات المستعادة: { $a }
desktop-engines-ignoree-s = ، المتخطاة: { $a }
desktop-engines-choisissez-abord-paquet = اختر مجموعة أولًا
desktop-engines-exporter-cartes = تصدير البطاقات
desktop-learn-importee-note-arrive-synchronisation = تم استيراد «{ $a }»: ستصل الملاحظة عبر المزامنة.
desktop-learn-note-n-pas-encore-cet = هذه الملاحظة ليست على هذا الجهاز بعد
desktop-learn-ouverture-impossible = تعذر الفتح: { $a }
desktop-learn-page-s-ajoutee-s-depuis = الصفحات المضافة من «{ $b }»: { $a }
desktop-learn-importe-nouvelle-note = تم استيراد «{ $a }» كملاحظة جديدة
desktop-learn-creee-serveur-elle-arrive-synchronisation = تم إنشاء «{ $a }» على الخادم: ستصل عبر المزامنة
desktop-learn-ouvrez-abord-note = افتح ملاحظة أولًا
desktop-learn-texte-transcriptions-reunis-notes-completes = دُمج النص والنصوص المنسوخة في ملاحظات كاملة
desktop-learn-synthese-inseree-note-z-annuler = أُدرج الملخص في الملاحظة (⌘Z للتراجع)
desktop-learn-copie-presse-papiers-markdown = تم النسخ إلى الحافظة (Markdown)
desktop-learn-joindre-images = إرفاق صور
desktop-learn-images = الصور
desktop-learn-lecture-impossible = تعذرت القراءة: { $a }
desktop-learn-ouvrez-abord-note-qui-recevra = افتح أولًا الملاحظة التي ستستقبل المستند
desktop-learn-convertir-document-office-serveur = تحويل مستند Office (الخادم)
desktop-learn-conversion-serveur = جارٍ تحويل «{ $a }» على الخادم…
desktop-phase2-presentation-note-gauche-recopiee-autre = العرض التقديمي: تُنسخ الملاحظة اليسرى على الشاشة الأخرى (Esc للإيقاف).
desktop-phase2-ouvrez-seconde-note-vue-partagee = افتح ملاحظة ثانية (العرض المنقسم) لنسخها على الشاشة.
desktop-phase2-reponse-inattendue = رد غير متوقع
desktop-phase2-modele-applique = تم تطبيق القالب «{ $a }»
desktop-phase2-enregistre-inserer-autocollant = تم حفظ «{ $a }» (إدراج ▸ ملصق)
desktop-phase2-trait-s-cree-s-partir = الخطوط المُنشأة من الصورة: { $a }
desktop-phase2-pipette-rien-lire-ici = القطّارة: لا شيء لقراءته هنا.
desktop-phase2-import-impossible = تعذر استيراد «{ $a }»
desktop-phase2-fichier-s-importe-s = الملفات المستوردة: { $a }
desktop-phase2-aucune-note = لا توجد ملاحظة
desktop-platform-pdf-illisible-impression = لا يمكن قراءة ملف PDF هذا للطباعة
desktop-platform-aucune-application-ne-sait-imprimer = لا يوجد تطبيق يمكنه طباعة ملفات PDF
desktop-platform-ouverture-code = فتح { $a }: الرمز { $b }
desktop-platform-ouverture = فتح { $a }: { $b }
desktop-platform-lien-non-ouvert-schema-non = لم يُفتح الرابط (مخطط غير مدعوم): { $a }
desktop-platform-affichage = عرض { $a }: { $b }
desktop-recognize-lecture-pdf-scannes-images-ecriture = يقرأ ملفات PDF الممسوحة ضوئيًا والصور، والكتابة اليدوية خارج macOS ‏(Apache-2.0).
desktop-recognize-formules-manuscrites-latex-mit = الصيغ المكتوبة بخط اليد ← LaTeX ‏(MIT).
desktop-recognize-lecture-secours-alphabet-latin-sans = قارئ احتياطي، الأبجدية اللاتينية بلا علامات تشكيل (MIT / Apache-2.0).
desktop-recognize-pages-ecriture-indexees-attente = صفحات الكتابة اليدوية المفهرسة: { $a }، قيد الانتظار: { $b }
desktop-recognize-page-s-document-lire = صفحات المستندات المتبقية للقراءة: { $a }
desktop-recognize-modele-installe-2 = تم تثبيت النموذج { $a }
desktop-recognize-telechargement-impossible = فشل التنزيل: { $a }
desktop-recognize-ecriture-convertie-texte = تم تحويل الكتابة اليدوية إلى نص
desktop-recognize-formule-convertie-latex = تم تحويل الصيغة إلى LaTeX
desktop-recognize-graphe-place = تم وضع الرسم البياني
desktop-recognize-conversion-formules-manuscrites-latex-utilise = يستخدم تحويل الصيغ المكتوبة بخط اليد إلى LaTeX نموذج Pix2Text MFR، الذي يُنزَّل مرة واحدة. يستمر التحويل فور تثبيته.
desktop-sys-transcription-terminee = اكتمل النسخ
desktop-sys-enregistrement-transcrit = تم نسخ تسجيلك.
desktop-sys-transcrite = تم نسخ «{ $a }».
desktop-sys-arretez-enregistrement-avant-quitter = أوقف التسجيل قبل الإنهاء.
desktop-sys-arretez-enregistrement-avant-redemarrer-mettre = أوقف التسجيل قبل إعادة التشغيل للتحديث.
desktop-sys-desactivee-reglages-systeme = معطّل في إعدادات النظام.
desktop-sys-autoriser-reglages-systeme-general-ouverture = اسمح به في إعدادات النظام ▸ عام ▸ عناصر تسجيل الدخول.
desktop-sys-indisponible = غير متاح: { $a }
desktop-sys-mises-jour-gerees-hors-encre = تُدار التحديثات خارج Dowze Note (إصدار تطوير أو حزمة نظام).
desktop-sys-aucun-flux-mises-jour-configure = لم يُعدّ أي مصدر للتحديثات.
desktop-sys-pas-encore-verifie = لم يُتحقق بعد.
desktop-sys-recherche-mises-jour = جارٍ البحث عن تحديثات…
desktop-sys-encre-jour = Dowze Note محدَّث.
desktop-sys-telechargement-mise-jour = جارٍ تنزيل التحديث… { $a }%
desktop-sys-version-prete-redemarrer-installer = الإصدار { $a } جاهز: أعد التشغيل لتثبيته.
desktop-sys-echec-mise-jour = فشل التحديث: { $a }
desktop-sys-ouverture-session = عنصر تسجيل الدخول: { $a }
desktop-text-sur = { $a } من { $b }
desktop-text-resultat-s = عدد النتائج: { $a }
desktop-transcribe-passage-trouve-enregistrement = عُثر على المقطع في التسجيل عند { $a }
desktop-transcribe-aucune-transcription-copier = لا يوجد نص منسوخ لنسخه
desktop-transcribe-transcription-copiee = تم نسخ النص المنسوخ
desktop-app-supprimer-definitivement-notes = هل تريد حذف { $a } ملاحظة نهائيًا؟
desktop-app-supprimer-note = هل تريد حذف هذه الملاحظة؟
desktop-app-supprimer-notes = هل تريد حذف { $a } ملاحظة؟
desktop-app-notes-restent-30-jours-supprimees = تبقى الملاحظات في «المحذوفة مؤخرًا» لمدة 30 يومًا.
desktop-app-supprimer = هل تريد حذف «{ $a }»؟
desktop-app-dossier-ses-sous-dossiers-note = سينتقل المجلد ومجلداته الفرعية والملاحظات (عددها: { $a }) إلى «المحذوفة مؤخرًا».
desktop-app-deplacer-note-vers = نقل الملاحظة إلى…
desktop-app-deplacer-notes-vers = نقل { $a } ملاحظة إلى…
desktop-app-toutes-notes-supprimees-seront-effacees = ستُمسح كل الملاحظات المحذوفة نهائيًا.
desktop-app-inserer-image = إدراج صورة
desktop-app-aucune-note-ouverte = لا توجد ملاحظة مفتوحة
desktop-app-insertion-impossible = تعذر إدراج «{ $a }»
desktop-app-importer-encre = استيراد إلى Dowze Note
desktop-app-documents-images = المستندات والصور
desktop-app-inserer-pdf-images-pages = إدراج ملف PDF أو صور كصفحات
desktop-app-pdf-images = PDF والصور
desktop-app-page-s = عدد الصفحات: { $a }
desktop-app-import-note-compiler-avec-fonction = استيراد ‎.note: قم بالبناء مع الميزة legacy-note
desktop-app-conversion-office-compiler-avec-fonction = تحويل Office: قم بالبناء مع الميزة office (يتطلب LibreOffice)
desktop-app-note-importee = تم استيراد الملاحظة
desktop-app-disposition-paginee-appliquee = تم تطبيق التخطيط المقسّم إلى صفحات
desktop-app-disposition-sans-pages-appliquee = تم تطبيق التخطيط بلا صفحات
desktop-app-tableau-blanc-applique = تم تطبيق السبورة البيضاء
desktop-app-six-niveaux-dossiers-plus = ستة مستويات من المجلدات كحد أقصى.
desktop-app-deplacement-impossible-boucle-plus-six = يتعذر النقل (حلقة أو أكثر من ستة مستويات).
desktop-app-rien-verrouille-page = لا يوجد شيء مقفل في هذه الصفحة
desktop-app-element-s-deverrouille-s = العناصر التي أُلغي قفلها: { $a }
desktop-app-verrouille-clic-droit-page-deverrouiller = مقفل — انقر بزر الماوس الأيمن على الصفحة لإلغاء القفل
desktop-engines-exporte = تم التصدير: { $a }
desktop-engines-ecriture-impossible = تعذرت كتابة الملف
desktop-audio-exporter-enregistrement = تصدير التسجيل
desktop-learn-conversion-office = تحويل Office
desktop-learn-documents = المستندات
desktop-phase2-autocollant-numero = الملصق { $a }
desktop-phase2-couleur-prise = اللون الملتقط: { $a }
desktop-sys-enregistrement-audio-cours = تسجيل صوتي قيد التنفيذ
desktop-sys-lien-non-reconnu = رابط Dowze Note غير معروف.
desktop-text-formule-erreur = الصيغة: { $a }
desktop-app-conversion-erreur = التحويل: { $a }
desktop-calendar-kind-course = مقرر
desktop-calendar-kind-deadline = موعد نهائي

# Compte : e-mail et mot de passe (comptes Supabase)
web-account-intro = حساب واحد للموقع ولكل تطبيقات Dowze Note.
web-account-name = الاسم (اختياري)
web-account-password = كلمة المرور
web-account-sign-in = تسجيل الدخول
web-account-create = إنشاء حساب
web-account-switch-login = لديك حساب؟ سجّل الدخول
web-account-switch-register = ليس لديك حساب؟ أنشئ واحدًا

# Étiquettes et barre latérale de la bibliothèque
desktop-library-tags = Tags
desktop-library-edit-tags = Edit tags…
desktop-library-tags-hint = Separate tags with commas.
desktop-library-collapse-sidebar = Collapse sidebar
desktop-library-expand-sidebar = Expand sidebar
desktop-library-resize-sidebar = Resize sidebar
