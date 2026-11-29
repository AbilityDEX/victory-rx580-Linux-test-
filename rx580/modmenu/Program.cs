// A menu over the game: switches groups of passes off or to every 2nd/4th frame while it runs (the file
// VICTORY_SKIP_FILE names) and changes a few detail values in the game's memory. Numpad 0 shows/hides it.
using System.Diagnostics;
using System.Drawing.Imaging;
using System.Globalization;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.Json;
using System.Text.RegularExpressions;

namespace ModMenu;

static class W
{
    public delegate IntPtr Hook(int c, IntPtr w, IntPtr l);
    [DllImport("user32")] public static extern IntPtr SetWindowsHookEx(int id, Hook h, IntPtr m, uint t);
    [DllImport("user32")] public static extern IntPtr CallNextHookEx(IntPtr h, int c, IntPtr w, IntPtr l);
    [DllImport("kernel32", CharSet = CharSet.Unicode)] public static extern IntPtr GetModuleHandleW(string n);
    [DllImport("user32")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32")] public static extern bool GetWindowRect(IntPtr h, out R r);
    [DllImport("user32")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint f);
    [DllImport("user32", CharSet = CharSet.Unicode)] public static extern int GetWindowTextW(IntPtr h, StringBuilder s, int n);
    [DllImport("kernel32")] public static extern IntPtr OpenProcess(uint a, bool b, int c);
    [DllImport("kernel32")] public static extern bool ReadProcessMemory(IntPtr h, IntPtr a, byte[] b, IntPtr n, out IntPtr r);
    [DllImport("kernel32")] public static extern bool WriteProcessMemory(IntPtr h, IntPtr a, byte[] b, IntPtr n, out IntPtr r);
    [DllImport("kernel32")] public static extern bool CloseHandle(IntPtr h);
    public struct R { public int L, T, Rt, B; }
}

class Item
{
    public string Page, Key, Name, Note, Live;
    public int Rate;            // gecis grubu: 0 acik, 2/4 = o kadar karede bir, 1 = kapali
    public bool Off { get => Rate == 1; set => Rate = value ? 1 : 0; }
    public float[] Steps;       // sayi ayari
    public int At = -1;         // secili basamak (-1: dokunulmadi)
    public long Rva;            // oyun bellegindeki adres (0: canli dosyadan)
    public Action Run;          // eylem
    public bool IsGroup => Steps == null && Run == null;
}

class Saved
{
    public Dictionary<string, bool> Skip { get; set; } = new();
    public Dictionary<string, int> Val { get; set; } = new();
    public Dictionary<string, int> Rate { get; set; } = new();
    public bool? En { get; set; }
}

class Menu : Form
{
    // modmenu.exe [--groups <folder with skip_*.txt>] [--skip <skip file>] [--process <name>] ; without them: this folder's
    // ..\\skip and %LOCALAPPDATA%\victory-rx580\skip.txt, process "victory".
    static string Arg(string name, string otherwise)
    {
        var a = Environment.GetCommandLineArgs();
        int k = Array.IndexOf(a, "--" + name);
        return k > 0 && k + 1 < a.Length ? a[k + 1] : otherwise;
    }
    static readonly string State = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "victory-rx580");
    static readonly string Boot = Arg("groups", Path.GetFullPath(Path.Combine(AppContext.BaseDirectory, "..", "..", "..", "..", "skip")));
    static readonly string SkipFile = Arg("skip", Path.Combine(State, "skip.txt"));
    static readonly string GameProcess = Arg("process", "victory");
    static readonly string Auto = Path.Combine(State, "modmenu.json");
    static readonly CultureInfo Inv = CultureInfo.InvariantCulture;

    readonly List<Item> all = new();
    readonly string[] pages;
    readonly W.Hook hook;
    readonly System.Windows.Forms.Timer timer = new() { Interval = 250 };
    readonly Queue<(DateTime t, float ms)> hist = new();
    int page, row, pid;
    bool open = true, codeOk, en = true;
    long modBase;
    float ms;
    IntPtr game;
    string run, info = "";
    DateTime infoTill;

