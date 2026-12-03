using System.Globalization;
using System.Text.Json;

namespace ModMenu;

/// Single-place localization table for the mod menu: English, Türkçe, Português (pt-BR), Français, العربية.
/// Keys are the English strings; numbers and key names stay invariant.
static class Loc
{
    public static readonly (string Code, string NativeName)[] Languages =
    {
        ("en", "English"),
        ("tr", "Türkçe"),
        ("pt", "Português"),
        ("fr", "Français"),
        ("ar", "العربية"),
        ("uk", "Українська"),
    };

    // Ukrainian (12-03, community request): [en] => uk. Missing keys stay English.
    static readonly Dictionary<string, string> Uk = new()
    {
        ["mod menu"] = "мод-меню",
        ["10 s average"] = "середнє за 10 с",
        ["waiting for the game"] = "очікування гри",
        ["PASSES"] = "ПРОХОДИ",
        ["RISKY"] = "РИЗИК",
        ["DISTANCE"] = "ДАЛЬНІСТЬ",
        ["LIGHT"] = "СВІТЛО",
        ["POP"] = "ЗНИКНЕННЯ",
        ["CRASH"] = "ЗБОЇ",
        ["SHADERS"] = "ШЕЙДЕРИ",
        ["TOOLS"] = "ІНСТР.",
        ["ON"] = "УВІМК.",
        ["OFF"] = "ВИМК.",
        ["default"] = "стандарт",
        ["show"] = "показати",
        ["move"] = "рух",
        ["change"] = "змінити",
        ["select"] = "вибрати",
        ["page"] = "сторінка",
        ["saved: {0}"] = "збережено: {0}",
        ["loaded: {0}"] = "завантажено: {0}",
        ["{0} is empty"] = "{0} порожній",
        ["missing: {0}"] = "відсутній: {0}",
        ["write failed: {0}"] = "не вдалося записати: {0}",
        ["RT character skinning"] = "RT-скінінг персонажів",
        ["Clouds and fog (all)"] = "Хмари й туман (усе)",
        ["Ground fog"] = "Приземний туман",
        ["Cloud data + sky light"] = "Дані хмар + світло неба",
        ["Screen probes: ray trace"] = "Екранні зонди: трасування",
        ["Screen probes: ray setup"] = "Екранні зонди: підготовка променів",
        ["Screen probes: filter"] = "Екранні зонди: фільтр",
        ["Screen probes: inject"] = "Екранні зонди: збір світла",
        ["World probes: gather"] = "Зонди світу: збір",
        ["World probes (all)"] = "Зонди світу (усе)",
        ["Reflections"] = "Відбиття",
        ["Blur, lens, skin light"] = "Розмиття, лінза, світло шкіри",
        ["Water sim (breaks hair too)"] = "Симуляція води (ламає й волосся)",
        ["Shadows"] = "Тіні",
        ["Ambient occlusion"] = "Фонове затінення",
        ["Far shadows"] = "Далекі тіні",
        ["RT resolve"] = "RT-обробка",
        ["no visual loss seen"] = "втрат зображення не помічено",
        ["no clouds, big gain"] = "без хмар, великий приріст",
        ["may leave ghosts"] = "може лишати сліди",
        ["clouds freeze"] = "хмари застигають",
        ["light stays"] = "світло лишається",
        ["may lose shadow light"] = "може зникнути світло в тінях",
        ["no gain, may leave ghosts"] = "без приросту, може лишати сліди",
        ["no gain, leaves ghosts"] = "без приросту, лишає сліди",
        ["turning it off breaks hair too; no gain, sea may break"] = "вимкнення ламає й волосся; без приросту, море може зламатися",
        ["no gain"] = "без приросту",
        ["Object detail distance"] = "Дальність деталізації об'єктів",
        ["higher = more detail, slower"] = "вище = більше деталей, повільніше",
        ["Small object culling"] = "Відсікання дрібних об'єктів",
        ["lower = more objects, slower"] = "нижче = більше об'єктів, повільніше",
        ["Vehicle detail cut"] = "Зменшення деталей транспорту",
        ["lower = more detail, slower"] = "нижче = більше деталей, повільніше",
        ["Game speed at low fps (ms)"] = "Швидкість гри при низькому fps (мс)",
        ["67 = the game's own: slow motion under 15 fps; 100+ = world at real speed (idea: El1xr / Mandy)"] = "67 = як у грі: сповільнення нижче 15 fps; 100+ = світ у реальній швидкості (ідея: El1xr / Mandy)",
        ["Ambient light"] = "Фонове світло",
        ["lifts black shadows (new exe)"] = "освітлює чорні тіні (новий exe)",
        ["Texture size limit"] = "Ліміт розміру текстур",
        ["1 = no limit; applies to new textures"] = "1 = без ліміту; діє для нових текстур",
        ["Crease shading"] = "Затінення кутів",
        ["needs the new exe"] = "потрібен новий exe",
        ["CPU occluder image"] = "Зображення оклюдерів CPU",
        ["stand still, turn off, do models stay?"] = "стійте, вимкніть: моделі лишаються?",
        ["Occlusion map (all)"] = "Карта оклюзії (усе)",
        ["stand still, turn off"] = "стійте й вимкніть",
        ["Previous frame culling"] = "Відсікання за попереднім кадром",
        ["Kill screen effect"] = "Ефект екрана при вбивстві",
        ["shown when someone dies"] = "з'являється, коли хтось гине",
        ["Blood decal cut"] = "Розрахунок слідів крові",
        ["runs on a hit"] = "працює при влучанні",
        ["Blood decal draw"] = "Малювання слідів крові",
        ["Hit particles"] = "Частинки влучання",
        ["Pipelines being made now"] = "Конвеєри, що створюються зараз",
        ["made when the game shows a new effect or model; stutter ends at 0"] = "створюються, коли гра показує новий ефект чи модель; підтормажування зникає на 0",
        ["Draws waiting (per frame)"] = "Малювання в очікуванні (на кадр)",
        ["draws without a ready pipeline are skipped: missing hair/objects"] = "малювання без готового конвеєра пропускаються: звідси відсутнє волосся/об'єкти",
        ["Pipelines compiled new"] = "Нові скомпільовані конвеєри",
        ["built from scratch by the driver this run (the slow kind)"] = "зібрані драйвером з нуля в цьому сеансі (повільні)",
        ["Loaded from cache"] = "Завантажено з кешу",
        ["ready from earlier runs (fast)"] = "готові з попередніх сеансів (швидко)",
        ["Pipelines set up this run"] = "Конвеєри цього сеансу",
        ["new + cached ones this session used"] = "нові + з кешу, використані в цьому сеансі",
        ["Shaders translated this run"] = "Шейдери, перекладені в цьому сеансі",
        ["Xbox shaders turned into PC shaders"] = "шейдери Xbox перетворено на шейдери ПК",
        ["Known from earlier runs"] = "Відомі з попередніх сеансів",
        ["pipelines / shaders seen on this PC before"] = "конвеєри / шейдери, які вже були на цьому ПК",
        ["Shader cache on disk"] = "Кеш шейдерів на диску",
        ["filled by Prepare; deleting it makes the first start very slow"] = "заповнюється «Підготувати»; якщо видалити, перший запуск буде дуже повільним",
        ["No game log found"] = "Журнал гри не знайдено",
        ["start the game from Old Wolf"] = "запустіть гру з Old Wolf",
        ["Waiting for the game..."] = "Очікування гри...",
        ["Building pipelines"] = "Створення конвеєрів",
        ["{0} in progress · objects may be missing"] = "{0} у процесі · об'єкти можуть бути відсутні",
        ["Some draws have no pipeline"] = "Деякі малювання без конвеєра",
        ["{0} draws a frame skipped, none being built"] = "{0} малювань на кадр пропущено, нічого не створюється",
        ["All pipelines ready"] = "Усі конвеєри готові",
        ["no stutter from shader building"] = "немає підтормажувань через шейдери",
        ["Frame generation (iGPU)"] = "Генерація кадрів (iGPU)",
        ["1 = off; game must be started with -Fg (new exe)"] = "1 = вимк.; гру треба запустити з генерацією кадрів (новий exe)",
        ["Sound"] = "Звук",
        ["0 = off (saves CPU), 1 = on"] = "0 = вимк. (економить CPU), 1 = увімк.",
        ["Take screenshot"] = "Зробити знімок екрана",
        ["to desktop, no menu"] = "на робочий стіл, без меню",
        ["Language: {0}"] = "Мова: {0}",
        ["switch language"] = "змінити мову",
        ["Full image (all on)"] = "Повне зображення (усе увімк.)",
        ["every pass runs"] = "працюють усі проходи",
        ["Balanced preset"] = "Збалансований пресет",
        ["clouds, fog, RT, kill/blood effects off"] = "хмари, туман, RT, ефекти вбивства/крові вимкнено",
        ["Save {0}"] = "Зберегти {0}",
        ["stores the current set"] = "зберігає поточний набір",
        ["Load {0}"] = "Завантажити {0}",
        ["loads the stored set"] = "завантажує збережений набір",
    };

