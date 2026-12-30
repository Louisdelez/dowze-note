# MACHINE-TRANSLATED DRAFT: to be reviewed by a native speaker before release.
# Dowze Note — shell texts (Portuguese).

## Common
common-ok = OK
common-cancel = Cancelar
common-close = Fechar
common-later = Mais tarde
settings-title = Configurações

## Sign-in
auth-title = Entrar
auth-intro = Entre para sincronizar suas notas e usar o Learn, o chat e o calendário.
auth-server = Servidor Dowze Note
auth-server-missing = Informe primeiro o endereço do servidor Dowze Note.
auth-email = Endereço de e-mail
auth-send-link = Enviar um link de acesso por e-mail
auth-link-sent = Link enviado para { $email }: abra-o neste dispositivo.
auth-apple = Continuar com a Apple
auth-or = ou
auth-signing-in = Entrando…
auth-signed-in = Conectado como { $email }.
auth-invalid-email = Endereço de e-mail inválido.
auth-offline = Não foi possível acessar o servidor. Verifique sua conexão e o endereço do servidor.
auth-sso-required = Sua organização exige o próprio sistema de login (SSO).
auth-link-expired = Este link expirou ou já foi usado. Solicite um novo.
auth-not-supported = Este servidor ainda não oferece este método de login.
auth-too-many = Tentativas demais. Tente novamente em alguns minutos.
auth-failed = Falha ao entrar.
auth-apple-failed = O login com a Apple não foi concluído.
auth-session-expired = Sua sessão expirou: entre novamente.

## Account (settings)
account-header = Conta
account-signed-in-as = Conectado: { $email }
account-signed-out = Não conectado
account-sign-in = Entrar…
account-sign-out = Sair
account-sign-out-title = Sair da conta?
account-sign-out-message = Suas notas continuam neste dispositivo; a sincronização para até você entrar novamente.
account-delete = Apagar conta…
account-delete-title = Apagar sua conta?
account-delete-message = Sua conta e todos os seus dados no servidor (notas, gravações, assinatura vinculada) serão apagados permanentemente após { $days } dias. Você será desconectado de todos os seus dispositivos. Durante esse período, basta entrar novamente para cancelar. Uma assinatura da App Store é cancelada nos ajustes de assinaturas da Apple.
account-delete-confirm = Apagar
account-delete-scheduled = Exclusão agendada para { $date }.
account-delete-cancel-hint = Entre novamente antes dessa data para cancelar a exclusão.
account-delete-cancel = Cancelar exclusão (entrar)…
account-delete-failed = Não foi possível solicitar a exclusão: { $reason }
account-subscriptions = Gerenciar assinatura da App Store

## AI consent
consent-title-learn = O Learn usa IA
consent-title-chat = O chat usa IA
consent-title-syllabus = A análise do programa de curso usa IA
consent-body = Para responder, o conteúdo relevante (texto das notas, transcrições, sua pergunta, o documento do programa de curso) é enviado ao nosso servidor e depois à Anthropic, que o processa para produzir a resposta. A Anthropic não o usa para treinar seus modelos. Você pode retirar este consentimento a qualquer momento em Configurações › Conta.
consent-body-minor = A IA está desativada por padrão na sua conta. Se você ativá-la, o conteúdo relevante será enviado à Anthropic para processamento.
consent-accept = Concordo
consent-enable = Ativar a IA
consent-decline = Não usar IA
consent-blocked-minor = Os recursos de IA não estão disponíveis para sua faixa etária.
consent-blocked-org = Sua escola desativou os recursos de IA.
consent-settings = Recursos de IA (Learn, chat, programa de curso)
consent-on = Consentimento dado em { $date }
consent-off = Sem consentimento
consent-withdraw = Retirar consentimento
consent-withdrawn = Consentimento retirado: nenhum conteúdo é mais enviado à IA.
consent-grant = Dar consentimento…

## Reporting an AI answer
report-button = Denunciar esta resposta
report-title = Por que você está denunciando esta resposta?
report-reason-inaccurate = Incorreta ou enganosa
report-reason-harmful = Prejudicial
report-reason-offensive = Ofensiva
report-reason-sexual = Conteúdo sexual
report-reason-self-harm = Automutilação ou suicídio
report-reason-privacy = Violação de privacidade
report-reason-copyright = Violação de direitos autorais
report-reason-other = Outro motivo
report-comment = Adicionar detalhes (opcional)
report-send = Enviar
report-thanks = Obrigado: a denúncia foi enviada.
report-queued = Denúncia salva: ela será enviada assim que possível.

## Editor and library
editor-assets-loading = { $count ->
    [one] 1 item sendo baixado…
   *[other] { $count } itens sendo baixados…
}
library-duplicate-remote = A cópia chegará pela sincronização.
transcribe-disk-full = Espaço insuficiente: { $needed } MB necessários, { $free } MB disponíveis.
billing-restore-none = Nenhuma compra para restaurar.
billing-restore-failed = Não foi possível restaurar as compras: { $reason }

## Shell interface (migrated strings, keys ios-<screen>-…)
ios-app-defaut = Padrão
ios-app-import-impossible = Falha na importação
ios-app-ouvrir-note = Abrir nota
ios-app-presentation = Apresentação
ios-audio-aucun-enregistrement-cette-note = Nenhuma gravação nesta nota.
ios-audio-avancer-10-secondes = Avançar 10 segundos
ios-audio-exporter-wav = Exportar (WAV)…
ios-audio-lire = Reproduzir
ios-audio-masquer-encre-venir = Ocultar a tinta seguinte
ios-audio-montrer-encre-venir = Mostrar a tinta seguinte
ios-audio-passer-decompte = Pular contagem regressiva
ios-audio-pause = Pausar
ios-audio-reculer-10-secondes = Voltar 10 segundos
ios-audio-renommer-enregistrement = Renomear gravação
ios-audio-reprendre = Retomar
ios-audio-transcriptions = Transcrições…
ios-audio-vitesse = Velocidade
ios-audio-vitesse-lecture = Velocidade de reprodução
ios-billing-abonnement = Assinatura
ios-billing-abonnement-gere-par-votre-organisation = Assinatura gerenciada pela sua organização: entre em contato com o administrador.
ios-billing-abonnement-indisponible = Assinatura indisponível.
ios-billing-abonnement-votre-organisation-n-est = A assinatura da sua organização não está mais ativa.
ios-billing-achat-attente-autorisation = Compra aguardando aprovação.
ios-billing-activation-abonnement = Ativando assinatura…
ios-billing-actualiser = Atualizar
ios-billing-code-offre = Código de oferta
ios-billing-gere-par-apple = Gerenciada pela Apple
ios-billing-gerer-abonnement = Gerenciar assinatura
ios-billing-ne-se-reinitialise-jamais = , nunca é renovada
ios-billing-offres = Planos
ios-billing-ouverture-app-store = Abrindo a App Store…
ios-billing-plus-tard = Mais tarde
ios-billing-restaurer-achats = Restaurar compras
ios-billing-utiliser-code = Resgatar um código
ios-billing-valider = Resgatar
ios-billing-verification-achat = Verificando a compra…
ios-billing-vie = vitalício
ios-billing-voir-offres = Ver planos
ios-calendar-acces-calendrier-expire-reconnectez = O acesso ao calendário expirou: reconecte-o.
ios-calendar-ajout-cours = Adicionando curso…
ios-calendar-ajouter-cours = Adicionar curso
ios-calendar-ajouter-url-calendrier = Adicionar URL de calendário…
ios-calendar-analyse-syllabus-echoue = A análise do programa de curso falhou.
ios-calendar-aucun-evenement-venir = Nenhum evento próximo.
ios-calendar-calendrier = Calendário
ios-calendar-calendrier-indisponible = Calendário indisponível.
ios-calendar-chargement-evenements = Carregando eventos…
ios-calendar-compte-connecte-ne-donne-pas = A conta conectada não dá acesso ao calendário: reconecte-a e marque a opção do calendário.
ios-calendar-comptes = Contas
ios-calendar-connecte = Conectado
ios-calendar-connecter-google-agenda = Conectar o Google Agenda
ios-calendar-connecter-outlook-microsoft = Conectar o Outlook (Microsoft)
ios-calendar-cours = Cursos
ios-calendar-cours-2 = Agora
ios-calendar-deconnecter = Desconectar
ios-calendar-deconnecter-ce-calendrier = Desconectar este calendário?
ios-calendar-evenements-ce-compte-ne-seront = Os eventos desta conta não serão mais exibidos.
ios-calendar-fermer = Fechar
ios-calendar-flux-ics-webcal = Feed ICS ou webcal
ios-calendar-ignorer = Ignorar
ios-calendar-importer-syllabus = Importar um programa de curso…
ios-calendar-impossible-charger-evenements = Não foi possível carregar os eventos.
ios-calendar-jour-precedent = Dia anterior
ios-calendar-jour-suivant = Próximo dia
ios-calendar-nom-cours = Nome do curso
ios-calendar-nom-cours-toucher-modifier = Nome do curso (toque para editar)
ios-calendar-ouvre-note-lance-enregistrement = Abre a nota e inicia a gravação
ios-calendar-pdf-plan-cours = PDF do plano do curso
ios-calendar-pensez-prevenir-participants-avant-enregistrer = Lembre-se de avisar os participantes antes de gravar.
ios-calendar-reconnecter = Precisa ser reconectado
ios-calendar-rejoindre-reunion = Entrar na reunião
ios-calendar-sans-acces-agenda = Sem acesso ao calendário
ios-calendar-synchronisation = Sincronizando…
ios-calendar-synchroniser = Sincronizar
ios-calendar-termine = Terminado
ios-calendar-toucher-retirer = Toque para remover
ios-calendar-toute-journee = Dia inteiro
ios-calendar-url-calendrier = URL do calendário
ios-canvas-aucun-format-surface = nenhum formato de superfície
ios-canvas-ecrivez-avec-apple-pencil-pincez = Escreva com o Apple Pencil. Faça o gesto de pinça para ampliar.
ios-canvas-page-note = Página da nota
ios-canvas-surface-non-prise-charge = superfície não compatível
ios-common-ajouter = Adicionar
ios-common-ajouter-page = Adicionar página
ios-common-annuler = Cancelar
ios-common-application-non-prete = app não está pronto
ios-common-arreter-enregistrement = Parar gravação
ios-common-bibliotheque = Biblioteca
ios-common-calendrier = Calendário…
ios-common-desactive = Desativado
ios-common-dupliquer = Duplicar
ios-common-ecriture = Escrita
ios-common-enregistrer = Gravar
ios-common-export-impossible = Falha na exportação
ios-common-image = Imagem
ios-common-inserer = Inserir
ios-common-langue = Idioma
ios-common-legal-us = Ofício EUA
ios-common-lettre-us = Carta EUA
ios-common-ligne = Pautado
ios-common-modeles = Modelos
ios-common-note-fermee = nota fechada
ios-common-note-sans-titre = Nota sem título
ios-common-ok = OK
ios-common-ouvrir-nouvelle-fenetre = Abrir em nova janela
ios-common-palette = Paleta
ios-common-papier = Papel
ios-common-pointille = Pontilhado
ios-common-quadrille = Quadriculado
ios-common-reessayer = Tentar novamente
ios-common-reglages = Configurações
ios-common-renommer = Renomear
ios-common-renommer-2 = Renomear…
ios-common-retirer = Remover
ios-common-supprimer = Apagar
ios-common-transcriptions = Transcrições
ios-common-uni = Em branco
ios-editor-arreter-presentation = Parar apresentação
ios-editor-aucun-ecran-externe = Nenhuma tela externa
ios-editor-audio-note = Áudio da nota…
ios-editor-autocollants = Adesivos…
ios-editor-autorisez-encre-utiliser-micro-reglages = Permita que o Dowze Note use o microfone em Ajustes › Privacidade.
ios-editor-branchez-ecran-choisissez-recopie-ecran = Conecte uma tela ou escolha “Espelhar Tela” para uma TV AirPlay e tente novamente.
ios-editor-cartes-etude = Cartões de estudo…
ios-editor-changer-note = Trocar de nota…
ios-editor-conversion-impossible = Falha na conversão
ios-editor-disposition = Layout
ios-editor-enregistrement-impossible = Não é possível gravar
ios-editor-enregistrer-fichiers = Salvar em Arquivos
ios-editor-formule = Fórmula
ios-editor-gestionnaire-pages = Gerenciador de páginas
ios-editor-graphique = Gráfico…
ios-editor-image-depuis-fichiers = Imagem de Arquivos…
ios-editor-image-encre-depuis-fichiers = Imagem → tinta de Arquivos…
ios-editor-learn-chat = Learn e chat…
ios-editor-micro-non-autorise = Microfone não permitido
ios-editor-mode-concentration = Modo foco
ios-editor-modele = Modelo…
ios-editor-modeles-page = Modelos de página…
ios-editor-ntb-fichiers = .ntb para Arquivos…
ios-editor-options-note = Opções da nota
ios-editor-page-vierge = Página em branco
ios-editor-papier-format = Papel e tamanho…
ios-editor-partager-exporter = Compartilhar e exportar
ios-editor-pdf-fichiers = PDF para Arquivos…
ios-editor-photo = Foto…
ios-editor-photo-encre = Foto → tinta…
ios-editor-photos-pages = Fotos como páginas…
ios-editor-presenter-ecran-externe = Apresentar em tela externa
ios-editor-quitter-mode-concentration = Sair do modo foco
ios-editor-rechercher-note = Buscar na nota…
ios-editor-retablir = Refazer
ios-editor-tableau = Tabela
ios-editor-zone-texte = Caixa de texto
ios-features-aucun-autocollant-selectionnez-encre-puis = Nenhum adesivo. Selecione um trecho de tinta e depois “Salvar como adesivo”.
ios-features-autocollant = Adesivo
ios-features-autocollants = Adesivos
ios-features-modele = Modelo
ios-features-nouvel-autocollant = Novo adesivo
ios-features-nouvelle-page = Nova página
ios-features-recherche = Pesquisa
ios-features-rechercher = Buscar
ios-features-rechercher-note = Buscar na nota
ios-files-creation-impossible = não foi possível criar
ios-files-identifiant-invalide = identificador inválido
ios-files-note-introuvable = nota não encontrada
ios-files-notes-note-ne-sont-pas = Os arquivos .note ainda não podem ser importados no iPad (recurso de notas antigas).
ios-files-url-sans-chemin = URL sem caminho
ios-graph-active = Ativado
ios-graph-ajouter-fonction = Adicionar uma função
ios-graph-axes = Eixos
ios-graph-bornes-x = Intervalo de x
ios-graph-bornes-y = Intervalo de y
ios-graph-convertir-aussi-formules = Converter também as fórmulas
ios-graph-courbes-seules = Somente curvas
ios-graph-ecriture-manuscrite = Escrita à mão
ios-graph-exemples-x-2-sin-x = Exemplos: x^2, sin(x), y = 2x + 1, g(x) = ln x.
ios-graph-fonction = Função
ios-graph-fonctions = Funções
ios-graph-graduations = Marcações em π
ios-graph-graphique = Gráfico
ios-graph-indexer-ecriture-recherche = Indexar escrita à mão para pesquisa
ios-graph-langue-ecriture = Idioma da escrita à mão
ios-graph-modifier-graphique = Editar gráfico
ios-graph-nouvelle-fonction = Nova função
ios-graph-placer = Posicionar
ios-graph-points-remarquables = Pontos notáveis
ios-graph-quadrillage = Grade
ios-graph-reconnaissance-indisponible-cet-appareil = Reconhecimento indisponível neste dispositivo.
ios-graph-reconnaissance-utilise-apple-vision-appareil = O reconhecimento usa o Apple Vision no dispositivo. A indexação é feita quando o aparelho está ocioso, uma página por vez.
ios-keys-affichage = Visualização
ios-learn-actions-mener = Tarefas
ios-learn-ajoute-note = , adicionado à nota
ios-learn-annule = Cancelado
ios-learn-arreter = Parar
ios-learn-autoriser = Permitir
ios-learn-commencer-quiz = Iniciar quiz
ios-learn-completer-mes-notes = Completar minhas notas
ios-learn-conversations-precedentes = Conversas anteriores
ios-learn-discuter-cette-note = Conversar sobre esta nota
ios-learn-discuter-toutes-mes-notes = Conversar sobre todas as minhas notas
ios-learn-ecrire-message = Escreva uma mensagem…
ios-learn-envoyer = Enviar
ios-learn-etudier-cette-note = Estudar esta nota
ios-learn-explique-moi = Explicar
ios-learn-fermer-quiz = Fechar quiz
ios-learn-fiches = Cartões de estudo
ios-learn-learn-chat-utilisent-serveur-encre = O Learn e o chat usam o servidor Dowze Note: entre em Configurações › Conta.
ios-learn-message = Mensagem
ios-learn-nouvelle-conversation = Nova conversa
ios-learn-passer = Pular
ios-learn-points-cles = Pontos principais
ios-learn-pret = Pronto
ios-learn-question-precedente = Pergunta anterior
ios-learn-question-suivante = Próxima pergunta
ios-learn-quota-ia-atteint-cette-periode = Cota de IA atingida neste período.
ios-learn-recommencer = Recomeçar
ios-learn-refuser = Recusar
ios-learn-synthese = Resumo
ios-learn-textes-trous = Preencher lacunas
ios-learn-vous = Você
ios-library-ajouter-aux-favorites = Adicionar aos favoritos
ios-library-cette-action-est-irreversible = Esta ação não pode ser desfeita.
ios-library-corbeille = Lixeira
ios-library-date-creation = Data de criação
ios-library-date-modification = Data de modificação
ios-library-deplacer-vers = Mover para
ios-library-deplier = Expandir
ios-library-discuter-mes-notes = Conversar sobre minhas notas…
ios-library-dossiers = Pastas
ios-library-favorite = Favorito
ios-library-favorites = Favoritos
ios-library-grille = Grade
ios-library-importer = Importar…
ios-library-impossible-ouvrir-note = Não foi possível abrir a nota
ios-library-liste = Lista
ios-library-mettre-corbeille = Mover para a lixeira
ios-library-non-classees = Não arquivadas
ios-library-notes-seront-supprimees-definitivement = As notas serão apagadas permanentemente.
ios-library-nouveau-dossier = Nova pasta
ios-library-nouveau-separateur = Novo divisor
ios-library-nouveau-sujet = Novo assunto
ios-library-nouveau-sujet-separateur = Novo assunto ou divisor
ios-library-nouvelle-note = Nova nota
ios-library-ouvrir = Abrir
ios-library-partager-ntb = Compartilhar como .ntb…
ios-library-partager-pdf = Compartilhar como PDF…
ios-library-presentation-tri = Visualização e ordenação
ios-library-recentes = Recentes
ios-library-rechercher-notes = Pesquisar notas
ios-library-recuperer = Recuperar
ios-library-renommer-dossier = Renomear pasta
ios-library-renommer-note = Renomear nota
ios-library-replier = Recolher
ios-library-retirer-favorites = Remover dos favoritos
ios-library-sujets = Assuntos
ios-library-supprimees-recemment = Apagadas recentemente
ios-library-supprimer = Apagar…
ios-library-supprimer-definitivement = Apagar permanentemente?
ios-library-supprimer-definitivement-2 = Apagar permanentemente…
ios-library-supprimer-dossier = Apagar a pasta?
ios-library-titre = Título
ios-library-touchez-deux-fois-ouvrir-actions = Toque duas vezes para abrir. Ações no rotor.
ios-library-trier-par = Ordenar por
ios-library-vider = Esvaziar
ios-library-vider-corbeille = Esvaziar a lixeira?
ios-library-vider-corbeille-2 = Esvaziar lixeira…
ios-pages-pages = Páginas
ios-pages-pivoter-droite = Girar para a direita
ios-pages-pivoter-gauche = Girar para a esquerda
ios-pages-signet = , com marcador
ios-pages-signet-2 = Marcador
ios-pages-supprimer-page = Apagar página
ios-pages-touchez-deux-fois-y-aller = Toque duas vezes para ir até ela.
ios-paper-cette-page = Esta página
ios-paper-toutes-pages = Todas as páginas
ios-photos-aucun-trait-insere = Nenhum traço inserido.
ios-photos-aucun-trait-reconnu-image = Nenhum traço foi encontrado na imagem.
ios-photos-image-illisible = imagem ilegível
ios-photos-photos-indisponibles = Fotos indisponíveis
ios-photos-selecteur-photos-n-est-pas = O seletor de fotos não está disponível neste dispositivo.
ios-services-achats-desactives-cet-appareil = As compras estão desativadas neste dispositivo.
ios-services-calendrier-synchronise = Calendário sincronizado.
ios-services-connexion-calendrier-impossible = Não foi possível conectar o calendário.
ios-services-deconnexion-impossible = Não foi possível desconectar.
ios-services-lien-calendrier-illisible = Link de calendário ilegível.
ios-services-produit-indisponible-app-store = Produto indisponível na App Store.
ios-services-rejoindre = Entrar
ios-services-retirez-aussi-acces-encre-votre = Remova também o acesso do Dowze Note na sua conta Microsoft.
ios-services-synchronisation-calendrier-echoue = A sincronização do calendário falhou.
ios-settings-abonnement = Assinatura…
ios-settings-apercu-pointe-survol = Pré-visualização da ponta ao passar o Pencil
ios-settings-apparence = Aparência
ios-settings-clair = Claro
ios-settings-comme-reglages-systeme = Igual aos ajustes do sistema
ios-settings-dessiner-doigt = Desenhar com o dedo
ios-settings-double-tap = Toque duplo
ios-settings-exporter-bibliotheque = Exportar biblioteca…
ios-settings-format = Tamanho
ios-settings-formes-parfaites-tracer-puis-maintenir = Formas perfeitas (desenhe e segure)
ios-settings-gestes = Gestos
ios-settings-gomme-temporaire = Borracha temporária
ios-settings-importer-notes-pdf-images-cartes = Importar (notas, PDF, imagens, cartões, arquivo compactado)…
ios-settings-nouvelles-notes = Novas notas
ios-settings-outil-actuel-gomme = Ferramenta atual ↔ borracha
ios-settings-outil-actuel-precedent = Ferramenta atual ↔ anterior
ios-settings-outil-precedent = Ferramenta anterior
ios-settings-outil-precedent-temporaire = Ferramenta anterior temporária
ios-settings-palette-couleurs = Paleta de cores
ios-settings-prediction-trait = Previsão de traço
ios-settings-pression-breve-pencil-pro = Apertar (Pencil Pro)
ios-settings-pression-maintenue = Apertar e segurar
ios-settings-propos = Sobre
ios-settings-reconnaissance-ecriture = Reconhecimento de escrita à mão…
ios-settings-scribble-zones-texte = Rabiscar em caixas de texto
ios-settings-sombre = Escuro
ios-settings-style-outil = Estilo da ferramenta
ios-settings-synchronisation = Sincronização
ios-settings-synchroniser-maintenant = Sincronizar agora
ios-settings-systeme = Sistema
ios-settings-theme = Tema
ios-settings-toucher-deux-doigts-annuler = Toque com dois dedos para desfazer
ios-settings-toucher-trois-doigts-retablir = Toque com três dedos para refazer
ios-share-export = Exportar
ios-share-image-non-inseree = Imagem não inserida
ios-share-import-cartes = Importação de cartões
ios-share-import-incomplet = Importação incompleta
ios-share-lecture-impossible = Não é possível ler o arquivo
ios-share-rien-exporter = Nada para exportar.
ios-study-afficher-reponse = Mostrar resposta
ios-study-ajouter-carte = Adicionar um cartão…
ios-study-aucun-paquet-cette-note = Nenhum baralho nesta nota.
ios-study-cartes-etude = Cartões de estudo
ios-study-creer = Criar
ios-study-exporter-csv = Exportar como CSV…
ios-study-importer-cartes = Importar cartões…
ios-study-nouveau-paquet = Novo baralho
ios-study-nouveau-paquet-2 = Novo baralho…
ios-study-recto = Frente
ios-study-renommer-paquet = Renomear baralho
ios-study-reviser = Revisar
ios-study-revision = Revisão
ios-study-seance-terminee = Sessão concluída.
ios-study-suivant = Próximo
ios-study-supprimer-paquet = Apagar baralho
ios-study-terminer = Concluído
ios-study-toutes-cartes-jour-sont-revues = Todos os cartões de hoje foram revisados.
ios-study-txt-csv-apkg-3-000 = TXT, CSV ou .apkg (até 3.000 cartões)
ios-study-verso = Verso
ios-switcher-aucune-note = Nenhuma nota.
ios-switcher-changer-note = Trocar de nota
ios-switcher-rechercher-note = Pesquisar uma nota
ios-toolbox-bas = Embaixo
ios-toolbox-boite-outils = Caixa de ferramentas
ios-toolbox-droite = Direita
ios-toolbox-gauche = Esquerda
ios-toolbox-haut = Em cima
ios-toolbox-position-boite-outils = Posição da caixa de ferramentas
ios-tools-autre-couleur = Outra cor
ios-tools-autre-couleur-2 = Outra cor…
ios-tools-couleur = Cor
ios-tools-epaisseur = Espessura
ios-tools-fixe = Fixa
ios-tools-forme = Forma
ios-tools-formes = Formas
ios-tools-gomme = Borracha
ios-tools-lasso-libre = Laço livre
ios-tools-mode = Modo
ios-tools-partielle = Parcial
ios-tools-plume = Ponta
ios-tools-points = Pontos
ios-tools-rectangle = Retângulo
ios-tools-selection = Seleção
ios-tools-stabilisation = Estabilização
ios-tools-taille = Tamanho
ios-tools-texte = Texto
ios-tools-tirets = Tracejado
ios-tools-touchez-page-creer-zone-texte = Toque na página para criar uma caixa de texto ou escreva nela com o Pencil (Rabiscar).
ios-tools-trait = Traço
ios-tools-trait-entier = Traço inteiro
ios-transcript-actives-pendant-enregistrements = Ativadas durante as gravações
ios-transcript-aucun-enregistrement-transcrire = Nenhuma gravação para transcrever.
ios-transcript-desactives = Desativadas
ios-transcript-detection-automatique = Detecção automática
ios-transcript-direct = Ao vivo
ios-transcript-ecoute = Ouvindo…
ios-transcript-interrompre = Pausar
ios-transcript-langue-parlee = Idioma falado
ios-transcript-modeles-sont-telecharges-fois-puis = Os modelos são baixados uma vez; depois, a transcrição é feita no dispositivo.
ios-transcript-moteur-local-indisponible-transcription-passe = Mecanismo local indisponível: a transcrição passa pelo servidor.
ios-transcript-sous-titres-direct = Legendas ao vivo
ios-transcript-telecharger = Baixar
ios-transcript-transcription-direct-interrompue = Transcrição ao vivo interrompida.
ios-transcript-transcrire = Transcrever
ios-transcript-utiliser-ce-modele = Usar este modelo
ios-billing-prix-indisponible = preço indisponível
ios-settings-indisponible = Indisponível
ios-learn-interrompu = (interrompido)
ios-learn-recherche-notes = (pesquisou suas notas)