    protected override bool ShowWithoutActivation => true;
    protected override CreateParams CreateParams
    {
        get
        {
            var p = base.CreateParams;
            p.ExStyle |= 0x08000000 | 0x80 | 0x8 | 0x80000 | 0x20; // odak almaz, ustte, tiklama gecirir
            return p;
        }
    }

    void G(string pg, string key, string name, string note, bool off = false) => all.Add(new Item { Page = pg, Key = key, Name = name, Note = note, Off = off });
    void V(string pg, string key, string name, string note, long rva, params float[] s) => all.Add(new Item { Page = pg, Key = key, Name = name, Note = note, Rva = rva, Steps = s });
    void L(string pg, string key, string name, string note, params float[] s) => all.Add(new Item { Page = pg, Key = key, Name = name, Note = note, Live = key, Steps = s });
    void A(string pg, string name, string note, Action a) => all.Add(new Item { Page = pg, Key = "act:" + name, Name = name, Note = note, Run = a });

    public Menu()
    {
        FormBorderStyle = FormBorderStyle.None;
        ShowInTaskbar = false;
        TopMost = true;
        StartPosition = FormStartPosition.Manual;
        BackColor = Color.FromArgb(14, 16, 20);
        Opacity = 0.9;
        DoubleBuffered = true;
        Size = new Size(470, 580);
        Location = new Point(1300, 60);

        const string g = "GEÇİŞ|PASSES", x9 = "RİSKLİ|RISKY", m = "MESAFE|DISTANCE", i = "IŞIK|LIGHT", o = "ARAÇ|TOOLS";
        G(g, "bvhskin", "RT karakter hazırlığı|RT character skinning", "görüntü kaybı görmedik|no visual loss seen", true);
        G(g, "fog", "Bulut ve sis (hepsi)|Clouds and fog (all)", "bulut gider, büyük kazanç|no clouds, big gain");
        G(x9, "fogvol", "Yer sisi|Ground fog", "eski görüntü kalabilir|may leave ghosts");
        G(x9, "cloudbake", "Bulut verisi + gök ışığı|Cloud data + sky light", "bulut donar|clouds freeze");
        G(g, "sptrace", "Ekran probu: ışın izleme|Screen probes: ray trace", "ışık kalır|light stays", true);
        G(g, "sprays", "Ekran probu: ışın hazırlığı|Screen probes: ray setup", "ışık kalır|light stays", true);
        G(g, "spfilter", "Ekran probu: yumuşatma|Screen probes: filter", "ışık kalır|light stays", true);
        G(g, "spinject", "Ekran probu: ışık toplama|Screen probes: inject", "ışık kalır|light stays", true);
        G(g, "probegather", "Dünya probu toplama|World probes: gather", "gölge ışığı azalabilir|may lose shadow light");
        G(g, "probes", "Dünya probları (hepsi)|World probes (all)", "gölge ışığı azalabilir|may lose shadow light");
        G(x9, "refl", "Yansımalar|Reflections", "kazanç yok, eski görüntü kalabilir|no gain, may leave ghosts");
        G(x9, "dof", "Bulanıklık, mercek, deri ışığı|Blur, lens, skin light", "kazanç yok, siluet bırakır|no gain, leaves ghosts");
        G(x9, "water", "Su simülasyonu|Water simulation", "kazanç yok, deniz bozulabilir|no gain, sea may break");
        G(x9, "shadow", "Gölge hesabı|Shadows", "kazanç yok, yerde iz bırakır|no gain, leaves ghosts");
        G(x9, "ao", "Ortam gölgesi|Ambient occlusion", "kazanç yok|no gain");
        G(x9, "farshadow", "Uzak gölge|Far shadows", "kazanç yok|no gain");
        G(x9, "rt", "RT çözümleme|RT resolve", "kazanç yok|no gain");
        V(m, "lod", "Nesne detay mesafesi|Object detail distance", "büyük = uzak detaylı ama yavaş|higher = more detail, slower", 0xa15e200, 0.05f, 0.1f, 0.15f, 0.25f, 0.35f, 0.5f, 0.75f, 1f, 1.5f);
        V(m, "small", "Küçük nesne eleme|Small object culling", "küçük = daha çok nesne, yavaş|lower = more objects, slower", 0x684984c, 0.5f, 1f, 1.5f, 2f, 2.5f, 3.5f, 5f, 7f);
        V(m, "veh", "Araç detay kısıntısı|Vehicle detail cut", "küçük = detaylı, yavaş|lower = more detail, slower", 0x8fe0850, 0f, 0.5f, 1f, 1.5f, 2f, 3f);
        L(i, "ambient", "Ortam ışığı gücü|Ambient light", "siyah gölgeyi açar (yeni exe)|lifts black shadows (new exe)", 0.3f, 0.6f, 0.8f, 1f, 1.3f, 1.6f, 2f, 3f);
        L(i, "texmax", "Doku sınırı (piksel)|Texture size limit", "1 = sınırsız; yeni yüklenen dokularda geçerli|1 = no limit; applies to new textures", 1f, 256f, 512f, 1024f, 2048f, 4096f);
        L(i, "shade", "Köşe karartma|Crease shading", "yeni exe ile çalışır|needs the new exe", 0f, 0.3f, 0.6f, 1f);
        const string fl = "KAYBOLAN|POP";
        G(fl, "hzbcpu", "İşlemci perde resmi|CPU occluder image", "sabit dur, KAPALI yap, modeller duruyor mu?|stand still, turn off, do models stay?");
        G(fl, "hzb", "Perde haritası (hepsi)|Occlusion map (all)", "sabit dur, KAPALI yap|stand still, turn off");
        G(fl, "cullprev", "Önceki kareyle eleme|Previous frame culling", "sabit dur, KAPALI yap|stand still, turn off");
        const string cr = "ÇÖKME|CRASH";
        G(cr, "killfx", "Ölüm filtresi (ekran efekti)|Kill screen effect", "adam ölünce çıkan filtre|shown when someone dies", true);
        G(cr, "bloodcut", "Kan izi kesme hesabı|Blood decal cut", "vurunca çalışır|runs on a hit");
        G(cr, "blooddecal", "Kan izi çizimi|Blood decal draw", "vurunca çalışır|runs on a hit");
        G(cr, "ptfxhit", "Vuruş parçacıkları|Hit particles", "vurunca çalışır|runs on a hit");
        L(o, "fg", "Kare üretme (iGPU)|Frame generation (iGPU)", "1 = kapalı; oyun -Fg ile açılmış olmalı (yeni exe)|1 = off; game must be started with -Fg (new exe)", 1f, 2f, 3f);
        L(o, "audio", "Ses|Sound", "0 = kapalı (işlemciyi de rahatlatır), 1 = açık|0 = off (saves CPU), 1 = on", 0f, 1f);
        A(o, "Ekran görüntüsü al|Take screenshot", "masaüstüne, menüsüz|to desktop, no menu", Shot);
        A(o, "Dil: Türkçe|Language: English", "dili değiştirir|switch language", () => { en = !en; SaveFile(Auto); });
        A(o, "Tam görüntü (hepsi açık)|Full image (all on)", "bütün geçişler çalışır|every pass runs", () => { foreach (var x in all.Where(x => x.IsGroup && x.Key != "killfx")) x.Off = false; Apply(); });
        // Balanced: screen probes, probes, reflections, shadows, AO and culling stay on (with them off the player glows
        // white at night); world probe gather stays off (breaks the night picture); killfx off (GPU hang suspect).
        A(o, "Dengeli ayar|Balanced preset", "bulut, sis, su, RT, ölüm/kan efektleri kapalı|clouds, fog, water, RT, kill/blood effects off", () => { foreach (var x in all.Where(x => x.IsGroup)) x.Off = x.Key is "bvhskin" or "fog" or "fogvol" or "cloudbake" or "probegather" or "dof" or "water" or "farshadow" or "rt" or "killfx" or "bloodcut" or "blooddecal" or "ptfxhit"; Apply(); });
        foreach (var n in new[] { 1, 2, 3 })
        {
            A(o, $"Kaydet {n}|Save {n}", "şimdiki ayarı saklar|stores the current set", () => { SaveFile(Slot(n)); Say((en ? "saved: " : "kaydedildi: ") + n); });
            A(o, $"Yükle {n}|Load {n}", "saklanan ayarı getirir|loads the stored set", () => LoadSlot(n));
        }
        pages = all.Select(x => x.Page).Distinct().ToArray();
        try { if (File.Exists(Auto)) LoadFile(Auto); } catch (Exception e) { Say(e.Message); }

        timer.Tick += (_, _) => { try { Find(); } catch (Exception e) { Say(e.Message); } Invalidate(); };
        timer.Start();
        hook = OnKey;
        W.SetWindowsHookEx(13, hook, W.GetModuleHandleW(null), 0);
    }