    // One entry per string: [en] => (tr, pt-BR, fr, ar).
    static readonly Dictionary<string, (string Tr, string Pt, string Fr, string Ar)> Table = new()
    {
        // Header & status
        ["mod menu"] = ("mod menü", "menu de mods", "menu de mods", "قائمة التعديلات"),
        ["10 s average"] = ("10 sn ortalama", "média de 10 s", "moyenne 10 s", "متوسط 10 ث"),
        ["waiting for the game"] = ("oyun bekleniyor", "aguardando o jogo", "en attente du jeu", "في انتظار اللعبة"),

        // Tabs
        ["PASSES"] = ("GEÇİŞ", "PASSOS", "PASSES", "المراحل"),
        ["RISKY"] = ("RİSKLİ", "RISCO", "RISQUÉ", "خطر"),
        ["DISTANCE"] = ("MESAFE", "DISTÂNCIA", "DISTANCE", "المسافة"),
        ["LIGHT"] = ("IŞIK", "LUZ", "LUMIÈRE", "الإضاءة"),
        ["POP"] = ("KAYBOLAN", "SUMIÇO", "POP-IN", "الاختفاء"),
        ["CRASH"] = ("ÇÖKME", "TRAVAR", "CRASH", "التعطل"),
        ["SHADERS"] = ("SHADER", "SHADERS", "SHADERS", "المظللات"),
        ["TOOLS"] = ("ARAÇ", "FERRAM.", "OUTILS", "أدوات"),

        // Values & pills
        ["ON"] = ("AÇIK", "LIGADO", "ACTIF", "مفعّل"),
        ["OFF"] = ("KAPALI", "DESLIG.", "INACTIF", "متوقف"),
        ["default"] = ("varsayılan", "padrão", "défaut", "افتراضي"),

        // Footer key labels (key caps stay unchanged)
        ["show"] = ("aç/kapa", "mostrar", "ouvrir", "عرض"),
        ["move"] = ("gez", "mover", "bouger", "تنقل"),
        ["change"] = ("değiştir", "mudar", "changer", "تغيير"),
        ["select"] = ("seç", "escolher", "valider", "اختيار"),
        ["page"] = ("sayfa", "aba", "onglet", "صفحة"),

        // Messages
        ["saved: {0}"] = ("kaydedildi: {0}", "salvo: {0}", "enregistré : {0}", "تم الحفظ: {0}"),
        ["loaded: {0}"] = ("yüklendi: {0}", "carregado: {0}", "chargé : {0}", "تم التحميل: {0}"),
        ["{0} is empty"] = ("{0} boş", "{0} está vazio", "{0} est vide", "{0} فارغ"),
        ["missing: {0}"] = ("yok: {0}", "ausente: {0}", "manquant : {0}", "مفقود: {0}"),
        ["write failed: {0}"] = ("yazılamadı: {0}", "falha ao gravar: {0}", "échec d'écriture : {0}", "فشل الكتابة: {0}"),

        // PASSES & RISKY names
        ["RT character skinning"] = ("RT karakter hazırlığı", "Skinning RT de personagens", "Skinning RT des personnages", "تحضير الشخصيات (RT)"),
        ["Clouds and fog (all)"] = ("Bulut ve sis (hepsi)", "Nuvens e névoa (tudo)", "Nuages et brouillard (tout)", "السحب والضباب (الكل)"),
        ["Ground fog"] = ("Yer sisi", "Névoa no solo", "Brouillard au sol", "ضباب الأرض"),
        ["Cloud data + sky light"] = ("Bulut verisi + gök ışığı", "Dados de nuvens + luz do céu", "Données nuages + lumière du ciel", "بيانات السحب + ضوء السماء"),
        ["Screen probes: ray trace"] = ("Ekran probu: ışın izleme", "Sondas de tela: ray trace", "Sondes écran : lancer de rayons", "مجسات الشاشة: تتبع الأشعة"),
        ["Screen probes: ray setup"] = ("Ekran probu: ışın hazırlığı", "Sondas de tela: preparo", "Sondes écran : prép. rayons", "مجسات الشاشة: إعداد الأشعة"),
        ["Screen probes: filter"] = ("Ekran probu: yumuşatma", "Sondas de tela: filtro", "Sondes écran : filtrage", "مجسات الشاشة: التنعيم"),
        ["Screen probes: inject"] = ("Ekran probu: ışık toplama", "Sondas de tela: injeção", "Sondes écran : injection", "مجسات الشاشة: جمع الضوء"),
        ["World probes: gather"] = ("Dünya probu toplama", "Sondas do mundo: coleta", "Sondes monde : collecte", "مجسات العالم: الجمع"),
        ["World probes (all)"] = ("Dünya probları (hepsi)", "Sondas do mundo (tudo)", "Sondes monde (tout)", "مجسات العالم (الكل)"),
        ["Reflections"] = ("Yansımalar", "Reflexos", "Reflets", "الانعكاسات"),
        ["Blur, lens, skin light"] = ("Bulanıklık, mercek, deri ışığı", "Desfoque, lente, luz na pele", "Flou, lentille, lumière peau", "التمويه والعدسة وإضاءة الجلد"),
        ["Water sim (breaks hair too)"] = ("Su simülasyonu (saçı da bozar)", "Sim. de água (afeta cabelo)", "Sim. eau (casse les cheveux)", "محاكاة الماء (تفسد الشعر أيضاً)"),
        ["Shadows"] = ("Gölge hesabı", "Sombras", "Ombres", "الظلال"),
        ["Ambient occlusion"] = ("Ortam gölgesi", "Oclusão de ambiente", "Occlusion ambiante", "التظليل المحيطي"),
        ["Far shadows"] = ("Uzak gölge", "Sombras distantes", "Ombres lointaines", "الظلال البعيدة"),
        ["RT resolve"] = ("RT çözümleme", "Resolução RT", "Résolution RT", "معالجة RT"),

        // PASSES & RISKY notes
        ["no visual loss seen"] = ("görüntü kaybı görmedik", "nenhuma perda visual vista", "aucune perte visuelle vue", "لم يُلاحظ أي فقدان بصري"),
        ["no clouds, big gain"] = ("bulut gider, büyük kazanç", "remove nuvens, grande ganho", "supprime les nuages, gros gain", "يزيل السحب مع تحسن كبير بالأداء"),
        ["may leave ghosts"] = ("eski görüntü kalabilir", "pode deixar rastros", "peut laisser des traînées", "قد يترك آثاراً شبحية"),
        ["clouds freeze"] = ("bulut donar", "as nuvens congelam", "les nuages se figent", "تتجمد السحب"),
        ["light stays"] = ("ışık kalır", "a luz continua", "la lumière reste", "تبقى الإضاءة سليمة"),
        ["may lose shadow light"] = ("gölge ışığı azalabilir", "pode perder luz nas sombras", "peut perdre la lumière d'ombre", "قد تقل إضاءة الظلال"),
        ["no gain, may leave ghosts"] = ("kazanç yok, eski görüntü kalabilir", "sem ganho, pode deixar rastros", "aucun gain, peut laisser des traînées", "بلا مكسب، قد يترك آثاراً شبحية"),
        ["no gain, leaves ghosts"] = ("kazanç yok, siluet bırakır", "sem ganho, deixa rastros", "aucun gain, laisse des silhouettes", "بلا مكسب، يترك آثاراً شبحية"),
        ["turning it off breaks hair too; no gain, sea may break"] = ("kapatınca saç da bozuluyor; kazanç yok, deniz bozulabilir", "desligar quebra o cabelo também; sem ganho, o mar pode quebrar", "le couper casse aussi les cheveux ; aucun gain, la mer peut bugger", "إيقافه يفسد الشعر أيضاً؛ بلا مكسب، وقد يفسد البحر"),
        ["no gain"] = ("kazanç yok", "sem ganho", "aucun gain", "بلا مكسب في الأداء"),

        // DISTANCE
        ["Object detail distance"] = ("Nesne detay mesafesi", "Distância de detalhes", "Distance de détail des objets", "مسافة تفاصيل العناصر"),
        ["higher = more detail, slower"] = ("büyük = uzak detaylı ama yavaş", "maior = mais detalhes, mais lento", "plus haut = plus de détails, plus lent", "أعلى = تفاصيل أكثر وأداء أبطأ"),
        ["Small object culling"] = ("Küçük nesne eleme", "Corte de objetos pequenos", "Masquage petits objets", "إخفاء العناصر الصغيرة"),
        ["lower = more objects, slower"] = ("küçük = daha çok nesne, yavaş", "menor = mais objetos, mais lento", "plus bas = plus d'objets, plus lent", "أقل = عناصر أكثر وأداء أبطأ"),
        ["Vehicle detail cut"] = ("Araç detay kısıntısı", "Corte de detalhes de veículos", "Réduction détail véhicules", "تقليل تفاصيل المركبات"),
        ["lower = more detail, slower"] = ("küçük = detaylı, yavaş", "menor = mais detalhes, mais lento", "plus bas = plus de détails, plus lent", "أقل = تفاصيل أكثر وأداء أبطأ"),
        ["Game speed at low fps (ms)"] = ("Düşük fps'te oyun hızı (ms)", "Velocidade em fps baixo (ms)", "Vitesse du jeu à bas fps (ms)", "سرعة اللعبة عند FPS منخفض (ms)"),
        ["67 = the game's own: slow motion under 15 fps; 100+ = world at real speed (idea: El1xr / Mandy)"] = (
            "67 = oyunun kendisi: 15 fps altında ağır çekim; 100+ = dünya gerçek hızda (fikir: El1xr / Mandy)",
            "67 = padrão do jogo: câmera lenta abaixo de 15 fps; 100+ = mundo em velocidade real (ideia: El1xr / Mandy)",
            "67 = valeur du jeu : ralenti sous 15 fps ; 100+ = monde à vitesse réelle (idée : El1xr / Mandy)",
            "67 = إعداد اللعبة: حركة بطيئة تحت 15 fps؛ 100+ = العالم بالسرعة الحقيقية (فكرة: El1xr / Mandy)"
        ),

        // LIGHT
        ["Ambient light"] = ("Ortam ışığı gücü", "Luz ambiente", "Lumière ambiante", "الإضاءة المحيطة"),
        ["lifts black shadows (new exe)"] = ("siyah gölgeyi açar (yeni exe)", "clareia sombras pretas (novo exe)", "éclaircit les ombres noires (nouvel exe)", "يفتح الظلال السوداء (exe الجديد)"),
        ["Texture size limit"] = ("Doku sınırı (piksel)", "Limite de textura (px)", "Limite taille textures (px)", "حد حجم القوام (بكسل)"),
        ["1 = no limit; applies to new textures"] = ("1 = sınırsız; yeni yüklenen dokularda geçerli", "1 = sem limite; vale para novas texturas", "1 = sans limite ; s'applique aux nouvelles textures", "1 = بلا حد؛ يُطبق على القوام الجديد"),
        ["Crease shading"] = ("Köşe karartma", "Sombra de vincos", "Ombrage des plis", "تظليل الزوايا"),
        ["needs the new exe"] = ("yeni exe ile çalışır", "precisa do novo exe", "nécessite le nouvel exe", "يتطلب exe الجديد"),

        // POP
        ["CPU occluder image"] = ("İşlemci perde resmi", "Oclusor da CPU", "Image d'occlusion CPU", "صورة الحجب للمعالج"),
        ["stand still, turn off, do models stay?"] = ("sabit dur, KAPALI yap, modeller duruyor mu?", "fique parado, desligue: os modelos ficam?", "restez immobile, coupez : les modèles restent ?", "قف ثابتاً وأوقفه: هل تبقى المجسمات؟"),
        ["Occlusion map (all)"] = ("Perde haritası (hepsi)", "Mapa de oclusão (tudo)", "Carte d'occlusion (tout)", "خريطة الحجب (الكل)"),
        ["stand still, turn off"] = ("sabit dur, KAPALI yap", "fique parado e desligue", "restez immobile et coupez", "قف ثابتاً وأوقفه"),
        ["Previous frame culling"] = ("Önceki kareyle eleme", "Corte pelo quadro anterior", "Masquage image précédente", "الإخفاء حسب الإطار السابق"),

        // CRASH
        ["Kill screen effect"] = ("Ölüm filtresi (ekran efekti)", "Efeito de tela ao matar", "Effet d'écran d'élimination", "تأثير شاشة القتل"),
        ["shown when someone dies"] = ("adam ölünce çıkan filtre", "aparece quando alguém morre", "affiché quand quelqu'un meurt", "يظهر عند موت شخص"),
        ["Blood decal cut"] = ("Kan izi kesme hesabı", "Corte de marcas de sangue", "Découpe traces de sang", "حساب بقع الدم"),
        ["runs on a hit"] = ("vurunca çalışır", "roda ao acertar", "se lance à l'impact", "يعمل عند الإصابة"),
        ["Blood decal draw"] = ("Kan izi çizimi", "Desenho de marcas de sangue", "Rendu traces de sang", "رسم بقع الدم"),
        ["Hit particles"] = ("Vuruş parçacıkları", "Partículas de impacto", "Particules d'impact", "جزيئات الإصابة"),

        // SHADERS page
        ["Pipelines being made now"] = ("Şu an yapılan pipeline", "Pipelines sendo feitos agora", "Pipelines en cours", "خطوط الأنابيب قيد البناء"),
        ["made when the game shows a new effect or model; stutter ends at 0"] = (
            "oyun yeni bir efekt/model görünce pipeline yapar; 0 olunca takılma biter",
            "feitos quando surge um efeito ou modelo novo; engasgos param no 0",
            "créés à chaque nouvel effet ou modèle ; les saccades s'arrêtent à 0",
            "تُبنى عند ظهور تأثير أو مجسم جديد؛ ينتهي التقطيع عند 0"
        ),
        ["Draws waiting (per frame)"] = ("Bekleyen çizim (kare başına)", "Desenhos aguardando (/quadro)", "Dessins en attente (/image)", "عمليات الرسم المنتظرة (/إطار)"),
        ["draws without a ready pipeline are skipped: missing hair/objects"] = (
            "pipeline'ı hazır olmayan çizimler atlanır: eksik saç/nesne bundan",
            "desenhos sem pipeline pronto são pulados: cabelo/objetos somem",
            "les dessins sans pipeline prêt sont ignorés : cheveux/objets manquants",
            "يتم تخطي الرسومات غير الجاهزة: هذا سبب اختفاء الشعر أو العناصر"
        ),
        ["Pipelines compiled new"] = ("Yeni derlenen pipeline", "Pipelines compilados novos", "Nouveaux pipelines compilés", "الأنابيب المجمّعة حديثاً"),
        ["built from scratch by the driver this run (the slow kind)"] = (
            "bu oyunda sürücünün sıfırdan derledikleri (yavaş olan)",
            "compilados do zero pelo driver nesta sessão (a parte lenta)",
            "compilés de zéro par le pilote sur cette session (la partie lente)",
            "بُنيت من الصفر بواسطة التعريف في هذه الجلسة (البطيئة)"
        ),
        ["Loaded from cache"] = ("Önbellekten yüklenen", "Carregados do cache", "Chargés du cache", "محمّلة من الذاكرة المؤقتة"),
        ["ready from earlier runs (fast)"] = ("önceki oyunlardan hazır gelenler (hızlı)", "prontos de sessões anteriores (rápido)", "prêts depuis les sessions précédentes (rapide)", "جاهزة من جلسات سابقة (سريع)"),
        ["Pipelines set up this run"] = ("Bu oyunda kurulan pipeline", "Pipelines usados nesta sessão", "Pipelines créés cette session", "الأنابيب المُعدّة هذه الجلسة"),
        ["new + cached ones this session used"] = ("yeni + önbellekten, bu oturumda kullanılanlar", "novos + do cache usados nesta sessão", "nouveaux + en cache utilisés sur cette session", "الجديدة + المخزنة المستخدمة في هذه الجلسة"),
        ["Shaders translated this run"] = ("Bu oyunda çevrilen shader", "Shaders traduzidos nesta sessão", "Shaders traduits cette session", "المظللات المترجمة هذه الجلسة"),
        ["Xbox shaders turned into PC shaders"] = ("Xbox shader'ı PC'ye çevrildi", "shaders de Xbox convertidos para PC", "shaders Xbox traduits en shaders PC", "مظللات Xbox حُوّلت إلى PC"),
        ["Known from earlier runs"] = ("Önceki oyunlardan bilinen", "Conhecidos de sessões anteriores", "Connus des sessions précédentes", "معروفة من جلسات سابقة"),
        ["pipelines / shaders seen on this PC before"] = ("bu bilgisayarda daha önce görülen pipeline / shader", "pipelines / shaders já vistos neste PC", "pipelines / shaders déjà vus sur ce PC", "أنابيب / مظللات ظهرت سابقاً على هذا الجهاز"),
        ["Shader cache on disk"] = ("Diskteki shader önbelleği", "Cache de shaders no disco", "Cache shaders sur disque", "ذاكرة المظللات على القرص"),
        ["filled by Prepare; deleting it makes the first start very slow"] = (
            "Prepare ile dolar; silinirse ilk açılış çok yavaşlar",
            "preenchido pelo Preparar; apagar deixa a primeira abertura bem lenta",
            "rempli par Préparer ; le supprimer rend le premier lancement très lent",
            "تمتلئ بالتجهيز؛ حذفها يجعل التشغيل الأول بطيئاً جداً"
        ),

        // SHADERS status card
        ["No game log found"] = ("Oyun logu bulunamadı", "Log do jogo não encontrado", "Journal du jeu introuvable", "لم يُعثر على سجل اللعبة"),
        ["start the game from Old Wolf"] = ("oyunu Old Wolf'tan aç", "inicie o jogo pelo Old Wolf", "lancez le jeu depuis Old Wolf", "شغّل اللعبة من Old Wolf"),
        ["Waiting for the game..."] = ("Oyun bekleniyor...", "Aguardando o jogo...", "En attente du jeu...", "في انتظار اللعبة..."),
        ["Building pipelines"] = ("Pipeline'lar yapılıyor", "Compilando pipelines", "Création des pipelines", "جارٍ بناء خطوط الأنابيب"),
        ["{0} in progress · objects may be missing"] = ("{0} tanesi yapılıyor · nesne eksik olabilir", "{0} em andamento · objetos podem faltar", "{0} en cours · des objets peuvent manquer", "{0} قيد البناء · قد تختفي بعض العناصر"),
        ["Some draws have no pipeline"] = ("Bazı çizimlerin pipeline'ı yok", "Alguns desenhos sem pipeline", "Des dessins n'ont pas de pipeline", "بعض الرسومات بلا خط أنابيب"),
        ["{0} draws a frame skipped, none being built"] = ("karede {0} çizim atlanıyor, yapılan yok", "{0} desenhos/quadro pulados, nenhum compilando", "{0} dessins/image ignorés, aucun en cours", "تخطي {0} رسم/إطار، لا يوجد بناء حالياً"),
        ["All pipelines ready"] = ("Bütün pipeline'lar hazır", "Todos os pipelines prontos", "Tous les pipelines sont prêts", "كل خطوط الأنابيب جاهزة"),
        ["no stutter from shader building"] = ("shader kaynaklı takılma yok", "sem engasgos por compilação de shaders", "plus de saccades dues aux shaders", "لا تقطيع بسبب بناء المظللات"),

        // TOOLS
        ["Frame generation (iGPU)"] = ("Kare üretme (iGPU)", "Geração de quadros (iGPU)", "Génération d'images (iGPU)", "توليد الإطارات (iGPU)"),
        ["1 = off; game must be started with -Fg (new exe)"] = (
            "1 = kapalı; oyun -Fg ile açılmış olmalı (yeni exe)",
            "1 = desligado; o jogo precisa abrir com -Fg (novo exe)",
            "1 = désactivé ; le jeu doit être lancé avec -Fg (nouvel exe)",
            "1 = متوقف؛ يجب تشغيل اللعبة مع -Fg (exe الجديد)"
        ),
        ["Sound"] = ("Ses", "Som", "Son", "الصوت"),
        ["0 = off (saves CPU), 1 = on"] = ("0 = kapalı (işlemciyi de rahatlatır), 1 = açık", "0 = desligado (poupa CPU), 1 = ligado", "0 = coupé (soulage le CPU), 1 = actif", "0 = متوقف (يخفف على المعالج)، 1 = مفعّل"),
        ["Take screenshot"] = ("Ekran görüntüsü al", "Capturar tela", "Capture d'écran", "التقاط لقطة شاشة"),
        ["to desktop, no menu"] = ("masaüstüne, menüsüz", "na área de trabalho, sem menu", "sur le bureau, sans le menu", "إلى سطح المكتب بدون القائمة"),
        ["Language: {0}"] = ("Dil: {0}", "Idioma: {0}", "Langue : {0}", "اللغة: {0}"),
        ["switch language"] = ("dili değiştirir", "troca o idioma", "changer la langue", "تغيير اللغة"),
        ["Full image (all on)"] = ("Tam görüntü (hepsi açık)", "Imagem completa (tudo ligado)", "Image complète (tout actif)", "صورة كاملة (الكل مفعّل)"),
        ["every pass runs"] = ("bütün geçişler çalışır", "todos os passos rodam", "toutes les passes tournent", "تعمل جميع المراحل"),
        ["Balanced preset"] = ("Dengeli ayar", "Predefinição equilibrada", "Préréglage équilibré", "الإعداد المتوازن"),
        ["clouds, fog, RT, kill/blood effects off"] = (
            "bulut, sis, RT, ölüm/kan efektleri kapalı",
            "nuvens, névoa, RT, efeitos de morte/sangue desligados",
            "nuages, brouillard, RT, effets mort/sang coupés",
            "إيقاف السحب والضباب وRT وتأثيرات القتل والدم"
        ),
        ["Save {0}"] = ("Kaydet {0}", "Salvar {0}", "Enregistrer {0}", "حفظ {0}"),
        ["stores the current set"] = ("şimdiki ayarı saklar", "salva a configuração atual", "enregistre les réglages actuels", "يحفظ الإعدادات الحالية"),
        ["Load {0}"] = ("Yükle {0}", "Carregar {0}", "Charger {0}", "تحميل {0}"),
        ["loads the stored set"] = ("saklanan ayarı getirir", "carrega a configuração salva", "charge les réglages enregistrés", "يحمل الإعدادات المحفوظة"),
    };