## Messages with arguments
ios-learn-note-created = Nota “{ $title }” criada.
ios-calendar-ics-connected = Calendário { $host } adicionado.
ios-files-unsupported = Formato não compatível: { $name }
ios-files-not-a-note = { $name }: não é uma nota
ios-features-preview = Pré-visualização: { $name }
ios-features-find-none = “{ $query }”: nenhum resultado.
ios-features-find-count = “{ $query }”: { $count ->
    [one] 1 resultado
   *[other] { $count } resultados
}. ⌘G próximo, ⇧⌘G anterior.
ios-billing-renews = Renovação automática em { $date }
ios-billing-expires = Expira em { $date }
ios-billing-ends = Termina em { $date }
ios-billing-trial-ends = Teste: termina em { $date } ({ $days } d)
ios-billing-payment-issue = Atualize sua forma de pagamento antes de { $date }
ios-billing-failed = A compra falhou ({ $error }).
ios-billing-welcome = Bem-vindo ao plano { $plan }!
ios-billing-plan = Plano { $plan }
ios-billing-note-limit = Limite de notas · { $used }/{ $limit } notas
ios-billing-resets = , renova em { $date }
ios-billing-ai-usage = Uso da IA · { $percent }%{ $reset }
ios-billing-current = { $price } · plano atual
ios-learn-quota = Plano { $plan } · { $badge }
ios-learn-deck = Baralho “{ $name }”: { $count } cartões{ $added }
ios-learn-insert = Inserir “{ $kind }” na nota
ios-learn-quiz-progress = Quiz · { $index }/{ $total }
ios-learn-score = Pontuação: { $percent }% ({ $correct } certas, { $incorrect } erradas, { $skipped } puladas)
ios-learn-turns = { $count ->
    [one] 1 troca
   *[other] { $count } trocas
}
ios-library-folder-count = { $title }, { $count ->
    [one] 1 nota
   *[other] { $count } notas
}
ios-library-folder-delete-notes = { $count ->
    [one] 1 nota será movida
   *[other] { $count } notas serão movidas
} para “Apagadas recentemente”.
ios-transcript-speaker = Interlocutor { $n }
ios-study-deck-stats = { $cards } cartões · { $new } novos · { $learning } em aprendizado · { $review } para revisar
ios-graph-range-prompt = { $label } (vazio: automático)
ios-graph-engine = Mecanismo: { $engine }
ios-calendar-in-minutes = Em { $minutes } min
ios-calendar-upcoming = Próximos · { $day }
ios-calendar-connecting = Conclua a conexão com { $provider } na janela de login.
ios-calendar-connect-error = Não foi possível conectar ({ $reason }).
ios-calendar-ics-link = Link ICS · { $host }
ios-calendar-last-update = Última atualização: { $time }
ios-calendar-parsing = Analisando “{ $name }”…
ios-settings-about = Dowze Note { $version } — mecanismo de PDF: { $engine }
ios-pages-page = Página { $n }
ios-audio-recording-in = Gravando em “{ $note }”

## Shell logic (dowze-note-ios-core)
ios-a11y-touchez-deux-fois-activer-desactiver = Toque duas vezes para ativar ou desativar.
ios-a11y-outil-actif-touchez-deux-fois = Ferramenta ativa. Toque duas vezes para ajustar o estilo.
ios-a11y-outil-actif = Ferramenta ativa.
ios-a11y-touchez-deux-fois-choisir-cet = Toque duas vezes para escolher esta ferramenta.
ios-a11y-note-sans-titre = Nota sem título
ios-a11y-encre-noire = Preto tinta
ios-a11y-ardoise = Ardósia
ios-a11y-sarcelle = Azul-petróleo
ios-a11y-bleu = Azul
ios-a11y-violet = Roxo
ios-a11y-framboise = Framboesa
ios-a11y-rouge = Vermelho
ios-a11y-orange = Laranja
ios-a11y-jaune = Amarelo
ios-a11y-vert = Verde
ios-a11y-brun = Marrom
ios-a11y-blanc = Branco
ios-bar-enregistrement = Gravando
ios-bar-pause = Em pausa
ios-bar-ecriture = Salvando…
ios-menu-appliquer-rognage = Aplicar recorte
ios-menu-image-entiere = Imagem inteira
ios-menu-annuler = Cancelar
ios-menu-coller = Colar
ios-menu-deverrouiller-page = Desbloquear página
ios-menu-couper = Recortar
ios-menu-copier = Copiar
ios-menu-dupliquer = Duplicar
ios-menu-couleur = Cor
ios-menu-grouper = Agrupar
ios-menu-degrouper = Desagrupar
ios-menu-ordre = Organizar
ios-menu-premier-plan = Trazer para a frente
ios-menu-avancer = Avançar
ios-menu-reculer = Recuar
ios-menu-arriere-plan = Enviar para trás
ios-menu-verrouiller = Bloquear
ios-menu-enregistrer-comme-autocollant = Salvar como adesivo…
ios-menu-modifier-graphique = Editar gráfico…
ios-menu-convertir = Converter
ios-menu-texte = Em texto
ios-menu-formule-latex = Em fórmula (LaTeX)
ios-menu-graphique = Em gráfico
ios-menu-rogner = Recortar
ios-menu-pivoter-gauche = Girar para a esquerda
ios-menu-pivoter-droite = Girar para a direita
ios-menu-miroir-horizontal = Espelhar na horizontal
ios-menu-miroir-vertical = Espelhar na vertical
ios-menu-supprimer = Apagar
ios-export-note-encre-ntb = Nota Dowze Note (.ntb)
ios-export-texte-enrichi-rtf = Texto formatado (RTF)
ios-export-texte-brut = Texto simples
ios-export-images-png-pages = Imagens PNG (páginas)
ios-export-images-jpeg-pages = Imagens JPEG (páginas)
ios-graph-minimum-doit-etre-inferieur-maximum = O mínimo deve ser menor que o máximo.
ios-graph-automatique = Automático
ios-graph-saisissez-expression-par-exemple-x = Digite uma expressão, por exemplo x^2 ou sin(x).
ios-graph-deux-fonctions-plus-par-graphique = No máximo duas funções por gráfico.
ios-paywall-fonction-offre-superieure = Recurso de plano superior
ios-paywall-cette-fonction-n-est-pas = Este recurso não está incluído no seu plano.
ios-paywall-quota-atteint = Cota atingida
ios-paywall-vous-avez-utilise-tout-quota = Você usou toda a cota deste período.
ios-paywall-contactez-administrateur-votre-organisation = Entre em contato com o administrador da sua organização.
ios-reminder-evenement = Evento
ios-reminder-commence-maintenant-touchez-enregistrer-prendre = Começando agora — toque em “Gravar” para fazer anotações.
ios-reminder-commence-1-minute = Começa em 1 minuto.
ios-shortcut-nouvelle-note = Nova nota
ios-shortcut-nouvelle-note-depuis-modele = Nova nota a partir de modelo
ios-shortcut-nouvelle-fenetre = Nova janela
ios-shortcut-reglages = Configurações
ios-shortcut-afficher-masquer-bibliotheque = Mostrar ou ocultar biblioteca
ios-shortcut-aide = Ajuda
ios-shortcut-rechercher = Buscar
ios-shortcut-resultat-suivant = Próximo resultado
ios-shortcut-resultat-precedent = Resultado anterior
ios-shortcut-dupliquer = Duplicar
ios-shortcut-mettre-corbeille = Mover para a lixeira
ios-shortcut-annuler = Desfazer
ios-shortcut-retablir = Refazer
ios-shortcut-imprimer = Imprimir
ios-shortcut-partager = Compartilhar
ios-shortcut-gestionnaire-pages = Gerenciador de páginas
ios-shortcut-selecteur-notes = Seletor de notas
ios-shortcut-mode-concentration = Modo foco
ios-shortcut-mode-nuit = Modo noturno
ios-shortcut-zoom-100 = Zoom 100%
ios-shortcut-zoom-avant = Ampliar
ios-shortcut-zoom-arriere = Reduzir
ios-shortcut-page-precedente = Página anterior
ios-shortcut-page-suivante = Próxima página
ios-shortcut-vue-suivante = Próxima visualização
ios-shortcut-vue-precedente = Visualização anterior
ios-shortcut-zone-texte = Caixa de texto
ios-shortcut-photo = Foto
ios-shortcut-maths = Matemática
ios-shortcut-graphe = Gráfico
ios-shortcut-audio-10-s = Áudio −10 s
ios-shortcut-audio-10-s-2 = Áudio +10 s
ios-shortcut-enregistrer = Gravar
ios-shortcut-fermer = Fechar
ios-shortcut-copier = Copiar
ios-shortcut-couper = Recortar
ios-shortcut-coller = Colar
ios-shortcut-tout-selectionner = Selecionar tudo
ios-shortcut-supprimer-selection = Apagar seleção
ios-shortcut-gras = Negrito
ios-shortcut-italique = Itálico
ios-shortcut-souligne = Sublinhado
ios-shortcut-augmenter-retrait = Aumentar recuo
ios-shortcut-diminuer-retrait = Diminuir recuo
ios-shortcut-terminer-saisie = Encerrar edição
ios-shortcut-supprimer = Apagar
ios-shortcut-outil-1 = Ferramenta 1
ios-shortcut-outil-2 = Ferramenta 2
ios-shortcut-outil-3 = Ferramenta 3
ios-shortcut-outil-4 = Ferramenta 4
ios-shortcut-outil-5 = Ferramenta 5
ios-shortcut-outil-6 = Ferramenta 6
ios-shortcut-outil-7 = Ferramenta 7
ios-shortcut-outil-8 = Ferramenta 8
ios-shortcut-outil-9 = Ferramenta 9
ios-store-transaction-sans-identifiant = transação sem identificador
ios-store-achat-refuse-par-app-store = compra recusada pela App Store
ios-study-revoir = De novo
ios-study-difficile = Difícil
ios-study-bien = Bom
ios-study-facile = Fácil
ios-sync-adresse-doit-commencer-par-ws = O endereço deve começar com ws:// ou wss://
ios-sync-adresse-incomplete = Endereço incompleto
ios-sync-desactivee-vos-notes-restent-cet = Desativada — suas notas continuam neste dispositivo.
ios-transcript-file-attente = Na fila
ios-transcript-chargement-modele = Carregando modelo…
ios-transcript-prete = Pronta
ios-transcript-aucune-parole-detectee = Nenhuma fala detectada
ios-transcript-echec = Falhou
ios-transcript-annulee = Cancelada
ios-transcript-pas-encore-transcrit = Ainda não transcrito
ios-transcript-model-ready = pronto
ios-transcript-model-failed = falhou
ios-transcript-model-to-download = para baixar