    string T(string t) { int k = t.IndexOf('|'); return k < 0 ? t : en ? t[(k + 1)..] : t[..k]; }
    static string Slot(int n) => Path.Combine(State, "modmenu_" + n + ".json");
    List<Item> Rows => all.Where(x => x.Page == pages[page]).ToList();
    void Say(string s) { info = s; infoTill = DateTime.Now.AddSeconds(5); }

    IntPtr OnKey(int c, IntPtr w, IntPtr l)
    {
        if (c >= 0 && game != IntPtr.Zero && W.GetForegroundWindow() == game)
        {
            int vk = Marshal.ReadInt32(l);
            bool ext = (Marshal.ReadInt32(l, 8) & 1) != 0;
            bool down = w == (IntPtr)0x100 || w == (IntPtr)0x104;
            if (vk == 0x2D || vk == 0x60) // Insert ya da Numpad 0
            {
                if (down) { open = !open; Visible = open; }
                return (IntPtr)1;
            }
            int k = Num(vk, ext);
            if (open && k >= 0)
            {
                if (down) BeginInvoke(() => Press(k));
                return (IntPtr)1;
            }
        }
        return W.CallNextHookEx(IntPtr.Zero, c, w, l);
    }

    // Numpad tusu (NumLock acik ya da kapali), degilse -1.
    static int Num(int vk, bool ext)
    {
        if (vk >= 0x60 && vk <= 0x69) return vk - 0x60;
        if (ext) return -1;
        return vk switch { 0x26 => 8, 0x28 => 2, 0x25 => 4, 0x27 => 6, 0x0C => 5, 0x24 => 7, 0x21 => 9, _ => -1 };
    }

