//! SimHub: a plugin that puts Apex Overlays in SimHub, made on this PC.
//!
//! The plugin's source is written here and compiled with the C# compiler that comes with
//! Windows (.NET Framework), against the SimHub this PC has, then copied into SimHub's folder.
//! In SimHub it gives:
//! - every Apex Overlays action (hotkeys, pit stop controls) under Controls and events, to put
//!   on any button SimHub knows: it calls `POST /api/action/<id>`;
//! - the numbers from `/api/external` (fuel, the pit stop set up...) as SimHub properties
//!   (`ApexOverlays.Fuel.ToAdd`), for dashboards on wheel screens and phones.

use std::path::{Path, PathBuf};

/// The plugin's file in SimHub's folder.
pub const PLUGIN_DLL: &str = "ApexOverlays.SimHub.dll";

/// The properties from the app: every number `topics::external` gives, and the last pit stop
/// message.
pub fn app_properties() -> Vec<String> {
    let e = crate::engine::Engine::new(crate::config::Config::default(), None);
    let mut v: Vec<String> = crate::topics::external(&e).as_object().map(|m| m.keys().cloned().collect()).unwrap_or_default();
    v.push("Pit.Message".into());
    v.sort();
    v
}

/// Every property the plugin gives: the app's, and Assetto Corsa EVO's own (read by the plugin
/// from the game's raw data, `Evo.<field>`, and `Evo.Active` while it is).
pub fn properties() -> Vec<String> {
    let mut v = app_properties();
    v.extend(crate::simhubdash::evo::EVO_FIELDS.iter().map(|f| format!("Evo.{f}")));
    v.push("Evo.Active".into());
    v.extend(crate::simhubdash::idle::SETTINGS.iter().map(|s| format!("Idle.{s}")));
    v.push("AppRunning".into());
    v.sort();
    v
}

/// The plugin's tab in SimHub's left menu: its title and icon (the logo), and what it shows.
const TAB_MEMBERS: &str = r#"
        public string LeftMenuTitle { get { return "Apex Overlays"; } }

        // SimHub draws its menu icons from their shape (white, tinted when picked): the Apex mark
        // alone, white on clear. Made once.
        private System.Windows.Media.ImageSource menuIcon;
        private bool menuIconTried;

        public System.Windows.Media.ImageSource PictureIcon
        {
            get
            {
                if (menuIconTried) return menuIcon;
                menuIconTried = true;
                var path = Path.Combine(Path.GetDirectoryName(LogoPath()), "ApexOverlays.menu.png");
                if (!File.Exists(path)) return null;
                // As SimHub's own plugins give theirs: through its ToIcon (found while running,
                // so a SimHub without it still loads the plugin).
                try
                {
                    var bitmap = new System.Drawing.Bitmap(path);
                    var asm = typeof(IPlugin).Assembly;
                    Type[] types;
                    try { types = asm.GetTypes(); }
                    catch (System.Reflection.ReflectionTypeLoadException e) { types = e.Types; }
                    foreach (var t in types)
                    {
                        if (t == null || !t.IsAbstract || !t.IsSealed) continue;
                        foreach (var m in t.GetMethods(System.Reflection.BindingFlags.Public | System.Reflection.BindingFlags.Static))
                        {
                            var ps = m.GetParameters();
                            if (m.Name != "ToIcon" || ps.Length != 2 || !ps[1].ParameterType.IsAssignableFrom(typeof(System.Drawing.Bitmap)) || !ps[0].ParameterType.IsInstanceOfType(this)) continue;
                            var icon = m.Invoke(null, new object[] { this, bitmap }) as System.Windows.Media.ImageSource;
                            if (icon != null) return menuIcon = icon;
                        }
                    }
                }
                catch { }
                // Else straight from the file, kept with its transparency (premultiplied BGRA, as
                // WPF draws with), so it is never taken for a solid square.
                try
                {
                    var bmp = new System.Windows.Media.Imaging.BitmapImage();
                    bmp.BeginInit();
                    bmp.CacheOption = System.Windows.Media.Imaging.BitmapCacheOption.OnLoad;
                    bmp.UriSource = new Uri(path);
                    bmp.EndInit();
                    var clear = new System.Windows.Media.Imaging.FormatConvertedBitmap(bmp, System.Windows.Media.PixelFormats.Pbgra32, null, 0);
                    clear.Freeze();
                    return menuIcon = clear;
                }
                catch { return null; }
            }
        }

        public System.Windows.Controls.Control GetWPFSettingsControl(PluginManager pluginManager)
        {
            return new ApexTab(this);
        }