## Shell logic: messages with arguments
ios-paywall-note-limit-title = Limite de notas atingido
ios-paywall-note-limit = Seu plano permite { $limit } notas.
ios-paywall-recover-title = Não é possível recuperar
ios-paywall-recover = Seu plano permite { $limit } notas: libere espaço ou mude de plano.
ios-paywall-history-title = Histórico limitado
ios-paywall-history = Seu plano mantém { $days } dias de histórico.
ios-paywall-cards-title = Limite de cartões
ios-paywall-cards = Você pode importar mais { $remaining } cartões.
ios-reminder-starts-in = Começa em { $minutes } minutos.
ios-transcript-downloading-model = Baixando modelo… { $pct }%
ios-transcript-transcribing = Transcrevendo… { $pct }%
ios-transcript-failed-reason = Falha: { $error }
ios-transcript-model-paused = pausado em { $pct }%
ios-transcript-model-downloading = baixando… { $pct }%
ios-transcript-model-line = { $id } — { $size } MB, { $state }
ios-a11y-page-zoom = Página { $page } de { $pages }, zoom { $zoom }%
ios-a11y-favorite = favorito
ios-a11y-color-hex = Cor #{ $hex }
ios-sync-pending = { $count ->
    [one] 1 alteração pendente
   *[other] { $count } alterações pendentes
}
ios-sync-peers = { $count ->
    [one] 1 dispositivo conectado
   *[other] { $count } dispositivos conectados
}
ios-graph-two-numbers = “{ $input }”: dois números esperados, por exemplo −10, 10

## Shell web (apps/dowze-note-web), chaves `web-<module>-…`; adicionado em 14 de novembro de 2026.

# web : account
web-account-connexion-impossible = Falha ao entrar
web-account-lien-ne-correspond-demande = Este link não corresponde a uma solicitação de entrada deste navegador.
web-account-connecte-bibliotheque-compte-arrive = Conectado a { $server } ({ $email }): a biblioteca da sua conta chega pela sincronização.
web-account-jeton-absent = token ausente
web-account-appareil-non-enregistre = dispositivo não registrado
web-account-deconnecte-notes-restent-cet = Desconectado: suas notas continuam neste dispositivo.

# web : audio
web-audio-audio-non-disponible-version = O áudio não está disponível nesta versão.
web-audio-enregistrement-impossible = Falha na gravação
web-audio-micro-indisponible = Microfone indisponível: { $e }
web-audio-audio = Áudio
web-audio-enregistrement-cours-autre-note = Gravação em andamento em outra nota
web-audio-depart = Começa em { $countdown }
web-audio-reprendre-enregistrement = Retomar gravação
web-audio-mettre-enregistrement-pause = Pausar gravação
web-audio-arreter = Parar
web-audio-reculer-10-secondes = Voltar 10 segundos
web-audio-pause = Pausar
web-audio-lire = Reproduzir
web-audio-avancer-10-secondes = Avançar 10 segundos
web-audio-position-lecture = Posição da reprodução
web-audio-vitesse-lecture = Velocidade de reprodução
web-audio-pendant-lecture-encre-ecrite = Durante a reprodução, a tinta escrita depois fica esmaecida ou oculta
web-audio-encre-venir-masquee = Tinta futura oculta
web-audio-encre-venir-attenuee = Tinta futura esmaecida
web-audio-enregistrements = Gravações
web-audio-nouvel-enregistrement = Nova gravação
web-audio-lire-2 = Reproduzir { $name }
web-audio-nom-enregistrement = Nome da gravação
web-audio-exporter-ogg = Exportar (Ogg)
web-audio-exporter-ogg-2 = Exportar { $name } como Ogg
web-audio-exporter-wav = Exportar (WAV)
web-audio-exporter-wav-2 = Exportar { $name } como WAV
web-audio-transcrire = Transcrever
web-audio-transcrire-2 = Transcrever { $name }
web-audio-supprimer = Apagar { $name }

# web : billing
web-billing-contactez-administrateur-organisation = Entre em contato com o administrador da sua organização.
web-billing-fonction-desactivee-organisation = Recurso desativado pela sua organização.
web-billing-limite-notes-atteinte = Limite de notas atingido
web-billing-offre-permet-notes-vous =
    Seu plano permite { $limit ->
        [one] { $limit } nota
       *[other] { $limit } notas
    }: você ainda pode criar { $allowed }.
web-billing-offre-permet-notes-passez =
    Seu plano permite { $limit ->
        [one] { $limit } nota
       *[other] { $limit } notas
    }. Faça upgrade para criar mais.
web-billing-restauration-impossible = Falha na restauração
web-billing-offre-permet-notes =
    Seu plano permite { $limit ->
        [one] { $limit } nota
       *[other] { $limit } notas
    }.
web-billing-fonction-offre-superieure = Recurso do plano superior
web-billing-chat-avec-notes-fait = O chat com suas notas faz parte do plano superior.
web-billing-syntheses-ia-font-partie = Os resumos com IA fazem parte do plano superior.
web-billing-quiz-fiches-ia-font = Os quizzes e cartões de estudo com IA fazem parte do plano superior.
web-billing-transcription-fait-partie-offre = A transcrição faz parte do plano superior.
web-billing-conversion-maths-fait-partie = A conversão de matemática faz parte do plano superior.
web-billing-fonction-fait-partie-offre = Este recurso ({ $c }) faz parte do plano superior.
web-billing-quota-atteint = Cota atingida
web-billing-vous-avez-utilise-tout = Você usou toda a cota do plano gratuito.
web-billing-quota-se-reinitialise = Sua cota é renovada em { $v0 }.
web-billing-quota-epuise-periode = Sua cota se esgotou neste período.
web-billing-historique-limite = Histórico limitado
web-billing-offre-garde-jours-historique =
    Seu plano mantém { $unlocked_days ->
        [one] { $unlocked_days } dia de histórico
       *[other] { $unlocked_days } dias de histórico
    }.
web-billing-limite-cartes = Limite de cartões
web-billing-vous-pouvez-encore-importer =
    Você ainda pode importar { $remaining ->
        [one] { $remaining } cartão
       *[other] { $remaining } cartões
    }.
web-billing-fermer = Fechar
web-billing-organisation-gere-abonnement-contactez = Sua organização gerencia sua assinatura: entre em contato com o administrador.
web-billing-compris = Entendi
web-billing-passer = Fazer upgrade para { $plan }
web-billing-voir-offres = Ver planos
web-billing-renouvellement-automatique = Renovação automática em { $v0 }
web-billing-expire = Expira em { $v0 }
web-billing-se-termine = Termina em { $v0 }
web-billing-essai-se-termine-j = Teste: termina em { $v0 } ({ $days_left } d)
web-billing-paiement-refuse-mettez-jour = Pagamento recusado: atualize sua forma de pagamento antes de { $v0 }
web-billing-ouverture-paiement = Abrindo o pagamento…
web-billing-activation-abonnement = Ativando sua assinatura…
web-billing-paiement-attente = Pagamento pendente
web-billing-achat-impossible = Falha na compra ({ $error })
web-billing-abonnement-actif-merci = Assinatura { $plan } ativa. Obrigado!
web-billing-abonnement = Assinatura
web-billing-payant = Pago
web-billing-gerer-abonnement = Gerenciar assinatura
web-billing-utilisation-ia = Uso de IA · { $percent } %
web-billing-code-cadeau-ou-promotionnel = Código de presente ou promocional
web-billing-utiliser = Resgatar
web-billing-actualiser = Atualizar

# web : calendar
web-calendar-calendrier-synchronise = Calendário sincronizado.
web-calendar-synchronisation-calendrier-impossible = A sincronização do calendário falhou.
web-calendar-deconnexion-impossible-reessayez = Falha ao desconectar: tente novamente.
web-calendar-lien-calendrier-refuse = Link de calendário recusado ({ $v0 }).
web-calendar-calendrier-ajoute = Calendário { $v0 } adicionado.
web-calendar-connexion-calendrier-impossible = Falha ao conectar o calendário.
web-calendar-pensez-aussi-retirer-acces = Lembre-se também de remover o acesso do Dowze Note na sua conta Microsoft.
web-calendar-min-ouvrez-encre-prendre = Em { $minutes_until_start } min · abra o Dowze Note para fazer anotações
web-calendar-maintenant-ouvrez-encre-prendre = Agora · abra o Dowze Note para fazer anotações
web-calendar-commande-illisible = comando ilegível: { $e }
web-calendar-toute-journee = Dia inteiro
web-calendar-cours = Agora
web-calendar-bientot = Em breve
web-calendar-termine = Encerrado
web-calendar-ouvrir-note = Abrir nota
web-calendar-enregistrer = Gravar
web-calendar-prendre-notes = Fazer anotações
web-calendar-rejoindre = Participar
web-calendar-rappel-active = Lembrete ativado
web-calendar-rappel-desactive = Lembrete desativado
web-calendar-rappel-avant-evenement = Lembrete antes do evento
web-calendar-venir = Em breve
web-calendar-calendrier = Calendário
web-calendar-connectez-calendrier-retrouver-cours = Conecte seu calendário para ver aqui suas aulas e reuniões, com uma nota pronta para cada uma.
web-calendar-connecter-calendrier = Conectar um calendário
web-calendar-je-ai-calendrier = Não tenho calendário
web-calendar-ajoutez-cours-main-ou = Adicione suas aulas manualmente ou importe um programa de curso pelo calendário.
web-calendar-chargement-evenements = Carregando eventos…
web-calendar-encre-acces-agenda-reconnectez = O Dowze Note não consegue acessar seu calendário: reconecte-o e permita a leitura.
web-calendar-connexion-calendrier-expire = A conexão com seu calendário expirou.
web-calendar-reconnecter = Reconectar
web-calendar-evenements-indisponibles = Eventos indisponíveis.
web-calendar-reessayer = Tentar novamente
web-calendar-rien-prevu-prochains-jours = Nada previsto para os próximos dias.
web-calendar-min = Em { $minutes_until_start } min
web-calendar-maintenant = Agora
web-calendar-rappel = Lembrete
web-calendar-ignorer-rappel = Dispensar lembrete
web-calendar-demandez-accord-participants-avant = Peça o consentimento dos participantes antes de gravar.
web-calendar-ne-plus-prevenir = Não lembrar novamente
web-calendar-recevoir-aussi-notification-systeme = Receber também uma notificação do sistema
web-calendar-synchronisation = Sincronizando…
web-calendar-synchroniser = Sincronizar
web-calendar-journee = Dia
web-calendar-jour-precedent = Dia anterior
web-calendar-jour-suivant = Próximo dia
web-calendar-plus-evenements-aujourd-hui = Não há mais eventos hoje.
web-calendar-aucun-evenement-jour = Nenhum evento neste dia.
web-calendar-sources-evenements = Fontes e eventos
web-calendar-sources = Fontes
web-calendar-connectez-vous-compte-encre = Entre em uma conta Dowze Note (Configurações → Conta) para vincular o Google Agenda ou o Outlook.
web-calendar-deconnecter = Desconectar
web-calendar-connexion = Conectando…
web-calendar-acces-agenda-refuse = Acesso ao calendário negado.
web-calendar-connexion-impossible = Falha na conexão.
web-calendar-google-agenda = Google Agenda
web-calendar-outlook = Outlook
web-calendar-retirer = Remover
web-calendar-lien-calendrier-ics = Link de calendário ICS
web-calendar-ajouter = Adicionar
web-calendar-ajouter-evenement = Adicionar um evento
web-calendar-nom-cours-reunion = Nome (aula, reunião…)
web-calendar-nom-evenement = Nome do evento
web-calendar-date = Data
web-calendar-heure = Hora
web-calendar-chaque-semaine = {" "}Toda semana
web-calendar-syllabus = Programa de curso
web-calendar-analyse-syllabus = Analisando seu programa de curso…
web-calendar-ajout-cours = Adicionando o curso…
web-calendar-echec-analyse-syllabus = Falha na análise do programa de curso
web-calendar-importez-syllabus-cours-pdf = Importe um programa de curso (PDF): o Dowze Note sugere as aulas e provas a adicionar.
web-calendar-importer-syllabus = Importar um programa de curso…
web-calendar-cours-2 = Cursos
web-calendar-exporter-seances-ics = Exportar aulas (ICS)
web-calendar-nom-cours = Nome do curso
web-calendar-ajouter-cours = Adicionar o curso
web-calendar-annuler = Cancelar

# web : canvas
web-canvas-surface-non-configurable = não foi possível configurar a superfície

# web : capture
web-capture-webaudio-indisponible = WebAudio indisponível

# web : core
web-core-identifiant-invalide = identificador inválido
web-core-ouverture-impossible = Não foi possível abrir
web-core-encre-ouverte-ecriture-autre = O Dowze Note está aberto para edição em outra aba.
web-core-creation-impossible = Não foi possível criar
web-core-note-placee-supprimees-recemment = Nota movida para Apagadas recentemente.
web-core-notes-placees-supprimees-recemment =
    { $n ->
        [one] { $n } nota movida
       *[other] { $n } notas movidas
    } para Apagadas recentemente.
web-core-suppression-impossible = Não foi possível apagar

# web : io
web-io-import = Importando “{ $name }” ({ $v1 }/{ $n })…
web-io-import-2 = Importando “{ $name }”…
web-io-import-incomplet = Importação incompleta
web-io-importe = Importado: { $v0 }
web-io-fichiers-importes =
    { $len ->
        [one] { $len } arquivo importado
       *[other] { $len } arquivos importados
    }.
web-io-documents-ne-peuvent-encore = documentos ainda não podem ir para um quadro branco; importe-o em uma nova nota
web-io-pages-ajoutees =
    { $name } ({ $n ->
        [one] { $n } página adicionada
       *[other] { $n } páginas adicionadas
    })
web-io-note-ios-illisible = Nota do iOS ilegível: { $e }
web-io-image-illisible-png-jpeg = imagem ilegível (PNG, JPEG, GIF ou WebP)
web-io-aucune-note-ouverte = nenhuma nota aberta
web-io-format-non-pris-charge = formato não suportado (PDF, imagens, .ntb, .note)
web-io-files = Arquivos
web-io-note = Nota
web-io-format-non-pris-charge-2 = formato não suportado
web-io-export = Exportando…
web-io-exporte = Exportado: { $v0 }
web-io-fichiers-exportes =
    { $n ->
        [one] { $n } arquivo exportado
       *[other] { $n } arquivos exportados
    }
web-io-export-impossible = Falha na exportação
web-io-note-exportee = Nota exportada.
web-io-notes-exportees =
    { $len ->
        [one] { $len } nota exportada
       *[other] { $len } notas exportadas
    }.
web-io-export-incomplet = Exportação incompleta
web-io-impression-impossible = Não foi possível imprimir
web-io-archive-bibliotheque = Arquivo da biblioteca…
web-io-archive-exportee-ko = Arquivo exportado ({ $v0 } KB)
web-io-archive-impossible = Falha ao criar o arquivo
web-io-restauration = Restaurando…
web-io-bibliotheque-restauree-note-deja =
    Biblioteca restaurada: { $restored ->
        [one] { $restored } nota
       *[other] { $restored } notas
    }, { $skipped ->
        [one] { $skipped } já existente
       *[other] { $skipped } já existentes
    }

# web : learn
web-learn-note-ouverte = Nota aberta
web-learn-note-inconnue = Nota desconhecida
web-learn-enregistrement-demarre = Gravação iniciada
web-learn-learn-ouvert = Learn aberto
web-learn-outil-indisponible-web = A ferramenta { $other } não está disponível na Web
web-learn-note-creee-elle-arrive = Nota “{ $title }” criada: ela chega pela sincronização.
web-learn-aucun-resultat-inserer = Nenhum resultado para inserir.
web-learn-note-change-depuis-demande = A nota mudou desde a solicitação: execute “Completar minhas notas” novamente.
web-learn-regenerer = Gerar novamente
web-learn-generer = Gerar
web-learn-ajoute-note = Adicionado à nota.
web-learn-inserer-note = Inserir na nota
web-learn-bonnes-reponses-erreurs-passees =
    { $correct ->
        [one] { $correct } certa
       *[other] { $correct } certas
    }, { $incorrect ->
        [one] { $incorrect } errada
       *[other] { $incorrect } erradas
    }, { $skipped ->
        [one] { $skipped } pulada
       *[other] { $skipped } puladas
    }.
web-learn-recommencer = Recomeçar
web-learn-question = Pergunta { $v0 } de { $total }
web-learn-precedente = Anterior
web-learn-passer = Pular
web-learn-explication = Explicando…
web-learn-terminer = Concluir
web-learn-suivante = Próxima
web-learn-quiz-choix-multiples-contenu = Um quiz de múltipla escolha sobre o conteúdo da nota.
web-learn-nouveau-quiz = Novo quiz
web-learn-creer-quiz = Criar um quiz
web-learn-commencer-questions =
    Começar ({ $n ->
        [one] { $n } pergunta
       *[other] { $n } perguntas
    })
web-learn-portee-discussion = Escopo da conversa
web-learn-note = Esta nota
web-learn-toutes-notes = Todas as notas
web-learn-discussions-precedentes = Conversas anteriores
web-learn-discussions = Conversas…
web-learn-historique = Histórico
web-learn-posez-question-notes-assistant = Faça uma pergunta sobre suas notas: o assistente cita as notas que usa e pede sua aprovação antes de agir.
web-learn-recherche-notes = Pesquisando suas notas
web-learn-autoriser = Permitir
web-learn-refuser = Recusar
web-learn-note-citee = Nota citada
web-learn-quota-messages-atteint = Cota de mensagens atingida
web-learn-question-2 = Sua pergunta…
web-learn-message = Mensagem
web-learn-envoyer = Enviar
web-learn-learn = Learn
web-learn-utilisation-ia = Uso de IA
web-learn-fermer-learn = Fechar o Learn
web-learn-chargement-learn = Carregando o Learn…
web-learn-learn-chat-passent-serveur = O Learn e o chat passam pelo servidor do Dowze Note: entre (Configurações → Conta).
web-learn-se-connecter = Entrar
web-learn-synthese = Resumo
web-learn-quiz = Quiz
web-learn-fiches = Cartões de estudo
web-learn-chat = Chat
web-learn-points-cles = Pontos principais
web-learn-actions = Tarefas
web-learn-completer-mes-notes = Completar minhas notas
web-learn-fiches-question-reponse-tirees = Cartões de pergunta / resposta tirados da nota, adicionados aos seus cartões de estudo.
web-learn-fiches-2 =
    { $card_count ->
        [one] { $card_count } cartão
       *[other] { $card_count } cartões
    } em “{ $deck_name }”
web-learn-cours-synchronisation = {" "}(sincronizando)
web-learn-reviser = Revisar
web-learn-creer-fiches = Criar cartões de estudo

# web : pdfimport
web-pdfimport-pdf-illisible = PDF ilegível: { $e }
web-pdfimport-pdf-illisible-aucune-page = PDF ilegível: nenhuma página
web-pdfimport-modele-inconnu = modelo desconhecido
web-pdfimport-modele-vide = modelo vazio
web-pdfimport-page-inconnue = página desconhecida
web-pdfimport-pages-ajoutees =
    { $n ->
        [one] { $n } página adicionada
       *[other] { $n } páginas adicionadas
    } ({ $file_name }).
web-pdfimport-insertion-impossible = Falha na inserção: { $e }