    void Press(int k)
    {
        var r = Rows;
        row = Math.Clamp(row, 0, r.Count - 1);
        var x = r[row];
        switch (k)
        {
            case 8: row = (row + r.Count - 1) % r.Count; break;
            case 2: row = (row + 1) % r.Count; break;
            case 7: page = (page + pages.Length - 1) % pages.Length; row = 0; break;
            case 9: page = (page + 1) % pages.Length; row = 0; break;
            case 5:
                if (x.Run != null) x.Run();
                else if (x.IsGroup) { x.Off = !x.Off; Apply(); }
                break;
            case 4:
            case 6:
                if (x.Steps != null)
                {
                    x.At = Math.Clamp((x.At < 0 ? Near(x) : x.At) + (k == 6 ? 1 : -1), 0, x.Steps.Length - 1);
                    Apply();
                }
                else if (x.IsGroup) { var o4 = new[] { 1, 4, 2, 0 }; x.Rate = o4[Math.Clamp(Array.IndexOf(o4, x.Rate) + (k == 6 ? 1 : -1), 0, 3)]; Apply(); }
                break;
        }
        Invalidate();
    }

    int Near(Item x)
    {
        float v = x.Rva != 0 ? ReadF(x.Rva) ?? x.Steps[0] : 0.6f;
        return Enumerable.Range(0, x.Steps.Length).MinBy(n => Math.Abs(x.Steps[n] - v));
    }