"#;
const TAB_CLASS: &str = include_str!("simhub_tab.cs");

/// The file the app writes its web address's port to, for the plugin (it can change when the
/// configured port is taken).
pub const PORT_FILE: &str = "api-port.txt";

fn cs_string(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// The plugin's C# source (C# 5: the compiler that comes with Windows).
pub fn plugin_source(actions: &[(String, String)], data_dir: &Path) -> String {
    plugin_source_with(actions, data_dir, true)
}

/// The plugin's C# source; `tab`: with its tab in SimHub (WPF), left out should that not compile.
pub fn plugin_source_with(actions: &[(String, String)], data_dir: &Path, tab: bool) -> String {
    let (tab_iface, tab_members, tab_class) = if tab { (", IWPFSettingsV2", TAB_MEMBERS, TAB_CLASS) } else { ("", "", "") };
    let props = app_properties().iter().map(|p| cs_string(p)).collect::<Vec<_>>().join(", ");
    let evo = crate::simhubdash::evo::EVO_FIELDS.iter().map(|p| cs_string(p)).collect::<Vec<_>>().join(", ");
    let acts = actions.iter().map(|(id, _)| cs_string(id)).collect::<Vec<_>>().join(", ");
    let port_file = cs_string(&data_dir.join(PORT_FILE).to_string_lossy());
    let pages = crate::simhubdash::PAGE_IDS.iter().map(|p| cs_string(p)).collect::<Vec<_>>().join(", ");
    let shapes = crate::simhubdash::idle::LOGO_SHAPES.iter().map(|x| format!("{x:.2}")).collect::<Vec<_>>().join(", ");
    format!(
        r##"// Apex Overlays for SimHub. Made by Apex Overlays on this PC; made again from its settings.
using System;
using System.Collections.Generic;
using System.IO;
using System.Net;
using System.Text;
using System.Threading;
using System.Web.Script.Serialization;
using GameReaderCommon;
using SimHub.Plugins;

namespace ApexOverlaysSimHub
{{
    [PluginDescription("Apex Overlays: its actions (hotkeys, pit stop controls) for your buttons, its fuel and pit stop numbers as properties")]
    [PluginAuthor("Apex Labs")]
    [PluginName("Apex Overlays")]
    public class ApexOverlays : IPlugin, IDataPlugin{tab_iface}
    {{
        static readonly string[] Properties = new string[] {{ {props} }};
        static readonly string[] Actions = new string[] {{ {acts} }};
        // Assetto Corsa EVO's own numbers (its shared memory, as SimHub reads it), for the Evo
        // dashboard: each found by its name in the game's raw data, as Evo.<name>.
        static readonly string[] EvoFields = new string[] {{ {evo} }};
        // The race dashboard's pages: the one shown is kept here (Dash.Page), its Page.* actions show one.
        static readonly string[] Pages = new string[] {{ {pages} }};
        volatile string page = "MAIN";
        const string PortFile = {port_file};

        readonly object gate = new object();
        Dictionary<string, object> values = new Dictionary<string, object>();
        volatile bool running;

        public PluginManager PluginManager {{ get; set; }}

        public static string AddressNow() {{ return Address(); }}

        // A call to the app's web address: the answer's text.
        public static string Http(string method, string path, string body)
        {{
            var req = (HttpWebRequest)WebRequest.Create(Address() + path);
            req.Method = method;
            req.Timeout = 2000;
            if (body != null)
            {{
                var b = Encoding.UTF8.GetBytes(body);
                req.ContentType = "application/json";
                req.ContentLength = b.Length;
                using (var w = req.GetRequestStream()) w.Write(b, 0, b.Length);
            }}
            else if (method != "GET") req.ContentLength = 0;
            using (var res = req.GetResponse())
            using (var r = new StreamReader(res.GetResponseStream())) return r.ReadToEnd();
        }}

        // The Apex Overlays logo, beside the plugin in SimHub's folder.
        public static string LogoPath()
        {{
            try {{ return Path.Combine(Path.GetDirectoryName(typeof(ApexOverlays).Assembly.Location), "ApexOverlays.logo.png"); }}
            catch {{ return ""; }}
        }}

        // The idle page's settings (the tab changes them), kept beside the app's port file.
        public class IdleSettings
        {{
            public bool Enabled {{ get; set; }}
            public string Message {{ get; set; }}
            public bool Clock {{ get; set; }}
            public bool Clock24 {{ get; set; }}
            public bool Date {{ get; set; }}
            public bool Logo {{ get; set; }}
            public bool Status {{ get; set; }}
            public string Accent {{ get; set; }}
            public string Background {{ get; set; }}
            // A logo of your own in the middle of the page (copied beside these settings), and
            // its width over its height.
            public string CustomLogo {{ get; set; }}
            public double CustomLogoAspect {{ get; set; }}
            public IdleSettings()
            {{
                Enabled = true; Message = "Ready when you are"; Clock = true; Clock24 = true; Date = true; Logo = true; Status = true;
                Accent = "#A855F7"; Background = "#0B0D12";
            }}
        }}
        public IdleSettings Idle = new IdleSettings();
        static string IdleFile() {{ return Path.Combine(Path.GetDirectoryName(PortFile), "simhub-idle.json"); }}

        void LoadIdle()
        {{
            try {{ Idle = new JavaScriptSerializer().Deserialize<IdleSettings>(File.ReadAllText(IdleFile())) ?? new IdleSettings(); }}
            catch {{ Idle = new IdleSettings(); }}
        }}

        public void SaveIdle()
        {{
            try {{ File.WriteAllText(IdleFile(), new JavaScriptSerializer().Serialize(Idle)); }} catch {{ }}
        }}

        // The logo boxes on the idle page, by shape (width over height): the one nearest the
        // logo's own shows it, so it is never squashed (`simhubdash::idle::LOGO_SHAPES`).
        static readonly double[] LogoShapes = new double[] {{ {shapes} }};

        // A custom logo for the idle page: a copy of the picture (a new name each time, so
        // SimHub shows the new one), its shape read from it. Null or empty: none.
        public string SetCustomLogo(string from)
        {{
            try
            {{
                var dir = Path.GetDirectoryName(PortFile);
                foreach (var old in Directory.GetFiles(dir, "simhub-idle-logo-*.png"))
                    try {{ File.Delete(old); }} catch {{ }}
                if (string.IsNullOrEmpty(from))
                {{
                    Idle.CustomLogo = "";
                    Idle.CustomLogoAspect = 0;
                    SaveIdle();
                    return null;
                }}
                var frame = System.Windows.Media.Imaging.BitmapFrame.Create(new Uri(from), System.Windows.Media.Imaging.BitmapCreateOptions.None, System.Windows.Media.Imaging.BitmapCacheOption.OnLoad);
                if (frame.PixelWidth <= 0 || frame.PixelHeight <= 0) return "That picture could not be read.";
                var to = Path.Combine(dir, "simhub-idle-logo-" + DateTime.Now.Ticks + ".png");
                File.Copy(from, to, true);
                Idle.CustomLogo = to;
                Idle.CustomLogoAspect = (double)frame.PixelWidth / frame.PixelHeight;
                SaveIdle();
                return null;
            }}
            catch (Exception e) {{ return "The logo could not be used: " + e.Message; }}
        }}

        string CustomLogoPath() {{ return !string.IsNullOrEmpty(Idle.CustomLogo) && File.Exists(Idle.CustomLogo) ? Idle.CustomLogo : ""; }}

        // Which logo box: the shape nearest the logo's (-1: no custom logo).
        int CustomLogoBox()
        {{
            if (CustomLogoPath() == "" || Idle.CustomLogoAspect <= 0) return -1;
            int best = 0;
            for (int i = 1; i < LogoShapes.Length; i++)
                if (Math.Abs(Math.Log(LogoShapes[i] / Idle.CustomLogoAspect)) < Math.Abs(Math.Log(LogoShapes[best] / Idle.CustomLogoAspect))) best = i;
            return best;
        }}

        // "#RRGGBB" as SimHub's "#AARRGGBB".
        static string Argb(string c, string def)
        {{
            c = (c ?? "").Trim().TrimStart('#');
            return c.Length == 6 ? "#FF" + c.ToUpperInvariant() : def;
        }}

        volatile bool appUp;
        public bool AppUp {{ get {{ return appUp; }} }}
        public object Value(string name) {{ return Get(name); }}

        static string Address()
        {{
            int port = 8182;
            try {{ port = int.Parse(File.ReadAllText(PortFile).Trim()); }} catch {{ }}
            return "http://127.0.0.1:" + port;
        }}

        object Get(string name)
        {{
            lock (gate)
            {{
                object v;
                return values.TryGetValue(name, out v) ? v : null;
            }}
        }}

        static void Run(string id)
        {{
            ThreadPool.QueueUserWorkItem(delegate
            {{
                try
                {{
                    var req = (HttpWebRequest)WebRequest.Create(Address() + "/api/action/" + id);
                    req.Method = "POST";
                    req.ContentLength = 0;
                    req.Timeout = 2000;
                    using (req.GetResponse()) {{ }}
                }}
                catch {{ }}
            }});
        }}

        void Poll()
        {{
            var json = new JavaScriptSerializer();
            json.MaxJsonLength = int.MaxValue;
            // About 60 times a second (as SimHub draws a dashboard at 60 fps): what the app gives
            // (delta, gaps, the map's cars...) moves smoothly.
            var clock = System.Diagnostics.Stopwatch.StartNew();
            while (running)
            {{
                var started = clock.ElapsedMilliseconds;
                try
                {{
                    var req = (HttpWebRequest)WebRequest.Create(Address() + "/api/external");
                    req.Timeout = 1000;
                    using (var res = req.GetResponse())
                    using (var r = new StreamReader(res.GetResponseStream()))
                    {{
                        var v = json.DeserializeObject(r.ReadToEnd()) as Dictionary<string, object>;
                        if (v != null) lock (gate) values = v;
                    }}
                    appUp = true;
                }}
                catch
                {{
                    appUp = false;
                    lock (gate) values = new Dictionary<string, object>();
                    Thread.Sleep(2000);
                }}
                var left = 16 - (int)(clock.ElapsedMilliseconds - started);
                if (left > 0) Thread.Sleep(left);
            }}
        }}

        public void Init(PluginManager pluginManager)
        {{
            foreach (var p in Properties)
            {{
                var name = p;
                this.AttachDelegate(name, () => Get(name));
            }}
            foreach (var a in Actions)
            {{
                var id = a;
                this.AddAction(id, (m, b) => Run(id));
            }}
            this.AttachDelegate("Dash.Page", () => page);
            // The idle page (its settings, the logo) and whether the app is running.
            LoadIdle();
            this.AttachDelegate("AppRunning", () => appUp);
            this.AttachDelegate("Idle.Enabled", () => Idle.Enabled);
            this.AttachDelegate("Idle.Message", () => Idle.Message ?? "");
            this.AttachDelegate("Idle.Clock", () => Idle.Clock);
            this.AttachDelegate("Idle.Clock24", () => Idle.Clock24);
            this.AttachDelegate("Idle.Date", () => Idle.Date);
            this.AttachDelegate("Idle.Logo", () => Idle.Logo);
            this.AttachDelegate("Idle.Status", () => Idle.Status);
            this.AttachDelegate("Idle.Accent", () => Argb(Idle.Accent, "#FFA855F7"));
            this.AttachDelegate("Idle.Background", () => Argb(Idle.Background, "#FF0B0D12"));
            var logo = LogoPath();
            this.AttachDelegate("Idle.LogoPath", () => File.Exists(logo) ? logo : "");
            this.AttachDelegate("Idle.CustomLogoPath", () => CustomLogoPath());
            this.AttachDelegate("Idle.CustomLogoBox", () => CustomLogoBox());
            foreach (var f in EvoFields)
            {{
                var name = f;
                this.AttachDelegate("Evo." + name, () => EvoGet(name));
            }}
            this.AttachDelegate("Evo.Active", () => evoActive);
            foreach (var pg in Pages)
            {{
                var name = pg;
                this.AddAction("Page." + name, (m, b) => {{ page = name; }});
            }}
            this.AddAction("Page.Next", (m, b) => {{ page = Pages[(Array.IndexOf(Pages, page) + 1) % Pages.Length]; }});
            this.AddAction("Page.Previous", (m, b) => {{ page = Pages[(Array.IndexOf(Pages, page) + Pages.Length - 1) % Pages.Length]; }});
            running = true;
            var t = new Thread(Poll);
            t.IsBackground = true;
            t.Name = "Apex Overlays";
            t.Start();
        }}

        // Assetto Corsa EVO: the fields above, read from the game's raw data each update.
        readonly object evoGate = new object();
        readonly Dictionary<string, object> evo = new Dictionary<string, object>();
        readonly Dictionary<string, List<System.Reflection.MemberInfo>> evoPaths = new Dictionary<string, List<System.Reflection.MemberInfo>>();
        Type evoType;
        volatile bool evoActive;

        object EvoGet(string name)
        {{
            lock (evoGate)
            {{
                object v;
                return evo.TryGetValue(name, out v) ? v : null;
            }}
        }}

        static string Norm(string n) {{ return n.Replace("_", "").ToLowerInvariant(); }}

        static Type TypeOf(System.Reflection.MemberInfo m)
        {{
            var f = m as System.Reflection.FieldInfo;
            if (f != null) return f.FieldType;
            var p = m as System.Reflection.PropertyInfo;
            return p != null ? p.PropertyType : null;
        }}

        static object ValueOf(System.Reflection.MemberInfo m, object o)
        {{
            var f = m as System.Reflection.FieldInfo;
            if (f != null) return f.GetValue(o);
            var p = m as System.Reflection.PropertyInfo;
            return p != null ? p.GetValue(o, null) : null;
        }}

        static IEnumerable<System.Reflection.MemberInfo> Members(Type t)
        {{
            var flags = System.Reflection.BindingFlags.Public | System.Reflection.BindingFlags.Instance;
            foreach (var f in t.GetFields(flags)) yield return f;
            foreach (var p in t.GetProperties(flags)) if (p.GetIndexParameters().Length == 0 && p.CanRead) yield return p;
        }}

        static bool Leaf(Type t) {{ return t == null || t.IsPrimitive || t.IsEnum || t == typeof(string) || t == typeof(decimal) || t.IsArray; }}

        // The members leading to `path` ("instrumentation.direction_light_left"): its first part
        // found anywhere in the raw data (up to 5 deep), the rest under it.
        static List<System.Reflection.MemberInfo> Find(Type root, string path)
        {{
            var parts = path.Split('.');
            var queue = new Queue<KeyValuePair<Type, List<System.Reflection.MemberInfo>>>();
            queue.Enqueue(new KeyValuePair<Type, List<System.Reflection.MemberInfo>>(root, new List<System.Reflection.MemberInfo>()));
            var seen = new HashSet<Type>();
            while (queue.Count > 0)
            {{
                var at = queue.Dequeue();
                if (at.Value.Count > 5 || !seen.Add(at.Key)) continue;
                foreach (var m in Members(at.Key))
                {{
                    if (Norm(m.Name) == Norm(parts[0]))
                    {{
                        var chain = new List<System.Reflection.MemberInfo>(at.Value);
                        chain.Add(m);
                        var t = TypeOf(m);
                        var ok = true;
                        for (int i = 1; i < parts.Length && ok; i++)
                        {{
                            System.Reflection.MemberInfo next = null;
                            foreach (var c in Members(t)) if (Norm(c.Name) == Norm(parts[i])) {{ next = c; break; }}
                            if (next == null) ok = false; else {{ chain.Add(next); t = TypeOf(next); }}
                        }}
                        if (ok && Leaf(t)) return chain;
                    }}
                    var mt = TypeOf(m);
                    if (!Leaf(mt)) {{
                        var c2 = new List<System.Reflection.MemberInfo>(at.Value);
                        c2.Add(m);
                        queue.Enqueue(new KeyValuePair<Type, List<System.Reflection.MemberInfo>>(mt, c2));
                    }}
                }}
            }}
            return null;
        }}

        static object Simple(object v)
        {{
            if (v == null) return null;
            if (v is bool) return v;
            if (v is Enum) return v.ToString();
            if (v is string) return v;
            if (v is byte[]) return System.Text.Encoding.ASCII.GetString((byte[])v).TrimEnd('\0');
            if (v is char[]) return new string((char[])v).TrimEnd('\0');
            try {{ return Convert.ToDouble(v); }} catch {{ return null; }}
        }}

        public void DataUpdate(PluginManager pluginManager, ref GameData data)
        {{
            try
            {{
                var game = data.GameName ?? "";
                if (!data.GameRunning || data.NewData == null || game.IndexOf("EVO", StringComparison.OrdinalIgnoreCase) < 0)
                {{
                    evoActive = false;
                    return;
                }}
                object nd = data.NewData;
                object raw = null;
                var get = nd.GetType().GetMethod("GetRawDataObject", Type.EmptyTypes);
                if (get != null) raw = get.Invoke(nd, null);
                if (raw == null) return;
                if (raw.GetType() != evoType)
                {{
                    evoType = raw.GetType();
                    evoPaths.Clear();
                }}
                var now = new Dictionary<string, object>();
                foreach (var f in EvoFields)
                {{
                    List<System.Reflection.MemberInfo> chain;
                    if (!evoPaths.TryGetValue(f, out chain))
                    {{
                        chain = Find(evoType, f);
                        evoPaths[f] = chain;
                    }}
                    if (chain == null) continue;
                    object o = raw;
                    foreach (var m in chain)
                    {{
                        if (o == null) break;
                        o = ValueOf(m, o);
                    }}
                    now[f] = Simple(o);
                }}
                lock (evoGate)
                {{
                    evo.Clear();
                    foreach (var kv in now) evo[kv.Key] = kv.Value;
                }}
                evoActive = true;
            }}
            catch
            {{
                evoActive = false;
            }}
        }}

        public void End(PluginManager pluginManager)
        {{
            running = false;
            SaveIdle();
        }}
{tab_members}
    }}
{tab_class}
}}
"##
    )
}

/// SimHub's folder: from the running SimHub, the SIMHUB_INSTALL_PATH variable, or where its
/// installer puts it.
pub fn find_simhub() -> Option<PathBuf> {
    let ok = |p: &Path| p.join("SimHub.Plugins.dll").is_file();
    let mut candidates: Vec<PathBuf> = vec![];
    let mut sys = sysinfo::System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    for p in sys.processes().values() {
        if p.name().to_string_lossy().eq_ignore_ascii_case("SimHubWPF.exe") {
            if let Some(dir) = p.exe().and_then(|e| e.parent()) {
                candidates.push(dir.to_path_buf());
            }
        }
    }
    if let Some(p) = std::env::var_os("SIMHUB_INSTALL_PATH") {
        candidates.push(PathBuf::from(p));
    }
    for var in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Some(p) = std::env::var_os(var) {
            candidates.push(PathBuf::from(p).join("SimHub"));
        }
    }
    candidates.push(PathBuf::from(r"C:\Program Files (x86)\SimHub"));
    candidates.into_iter().find(|p| ok(p))
}