# web : pdfworker
web-pdfworker-worker-pdf-indisponible = Worker de PDF indisponível
web-pdfworker-worker-pdf-interrompu = Worker de PDF interrompido
web-pdfworker-apercu-vide = pré-visualização vazia
web-pdfworker-stockage-indisponible = armazenamento indisponível
web-pdfworker-document-pdf-absent = documento PDF ausente
web-pdfworker-page-vide = página vazia

# web : persist
web-persist-echec-requete-indexeddb = Falha na solicitação IndexedDB
web-persist-transaction-indexeddb-echec = Falha na transação IndexedDB
web-persist-transaction-indexeddb-annulee-quota = Transação IndexedDB cancelada (cota?)
web-persist-indexeddb-indisponible = IndexedDB indisponível

# web : present
web-present-presentation-impossible = Não foi possível apresentar
web-present-navigateur-bloque-fenetre-presentation = O navegador bloqueou a janela de apresentação (pop-ups).
web-present-presentation-deplacez-fenetre-autre = Apresentação: mova a janela para a outra tela (Esc para parar).
web-present-presentation-autre-ecran-echap = Apresentando na outra tela (Esc para parar).
web-present-presentation-seul-ecran-detecte = Apresentação: apenas uma tela detectada; a janela fica aqui.
web-present-document = nenhum documento
web-present-encre-presentation = Dowze Note — apresentação
web-present-body = sem body

# web : recognize
web-recognize-worker-reconnaissance-indisponible = worker de reconhecimento indisponível
web-recognize-worker-interrompu = worker interrompido
web-recognize-formule-non-lue = fórmula não lida
web-recognize-selection-ne-contient-ecriture = A seleção não contém escrita à mão
web-recognize-conversion-maths-serveur-connectez = Conversão de matemática pelo servidor: entre (Configurações → Conta) ou ative o modelo local (Configurações → Escrita à mão e desenho).
web-recognize-conversion-impossible = falha na conversão
web-recognize-rien-ete-reconnu = Nada foi reconhecido
web-recognize-ecriture-convertie-texte = Escrita à mão convertida em texto.
web-recognize-formule-convertie-latex-modifiable = Fórmula convertida (LaTeX editável).
web-recognize-graphique-cree = Gráfico criado.
web-recognize-texte-reconnu-page-il =
    Texto reconhecido em { $n ->
        [one] { $n } página
       *[other] { $n } páginas
    }: agora ele pode ser pesquisado.
web-recognize-image-absente = imagem ausente
web-recognize-reconnaissance-ecriture = Reconhecimento de escrita à mão
web-recognize-convertir-ecriture-texte-chercher = Converta escrita à mão em texto e pesquise na escrita à mão e em PDFs digitalizados. Os modelos abertos PP-OCRv5 rodam no navegador (≈ 21 MB, baixados uma vez).
web-recognize-langue-ecriture = Idioma da escrita à mão
web-recognize-recherche-ecriture = Pesquisa na escrita à mão
web-recognize-pages-reconnues-repos-fois = Páginas reconhecidas em segundo plano, uma de cada vez.
web-recognize-modeles-presents-cet-appareil = Modelos presentes neste dispositivo.
web-recognize-modele-ecriture-present-detecteur = Modelo de escrita à mão presente; detector (OCR) ainda a baixar.
web-recognize-modeles-non-telecharges = Modelos não baixados.
web-recognize-telechargement-mo-fichiers =
    Baixando… { $v0 } MB ({ $files ->
        [one] { $files } arquivo
       *[other] { $files } arquivos
    })
web-recognize-telechargement-impossible = Falha no download: { $e }
web-recognize-telecharger-21-mo = Baixar (≈ 21 MB)
web-recognize-conversion-maths-appareil = Conversão de matemática no dispositivo
web-recognize-modele-pix2text-120-mo = Modelo Pix2Text (≈ 120 MB). Caso contrário, a fórmula é lida pelo servidor do Dowze Note (requer conta).
web-recognize-modele-maths-indisponible = Modelo de matemática indisponível: { $e }
web-recognize-telechargement-modele-reconnaissance-mo = Baixando o modelo de reconhecimento… { $v0 } MB
web-recognize-reconnaissance = Reconhecendo…
web-recognize-bornes-ecrivez-min-max = Limites “{ $s }”: escreva “mín ; máx”
web-recognize-ecrivez-moins-fonction-exemple = Escreva pelo menos uma função (por exemplo “x^2” ou “y = sin x”).
web-recognize-deux-fonctions-plus = No máximo duas funções.
web-recognize-modifier-graphique = Editar gráfico
web-recognize-graphique = Gráfico
web-recognize-fonction = Função
web-recognize-seconde-fonction-facultative = Segunda função (opcional)
web-recognize-g-x-sin-x = g(x) = sin x
web-recognize-quadrillage = {" "}Grade
web-recognize-points-remarquables = {" "}Pontos notáveis
web-recognize-graduations = {" "}Marcações em π
web-recognize-placer = Inserir

# web : services
web-services-services-indisponibles-module-non = Serviços indisponíveis (módulo não carregado).
web-services-module-services-non-charge = módulo de serviços não carregado

# web : text
web-text-occupe = ocupado
web-text-lien-non-pris-charge = Link não suportado.

# web : transcribe
web-transcribe-aucune-parole-detectee = Nenhuma fala detectada
web-transcribe-audio-illisible-serveur = Áudio ilegível para o servidor
web-transcribe-quota-transcription-epuise = Cota de transcrição esgotada
web-transcribe-serveur-pu-transcrire-cet = O servidor não conseguiu transcrever esta gravação
web-transcribe-serveur-occupe-reessayez-plus = Servidor ocupado: tente novamente mais tarde
web-transcribe-echec-transcription = Falha na transcrição
web-transcribe-echec-transcription-2 = Falha na transcrição ({ $c })
web-transcribe-serveur-injoignable = Servidor inacessível
web-transcribe-note-absente-serveur-attendez = A nota ainda não está no servidor: aguarde o fim da sincronização
web-transcribe-erreur-serveur = Erro do servidor ({ $status })
web-transcribe-connectez-vous-compte-encre = Entre em uma conta Dowze Note (Configurações → Conta) para transcrever com o servidor.
web-transcribe-audio-enregistrement-introuvable-cet = Áudio da gravação não encontrado neste dispositivo.
web-transcribe-compte-deconnecte = Conta desconectada
web-transcribe-reponse-serveur-illisible = Resposta do servidor ilegível
web-transcribe-delai-depasse = Tempo esgotado
web-transcribe-transcription-terminee-aucune-parole = Transcrição concluída: nenhuma fala detectada.
web-transcribe-transcription-terminee-segments =
    Transcrição concluída ({ $n ->
        [one] { $n } segmento
       *[other] { $n } segmentos
    }).
web-transcribe-transcription-copiee = Transcrição copiada.
web-transcribe-transcriptions = Transcrições
web-transcribe-transcription = Transcrição
web-transcribe-langue-transcription = Idioma da transcrição
web-transcribe-copier-toute-transcription = Copiar a transcrição inteira
web-transcribe-rechercher-transcription = Buscar na transcrição
web-transcribe-resultats = Resultados
web-transcribe-aucun-passage-trouve = Nenhum trecho encontrado
web-transcribe-file-serveur = Na fila do servidor…
web-transcribe-transcription-cours = Transcrevendo…
web-transcribe-lire-partir = Reproduzir a partir de { $time_label }

# web : dialogs
web-dialogs-supprimer-definitivement-note = Apagar esta nota permanentemente?
web-dialogs-supprimer-definitivement-notes =
    Apagar { $len ->
        [one] { $len } nota
       *[other] { $len } notas
    } permanentemente?
web-dialogs-action-definitive-note-fichiers = Esta ação não pode ser desfeita: a nota e seus arquivos serão apagados deste dispositivo.
web-dialogs-supprimer-definitivement = Apagar permanentemente
web-dialogs-supprimee-definitivement = Apagada permanentemente.
web-dialogs-supprimer = Apagar “{ $title }”?
web-dialogs-sous-dossiers-sont-supprimes =
    Suas subpastas são apagadas e { $n ->
        [one] { $n } nota vai
       *[other] { $n } notas vão
    } para Apagadas recentemente (30 dias).
web-dialogs-dossier-sous-dossiers-sont = A pasta e suas subpastas são apagadas.
web-dialogs-supprimer-2 = Apagar
web-dialogs-vider-supprimees-recemment = Esvaziar Apagadas recentemente?
web-dialogs-toutes-notes-corbeille-seront = Todas as notas da lixeira serão apagadas permanentemente deste dispositivo.
web-dialogs-vider = Esvaziar
web-dialogs-corbeille-videe = Lixeira esvaziada.
web-dialogs-passer-disposition-paginee = Mudar para o layout paginado?
web-dialogs-contenu-suit-marges-limites = O conteúdo segue as margens e os limites da página. O que ficar fora é ocultado, mas nada se perde.
web-dialogs-continuer-paginee = Continuar paginado
web-dialogs-disposition-paginee-appliquee = Layout paginado aplicado.
web-dialogs-passer-disposition-sans-pages = Mudar para o layout sem páginas?
web-dialogs-plus-limites-page-contenu = Sem limites de página: o conteúdo pode ser levemente reorganizado, sem perder nada.
web-dialogs-continuer-sans-pages = Continuar sem páginas
web-dialogs-disposition-sans-pages-appliquee = Layout sem páginas aplicado.
web-dialogs-renommer-note = Renomear nota
web-dialogs-titre = Título
web-dialogs-renommer = Renomear
web-dialogs-modifier-dossier = Editar pasta
web-dialogs-nom = Nome
web-dialogs-couleur = Cor
web-dialogs-aucune-couleur = Sem cor
web-dialogs-emoji-facultatif = Emoji (opcional)
web-dialogs-modification-impossible = Falha na edição
web-dialogs-deplacer-note = Mover nota
web-dialogs-deplacer-notes =
    Mover { $n ->
        [one] { $n } nota
       *[other] { $n } notas
    }
web-dialogs-destination = Destino
web-dialogs-deplacee-non-classees = Movida para Não arquivadas.
web-dialogs-non-classees = Não arquivadas
web-dialogs-deplacee = Movida para “{ $t }”.
web-dialogs-ouvrez-note-personnaliser-boite = Abra uma nota para personalizar a caixa de ferramentas.
web-dialogs-personnaliser-boite-outils = Personalizar caixa de ferramentas
web-dialogs-position = Posição
web-dialogs-position-boite-outils = Posição da caixa de ferramentas
web-dialogs-haut = Em cima
web-dialogs-bas = Embaixo
web-dialogs-outils-affiches = Ferramentas visíveis
web-dialogs-monter = Mover { $label } para cima
web-dialogs-descendre = Mover { $label } para baixo
web-dialogs-dupliquer = Duplicar { $label }
web-dialogs-masquer = Ocultar { $label }
web-dialogs-outils-masques = Ferramentas ocultas
web-dialogs-afficher = Mostrar { $label }

# web : editor
web-editor-sans-titre = Sem título
web-editor-element-deverrouille =
    { $value ->
        [one] { $value } item desbloqueado
       *[other] { $value } itens desbloqueados
    }
web-editor-canevas-ecriture = tela de escrita
web-editor-pages-note-ecrivez-stylet = Páginas da nota. Escreva com caneta, mouse ou dedo; use a roda do mouse para rolar e ⌘ + roda para ampliar.
web-editor-saisie-texte-zone-selectionnee = Entrada de texto da caixa selecionada
web-editor-notes-ouvertes = Notas abertas
web-editor-fermer-onglet = Fechar a aba { $title }
web-editor-ouvrir-note-k = Abrir uma nota (⌘K)
web-editor-ouvrir-note = Abrir uma nota
web-editor-panneau-droite-actif = Painel direito ativo
web-editor-panneau-gauche-actif = Painel esquerdo ativo
web-editor-echanger-panneaux = Trocar painéis
web-editor-echanger-deux-notes-vue = Trocar as duas notas da visualização dividida
web-editor-echanger = Trocar
web-editor-fermer-vue-partagee = Fechar visualização dividida
web-editor-vue-simple = Visualização única
web-editor-barre-note = Barra da nota
web-editor-bibliotheque = Biblioteca
web-editor-retour-bibliotheque = Voltar à biblioteca
web-editor-masquer-bibliotheque = Ocultar biblioteca
web-editor-afficher-bibliotheque = Mostrar biblioteca
web-editor-titre-note = Título da nota
web-editor-lecture-seule = Somente leitura
web-editor-paginee = Paginado
web-editor-sans-pages = Sem páginas
web-editor-tableau-blanc = Quadro branco
web-editor-pages-p = Páginas (⌥⌘P)
web-editor-gestionnaire-pages = Gerenciador de páginas
web-editor-inserer = Inserir
web-editor-learn-chat = Learn e chat
web-editor-rechercher-note-f = Buscar na nota (⌘F)
web-editor-rechercher-note = Buscar na nota
web-editor-vue-partagee-ouvrir-autre = Visualização dividida: abrir outra nota à direita
web-editor-vue-partagee = Visualização dividida
web-editor-mode-concentration = Modo foco
web-editor-arreter-presentation = Parar apresentação
web-editor-presenter-autre-ecran = Apresentar em outra tela
web-editor-presentation = Apresentação
web-editor-options-note = Opções da nota
web-editor-plus-options = Mais opções
web-editor-affichage = Visualização
web-editor-disposition = Layout
web-editor-tableau-blanc-infini = Quadro branco infinito
web-editor-niveaux-zoom = Níveis de zoom
web-editor-reinitialiser-zoom = Redefinir zoom
web-editor-exporter-pdf = Exportar como PDF
web-editor-exporter-ntb = Exportar como .ntb
web-editor-exporter-texte-markdown = Exportar texto (Markdown)
web-editor-exporter-texte-rtf = Exportar texto (RTF)
web-editor-exporter-texte-txt = Exportar texto (TXT)
web-editor-exporter-pages-png = Exportar páginas como PNG
web-editor-exporter-pages-jpeg = Exportar páginas como JPEG
web-editor-impression-impossible-tableau-blanc = Não é possível imprimir um quadro branco: exporte como PDF.
web-editor-imprimer = Imprimir
web-editor-papier-page = Papel da página…
web-editor-inserer-page-modele = Inserir uma página de modelo…
web-editor-cartes-etude = Cartões de estudo
web-editor-personnaliser-boite-outils = Personalizar caixa de ferramentas…
web-editor-copie-ouverte = Cópia aberta.
web-editor-dupliquer = Duplicar
web-editor-reglages-encre = Configurações do Dowze Note
web-editor-canevas-ne-peut-afficher = Não é possível exibir a tela
web-editor-navigateur-ni-webgpu-ni = Este navegador não tem WebGPU nem WebGL 2 utilizáveis (aceleração de hardware desativada?).
web-editor-recharger-note = Recarregar a nota
web-editor-quitter-mode-concentration-echap = Sair do modo foco (Esc)
web-editor-quitter-concentration = Sair do foco
web-editor-telechargement-cours = { $label }: baixando
web-editor-passer-sans-pages = Mudar para sem páginas
web-editor-navigation-pages = Navegação de páginas
web-editor-page-courante = Página atual, de { $pages }
web-editor-zoom = Zoom
web-editor-zoom-arriere = Reduzir
web-editor-zoom-reinitialiser-100 = Zoom { $zoom } %: redefinir para 100 %
web-editor-zoom-avant = Ampliar
web-editor-selection-objets =
    Seleção: { $count ->
        [one] { $count } objeto
       *[other] { $count } objetos
    }
web-editor-couper = Recortar
web-editor-copier = Copiar
web-editor-copie = Copiado.
web-editor-coller = Colar
web-editor-grouper = Agrupar
web-editor-degrouper = Desagrupar
web-editor-premier-plan = Trazer para a frente
web-editor-avancer = Avançar
web-editor-avancer-plan = Avançar uma camada
web-editor-reculer = Recuar
web-editor-reculer-plan = Recuar uma camada
web-editor-arriere-plan = Enviar para trás
web-editor-verrouiller = Bloquear
web-editor-verrouiller-clic-droit-page = Bloquear (clique com o botão direito na página para desbloquear)
web-editor-verrouille-clic-droit-page = Bloqueado — clique com o botão direito na página para desbloquear.
web-editor-epaisseur-pt = Espessura { $w } pt
web-editor-rogner = Cortar
web-editor-rogner-image = Cortar imagem
web-editor-pivoter = Girar
web-editor-pivoter-quart-tour = Girar um quarto de volta
web-editor-miroir-horizontal = Espelhar horizontalmente
web-editor-miroir-vertical = Espelhar verticalmente
web-editor-convertir-encre = Converter em tinta
web-editor-convertir-image-encre = Converter imagem em tinta
web-editor-enregistrer-comme-autocollant = Salvar como adesivo
web-editor-convertir-ecriture = Converter escrita à mão
web-editor-convertir-texte = Converter em texto
web-editor-convertir-ecriture-texte = Converter escrita à mão em texto
web-editor-convertir-formule-latex = Converter em fórmula (LaTeX)
web-editor-convertir-ecriture-formule = Converter escrita à mão em fórmula
web-editor-convertir-graphique = Converter em gráfico
web-editor-convertir-fonction-ecrite-graphique = Converter a função escrita em gráfico
web-editor-couleur-selection = Cor da seleção
web-editor-rognage-image = Corte da imagem
web-editor-tirez-poignees-rogner = Arraste as alças para cortar
web-editor-reinitialiser = Redefinir

# web : extras
web-extras-ouvrir-droite-vue-partagee = Abrir à direita (visualização dividida)
web-extras-titre-ou-contenu = Título ou conteúdo…
web-extras-rechercher-note = Buscar uma nota
web-extras-ouvrir-ouvrir-droite-vue = ⏎ abrir · ⌥⏎ abrir à direita (visualização dividida)
web-extras-notes = Notas
web-extras-ouverte = Aberta
web-extras-ouvrir-droite = Abrir à direita
web-extras-ouvrir-droite-2 = Abrir { $title } à direita
web-extras-modeles-page-appliquent-notes = Os modelos de página se aplicam a notas paginadas.
web-extras-modele = Modelo
web-extras-modele-applique = Modelo “{ $name }” aplicado
web-extras-modele-impossible = Falha no modelo
web-extras-nouvelle-note-partir-modele = Nova nota a partir de um modelo
web-extras-inserer-page-modele = Inserir uma página de modelo
web-extras-orientation = Orientação
web-extras-portrait = Retrato
web-extras-paysage = Paisagem
web-extras-modele-2 = Modelo { $name }
web-extras-pdf-ou-image = PDF ou imagem…
web-extras-image-convertie-encre = Imagem convertida em tinta…
web-extras-tableau-3-3 = Tabela (3 × 3)
web-extras-graphique = Gráfico…
web-extras-page-modele = Página de modelo…
web-extras-autocollants = Adesivos
web-extras-selectionnez-traits-lasso-puis = Selecione traços com o laço e depois “Salvar como adesivo”.
web-extras-inserer-autocollant = Inserir adesivo { $name }
web-extras-autocollant-introuvable = Adesivo não encontrado.
web-extras-autocollant = Adesivo { $v0 }
web-extras-enregistre-inserer-autocollants = “{ $name }” salvo (Inserir ▸ Adesivos)
web-extras-selectionnez-abord-traits-ou = Selecione traços ou formas primeiro.
web-extras-image-encre = Imagem para tinta
web-extras-image-illisible-ou-sans = Imagem ilegível ou sem linhas utilizáveis.
web-extras-aucun-trace-trouve-image = Nenhum traço encontrado na imagem
web-extras-trait-cree-partir-image =
    { $n ->
        [one] { $n } traço criado
       *[other] { $n } traços criados
    } a partir da imagem