    public static string Normalize(string code)
    {
        if (string.IsNullOrWhiteSpace(code)) return "";
        string s = code.Trim().ToLowerInvariant();
        if (s.StartsWith("tr")) return "tr";
        if (s.StartsWith("pt")) return "pt";
        if (s.StartsWith("fr")) return "fr";
        if (s.StartsWith("ar")) return "ar";
        if (s.StartsWith("uk")) return "uk";
        if (s.StartsWith("en")) return "en";
        return "";
    }

    public static string FromWindows()
    {
        string c = Normalize(CultureInfo.CurrentUICulture.TwoLetterISOLanguageName);
        return string.IsNullOrEmpty(c) ? "en" : c;
    }

    /// Reads %LOCALAPPDATA%\OldWolf\settings.json ("Language") and falls back to Windows display language when empty.
    /// Returns null when OldWolf\settings.json does not exist or has no Language property, so caller can fall back to modmenu.json.
    public static string FromOldWolfSettings(string localAppData)
    {
        string env = Normalize(Environment.GetEnvironmentVariable("OLDWOLF_LANG"));
        if (!string.IsNullOrEmpty(env)) return env;
        try
        {
            string path = Path.Combine(localAppData, "OldWolf", "settings.json");
            if (!File.Exists(path)) return null;
            using var doc = JsonDocument.Parse(File.ReadAllText(path));
            if (doc.RootElement.TryGetProperty("Language", out var prop) && prop.ValueKind == JsonValueKind.String)
            {
                string raw = prop.GetString() ?? "";
                if (string.IsNullOrWhiteSpace(raw)) return FromWindows();
                string norm = Normalize(raw);
                return string.IsNullOrEmpty(norm) ? FromWindows() : norm;
            }
        }
        catch { }
        return null;
    }

    public static string Next(string current)
    {
        int i = Array.FindIndex(Languages, l => l.Code == current);
        return Languages[(i < 0 ? 0 : i + 1) % Languages.Length].Code;
    }

    public static string NativeName(string code)
    {
        foreach (var l in Languages) if (l.Code == code) return l.NativeName;
        return "English";
    }

    public static bool IsRtl(string code) => code == "ar";

    public static string T(string lang, string en)
    {
        if (lang == "en" || string.IsNullOrEmpty(en)) return en;
        if (lang == "uk") return Uk.TryGetValue(en, out var uk) ? uk : en;
        if (!Table.TryGetValue(en, out var row)) return en;
        return lang switch
        {
            "tr" => row.Tr,
            "pt" => row.Pt,
            "fr" => row.Fr,
            "ar" => row.Ar,
            _ => en,
        };
    }

    public static string F(string lang, string enFormat, params object[] args) =>
        string.Format(CultureInfo.InvariantCulture, T(lang, enFormat), args);
}