/// Is SimHub running (it loads plugins when it starts, and keeps their files open)?
pub fn simhub_running() -> bool {
    let mut sys = sysinfo::System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    sys.processes().values().any(|p| p.name().to_string_lossy().eq_ignore_ascii_case("SimHubWPF.exe"))
}

/// What the settings page shows: SimHub found, the plugin installed.
pub fn status() -> serde_json::Value {
    let dir = find_simhub();
    let installed = dir.as_ref().is_some_and(|d| d.join(PLUGIN_DLL).is_file());
    serde_json::json!({
        "found": dir.is_some(),
        "folder": dir.map(|d| d.display().to_string()),
        "installed": installed,
        "running": simhub_running(),
    })
}

/// The missing reference a C# compiler error asks for (CS0012: "You must add a reference to
/// assembly 'PresentationCore, Version=...'").
#[cfg_attr(not(windows), allow(dead_code))]
fn missing_reference(out: &str) -> Vec<String> {
    out.lines().filter(|l| l.contains("CS0012")).filter_map(|l| l.split("assembly '").nth(1)?.split([',', '\'']).next().map(str::to_string)).collect()
}

/// Makes the plugin and puts it in SimHub's folder. Ok: what to tell the user.
#[cfg(windows)]
pub fn install(data_dir: &Path, actions: &[(String, String)]) -> Result<String, String> {
    use std::os::windows::process::CommandExt;
    const NO_WINDOW: u32 = 0x0800_0000;
    let simhub = find_simhub().ok_or("SimHub was not found. Install SimHub (or start it) and try again.")?;
    let windir = std::env::var_os("WINDIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    let fw = windir.join(r"Microsoft.NET\Framework64\v4.0.30319");
    let fw = if fw.join("csc.exe").is_file() { fw } else { windir.join(r"Microsoft.NET\Framework\v4.0.30319") };
    let csc = fw.join("csc.exe");
    if !csc.is_file() {
        return Err("The C# compiler that comes with Windows (.NET Framework 4) was not found.".into());
    }
    let work = data_dir.join("simhub");
    std::fs::create_dir_all(&work).map_err(|e| e.to_string())?;
    let src = work.join("ApexOverlays.SimHub.cs");
    let out = work.join(PLUGIN_DLL);
    let mut refs: Vec<PathBuf> = vec![
        simhub.join("SimHub.Plugins.dll"),
        simhub.join("GameReaderCommon.dll"),
        fw.join("System.Web.Extensions.dll"),
        // The menu icon goes through SimHub's ToIcon, which takes a System.Drawing bitmap.
        fw.join("System.Drawing.dll"),
        fw.join("WPF").join("PresentationCore.dll"),
        fw.join("WPF").join("PresentationFramework.dll"),
        fw.join("WPF").join("WindowsBase.dll"),
        fw.join("System.Xaml.dll"),
    ];
    // With its tab in SimHub; should that not compile against this SimHub, without it (the rest
    // of the plugin works the same).
    let mut failed = String::new();
    for tab in [true, false] {
        std::fs::write(&src, plugin_source_with(actions, data_dir, tab)).map_err(|e| e.to_string())?;
        let _ = std::fs::remove_file(&out);
        let mut log = String::new();
        // Compiled; when the compiler asks for another of SimHub's (or Windows') libraries, again with it.
        for _ in 0..12 {
            let mut cmd = std::process::Command::new(&csc);
            cmd.arg("/nologo").arg("/target:library").arg("/optimize+").arg(format!("/out:{}", out.display()));
            for r in refs.iter().filter(|r| r.is_file()) {
                cmd.arg(format!("/reference:{}", r.display()));
            }
            cmd.arg(&src).creation_flags(NO_WINDOW);
            let res = cmd.output().map_err(|e| format!("Could not run the C# compiler: {e}"))?;
            log = String::from_utf8_lossy(&res.stdout).into_owned() + &String::from_utf8_lossy(&res.stderr);
            if res.status.success() {
                break;
            }
            let more: Vec<PathBuf> = missing_reference(&log)
                .into_iter()
                .flat_map(|name| [simhub.join(format!("{name}.dll")), fw.join(format!("{name}.dll")), fw.join("WPF").join(format!("{name}.dll"))])
                .filter(|p| p.is_file() && !refs.contains(p))
                .collect();
            if more.is_empty() {
                break;
            }
            refs.extend(more);
        }
        if out.is_file() {
            if !tab {
                log::warn!("simhub: the plugin's tab did not compile, installed without it:\n{failed}");
            }
            break;
        }
        log::warn!("simhub: the plugin did not compile{}:\n{log}", if tab { " (with its tab)" } else { "" });
        failed = log;
    }
    if !out.is_file() {
        return Err(format!(
            "The plugin did not compile against this SimHub (the log has the details): {}",
            failed.lines().find(|l| l.contains("error")).unwrap_or("").trim()
        ));
    }
    // Everything to copy, laid out as in SimHub's folder: the plugin, each dashboard (its
    // .djson, sidecars, pictures and type) and the type in DashFonts (where SimHub loads type
    // from when it starts).
    let stage = work.join("stage");
    let _ = std::fs::remove_dir_all(&stage);
    let mut files: Vec<PathBuf> = vec![];
    let mut put = |rel: PathBuf, bytes: &[u8]| -> Result<(), String> {
        let at = stage.join(&rel);
        if let Some(d) = at.parent() {
            std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        std::fs::write(&at, bytes).map_err(|e| e.to_string())?;
        files.push(rel);
        Ok(())
    };
    put(PathBuf::from(PLUGIN_DLL), &std::fs::read(&out).map_err(|e| e.to_string())?)?;
    // The logo, beside it: its tab's icon and the idle page's.
    put(PathBuf::from("ApexOverlays.logo.png"), include_bytes!("../../../ui/static/assets/brand/apex-overlays-icon-256.png"))?;
    // SimHub's left menu: the mark alone, white on clear (SimHub colours it as its own icons).
    put(PathBuf::from("ApexOverlays.menu.png"), include_bytes!("../../../data/simhub/menu-icon.png"))?;
    for (dash, d, meta, png, ressources) in crate::simhubdash::dashboards() {
        let dir = PathBuf::from("DashTemplates").join(dash);
        put(dir.join(format!("{dash}.djson")), d.to_string().as_bytes())?;
        put(dir.join(format!("{dash}.djson.metadata")), meta.to_string().as_bytes())?;
        put(dir.join(format!("{dash}.djson.png")), png)?;
        if let Some(r) = ressources {
            put(dir.join(format!("{dash}.djson.ressources")), r)?;
        }
        for (f, bytes) in crate::simhubdash::FONT_FILES {
            put(dir.join("_SHFonts").join(f), bytes)?;
        }
    }
    for (f, bytes) in crate::simhubdash::FONT_FILES {
        put(PathBuf::from("DashFonts").join(f), bytes)?;
    }
    // Dashboards made by earlier versions and no longer made (renamed): taken away.
    // Renamed or gone: the old ones taken away (the 1280 x 400 ones now say so in their name).
    let gone = ["Apex Overlays Race 480x854", "Apex Overlays Pit Stop", "Apex Overlays Race", "Apex Evo", "Apex Overlays All"]
        .map(|d| simhub.join("DashTemplates").join(d));
    let copied = || files.iter().all(|f| std::fs::read(stage.join(f)).ok().is_some_and(|x| std::fs::read(simhub.join(f)).ok() == Some(x)));
    let direct = files.iter().all(|f| {
        let to = simhub.join(f);
        to.parent().is_some_and(|d| std::fs::create_dir_all(d).is_ok()) && std::fs::copy(stage.join(f), &to).is_ok()
    });
    if direct {
        for g in &gone {
            let _ = std::fs::remove_dir_all(g);
        }
    } else {
        // SimHub's folder is under Program Files: copied with Windows' permission prompt, by a
        // script (one copy of the whole folder: no command too long, whatever there is to copy).
        let mut script = String::from("@echo off\r\n");
        for g in &gone {
            script += &format!("if exist \"{}\" rmdir /s /q \"{}\"\r\n", g.display(), g.display());
        }
        script += &format!("xcopy \"{}\" \"{}\" /E /Y /I /Q /R\r\n", stage.display(), simhub.display());
        let cmd = work.join("install.cmd");
        std::fs::write(&cmd, script).map_err(|e| e.to_string())?;
        let ps = format!(
            "Start-Process -FilePath cmd.exe -ArgumentList '/c \"\"{}\"\"' -Verb RunAs -Wait -WindowStyle Hidden",
            cmd.display().to_string().replace('\'', "''")
        );
        let _ = std::process::Command::new("powershell").args(["-NoProfile", "-Command", &ps]).creation_flags(NO_WINDOW).status();
        if !copied() {
            if simhub_running() {
                return Err("The plugin could not be copied: close SimHub (it keeps the plugin open), then install again.".into());
            }
            return Err("The plugin could not be copied into SimHub's folder (Windows' permission was not given).".into());
        }
    }
    log::info!("simhub: plugin installed in {}", simhub.display());
    Ok(format!(
        "Installed, with the “{}” and “{}” dashboards (and the race one for 800 x 480 and 854 x 480 screens, and “Apex Evo” for Assetto Corsa EVO in three sizes). {} SimHub: it asks to enable the new plugin, say yes. The dashboards are in Dash Studio.",
        crate::simhubdash::PIT,
        crate::simhubdash::RACE,
        if simhub_running() { "Restart" } else { "Start" }
    ))
}

#[cfg(not(windows))]
pub fn install(_data_dir: &Path, _actions: &[(String, String)]) -> Result<String, String> {
    Err("SimHub runs on Windows.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_has_the_actions_and_properties() {
        let src = plugin_source(
            &[("fuelAdd".into(), "Fuel: add more".into()), ("layout:a\"b".into(), "x".into())],
            Path::new(r"C:\Users\Me\AppData\Roaming\Apex Overlays"),
        );
        assert!(src.contains(r#""fuelAdd", "layout:a\"b""#), "{src}");
        assert!(src.contains(r#""Fuel.ToAdd""#) && src.contains(r#""Pit.Message""#));
        assert!(src.contains(r#"C:\\Users\\Me\\AppData\\Roaming\\Apex Overlays"#) && src.contains("api-port.txt"), "{src}");
        // C# 5 (the compiler that comes with Windows): no string interpolation or `=>` members.
        assert!(!src.contains("$\"") && !src.contains("?."));
        assert_eq!(src.matches('{').count(), src.matches('}').count());
        // Its tab in SimHub, and without it (should that not compile).
        assert!(src.contains("IWPFSettingsV2") && src.contains("class ApexTab"));
        let bare = plugin_source_with(&[], Path::new("C:/x"), false);
        assert!(!bare.contains("IWPFSettingsV2") && !bare.contains("ApexTab") && bare.contains("Idle.Message"));
        assert_eq!(bare.matches('{').count(), bare.matches('}').count());
    }

    /// The plugin's source, written to APEX_PLUGIN_SRC to check it with a C# compiler
    /// (`mcs --parse` checks its syntax without SimHub's libraries).
    #[test]
    #[ignore]
    fn write_plugin_source() {
        let Ok(to) = std::env::var("APEX_PLUGIN_SRC") else { return };
        std::fs::write(to, plugin_source(&[("toggleVisibility".into(), "Show / hide".into())], std::path::Path::new("C:/data"))).unwrap();
    }

    #[test]
    fn missing_references_from_compiler_errors() {
        let out = "x.cs(1,1): error CS0012: The type 'System.Windows.Media.ImageSource' is defined in an assembly that is not referenced. You must add a reference to assembly 'PresentationCore, Version=4.0.0.0, Culture=neutral'.\nother line";
        assert_eq!(missing_reference(out), vec!["PresentationCore".to_string()]);
    }

    #[test]
    fn every_property_is_published() {
        let p = properties();
        for k in ["Fuel.ToAdd", "Pit.Message", "Car.TC2", "Tyre.LF.TempM", "Track.Corner", "Engine.Running", "Gap.Ahead"] {
            assert!(p.iter().any(|x| x == k), "{k}");
        }
    }
}