    void Find()
    {
        var p = Process.GetProcessesByName(GameProcess).FirstOrDefault();
        if (p == null) { game = IntPtr.Zero; pid = 0; run = null; modBase = 0; if (Visible) Visible = false; return; }
        if (p.Id != pid) { pid = p.Id; modBase = 0; codeOk = false; run = null; hist.Clear(); }
        game = p.MainWindowHandle;
        var sb = new StringBuilder(256);
        W.GetWindowTextW(game, sb, 256);
        var mt = Regex.Match(sb.ToString(), @"([\d.]+) ms/frame");
        if (mt.Success)
        {
            ms = float.Parse(mt.Groups[1].Value, Inv);
            hist.Enqueue((DateTime.Now, ms));
            while (hist.Count > 0 && (DateTime.Now - hist.Peek().t).TotalSeconds > 10) hist.Dequeue();
        }
        if (modBase == 0)
            foreach (ProcessModule mod in p.Modules)
                if (mod.ModuleName.StartsWith("victory-image-b99f876b"))
                {
                    modBase = mod.BaseAddress.ToInt64();
                    var b = Read(0x1df504d, 8); // bildigimiz surum mu
                    codeOk = b != null && Convert.ToHexString(b) is "C5F81105AB913608" or "C5F81105AF913608";
                    break;
                }
        if (run == null) { run = SkipFile; Apply(); }
        if (!open) return;
        bool fg = W.GetForegroundWindow() == game;
        if (Visible != fg) Visible = fg;
        if (fg && W.GetWindowRect(game, out var r))
        {
            var q = new Point(r.Rt - Width - 16, r.T + 44);
            if (Location != q) Location = q;
        }
    }

    byte[] Read(long rva, int n)
    {
        var h = W.OpenProcess(0x410, false, pid);
        if (h == IntPtr.Zero) return null;
        var b = new byte[n];
        bool k = W.ReadProcessMemory(h, (IntPtr)(modBase + rva), b, (IntPtr)n, out _);
        W.CloseHandle(h);
        return k ? b : null;
    }

    float? ReadF(long rva)
    {
        if (!codeOk) return null;
        var b = Read(rva, 4);
        return b == null ? null : BitConverter.ToSingle(b);
    }

    bool WriteF(long rva, float v)
    {
        if (!codeOk) return false;
        var h = W.OpenProcess(0x438, false, pid);
        if (h == IntPtr.Zero) return false;
        bool k = W.WriteProcessMemory(h, (IntPtr)(modBase + rva), BitConverter.GetBytes(v), (IntPtr)4, out _);
        W.CloseHandle(h);
        return k;
    }

    void Apply()
    {
        try
        {
            var t = new StringBuilder("# mod menu\n");
            foreach (var x in all.Where(x => x.IsGroup && x.Rate != 0))
            {
                var f = Path.Combine(Boot, "skip_" + x.Key + ".txt");
                if (File.Exists(f)) t.Append(x.Rate == 1 ? "%0\n" : "%" + x.Rate + "\n").Append(File.ReadAllText(f)).Append('\n'); else Say((en ? "missing: " : "yok: ") + f);
            }
            foreach (var x in all.Where(x => x.Live != null && x.At >= 0)) t.Append('@').Append(x.Live).Append('=').Append(x.Steps[x.At].ToString(Inv)).Append('\n');
            if (run != null) { Directory.CreateDirectory(Path.GetDirectoryName(SkipFile)); File.WriteAllText(SkipFile, t.ToString()); }
            foreach (var x in all.Where(x => x.Rva != 0 && x.At >= 0 && modBase != 0))
                if (!WriteF(x.Rva, x.Steps[x.At])) Say((en ? "write failed: " : "yazılamadı: ") + T(x.Name));
            SaveFile(Auto);
            hist.Clear(); // ortalama yeni ayarla baslasin
        }
        catch (Exception e) { Say(e.Message); }
    }

    void SaveFile(string f)
    {
        var s = new Saved { En = en };
        foreach (var x in all)
            if (x.IsGroup) { s.Skip[x.Key] = x.Off; s.Rate[x.Key] = x.Rate; }
            else if (x.Steps != null) s.Val[x.Key] = x.At;
        File.WriteAllText(f, JsonSerializer.Serialize(s));
    }