web-extras-image-absente-stockage = Imagem ausente do armazenamento.

# web : find
web-find-aucun-resultat = Nenhum resultado
web-find-resultat =
    { $n ->
        [one] { $n } resultado
       *[other] { $n } resultados
    }
web-find-precedent = Anterior (⇧⏎)
web-find-occurrence-precedente = Ocorrência anterior
web-find-suivant = Próximo (⏎)
web-find-occurrence-suivante = Próxima ocorrência
web-find-respecter-casse = Diferenciar maiúsculas
web-find-aa = Aa
web-find-mot-entier = Palavra inteira
web-find-mot = Palavra
web-find-masquer-remplacement = Ocultar substituição
web-find-remplacer = Substituir…
web-find-remplacer-2 = Substituir
web-find-fermer-recherche = Fechar busca
web-find-remplacer-3 = Substituir por
web-find-tout-remplacer = Substituir tudo
web-find-lien = Link
web-find-adresse = Endereço
web-find-texte = Texto
web-find-retirer-lien = Remover link
web-find-appliquer = Aplicar
web-find-mise-forme-texte = Formatação de texto
web-find-gras-b = Negrito (⌘B)
web-find-gras = Negrito
web-find-italique-i = Itálico (⌘I)
web-find-italique = Itálico
web-find-souligne-u = Sublinhado (⌘U)
web-find-souligne = Sublinhado
web-find-barre = Tachado
web-find-liste-puces = Lista com marcadores
web-find-liste-numerotee = Lista numerada
web-find-cases-cocher = Caixas de seleção
web-find-taille-pt = Tamanho { $s } pt
web-find-couleur-texte = Cor do texto
web-find-lien-k = Link (⌘K)
web-find-rechercher-f = Buscar (⌘F)
web-find-ligne-dessous = Linha abaixo
web-find-colonne-droite = Coluna à direita
web-find-supprimer-ligne = Apagar linha
web-find-supprimer-colonne = Apagar coluna
web-find-tete = Cabeçalho
web-find-commandes = Comandos
web-find-emojis = Emoji

# web : library
web-library-encre = Dowze Note
web-library-theme-clair = Tema claro
web-library-theme-sombre = Tema escuro
web-library-passer-theme-clair = Mudar para o tema claro
web-library-passer-theme-sombre = Mudar para o tema escuro
web-library-reglages = Configurações (⌘,)
web-library-reglages-2 = Configurações
web-library-collections = Coleções
web-library-dossiers = Pastas
web-library-nouveau-dossier = Nova pasta
web-library-rangez-notes-dossiers = Organize suas notas em pastas.
web-library-enregistre-cet-appareil = Salvo neste dispositivo
web-library-hors-ligne-enregistre-cet = Offline — salvo neste dispositivo
web-library-stockage-persistant = {" "}· armazenamento persistente
web-library-rechercher-titre = Pesquisar por título
web-library-rechercher-notes-dossiers = Pesquisar notas e pastas
web-library-effacer-recherche = Limpar pesquisa
web-library-recherches-recentes = Pesquisas recentes
web-library-retirer = Remover “{ $r }”
web-library-note-deplacee = Nota movida.
web-library-deplacement-impossible = Não foi possível mover
web-library-separateur = Divisor { $title }
web-library-options-separateur = Opções do divisor { $title }
web-library-deplacement-refuse-profondeur-maximale = Movimento recusado (profundidade máxima ou pasta pai).
web-library-replier = Recolher
web-library-deplier = Expandir
web-library-nom-dossier = Nome da pasta
web-library-options-dossier = Opções da pasta { $title }
web-library-date-creation = Data de criação
web-library-date-modification = Data de modificação
web-library-actions-liste = Ações da lista
web-library-trier-actuellement = Ordenar (atual: { $sort_label })
web-library-afficher-liste = Mostrar em lista
web-library-afficher-grille = Mostrar em grade
web-library-selectionner-notes = Selecionar notas
web-library-importer-pdf-images-ntb = Importar (PDF, imagens, .ntb, .note)
web-library-importer-fichiers = Importar arquivos
web-library-nouvelle-note = Nova nota
web-library-autres-creations = Mais opções de criação
web-library-dossiers-trouves = Pastas encontradas
web-library-creer-note = Criar uma nota
web-library-importer-pdf = Importar um PDF
web-library-supprimee-definitivement-j = { $folder } · apagada permanentemente em { $d } d
web-library-trouve = Encontrado em: { $source }
web-library-note-recuperee-non-classees = Nota recuperada em Não arquivadas ou na sua pasta.
web-library-recuperer = Recuperar
web-library-options = Opções de “{ $title }”
web-library-notes-selectionnees = Notas selecionadas
web-library-1-note-selectionnee = 1 nota selecionada
web-library-notes-selectionnees-2 =
    { $count ->
        [one] { $count } nota selecionada
       *[other] { $count } notas selecionadas
    }
web-library-tout-selectionner-deselectionner = Selecionar / desmarcar tudo
web-library-favori = Favorito
web-library-deplacer = Mover
web-library-exporter = Exportar
web-library-decroissant = decrescente
web-library-trier = Ordenar por
web-library-nouveau-tableau-blanc = Novo quadro branco
web-library-nouvelle-note-avec-papier = Nova nota com papel…
web-library-importer = Importar…
web-library-ouvrir = Abrir
web-library-retirer-favoris = Remover dos favoritos
web-library-ajouter-favoris = Adicionar aos favoritos
web-library-deplacer-2 = Mover…
web-library-creer = Criar
web-library-dossier = Pasta
web-library-sujet = Assunto
web-library-separateur-2 = Divisor
web-library-profondeur-maximale-atteinte-6 = Profundidade máxima atingida (6 níveis).
web-library-nouveau-sous-dossier = Nova subpasta
web-library-nouvelle-note-ici = Nova nota aqui
web-library-modifier-couleur-emoji = Editar (cor, emoji)…
web-library-importer-ici = Importar aqui…

# web : app
web-app-encre-ouverte-autre-onglet = O Dowze Note está aberto em outra aba: esta aba é somente leitura.
web-app-utiliser-ici = Usar aqui
web-app-enregistrement-impossible = Não foi possível salvar: { $e }
web-app-nouvelle-version-encre-prete = Uma nova versão do Dowze Note está pronta.
web-app-mettre-jour = Atualizar
web-app-bienvenue-encre = Boas-vindas ao Dowze Note
web-app-prenez-notes-manuscrites-annotez = Faça anotações à mão, anote seus PDFs e encontre tudo, mesmo offline.
web-app-ecriture-fluide-stylet-souris = Escrita fluida com caneta, mouse ou dedo
web-app-import-pdf-images-notes = Importe PDFs, imagens e notas .ntb / .note
web-app-notes-restent-cet-appareil = Suas notas ficam neste dispositivo (sem precisar de conta)
web-app-commencer = Começar
web-app-comptes-synchronisation-arriveront-avec = Entre em uma conta Dowze Note nas Configurações para sincronizar suas notas.
web-app-deposez-importer-pdf-images = Solte para importar (PDF, imagens, .ntb, .note)

# web : pages
web-pages-vierge = Em branco
web-pages-lignes = Pautado
web-pages-carreaux = Quadriculado
web-pages-points = Pontilhado
web-pages-lettre-us = Carta (EUA)
web-pages-legal-us = Ofício (EUA)
web-pages-page = Página { $v0 }
web-pages-page-pdf = , página { $p } do PDF
web-pages-page-affichee = , página exibida
web-pages-pages = Páginas
web-pages-fermer-gestionnaire-pages = Fechar gerenciador de páginas
web-pages-pages-note-alt-fleches = Páginas da nota (Alt + setas para mover)
web-pages-pdf-p = PDF p. { $p }
web-pages-retirer-signet-page = Remover marcador da página { $v0 }
web-pages-ajouter-signet-page = Marcar a página { $v0 }
web-pages-faire-pivoter-page = Girar a página { $v0 }
web-pages-inserer-page-apres-page = Inserir uma página após a página { $v0 }
web-pages-inserer-page-apres = Inserir uma página depois
web-pages-dupliquer-page = Duplicar a página { $v0 }
web-pages-supprimer-page = Apagar a página { $v0 }
web-pages-page-supprimee-z-annuler = Página apagada (⌘Z para desfazer).
web-pages-ajouter-page = Adicionar uma página
web-pages-modele = Modelo…
web-pages-papier = Papel…
web-pages-papier-page = Papel da página
web-pages-papier-2 = Papel
web-pages-format = Tamanho
web-pages-appliquer-toutes-pages = Aplicar a todas as páginas
web-pages-utiliser-nouvelles-notes = Usar para novas notas
web-pages-creer-note = Criar nota

# web : settings
web-settings-cours-reunions-venir-note = Próximas aulas e reuniões, uma nota pronta para cada uma, lembretes, importação de programa de curso.
web-settings-ouvrir-calendrier = Abrir calendário
web-settings-archive-bibliotheque = Arquivo da biblioteca
web-settings-toutes-notes-ntb-dossiers = Todas as notas (.ntb), pastas e gravações em um único arquivo zip; a restauração mantém as notas já existentes.
web-settings-exporter-bibliotheque = Exportar biblioteca
web-settings-restaurer-archive = Restaurar um arquivo…
web-settings-theme = Tema
web-settings-clair = Claro
web-settings-sombre = Escuro
web-settings-systeme = Sistema
web-settings-papier-nouvelles-notes = Papel para novas notas
web-settings-format-pages = Tamanho da página
web-settings-titre-date = Título com data
web-settings-note-13-nov-2026 = “Nota de 13 nov. 2026” em vez de “Nota sem título”.
web-settings-bibliotheque-cote-note = Biblioteca ao lado da nota
web-settings-grand-ecran = Em telas grandes.
web-settings-formes-parfaites = Formas perfeitas
web-settings-tracer-puis-maintenir-forme = Desenhe e segure: a forma é redesenhada.
web-settings-lignes-droites = Linhas retas
web-settings-tracer-puis-maintenir-redresse = Desenhe e segure para endireitar o traço.
web-settings-prediction-trait = Previsão de traço
web-settings-reduit-retard-percu-encre = Reduz o atraso percebido da tinta em relação à ponta.
web-settings-ecrire-avec-souris-ou = Escrever com mouse ou dedo
web-settings-sinon-seul-stylet-ecrit = Caso contrário, só a caneta escreve; mouse e dedo rolam.
web-settings-stabilisation-defaut = Estabilização padrão
web-settings-aucune = Nenhuma
web-settings-faible = Baixa
web-settings-moyenne = Média
web-settings-forte = Alta
web-settings-affichage-notes = Visualização das notas
web-settings-grille = Grade
web-settings-liste = Lista
web-settings-effacer = Apagar
web-settings-notes-supprimees-restent-30 = As notas apagadas ficam 30 dias em Apagadas recentemente e depois são eliminadas.
web-settings-1-note-trouve-actuellement = 1 nota está lá agora.
web-settings-notes-trouvent-actuellement =
    { $n ->
        [one] { $n } nota está lá agora.
       *[other] { $n } notas estão lá agora.
    }
web-settings-ouvrir-supprimees-recemment = Abrir Apagadas recentemente
web-settings-sections-reglages = Seções das configurações
web-settings-fermer-reglages = Fechar configurações
web-settings-stockage = Armazenamento
web-settings-utilise-mo-go-disponibles = Usado: { $v0 } MB de { $v1 } GB disponíveis.
web-settings-stockage-persistant-accorde-navigateur = Armazenamento persistente concedido: o navegador não o apagará para liberar espaço.
web-settings-stockage-persistant-non-accorde = Armazenamento persistente não concedido: instale o Dowze Note (PWA) para pedir novamente.
web-settings-hayro-web-worker = hayro, em um Web Worker
web-settings-encre-web = Dowze Note { $v0 } (Web)
web-settings-coquille-dioxus-web-canevas = Shell web Dioxus, tela nb-render (wgpu), texto nb-text, PDF nb-pdf ({ $pdf }), armazenamento nb-store (IndexedDB).
web-settings-mesures-session = Medições da sessão: { $lat }
web-settings-licences = Licenças
web-settings-icones-lucide-isc-polices = Ícones Lucide (ISC). Fontes Inter, JetBrains Mono, Noto Sans Arabic e Hebrew (SIL OFL 1.1). Mecanismos: wgpu, lyon, parley, hayro, krilla (MIT / Apache-2.0).
web-settings-synchronisation-ne-tourne-que = A sincronização só roda na aba em que o Dowze Note está aberto para edição.
web-settings-statut = Status
web-settings-op-attente-envoi =
    { $pending_ops ->
        [one] { $pending_ops } operação aguardando envio
       *[other] { $pending_ops } operações aguardando envio
    }
web-settings-presents = Presentes:{" "}
web-settings-serveur = Servidor
web-settings-jeton-acces = Token de acesso
web-settings-synchronisation-desactivee = Sincronização desativada
web-settings-synchronisation-configuree = Sincronização configurada
web-settings-desactiver = Desativar
web-settings-compte-encre = Conta Dowze Note
web-settings-compte = Conta
web-settings-apparence = Aparência
web-settings-editeur-notes = Editor de notas
web-settings-ecriture-dessin = Escrita à mão e desenho
web-settings-synchronisation = Sincronização
web-settings-supprimees-recemment = Apagadas recentemente
web-settings-propos = Sobre
web-settings-serveur-notes-compte-apparaissent = Servidor { $srv } · as notas da conta aparecem na biblioteca e sincronizam ao serem abertas.
web-settings-mode-local = Modo local
web-settings-encre-fonctionne-sans-compte = O Dowze Note funciona sem conta: suas notas são salvas neste navegador (IndexedDB) e continuam disponíveis offline.
web-settings-lien-connexion-envoye-adresse = Um link de entrada é enviado para seu endereço; abra-o neste navegador. A sincronização é ativada automaticamente.
web-settings-envoi-lien-impossible = Não foi possível enviar o link

# web : study
web-study-cartes-importees = Cartões importados
web-study-revision = Revisão
web-study-revision-2 = Revisão · { $deck_name }
web-study-terminer-seance = Encerrar sessão
web-study-revisee-restante =
    { $done ->
        [one] { $done } revisado
       *[other] { $done } revisados
    } · { $remaining ->
        [one] { $remaining } restante
       *[other] { $remaining } restantes
    }
web-study-seance-terminee-bravo = Sessão concluída. Parabéns!
web-study-afficher-reponse-espace = Mostrar resposta (Espaço)
web-study-difficulte = Dificuldade
web-study-revoir = De novo
web-study-difficile = Difícil
web-study-correct = Bom
web-study-facile = Fácil
web-study-fermer-cartes-etude = Fechar cartões de estudo
web-study-cartes-nouvelles-cours-revoir =
    { $cards ->
        [one] { $cards } cartão
       *[other] { $cards } cartões
    } · { $new ->
        [one] { $new } novo
       *[other] { $new } novos
    } · { $learning } em aprendizado · { $review } para revisar
web-study-aucun-paquet-note = Nenhum baralho nesta nota.
web-study-nouveau-paquet = Novo baralho
web-study-nom-nouveau-paquet = Nome do novo baralho
web-study-retour-paquets = Voltar aos baralhos
web-study-reactiver = Reativar
web-study-suspendre = Suspender
web-study-reactiver-carte = Reativar cartão
web-study-suspendre-carte = Suspender cartão
web-study-supprimer-carte = Apagar cartão
web-study-recto = Frente
web-study-recto-nouvelle-carte = Frente do novo cartão
web-study-verso = Verso
web-study-verso-nouvelle-carte = Verso do novo cartão
web-study-ajouter-carte = Adicionar cartão
web-study-exporter-csv = Exportar como CSV
web-study-supprimer-paquet = Apagar baralho

# web : toolbox
web-toolbox-boite-outils = Caixa de ferramentas
web-toolbox-annuler-z = Desfazer (⌘Z)
web-toolbox-retablir-z = Refazer (⇧⌘Z)
web-toolbox-retablir = Refazer
web-toolbox-couleur-prise = Cor capturada: { $to_hex }
web-toolbox-pipette-touchez-couleur-page = Conta-gotas: toque em uma cor na página.
web-toolbox-touchez-page-creer-zone = Toque na página para criar uma caixa de texto. Toque em uma caixa existente para editá-la.
web-toolbox-reglages = Configurações: { $label }
web-toolbox-couleurs = Cores
web-toolbox-couleurs-recentes = Cores recentes
web-toolbox-palette-compacte = Paleta compacta
web-toolbox-plus-couleurs = Mais cores
web-toolbox-palette-etendue = Paleta estendida
web-toolbox-palette = Paleta
web-toolbox-hex = Hex
web-toolbox-code-hexadecimal-invalide-6 = Código hexadecimal inválido (6 caracteres).
web-toolbox-pipette = Conta-gotas
web-toolbox-pipette-prendre-couleur = Conta-gotas: capturar uma cor
web-toolbox-epaisseur = Espessura
web-toolbox-cran = Nível { $step_label }
web-toolbox-style = Estilo
web-toolbox-style-trait = Estilo do traço
web-toolbox-pression = Pressão
web-toolbox-fixe = Fixo
web-toolbox-tirets = Tracejado
web-toolbox-stabilisation = Estabilização
web-toolbox-plateau-styles = Bandeja de estilos
web-toolbox-plateau = Bandeja
web-toolbox-style-deja-present-ou = Estilo já existente ou bandeja cheia (8).
web-toolbox-retirer-style = Remover estilo { $v0 }
web-toolbox-type-gomme = Tipo de borracha
web-toolbox-trait-entier = Traço inteiro
web-toolbox-partielle = Parcial
web-toolbox-taille = Tamanho
web-toolbox-cran-12 = Nível { $v0 } de 12
web-toolbox-mode-selection = Modo de seleção
web-toolbox-main-levee = À mão livre
web-toolbox-rectangle = Retângulo
web-toolbox-entourez-objets-puis-glissez = Circule os objetos e depois arraste o interior para movê-los.
web-toolbox-forme = Forma
web-toolbox-remplissage = Preenchimento
web-toolbox-astuce-avec-stylo-tracez = Dica: com a caneta, desenhe uma forma e segure para deixá-la perfeita.
web-toolbox-image-ou-pdf = Imagem ou PDF…
web-settings-langue = Idioma
web-settings-langue-navigateur = Idioma do navegador

# web : live
web-live-transcription-direct = Transcrição ao vivo
web-live-en-direct = Ao vivo
web-live-connexion = Conectando à transcrição ao vivo…
web-live-interrompue = Transcrição ao vivo interrompida ({ $reason })
web-live-enregistree =
    Transcrição ao vivo salva ({ $n ->
        [one] { $n } segmento
       *[other] { $n } segmentos
    }).