    void LoadFile(string f)
    {
        var s = JsonSerializer.Deserialize<Saved>(File.ReadAllText(f));
        if (f == Auto && s.En.HasValue) en = s.En.Value;
        // Eski kayitlar: bulut isinlari artik "bulut ve sis (hepsi)" icinde.
        if (!s.Skip.ContainsKey("fog") && s.Skip.TryGetValue("cloudmarch", out var old)) s.Skip["fog"] = old;
        foreach (var x in all)
            if (x.IsGroup) { if (s.Rate.TryGetValue(x.Key, out var rt)) x.Rate = rt; else if (s.Skip.TryGetValue(x.Key, out var b)) x.Off = b; }
            else if (x.Steps != null && s.Val.TryGetValue(x.Key, out var n)) x.At = Math.Clamp(n, -1, x.Steps.Length - 1);
    }

    void LoadSlot(int n)
    {
        if (!File.Exists(Slot(n))) { Say(n + (en ? " is empty" : " boş")); return; }
        LoadFile(Slot(n));
        Apply();
        Say((en ? "loaded: " : "yüklendi: ") + n);
    }

    void Shot()
    {
        if (game == IntPtr.Zero || !W.GetWindowRect(game, out var r)) return;
        using var b = new Bitmap(r.Rt - r.L, r.B - r.T);
        using (var g = Graphics.FromImage(b)) { var dc = g.GetHdc(); W.PrintWindow(game, dc, 2); g.ReleaseHdc(dc); }
        var f = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Desktop), $"gta6_rx580_{ms:0}ms_{DateTime.Now:HHmmss}.png");
        b.Save(f, ImageFormat.Png);
        Say(Path.GetFileName(f));
    }


    protected override void OnPaint(PaintEventArgs e)
    {
        var g = e.Graphics;
        using var f = new Font("Segoe UI", 11);
        using var fb = new Font("Segoe UI", 12, FontStyle.Bold);
        using var fs = new Font("Segoe UI", 8.5f);
        float avg = hist.Count > 0 ? hist.Average(h => h.ms) : ms;
        g.DrawString(ms > 0 ? $"{1000 / Math.Max(avg, 1):0.0} fps   {avg:0.0} ms   {(en ? "(10 s average)" : "(10 sn ortalama)")}" : en ? "waiting for the game" : "oyun bekleniyor", fb, Brushes.Orange, 12, 8);
        for (int n = 0; n < pages.Length; n++) g.DrawString(T(pages[n]), fs, n == page ? Brushes.White : Brushes.Gray, 8 + n * 77, 40);
        var r = Rows;
        int y = 70;
        using var sel = new SolidBrush(Color.FromArgb(45, 70, 110));
        for (int n = 0; n < r.Count; n++, y += 25)
        {
            var it = r[n];
            if (n == row) g.FillRectangle(sel, 6, y - 1, Width - 12, 24);
            g.DrawString(T(it.Name), f, Brushes.White, 14, y);
            string v = it.Run != null ? ">" : it.IsGroup ? (it.Off ? (en ? "OFF" : "KAPALI") : it.Rate > 1 ? "1/" + it.Rate : en ? "on" : "açık") : it.At >= 0 ? it.Steps[it.At].ToString("0.##", Inv) : it.Rva != 0 ? (ReadF(it.Rva)?.ToString("0.##", Inv) ?? "-") : en ? "default" : "varsayılan";
            var sz = g.MeasureString(v, f);
            g.DrawString(v, f, !it.IsGroup ? Brushes.Khaki : it.Off ? Brushes.Tomato : it.Rate > 1 ? Brushes.Gold : Brushes.LightGreen, Width - sz.Width - 14, y);
        }
        if (row < r.Count) g.DrawString(T(r[row].Note), f, Brushes.LightGray, 12, Height - 62);
        bool say = DateTime.Now < infoTill;
        g.DrawString(say ? info : en ? "NUM 0 show/hide    NUM 8/2 move    4/6 change    5 select    7/9 page" : "NUM 0 aç/kapa    NUM 8/2 gez    4/6 değiştir    5 seç    7/9 sayfa", fs, say ? Brushes.Orange : Brushes.Gray, 12, Height - 30);
    }

    [STAThread]
    static void Main()
    {
        using var one = new Mutex(true, "victory-rx580-modmenu", out var first);
        if (!first) return;
        ApplicationConfiguration.Initialize();
        Application.Run(new Menu());
    }
}