## Shell desktop (apps/dowze-note-desktop), chaves `desktop-<module>-…`; assinatura (tela 43).
desktop-billing-per-month = / mês
desktop-billing-per-year = / ano
desktop-billing-price-at-checkout = Preço exibido no pagamento
desktop-billing-link-unknown = Link de pagamento não reconhecido.
desktop-billing-browser-opened = Pagamento aberto no seu navegador.
desktop-billing-error-other = Falha na compra ({ $code }).
desktop-billing-hidden = Este recurso foi desativado pela sua organização.
desktop-billing-quota-title = Limite atingido
desktop-billing-upgrade-body = Escolha o plano ideal para você: o pagamento é feito no navegador e o plano fica ativo assim que você voltar.
desktop-billing-free-desc = Recursos básicos com { $limit } notas editáveis, sem sincronização nem backup automático.
desktop-billing-free-desc-unlimited = Acesso limitado aos recursos avançados.
desktop-billing-opening-checkout = Abrindo o pagamento…
desktop-billing-verifying = Verificando sua compra…
desktop-billing-refreshing = Atualizando seu plano…
desktop-billing-bullets-notes = Notas ilimitadas | Sincronização e backup | Pesquisa na escrita à mão
desktop-billing-bullets-study = Tudo do Notas | Resumos, quizzes e cartões com IA | Transcrição de gravações
desktop-billing-bullets-study-max = Tudo do Estudo | Sem limite mensal de IA | Transcrição ao vivo | Chat com toda a sua biblioteca
desktop-billing-welcome-notes = Suas notas agora são ilimitadas, sincronizadas e com backup.
desktop-billing-welcome-study = Resumos, quizzes, cartões e transcrições estão prontos: abra uma nota para começar.
desktop-billing-welcome-study-max = Toda a IA do Dowze Note sem limite mensal, incluindo a transcrição ao vivo.
desktop-billing-welcome-generic = Seu novo plano está ativo em todos os seus dispositivos.
desktop-billing-cap-generic = Este recurso não está incluído no seu plano atual.
desktop-billing-cap-ai-chat = O chat com suas notas está incluído nos planos Estudo.
desktop-billing-cap-ai-summaries = Os resumos com IA estão incluídos nos planos Estudo.
desktop-billing-cap-ai-study = Os quizzes e cartões com IA estão incluídos nos planos Estudo.
desktop-billing-cap-ai-realtime-notes = "Completar minhas notas" está incluído nos planos Estudo.
desktop-billing-cap-live-transcription = A transcrição ao vivo está incluída no plano Estudo Max.
desktop-billing-cap-youtube-import = Aprender com vídeos do YouTube está incluído nos planos Estudo.
desktop-billing-cap-link-sharing = O compartilhamento por link requer um plano pago.
desktop-billing-cap-live-collaboration = A colaboração ao vivo requer um plano pago.

# web : a11y (acessibilidade, fase 7)
web-a11y-aller-contenu = Pular para o conteúdo
web-a11y-editeur-note = Editor de nota
web-a11y-plan-note = Estrutura da nota
web-a11y-texte-note = Texto da nota
web-a11y-page = Página { $n }
web-a11y-page-courante = (página atual)
web-a11y-page-pdf = (página PDF)
web-a11y-page-signet = (com marcador)
web-a11y-aller-page = Mostrar esta página
web-a11y-traits =
    { $n ->
        [one] { $n } traço manuscrito.
       *[other] { $n } traços manuscritos.
    }
web-a11y-ecriture-reconnue = Escrita à mão reconhecida:
web-a11y-ecriture-non-reconnue = Escrita à mão ainda não reconhecida (Configurações → Escrita à mão e desenho → Reconhecimento).
web-a11y-ajouter-bloc-texte = Adicionar um bloco de texto
web-a11y-bloc-texte-ajoute = Bloco de texto adicionado: digite seu texto, Esc para terminar.
web-a11y-modifier = Editar
web-a11y-modifier-bloc = Editar — { $text }
web-a11y-objets-page = Objetos na página
web-a11y-objet-texte = Bloco de texto: { $text }
web-a11y-objet-image = Imagem
web-a11y-objet-forme = Forma
web-a11y-objet-formule = Fórmula: { $latex }
web-a11y-objet-tableau = Tabela
web-a11y-objet-enregistrement = Gravação de áudio
web-a11y-objet-selectionne = Objeto selecionado na tela.
web-a11y-sans-titre = Sem título
web-a11y-resume-note = Nota “{ $title }”, { $pages ->
        [one] { $pages } página
       *[other] { $pages } páginas
    }, página { $page } exibida; { $strokes ->
        [one] { $strokes } traço
       *[other] { $strokes } traços
    }, { $objects ->
        [one] { $objects } objeto
       *[other] { $objects } objetos
    }. Pressione Tab para ir à estrutura da nota, que lê o texto e lista os objetos.
web-a11y-synchronisation = Sincronização: { $status }
web-a11y-synchronisation-erreur = Erro de sincronização: { $error }
web-a11y-enregistrement-demarre = Gravação iniciada
web-a11y-enregistrement-pause = Gravação pausada
web-a11y-enregistrement-arrete = Gravação parada
web-a11y-raccourcis-clavier = Atalhos de teclado
web-a11y-raccourcis-general = Geral
web-a11y-raccourcis-editeur = Editor
web-a11y-raccourcis-audio = Áudio
web-a11y-raccourcis-lettres-canevas = Os atalhos de uma letra (ferramentas) só funcionam quando a tela está em foco.
web-a11y-raccourci-nouvelle-note = Nova nota
web-a11y-raccourci-ouvrir-note = Abrir uma nota
web-a11y-raccourci-rechercher = Buscar (biblioteca ou nota)
web-a11y-raccourci-reglages = Configurações
web-a11y-raccourci-aide = Esta lista de atalhos
web-a11y-raccourci-echap = Fechar a caixa de diálogo, o menu ou a seleção
web-a11y-raccourci-tab = Ir para o controle seguinte ou anterior
web-a11y-raccourci-fleches-barres = Navegar em uma barra de ferramentas ou menu
web-a11y-raccourci-annuler = Desfazer · refazer
web-a11y-raccourci-tout-selectionner = Selecionar tudo na página
web-a11y-raccourci-copier = Copiar · recortar · colar
web-a11y-raccourci-dupliquer = Duplicar a seleção
web-a11y-raccourci-grouper = Agrupar · desagrupar
web-a11y-raccourci-outil-numero = Escolher uma ferramenta da caixa de ferramentas pela posição
web-a11y-raccourci-zoom = Ampliar · reduzir · 100%
web-a11y-raccourci-imprimer = Imprimir · apresentar
web-a11y-raccourci-pages = Página anterior · seguinte
web-a11y-raccourci-defiler = Rolar a nota (tela)
web-a11y-raccourci-supprimer = Apagar a seleção
web-a11y-raccourci-espace = Segure para mover a visualização
web-a11y-raccourci-lettres = Ferramentas: caneta, marca-texto, borracha, texto…
web-a11y-raccourci-enregistrer = Iniciar · parar gravação
web-a11y-raccourci-lecture = Reproduzir · pausar
web-a11y-raccourci-sauter = Voltar · avançar 10 s
web-a11y-touche-echap = Esc
web-a11y-touche-espace = Espaço
web-a11y-touche-suppr = Delete
web-a11y-touches-pages = Page Up · Page Down
## Coquille de bureau : reconnaissance, étude, bibliothèque, audio
desktop-recognize-langue-globale = Idioma global
desktop-recognize-ecriture-reconnaissance = Escrita à mão e reconhecimento
desktop-recognize-reconnaissance-ecriture-n-pas-incluse = O reconhecimento de escrita à mão não está incluído nesta versão.
desktop-recognize-aucun-moteur-ecriture-telechargez-modele = Nenhum mecanismo de escrita à mão: baixe o modelo PP-OCRv5 abaixo.
desktop-recognize-langue-ecriture = IDIOMA DA ESCRITA À MÃO
desktop-recognize-defaut = Padrão
desktop-recognize-convertir-formules-latex = Converter fórmulas em LaTeX
desktop-recognize-indexer-ecriture-documents = Indexar escrita à mão e documentos
desktop-recognize-indexation-tourne-repos-rend-ecriture = A indexação é feita enquanto o app está ocioso e torna pesquisáveis a escrita à mão, os PDFs digitalizados e as imagens.
desktop-recognize-modeles = MODELOS
desktop-recognize-telecharges-demande-cache-encre-jamais = Baixados sob demanda no cache do Dowze Note; nunca incluídos no app.
desktop-recognize-installe = Instalado
desktop-recognize-modele-installe = Modelo instalado.
desktop-recognize-nouveau-graphe = Novo gráfico
desktop-recognize-modifier-graphe = Editar gráfico
desktop-recognize-fonctions = FUNÇÕES
desktop-recognize-bornes = INTERVALOS
desktop-recognize-axe-x-automatique = Eixo x automático
desktop-recognize-x = x de / até
desktop-recognize-axe-y-automatique = Eixo y automático
desktop-recognize-y = y de / até
desktop-recognize-affichage = EXIBIÇÃO
desktop-recognize-courbes-seules-sans-axes = Somente curvas (sem eixos)
desktop-recognize-axe-x = Eixo x
desktop-recognize-etiquette = rótulo
desktop-recognize-axe-y = Eixo y
desktop-recognize-apercu = PRÉVIA
desktop-recognize-apercu-graphe = Prévia do gráfico
desktop-recognize-points-remarquables = PONTOS NOTÁVEIS
desktop-learn-passez-offre-superieure-continuer = Faça upgrade do seu plano para continuar.
desktop-learn-fonction-non-incluse-offre = Não incluído no seu plano.
desktop-learn-fermer-etude = Fechar estudo
desktop-learn-fonctions-etude-ia-passent-serveur = Os recursos de estudo com IA passam pelo servidor do Dowze Note. Informe o endereço dele em Configurações › Sincronização.
desktop-learn-ouvrir-reglages = Abrir configurações
desktop-learn-bonne-reponse = , resposta correta
desktop-learn-reponse-incorrecte = , resposta incorreta
desktop-learn-explication-cours = Explicando…
desktop-learn-explication = EXPLICAÇÃO
desktop-learn-precedent = Anterior
desktop-learn-continuer = Continuar
desktop-learn-parfait = Perfeito!
desktop-learn-bien-joue = Muito bem!
desktop-learn-continuez-reviser = Continue estudando
desktop-learn-resume-note-ses-points-cles = Um resumo da nota, seus pontos-chave e as tarefas.
desktop-learn-points-cles = PONTOS-CHAVE
desktop-learn-faire = A FAZER
desktop-learn-questions-choix-multiple-vous-tester = Perguntas de múltipla escolha para você se testar (pelo menos 250 palavras).
desktop-learn-fiches-recto-verso-generees-depuis = Cartões de frente e verso gerados a partir da nota e adicionados aos cartões de estudo dela.
desktop-learn-ouvrir-cartes-etude = Abrir cartões de estudo
desktop-learn-reunit-notes-transcription-enregistrement-notes = Reúne suas notas e a transcrição da gravação em notas completas; seu próprio texto fica em negrito.
desktop-learn-completer = Completar
desktop-learn-discuter-avec-notes = Conversar com suas notas
desktop-learn-posez-question-note-toute-bibliotheque = Faça uma pergunta sobre esta nota ou sobre toda a sua biblioteca.
desktop-learn-cours = Em andamento…
desktop-learn-renvoyer = Reenviar
desktop-learn-discussion = Chat
desktop-learn-conversations = Conversas
desktop-learn-fermer-discussion = Fechar chat
desktop-learn-discussion-passe-serveur-encre-indiquez = O chat passa pelo servidor do Dowze Note. Informe o endereço dele em Configurações › Sincronização.
desktop-learn-aucune-conversation = Nenhuma conversa.
desktop-learn-supprimer-conversation = Apagar conversa
desktop-learn-posez-question-toute-bibliotheque = Faça uma pergunta sobre toda a sua biblioteca.
desktop-learn-posez-question-note = Faça uma pergunta sobre esta nota.
desktop-learn-assistant-repond-partir-notes-demande = O assistente responde com base nas suas notas e pede sua permissão antes de agir.
desktop-learn-limite-usage-ia-atteinte = Limite de uso de IA atingido
desktop-learn-quota-discussions-epuise-periode = Você esgotou sua cota de chat neste período.
desktop-learn-envoi-cours = , enviando
desktop-learn-echec = , falhou
desktop-learn-envoi = Enviando…
desktop-learn-joindre-image-4-plus = Anexar uma imagem (até 4)
desktop-learn-limite-usage-atteinte = Limite de uso atingido
desktop-learn-demandez-notes = Pergunte às suas notas…
desktop-learn-arreter-reponse = Parar a resposta
desktop-library-modifier-dossier = Editar pasta…
desktop-library-inserer-dossier = Inserir uma pasta
desktop-library-inserer-sujet = Inserir um assunto
desktop-library-barre-laterale-bibliotheque = Barra lateral da biblioteca
desktop-library-favorite = , favorita
desktop-library-deplacer-vers = Mover para…
desktop-library-exporter = Exportar…
desktop-library-terminer-selection = Concluir seleção
desktop-library-discuter-avec-toute-bibliotheque = Conversar com toda a sua biblioteca
desktop-library-nouvelle-note-avec-enregistrement = Nova nota com gravação
desktop-library-nouveau = Novo
desktop-library-nouvelle-note-depuis-modele = Nova nota a partir de um modelo…
desktop-library-importer-fichier = Importar um arquivo
desktop-library-notes-sont-supprimees-definitivement-apres = As notas são apagadas definitivamente após 30 dias.
desktop-library-vider-corbeille = Esvaziar lixeira
desktop-library-dossiers = PASTAS
desktop-library-aucune-note-selectionnee = Nenhuma nota selecionada
desktop-library-tout-deselectionner = Desmarcar tudo
desktop-library-ordre-croissant = Crescente
desktop-library-ordre-decroissant = Decrescente
desktop-audio-extra-niveau-micro = Nível do microfone
desktop-audio-extra-niveau-son-ordinateur = Nível do áudio do computador
desktop-audio-extra-enregistrer = GRAVAR
desktop-audio-extra-micro = Microfone
desktop-audio-extra-son-ordinateur = Áudio do computador
desktop-audio-extra-visioconference-video = Videochamada, vídeo
desktop-audio-extra-micro-ordinateur = Microfone + computador
desktop-audio-extra-reunion-voix-celle-autres = Reunião: sua voz e a dos outros participantes
desktop-audio-extra-acces-son-ordinateur-refuse = O acesso ao áudio do computador foi negado.
desktop-audio-extra-ouvrir-reglages-systeme = Abrir Ajustes do Sistema
desktop-audio-extra-sources = FONTES
desktop-audio-extra-ordinateur = Computador
desktop-audio-extra-gain-micro = Ganho do microfone
desktop-audio-extra-gain-ordinateur = Ganho do computador
desktop-audio-extra-gain-son-ordinateur = Ganho do áudio do computador
desktop-audio-extra-j-utilise-ecouteurs = Estou usando fones de ouvido
desktop-audio-extra-voix-n-jamais-attenuee = Sua voz nunca é atenuada.
desktop-audio-extra-sans-ecouteurs-micro-attenue-quand = Sem fones de ouvido, seu microfone é atenuado enquanto o computador reproduz som (evita eco).
desktop-audio-extra-pret = , pronto
desktop-audio-extra-equilibre = equilibrado
desktop-audio-extra-precis = preciso
desktop-audio-extra-pret-utilise = Pronto · em uso
desktop-audio-extra-modeles-transcription = Modelos de transcrição
desktop-audio-extra-transcription-se-fait-cet-ordinateur = A transcrição é feita neste computador. Os modelos são baixados no primeiro uso para o cache do Dowze Note (nunca enviados a lugar nenhum); quanto maior o modelo, mais preciso e mais lento ele é.
desktop-audio-extra-transcrit = Transcrito
desktop-audio-extra-transcription-indisponible-version = A transcrição não está disponível nesta versão.
desktop-audio-extra-modeles = Modelos…
desktop-audio-extra-pas-moteur-cet-appareil-transcription = Nenhum mecanismo neste dispositivo: a transcrição passa pelo servidor.
desktop-audio-extra-direct = AO VIVO
desktop-audio-extra-transcription-direct-interrompue = Transcrição ao vivo interrompida
desktop-audio-extra-aucun-passage-trouve = Nenhum trecho encontrado.
desktop-audio-extra-aucun-enregistrement-transcrire-note = Nenhuma gravação para transcrever nesta nota.
desktop-audio-extra-relancer = Tentar novamente
desktop-settings-language = Idioma
desktop-settings-language-hint = O idioma da interface é aplicado imediatamente a todas as janelas.

## Bureau : application, éditeur, calendrier, abonnement
desktop-app-outils-boite = Ferramentas da caixa
desktop-app-outils-masques = FERRAMENTAS OCULTAS
desktop-app-titre-dossier = Título da pasta
desktop-app-emoji = Emoji
desktop-app-facultatif-remplace-couleur = (opcional, substitui a cor)
desktop-app-papier-format = Papel e tamanho
desktop-app-page-courante = Página atual
desktop-app-passer-tableau-blanc = Mudar para quadro branco?
desktop-app-contenu-suivra-marges-limites-pages = O conteúdo seguirá as margens e os limites das páginas. O que ficar de fora será ocultado, mas poderá ser recuperado.
desktop-app-limites-page-disparaissent-contenu-peut = Os limites das páginas desaparecem. O conteúdo pode ser levemente reorganizado; nada é perdido.
desktop-app-note-devient-surface-infinie = A nota se torna uma tela infinita.
desktop-app-glissez-poignee-reordonner-dupliquez-stylo = Arraste a alça para reordenar. Duplique uma caneta para manter duas configurações; oculte as ferramentas que você usa pouco. ⌘1…⌘9 seguem esta ordem.
desktop-app-pdf = PDF
desktop-app-note-encre-notability-ntb = Nota Dowze Note / Notability (.ntb)
desktop-app-images-png = Imagens PNG
desktop-app-images-jpeg = Imagens JPEG
desktop-app-texte-note-zones-corps-tableaux = Texto da nota (caixas, corpo, tabelas, fórmulas)
desktop-app-markdown = Markdown
desktop-app-rtf = RTF
desktop-app-rechercher-note = Pesquisar uma nota…
desktop-app-ouvrir-ici = Abrir aqui
desktop-app-ajouter-page-depuis-modele = Adicionar uma página a partir de um modelo
desktop-app-format-celui-reglages = Tamanho: o das Configurações
desktop-app-connexion-reussie = Conectado
desktop-app-demande-refusee = Solicitação recusada
desktop-app-application-non-verifiee-n-autorisez = App não verificado: só permita se você confiar nele.
desktop-app-creer-notes-accorde = Criar notas (concedido)
desktop-app-ne-pourra-rien-creer-modifier = Não poderá criar, editar nem apagar nada
desktop-app-autoriser-aussi-creation-notes = Permitir também a criação de notas
desktop-app-annuler-revenir-arriere = Cancelar e voltar
desktop-app-signalement-aide-ameliorer-reponses-ia = Sua denúncia ajuda a melhorar as respostas da IA. Um trecho da resposta é enviado para análise.
desktop-app-motif = MOTIVO
desktop-app-commentaire-facultatif = Comentário (opcional)
desktop-app-importer-video-youtube = Importar um vídeo do YouTube
desktop-app-encre-cree-note-avec-transcription = O Dowze Note cria uma nota com a transcrição do vídeo com marcação de tempo (quando há legendas disponíveis).
desktop-app-https-www-youtube-com-watch = https://www.youtube.com/watch?v=…
desktop-app-importer = Importar
desktop-app-audio-transcription = Áudio e transcrição
desktop-app-ia-apps-ia = IA e apps de IA
desktop-app-afficher-bibliotheque-cote-editeur = Mostrar a biblioteca ao lado do editor
desktop-app-francais = Français
desktop-app-english = English
desktop-app-reconnaissance-formes-tracer-puis-maintenir = Reconhecimento de formas (desenhe e mantenha pressionado)
desktop-app-ecrire-avec-souris-trackpad-sinon = Escrever com o mouse ou trackpad (caso contrário: rolar)
desktop-app-titre-defaut-date = Título padrão com data
desktop-app-tri = Ordenação
desktop-app-archive = Arquivo
desktop-app-toute-bibliotheque-fichier-zip-notes = Toda a sua biblioteca em um único arquivo .zip (notas .ntb, pastas, gravações, revisões), que pode ser restaurado aqui ou em outro dispositivo. Uma nota que já existe é restaurada como cópia.
desktop-app-audio-indisponible-cet-ordinateur = O áudio não está disponível neste computador.
desktop-app-transcription = TRANSCRIÇÃO
desktop-app-sous-titres-direct-pendant-enregistrement = Legendas ao vivo durante a gravação
desktop-app-modeles-telecharges-premier-usage-cache = Modelos (baixados no primeiro uso para o cache do Dowze Note)
desktop-app-desactivee-defaut-notes-restent-cet = Desativada por padrão: suas notas ficam neste dispositivo até que um servidor seja definido.
desktop-app-adresse-serveur = Endereço do servidor
desktop-app-wss-serveur-exemple-v1-sync = wss://servidor.exemplo/v1/sync (vazio = desativado)
desktop-app-jeton = Token
desktop-app-presents-note = Nesta nota agora
desktop-app-demarrage = Inicialização
desktop-app-ouvrir-encre-ouverture-session = Abrir o Dowze Note ao iniciar a sessão
desktop-app-icone-barre-menus-reunions-enregistrement = Ícone na barra de menus (reuniões, gravação)
desktop-app-sans-icone-encre-ne-s = Sem o ícone, o Dowze Note não abre ao iniciar a sessão e é encerrado com a última janela.
desktop-app-garder-ordinateur-eveille-pendant-enregistrement = Manter o computador ativo durante a gravação
desktop-app-mises-jour = Atualizações
desktop-app-canal = Canal
desktop-app-stable = Estável
desktop-app-beta = Beta
desktop-app-rechercher-mises-jour = Verificar atualizações
desktop-app-redemarrer-mettre-jour = Reiniciar para atualizar
desktop-app-services-systeme-inactifs-session-captures = Os serviços do sistema estão desativados nesta sessão (capturas ou testes).
desktop-app-ia = IA
desktop-app-fonctions-ia-passent-serveur-encre = Os recursos de IA passam pelo servidor do Dowze Note: defina o endereço dele em Sincronização.
desktop-app-apps-ia = Apps de IA
desktop-app-apps-ia-peuvent-chercher-lire = Os apps de IA podem pesquisar e ler suas notas, sem alterá-las.
desktop-app-revoquer = Revogar
desktop-app-aucune-app-connectee = Nenhum app conectado.
desktop-app-autoriser-app-lien-encre-mcp = Autorizar um app (link dowze-note://mcp-consent…)
desktop-app-encre-mcp-consent-request-id = dowze-note://mcp-consent?request_id=…
desktop-app-afficher-notes-supprimees = Mostrar notas apagadas
desktop-app-prise-notes-manuscrites-icones-lucide = Anotações à mão. Ícones Lucide (licença ISC).
desktop-app-fichier = Arquivo
desktop-app-imprimer = Imprimir…
desktop-app-exporter-pages-images = Exportar páginas como imagens…
desktop-app-importer-video-youtube-2 = Importar um vídeo do YouTube…
desktop-app-convertir-document-office-serveur = Converter um documento do Office (servidor)…
desktop-app-reglages = Configurações…
desktop-app-fermer-fenetre = Fechar janela
desktop-app-edition = Editar
desktop-app-taille-reelle = Tamanho real
desktop-app-etude-ia = Estudo (IA)
desktop-app-basculer-clair-sombre = Alternar claro / escuro
desktop-app-propos-encre = Sobre o Dowze Note
desktop-app-retourner-note = Voltar para a nota
desktop-app-enregistrement-cours = Há uma gravação em andamento
desktop-app-enregistrement-sera-arrete-sauvegarde-sa = A gravação será interrompida e salva na nota antes de a janela fechar.
desktop-app-continuer-enregistrement = Continuar gravando
desktop-app-arreter-fermer = Parar e fechar
desktop-editor-retirer-plateau = Remover da bandeja
desktop-editor-autres-outils = Mais ferramentas
desktop-editor-roue-chromatique-teinte-saturation = Roda de cores: matiz e saturação
desktop-editor-luminosite = Brilho
desktop-editor-roue = Roda
desktop-editor-pipette-prendre-couleur-page = Conta-gotas: capturar uma cor da página
desktop-editor-palette-14-teintes-5-nuances = Paleta: 14 matizes × 5 tons
desktop-editor-code-hexadecimal = Código hexadecimal
desktop-editor-ajouter-plateau = Adicionar à bandeja
desktop-editor-cotes-polygone = Lados do polígono
desktop-editor-moins-cotes = Menos lados
desktop-editor-plus-cotes = Mais lados
desktop-editor-image-cours-telechargement = Imagem sendo baixada
desktop-editor-chargement-page = Carregando página…
desktop-editor-telechargement-image = Baixando imagem…
desktop-editor-g = N
desktop-editor-i = I
desktop-editor-s = S
desktop-editor-b = S̶
desktop-editor-ligne = +linha
desktop-editor-ajouter-ligne-dessous = Adicionar uma linha abaixo
desktop-editor-col = +col.
desktop-editor-ajouter-colonne-droite = Adicionar uma coluna à direita
desktop-editor-ligne-2 = −linha
desktop-editor-col-2 = −col.
desktop-editor-ligne-tete = Linha de cabeçalho
desktop-editor-avec-signet = , com marcador
desktop-editor-monter-page = Mover página para cima
desktop-editor-descendre-page = Mover página para baixo
desktop-editor-dupliquer-page = Duplicar página
desktop-editor-pivoter-page = Girar página
desktop-editor-enregistrement-cours-ecriture = Gravação sendo salva
desktop-editor-enregistrer-audio-r = Gravar áudio (⌘R)
desktop-editor-mettre-pause-espace = Pausar (Espaço)
desktop-editor-lire-audio-espace = Reproduzir áudio (Espaço)
desktop-editor-telechargement-enregistrement = Baixando gravação…
desktop-editor-mettre-pause = Pausar
desktop-editor-lire-audio = Reproduzir áudio
desktop-editor-vitesse = VELOCIDADE
desktop-editor-0-7 = 0,7×
desktop-editor-normale = Normal
desktop-editor-1-25 = 1,25×
desktop-editor-1-5 = 1,5×
desktop-editor-2 = 2×
desktop-editor-reglage-son = SOM
desktop-editor-amplification-voix = Realce de voz
desktop-editor-egaliseur-neutre = Equalizador neutro
desktop-editor-microphone = MICROFONE
desktop-editor-aucun-enregistrement-bouton-enregistrer-barre = Nenhuma gravação. O botão Gravar na barra superior captura o som enquanto você escreve; sua tinta será sincronizada com ele.
desktop-editor-monter = Mover para cima
desktop-editor-descendre = Mover para baixo
desktop-editor-modifier-extrait = Editar trecho
desktop-editor-rogner-faites-glisser-debut-fin = Cortar: arraste o início e o fim.
desktop-editor-debut = Início
desktop-editor-debut-extrait = Início do trecho
desktop-editor-fin = Fim
desktop-editor-fin-extrait = Fim do trecho
desktop-editor-scinder-ici = Dividir aqui
desktop-editor-exporter-ogg = Exportar OGG
desktop-editor-wav = WAV
desktop-editor-m4a = M4A
desktop-editor-fusionner-enregistrements = Mesclar gravações
desktop-editor-enregistrement-commence = A gravação começa em
desktop-editor-demarrer-maintenant = Começar agora
desktop-editor-terminee = concluída
desktop-editor-seance-terminee-cartes-reviendront-leur = Sessão concluída. Os cartões voltarão quando for a hora de revisá-los.
desktop-editor-arreter-seance = Encerrar sessão
desktop-editor-paquets = BARALHOS
desktop-editor-aucun-paquet-creez-importez-fichier = Nenhum baralho. Crie um ou importe um arquivo TXT, CSV ou Anki (.apkg).
desktop-editor-exporter-csv = Exportar CSV…
desktop-editor-reviser-paquet = Revisar este baralho
desktop-editor-cartes = CARTÕES
desktop-editor-recto-terme-question = Frente (termo, pergunta)
desktop-editor-verso-definition-reponse = Verso (definição, resposta)
desktop-editor-barre-superieure-note = Barra superior da nota
desktop-editor-local = Local
desktop-editor-changer-note-k = Trocar de nota (⌘K)
desktop-editor-vue-partagee-deux-notes = Visualização dividida (duas notas)
desktop-editor-intervertir-notes = Trocar as notas de lugar
desktop-editor-mode-concentration = Modo foco (⌘.)
desktop-editor-statistiques-rendu = Estatísticas de renderização
desktop-editor-partager-bientot-disponible = Compartilhar (em breve)
desktop-editor-lecture-seule-acces-ecriture-note = Somente leitura — o acesso de escrita a esta nota foi removido. Você pode lê-la, navegar por ela e copiá-la.
desktop-editor-separateur-vue-partagee = Divisor da visualização dividida
desktop-editor-navigateur-pages = Navegador de páginas
desktop-editor-page = Página
desktop-editor-menu-selection = Menu de seleção
desktop-editor-convertir-latex = Converter em LaTeX
desktop-editor-convertir-graphe = Converter em gráfico
desktop-editor-recolorer = Recolorir
desktop-editor-https = https://…
desktop-editor-adresse-lien = Endereço do link
desktop-editor-texte-affiche = Texto exibido
desktop-editor-texte-lien = Texto do link
desktop-editor-tout = Tudo
desktop-editor-nouvelle-formule = Nova fórmula
desktop-editor-latex-apercu-direct-page = LaTeX (prévia ao vivo na página)
desktop-editor-source-latex-formule = Código LaTeX da fórmula
desktop-editor-moins-lignes = Menos linhas
desktop-editor-plus-lignes = Mais linhas
desktop-editor-colonnes = Colunas
desktop-editor-moins-colonnes = Menos colunas
desktop-editor-plus-colonnes = Mais colunas
desktop-editor-inserer-tableau = Inserir tabela
desktop-editor-quitter-concentration-echap = Sair do modo foco (Esc)
desktop-editor-pipette-cliquez-couleur-prendre-echap = Conta-gotas: clique na cor a capturar (Esc para cancelar)
desktop-editor-document-pdf = Documento PDF…
desktop-editor-image = Imagem…
desktop-editor-graphe = Gráfico…
desktop-editor-tableau = Tabela…
desktop-editor-formule = Fórmula…
desktop-editor-image-encre = Imagem para tinta…
desktop-editor-page-depuis-modele = Página a partir de um modelo…
desktop-editor-autocollant = Adesivo…
desktop-editor-reinitialiser-0 = Redefinir (⌘0)
desktop-editor-langue-ecriture = Idioma da escrita à mão…
desktop-editor-disposition = LAYOUT
desktop-editor-completer-mes-notes-ia = Completar minhas notas (IA)
desktop-editor-imprimer-p = Imprimir… (⌘P)
desktop-editor-recopie-note-gauche = Espelhar: nota da esquerda
desktop-editor-recopie-note-droite = Espelhar: nota da direita
desktop-editor-reglages-application = Configurações do app
desktop-calendar-ne-plus-me-prevenir-cet = Não me lembrar deste evento
desktop-calendar-me-prevenir-avant-cet-evenement = Lembrar-me antes deste evento
desktop-calendar-options-calendrier = Opções do calendário
desktop-calendar-plus-rien-prevu-aujourd-hui = Nada mais previsto para hoje.
desktop-calendar-importer-syllabus = Importar um programa de curso
desktop-calendar-mettre-jour-evenements = Atualizar eventos…
desktop-calendar-cours-examens = Cursos e provas…
desktop-calendar-ajouter-evenement = Adicionar um evento…
desktop-calendar-connecter-calendrier = Conectar um calendário…
desktop-calendar-note-cours-reunion-rappel-moment = Uma nota por aula ou reunião, e um lembrete na hora de gravar.
desktop-calendar-microsoft-outlook = Microsoft Outlook
desktop-calendar-google-microsoft-passent-serveur-encre = Google e Microsoft passam pelo seu servidor Dowze Note: defina-o em Configurações ▸ Sincronização.
desktop-calendar-lien-ics = LINK ICS
desktop-calendar-https-calendrier-ics = https://…/calendar.ics
desktop-calendar-cours-chimie-reunion-equipe = Aula de química, reunião de equipe…
desktop-calendar-se-repete-chaque-semaine = Repete toda semana
desktop-calendar-date-aaaa-mm-jj = Data (AAAA-MM-DD)
desktop-calendar-jours = Dias
desktop-calendar-heure-hh-mm = Hora (HH:MM)
desktop-calendar-duree-minutes = Duração (minutos)
desktop-calendar-mettre-jour-evenements-2 = Atualizar eventos
desktop-calendar-choisissez-evenements-qui-apparaissent-venir = Escolha quais eventos aparecem em “Em breve” e quais geram lembretes.
desktop-calendar-aucun-evenement-instant = Nenhum evento por enquanto.
desktop-calendar-prevenir = Lembrar
desktop-calendar-supprimer-evenement = Apagar evento
desktop-calendar-enregistrer-modifications = Salvar alterações
desktop-calendar-cours-examens-2 = Cursos e provas
desktop-calendar-aucun-cours-ajoutez-importez-syllabus = Nenhum curso. Adicione um ou importe um programa de curso.
desktop-calendar-ouvrir-dossier = Abrir pasta
desktop-calendar-creer-dossier = Criar pasta
desktop-calendar-supprimer-cours = Apagar curso
desktop-calendar-ajouter-examen = Adicionar uma prova
desktop-calendar-ajouter-seances = Adicionar aulas
desktop-calendar-modifier-date = Editar data
desktop-calendar-ajouter-date = Adicionar uma data
desktop-calendar-partiel-rendu-devoir = Prova parcial, entrega de trabalho…
desktop-calendar-heure-facultative = Hora (opcional)
desktop-calendar-hh-mm = HH:MM
desktop-calendar-modifier-seances = Editar aulas
desktop-calendar-cours-magistral-td = Aula expositiva, aula prática…
desktop-calendar-debut-hh-mm = Início (HH:MM)
desktop-calendar-fin-hh-mm = Fim (HH:MM)
desktop-calendar-lieu-facultatif = Local (opcional)
desktop-calendar-verifier-cours = Revisar o curso
desktop-calendar-import-syllabus = Importação do programa de curso
desktop-calendar-seances = AULAS
desktop-calendar-ajouter-seance = Adicionar uma aula
desktop-calendar-dates = DATAS
desktop-calendar-cours-n-pas-pu-etre = Não foi possível adicionar o curso. Tente novamente.
desktop-calendar-ajout = Adicionando…
desktop-calendar-encre-rappel = Dowze Note — lembrete
desktop-calendar-enregistrez-sa-note = Grave-o na nota correspondente.
desktop-billing-conseillee = Recomendado
desktop-billing-offre = Seu plano
desktop-billing-offre-geree-organisation-contactez-son = Seu plano é gerenciado pela sua organização: fale com o administrador para fazer upgrade.
desktop-billing-paiement-s-ouvre-navigateur-paiement = O pagamento abre no seu navegador (pagamento seguro). Depois, você volta automaticamente ao Dowze Note.
desktop-billing-connectez-compte-encre-reglages-synchronisation = Conecte sua conta Dowze Note (Configurações ▸ Sincronização) para mudar de plano.
desktop-billing-toujours-cours-paiement-bien-recu = Ainda em andamento: seu pagamento foi recebido, a ativação pode levar um minuto.
desktop-billing-instant-nous-confirmons-paiement = Um momento, estamos confirmando seu pagamento.
desktop-billing-abonnement-lie-compte-encre-sans = Sua assinatura está vinculada à sua conta Dowze Note. Sem conta (nenhum servidor em Configurações ▸ Sincronização), o Dowze Note funciona neste dispositivo sem limite de notas; os recursos de IA e a sincronização exigem uma conta.
desktop-billing-offre-actuelle = PLANO ATUAL
desktop-billing-abonne = Assinante
desktop-billing-allez-plus-loin-avec-notes = Vá além com suas notas
desktop-billing-notes-illimitees-synchronisation-resumes-quiz = Notas ilimitadas, sincronização, resumos, quizzes e transcrição, conforme o plano.
desktop-billing-code-essai = CÓDIGO OU AVALIAÇÃO
desktop-billing-actualiser-mes-droits = Atualizar meu plano
desktop-billing-questions-frequentes = PERGUNTAS FREQUENTES
desktop-billing-abonnement-suit-compte-encre-connectez = • Sua assinatura acompanha sua conta Dowze Note: entre com a mesma conta nos seus outros dispositivos.
desktop-billing-vous-avez-paye-mais-offre = • Pagou, mas seu plano não mudou? Use “Atualizar meu plano”; caso contrário, fale com o suporte.

## Bureau : textes avec valeurs (Tr.t1 / t2 / t3)
desktop-app-deplacer = Mover { $a }
desktop-app-dupliquer = Duplicar { $a }
desktop-app-masquer = Ocultar { $a }
desktop-app-ajouter = Adicionar { $a }
desktop-app-papier = Papel { $a }
desktop-app-exporter = Exportar “{ $a }”
desktop-app-ouverte = { " " }· aberta
desktop-app-modele = Modelo { $a }, { $b }
desktop-app-connecter-encre = Conectar { $a } ao Dowze Note
desktop-app-pourra = { $a } PODERÁ:
desktop-app-autoriser = Permitir { $a }
desktop-app-retournez-continuer = Volte para { $a } para continuar.
desktop-app-modification = Modificação
desktop-app-creation = Criação
desktop-app-modification-s-attente-envoi = { $a } alteração(ões) aguardando envio
desktop-app-serveur = Servidor: { $a }
desktop-app-usage-mois-ci = Uso neste mês: { $a }
desktop-app-note-s-recuperables-pendant-30 = { $a } nota(s). Recuperáveis por 30 dias e depois apagadas definitivamente. Uma nota recuperada volta para a sua pasta ou para “Não arquivadas”.
desktop-app-enregistrement-cours-2 = Gravação em andamento em { $a }
desktop-app-enregistrement-cours-3 = Gravação em andamento em “{ $a }” · { $b }
desktop-audio-extra-source-enregistrement = Fonte de gravação: { $a }
desktop-audio-extra-autorise = Permitido
desktop-audio-extra-refuse-autorisez-encre-reglages-systeme = Negado: permita o Dowze Note nos Ajustes do Sistema
desktop-audio-extra-pas-encore-demande-systeme-demandera = Ainda não solicitado: o sistema perguntará na primeira gravação
desktop-audio-extra-verifie-enregistrement-systeme-ne-permet = Verificado na gravação (o sistema não permite que os apps leiam essa informação)
desktop-audio-extra-indisponible-cet-ordinateur = Indisponível neste computador
desktop-audio-extra-db = { $a } dB
desktop-audio-extra-telechargement = , baixando { $a }%
desktop-audio-extra-telechargement-2 = Baixando… { $a }%
desktop-audio-extra-telechargement-interrompu-reprise-possible = Download pausado em { $a }% (pode ser retomado)
desktop-audio-extra-supprimer-modele = Apagar o modelo { $a }
desktop-audio-extra-langue-transcription = Idioma da transcrição: { $a }
desktop-audio-extra-telechargement-modele = Baixando modelo… { $a }%
desktop-audio-extra-transcription = Transcrevendo… { $a }%
desktop-audio-extra-modele = Modelo: { $a }
desktop-audio-extra-lire-passage = Reproduzir a partir de { $a }: { $b }
desktop-audio-extra-sous-titres-direct = Legendas ao vivo: { $a }
desktop-billing-mensuel = Mensal
desktop-billing-annuel = Anual
desktop-billing-choisir = Escolher { $a }
desktop-calendar-connecte = Conectado a { $a }
desktop-calendar-ajoute-vous = { " " }· adicionado por você
desktop-calendar-supprimer = Apagar “{ $a }”
desktop-calendar-examen = Prova
desktop-calendar-termine = { " " }· encerrado
desktop-calendar-modifier = Editar “{ $a }”
desktop-calendar-retirer = Remover “{ $a }”
desktop-editor-style-favori = Estilo favorito { $a }
desktop-editor-couleur-recente = Cor recente { $a }
desktop-editor-teinte-nuance = Matiz { $a }, tom { $b }
desktop-editor-page-note = Página { $a } da nota
desktop-editor-taille = Tamanho { $a }
desktop-editor-page-2 = Página { $a }
desktop-editor-arreter-enregistrement = Parar a gravação, { $a }
desktop-editor-vitesse-2 = Velocidade { $a }
desktop-editor-pause = Em pausa ·{ " " }
desktop-editor-enregistrement = Gravando ·{ " " }
desktop-editor-graves = Graves
desktop-editor-bas-mediums = Médios-graves
desktop-editor-mediums = Médios
desktop-editor-aigus = Agudos
desktop-editor-brillance = Brilho
desktop-editor-microphone-2 = Microfone { $a }
desktop-editor-enregistrement-commence-2 = A gravação começa em { $a }
desktop-editor-restante-s = { $a } restante(s)
desktop-editor-vue-s = { $a } vista(s)
desktop-editor-cartes-2 = { $a }, { $b } cartões
desktop-editor-carte-s = { $a } cartão(ões)
desktop-editor-nouvelle-s = { $a } novo(s)
desktop-editor-cours-apprentissage = { $a } em aprendizado
desktop-editor-revoir = { $a } para revisar
desktop-editor-supprimer-carte = Apagar o cartão { $a }
desktop-editor-modification-s-attente = , { $a } alteração(ões) pendente(s)
desktop-editor-synthese-quiz-fiches = Resumo, quiz, cartões de estudo
desktop-editor-etude-ia-serveur-non-configure = Estudo com IA: servidor não configurado
desktop-editor-discussion-serveur-non-configure = Chat: servidor não configurado
desktop-editor-fermer-onglet = Fechar a aba { $a }
desktop-editor-zoom = Zoom { $a }
desktop-editor-convertir-texte-indisponible-version = Converter em texto: indisponível nesta versão
desktop-editor-convertir-latex-indisponible-version = Converter em LaTeX: indisponível nesta versão
desktop-editor-convertir-graphe-indisponible-version = Converter em gráfico: indisponível nesta versão
desktop-editor-aucun-autocollant-selectionnez-traits-lasso = Nenhum adesivo. Selecione traços com o laço e depois escolha “Salvar como adesivo”.
desktop-editor-autocollant-2 = Adesivo { $a }
desktop-learn-usage-ia = Uso de IA: { $a }
desktop-learn-question = Pergunta { $a } de { $b }
desktop-learn-score = Pontuação: { $a }%
desktop-learn-juste-s-fausse-s-passee = { $a } certa(s) · { $b } errada(s) · { $c } pulada(s)
desktop-learn-courte = Curto
desktop-learn-longue = Longo
desktop-learn-synthese = Resumo { $a }
desktop-learn-questions-pretes = { $a } perguntas prontas
desktop-learn-paquet-fiches-ajoute-note-il = Baralho “{ $a }” ({ $b } cartões) adicionado à nota: ele chega pela sincronização.
desktop-learn-fiches-generees-note-lecture-seule = { $a } cartões gerados (nota somente leitura: não adicionados).
desktop-learn-inserer-quand-meme = Inserir mesmo assim
desktop-learn-vous = Você: { $a }
desktop-learn-image-s-jointe-s = { $a } imagem(ns) anexada(s)
desktop-learn-interrompu = { " " }(interrompido)
desktop-learn-assistant = Assistente: { $a }
desktop-learn-sources-note-s-citee-s = Fontes: { $a } nota(s) citada(s)
desktop-learn-toute-bibliotheque = Toda a biblioteca
desktop-learn-retirer = Remover { $a }
desktop-library-separateur = Divisor { $a }
desktop-library-dossier-notes = Pasta { $a }, { $b } notas
desktop-library-note = Nota { $a }, { $b }
desktop-library-supprimee-j-restants = Apagada · { $a } dias restantes
desktop-library-pages = { $a } páginas
desktop-library-page = { $a } página
desktop-library-menu-note = Menu da nota { $a }
desktop-library-notes-selectionnees = { $a } notas selecionadas
desktop-library-trier = Ordenar por { $a }
desktop-recognize-langue-globale-2 = Idioma global ({ $a })
desktop-recognize-non-reconnue-moteur = { " " }(não compatível com este mecanismo)
desktop-recognize-langue-ecriture-note = Idioma da escrita à mão da nota: { $a }
desktop-recognize-langue-ecriture-2 = Idioma da escrita à mão: { $a }
desktop-recognize-moteur-ecriture = Mecanismo de escrita à mão: { $a }
desktop-recognize-mo = { $a } · { $b } MB
desktop-recognize-echec = Falha: { $a }
desktop-recognize-telecharger = Baixar { $a }
desktop-recognize-taille-mo-enregistre-cache-encre = Tamanho: { $a } MB · salvo no cache do Dowze Note (reutilizado depois, removível nas Configurações).
desktop-recognize-telechargement-mo = Baixando… { $a }% ({ $b } / { $c } MB)
desktop-recognize-apercu-indisponible = Prévia indisponível: { $a }
desktop-audio-extra-transcrit-2 = Transcrito · { $a }

## Bureau : messages produits par Rust (toasts, erreurs, dialogues)
desktop-audio-enregistrement-exporte = Gravação exportada
desktop-calendar-cours = CURSOS
desktop-calendar-examens-echeances = PROVAS E PRAZOS
desktop-calendar-autres = OUTROS
desktop-calendar-min = { $a } · em { $b } min
desktop-calendar-1-min = { $a } · em 1 min
desktop-calendar-commence-maintenant = { $a } · começando agora
desktop-calendar-cours-ajoute-calendrier = Curso adicionado ao calendário.
desktop-engines-copie-arrive = A cópia está a caminho…
desktop-engines-copies-creees-notes-synchronisees-arrivent = Cópias criadas; as notas sincronizadas estão a caminho…
desktop-engines-importer-cartes = Importar cartões
desktop-engines-cartes-txt-csv-anki = Cartões (TXT, CSV, Anki)
desktop-engines-exporter-texte = Exportar texto
desktop-engines-exporter-pages-images = Exportar páginas como imagens
desktop-engines-image-s-exportee-s = { $a } imagem(ns) exportada(s) para { $b }
desktop-engines-images-ajoutees-pages = Imagens adicionadas como páginas
desktop-engines-images-importees-page-image = Imagens importadas (uma página por imagem)
desktop-engines-import-images-impossible = Não foi possível importar as imagens
desktop-engines-export-bibliotheque-impossible = Não foi possível exportar a biblioteca
desktop-engines-restaurer-archive = Restaurar um arquivo
desktop-engines-archive-encre = Arquivo do Dowze Note
desktop-engines-note-s-restauree-s = { $a } nota(s) restaurada(s)
desktop-engines-ignoree-s = , { $a } ignorada(s)
desktop-engines-choisissez-abord-paquet = Escolha um baralho primeiro
desktop-engines-exporter-cartes = Exportar cartões
desktop-learn-importee-note-arrive-synchronisation = “{ $a }” importado: a nota chega pela sincronização.
desktop-learn-note-n-pas-encore-cet = esta nota ainda não está neste dispositivo
desktop-learn-ouverture-impossible = Não foi possível abrir: { $a }
desktop-learn-page-s-ajoutee-s-depuis = { $a } página(s) adicionada(s) de “{ $b }”
desktop-learn-importe-nouvelle-note = “{ $a }” importado como nova nota
desktop-learn-creee-serveur-elle-arrive-synchronisation = “{ $a }” criada no servidor: ela chega pela sincronização
desktop-learn-ouvrez-abord-note = Abra uma nota primeiro
desktop-learn-texte-transcriptions-reunis-notes-completes = Texto e transcrições reunidos em notas completas
desktop-learn-synthese-inseree-note-z-annuler = Resumo inserido na nota (⌘Z para desfazer)
desktop-learn-copie-presse-papiers-markdown = Copiado para a área de transferência (Markdown)
desktop-learn-joindre-images = Anexar imagens
desktop-learn-images = Imagens
desktop-learn-lecture-impossible = Não foi possível ler: { $a }
desktop-learn-ouvrez-abord-note-qui-recevra = Abra primeiro a nota que vai receber o documento
desktop-learn-convertir-document-office-serveur = Converter um documento do Office (servidor)
desktop-learn-conversion-serveur = Convertendo “{ $a }” no servidor…
desktop-phase2-presentation-note-gauche-recopiee-autre = Apresentação: a nota da esquerda é espelhada na outra tela (Esc para parar).
desktop-phase2-ouvrez-seconde-note-vue-partagee = Abra uma segunda nota (visualização dividida) para espelhá-la.
desktop-phase2-reponse-inattendue = resposta inesperada
desktop-phase2-modele-applique = Modelo “{ $a }” aplicado
desktop-phase2-enregistre-inserer-autocollant = “{ $a }” salvo (Inserir ▸ Adesivo)
desktop-phase2-trait-s-cree-s-partir = { $a } traço(s) criado(s) a partir da imagem
desktop-phase2-pipette-rien-lire-ici = Conta-gotas: nada para ler aqui.
desktop-phase2-import-impossible = Não foi possível importar “{ $a }”
desktop-phase2-fichier-s-importe-s = { $a } arquivo(s) importado(s)
desktop-phase2-aucune-note = Nenhuma nota
desktop-platform-pdf-illisible-impression = Não é possível ler este PDF para impressão
desktop-platform-aucune-application-ne-sait-imprimer = Nenhum app consegue imprimir PDFs
desktop-platform-ouverture-code = abrindo { $a }: código { $b }
desktop-platform-ouverture = abrindo { $a }: { $b }
desktop-platform-lien-non-ouvert-schema-non = link não aberto (esquema não compatível): { $a }
desktop-platform-affichage = exibindo { $a }: { $b }
desktop-recognize-lecture-pdf-scannes-images-ecriture = Lê PDFs digitalizados e imagens, e escrita à mão fora do macOS (Apache-2.0).
desktop-recognize-formules-manuscrites-latex-mit = Fórmulas manuscritas → LaTeX (MIT).
desktop-recognize-lecture-secours-alphabet-latin-sans = Leitor de reserva, alfabeto latino sem acentos (MIT / Apache-2.0).
desktop-recognize-pages-ecriture-indexees-attente = Páginas de escrita à mão indexadas: { $a }, em espera: { $b }
desktop-recognize-page-s-document-lire = { $a } página(s) de documento para ler
desktop-recognize-modele-installe-2 = Modelo { $a } instalado
desktop-recognize-telechargement-impossible = Falha no download: { $a }
desktop-recognize-ecriture-convertie-texte = Escrita à mão convertida em texto
desktop-recognize-formule-convertie-latex = Fórmula convertida em LaTeX
desktop-recognize-graphe-place = Gráfico inserido
desktop-recognize-conversion-formules-manuscrites-latex-utilise = A conversão de fórmulas manuscritas em LaTeX usa o modelo Pix2Text MFR, baixado uma única vez. A conversão continua assim que ele for instalado.
desktop-sys-transcription-terminee = Transcrição concluída
desktop-sys-enregistrement-transcrit = Sua gravação foi transcrita.
desktop-sys-transcrite = “{ $a }” foi transcrita.
desktop-sys-arretez-enregistrement-avant-quitter = Pare a gravação antes de sair.
desktop-sys-arretez-enregistrement-avant-redemarrer-mettre = Pare a gravação antes de reiniciar para atualizar.
desktop-sys-desactivee-reglages-systeme = Desativado nos Ajustes do Sistema.
desktop-sys-autoriser-reglages-systeme-general-ouverture = Permita em Ajustes do Sistema ▸ Geral ▸ Itens de Início.
desktop-sys-indisponible = Indisponível: { $a }
desktop-sys-mises-jour-gerees-hors-encre = As atualizações são gerenciadas fora do Dowze Note (build de desenvolvimento ou pacote do sistema).
desktop-sys-aucun-flux-mises-jour-configure = Nenhum feed de atualizações configurado.
desktop-sys-pas-encore-verifie = Ainda não verificado.
desktop-sys-recherche-mises-jour = Verificando atualizações…
desktop-sys-encre-jour = O Dowze Note está atualizado.
desktop-sys-telechargement-mise-jour = Baixando a atualização… { $a }%
desktop-sys-version-prete-redemarrer-installer = Versão { $a } pronta: reinicie para instalá-la.
desktop-sys-echec-mise-jour = Falha na atualização: { $a }
desktop-sys-ouverture-session = Item de início: { $a }
desktop-text-sur = { $a } de { $b }
desktop-text-resultat-s = { $a } resultado(s)
desktop-transcribe-passage-trouve-enregistrement = Trecho encontrado na gravação em { $a }
desktop-transcribe-aucune-transcription-copier = Nenhuma transcrição para copiar
desktop-transcribe-transcription-copiee = Transcrição copiada
desktop-app-supprimer-definitivement-notes = Apagar { $a } notas definitivamente?
desktop-app-supprimer-note = Apagar esta nota?
desktop-app-supprimer-notes = Apagar { $a } notas?
desktop-app-notes-restent-30-jours-supprimees = As notas ficam em “Apagadas recentemente” por 30 dias.
desktop-app-supprimer = Apagar “{ $a }”?
desktop-app-dossier-ses-sous-dossiers-note = A pasta, suas subpastas e { $a } nota(s) irão para “Apagadas recentemente”.
desktop-app-deplacer-note-vers = Mover a nota para…
desktop-app-deplacer-notes-vers = Mover { $a } notas para…
desktop-app-toutes-notes-supprimees-seront-effacees = Todas as notas apagadas serão eliminadas definitivamente.
desktop-app-inserer-image = Inserir uma imagem
desktop-app-aucune-note-ouverte = Nenhuma nota aberta
desktop-app-insertion-impossible = Não foi possível inserir “{ $a }”
desktop-app-importer-encre = Importar para o Dowze Note
desktop-app-documents-images = Documentos e imagens
desktop-app-inserer-pdf-images-pages = Inserir um PDF ou imagens como páginas
desktop-app-pdf-images = PDF e imagens
desktop-app-page-s = { $a } página(s)
desktop-app-import-note-compiler-avec-fonction = Importação de .note: compile com o recurso legacy-note
desktop-app-conversion-office-compiler-avec-fonction = Conversão do Office: compile com o recurso office (LibreOffice necessário)
desktop-app-note-importee = Nota importada
desktop-app-disposition-paginee-appliquee = Layout paginado aplicado
desktop-app-disposition-sans-pages-appliquee = Layout sem páginas aplicado
desktop-app-tableau-blanc-applique = Quadro branco aplicado
desktop-app-six-niveaux-dossiers-plus = No máximo seis níveis de pastas.
desktop-app-deplacement-impossible-boucle-plus-six = Não é possível mover (loop ou mais de seis níveis).
desktop-app-rien-verrouille-page = Nada bloqueado nesta página
desktop-app-element-s-deverrouille-s = { $a } item(ns) desbloqueado(s)
desktop-app-verrouille-clic-droit-page-deverrouiller = Bloqueado — clique com o botão direito na página para desbloquear
desktop-engines-exporte = Exportado: { $a }
desktop-engines-ecriture-impossible = Não foi possível gravar o arquivo
desktop-audio-exporter-enregistrement = Exportar gravação
desktop-learn-conversion-office = Conversão do Office
desktop-learn-documents = Documentos
desktop-phase2-autocollant-numero = Adesivo { $a }
desktop-phase2-couleur-prise = Cor capturada: { $a }
desktop-sys-enregistrement-audio-cours = Gravação de áudio em andamento
desktop-sys-lien-non-reconnu = Link do Dowze Note não reconhecido.
desktop-text-formule-erreur = Fórmula: { $a }
desktop-app-conversion-erreur = Conversão: { $a }
desktop-calendar-kind-course = Curso
desktop-calendar-kind-deadline = Prazo

# Compte : e-mail et mot de passe (comptes Supabase)
web-account-intro = Uma só conta para o site e todas as apps Dowze Note.
web-account-name = Nome (opcional)
web-account-password = Palavra-passe
web-account-sign-in = Entrar
web-account-create = Criar conta
web-account-switch-login = Já tem conta? Entrar
web-account-switch-register = Sem conta? Criar uma

# Étiquettes et barre latérale de la bibliothèque
desktop-library-tags = Tags
desktop-library-edit-tags = Edit tags…
desktop-library-tags-hint = Separate tags with commas.
desktop-library-collapse-sidebar = Collapse sidebar
desktop-library-expand-sidebar = Expand sidebar
desktop-library-resize-sidebar = Resize sidebar
