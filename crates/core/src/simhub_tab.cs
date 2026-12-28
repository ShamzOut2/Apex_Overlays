    // Apex Overlays' tab in SimHub (left menu): every setting of the Apex Overlays dashboards
    // (kept by the app, read and changed through its web address; they show on the dashboards
    // at once) and the idle page's (kept by the plugin).
    public class ApexTab : System.Windows.Controls.UserControl
    {
        readonly ApexOverlays plugin;
        readonly System.Windows.Controls.TextBlock status = new System.Windows.Controls.TextBlock();
        readonly System.Windows.Controls.TextBlock showing = new System.Windows.Controls.TextBlock();
        // Everything kept by the app: off while it is not running.
        readonly System.Windows.Controls.StackPanel dash = new System.Windows.Controls.StackPanel();
        readonly System.Windows.Controls.ComboBox left = new System.Windows.Controls.ComboBox();
        readonly System.Windows.Controls.ComboBox right = new System.Windows.Controls.ComboBox();
        readonly System.Windows.Controls.TextBox accent = new System.Windows.Controls.TextBox();
        readonly System.Windows.Controls.WrapPanel viewChecks = new System.Windows.Controls.WrapPanel();
        readonly System.Windows.Controls.WrapPanel chipRow = new System.Windows.Controls.WrapPanel();
        readonly System.Windows.Controls.StackPanel signalRows = new System.Windows.Controls.StackPanel();
        readonly Dictionary<string, System.Windows.Controls.ComboBox> combos = new Dictionary<string, System.Windows.Controls.ComboBox>();
        readonly Dictionary<string, System.Windows.Controls.TextBox> numbers = new Dictionary<string, System.Windows.Controls.TextBox>();
        readonly Dictionary<string, System.Windows.Controls.CheckBox> checks = new Dictionary<string, System.Windows.Controls.CheckBox>();
        readonly System.Windows.Controls.TextBox ignition = new System.Windows.Controls.TextBox();
        readonly System.Windows.Controls.StackPanel ownShift = new System.Windows.Controls.StackPanel();
        // What the app sent: the names of the views, chips and signals, and the background's
        // signals as set (in their order).
        object[] viewNames = new object[0];
        object[] chipNames = new object[0];
        object[] signalNames = new object[0];
        List<string> views = new List<string>();
        List<string> chips = new List<string>();
        List<Dictionary<string, object>> signals = new List<Dictionary<string, object>>();
        bool backgroundOn = true;
        double lowFuelLaps = 2;
        bool loading;

        static readonly string[][] Swatches = new string[][] {
            new string[] { "#A855F7", "Purple" }, new string[] { "#FF3D57", "Red" }, new string[] { "#3D9BFF", "Blue" },
            new string[] { "#2EE07F", "Green" }, new string[] { "#FFB21E", "Orange" }, new string[] { "#F4F1EA", "White" } };

        public ApexTab(ApexOverlays plugin)
        {
            this.plugin = plugin;
            var root = new System.Windows.Controls.StackPanel();
            root.Margin = new System.Windows.Thickness(20);
            root.MaxWidth = 900;
            root.HorizontalAlignment = System.Windows.HorizontalAlignment.Left;

            // The logo and name, and whether the app is running.
            var head = new System.Windows.Controls.StackPanel();
            head.Orientation = System.Windows.Controls.Orientation.Horizontal;
            var logo = Logo(44);
            if (logo != null) { logo.Margin = new System.Windows.Thickness(0, 0, 14, 0); head.Children.Add(logo); }
            var names = new System.Windows.Controls.StackPanel();
            names.VerticalAlignment = System.Windows.VerticalAlignment.Center;
            names.Children.Add(Text("Apex Overlays", 22, true));
            status.Opacity = 0.8;
            names.Children.Add(status);
            head.Children.Add(names);
            root.Children.Add(head);

            // Dashboards: what shows now.
            dash.Children.Add(Title("Dashboards"));
            dash.Children.Add(Note("The settings of the Apex Overlays dashboards. They show on the dashboards as you change them; no need to install the plugin again."));
            dash.Children.Add(Row("All-in-one dashboard shows", Choices(new string[][] { new string[] { "PIT", "Pit stop" }, new string[] { "RACE", "Race" }, new string[] { "EVO", "Apex Evo" } }, "which")));
            dash.Children.Add(Row("Apex Evo view", Choices(new string[][] { new string[] { "TIMING", "Timing" }, new string[] { "CAR", "Car" } }, "evoView")));
            showing.Opacity = 0.8;
            showing.Margin = new System.Windows.Thickness(0, 6, 0, 0);
            showing.TextWrapping = System.Windows.TextWrapping.Wrap;
            dash.Children.Add(showing);

            // The race dashboard.
            dash.Children.Add(Title("Race dashboard: look"));
            dash.Children.Add(Row("Accent colour", Colour(accent, delegate(string c) { Put("accent", c.ToLowerInvariant()); })));
            dash.Children.Add(Note("Lines, title marks, your row in the standings and relative, and the chips that are not car settings."));

            dash.Children.Add(Title("Race dashboard: boxes"));
            left.MinWidth = 180;
            right.MinWidth = 180;
            left.SelectionChanged += delegate { if (!loading && left.SelectedValue != null) Put("left", (string)left.SelectedValue); };
            right.SelectionChanged += delegate { if (!loading && right.SelectedValue != null) Put("right", (string)right.SelectedValue); };
            dash.Children.Add(Row("Left box shows", left));
            dash.Children.Add(Row("Right box shows", right));
            dash.Children.Add(Row("A tap goes through", viewChecks));
            dash.Children.Add(Note("Tap a box (or use its hotkeys in Apex Overlays) to show its next view. Untick the views you never want."));

            dash.Children.Add(Title("Race dashboard: along the bottom"));
            dash.Children.Add(chipRow);
            dash.Children.Add(Note("The eight chips, left to right (the eighth is wide). The car's settings show in their own colours and flash when you change them; the rest are in the accent."));

            dash.Children.Add(Title("Race dashboard: revs"));
            var shift = Combo("shiftLights", new string[][] { new string[] { "car", "The car's own (iRacing)" }, new string[] { "percent", "Set my own" } }, delegate(string v) { Put("shiftLights", v); ownShift.Visibility = v == "percent" ? System.Windows.Visibility.Visible : System.Windows.Visibility.Collapsed; });
            dash.Children.Add(Row("Shift lights", shift));
            ownShift.Orientation = System.Windows.Controls.Orientation.Horizontal;
            ownShift.Margin = new System.Windows.Thickness(220, 2, 0, 2);
            ownShift.Children.Add(Small("First light at "));
            ownShift.Children.Add(Number("shiftFirst", 30, 99));
            ownShift.Children.Add(Small(" %, shift at "));
            ownShift.Children.Add(Number("shiftAt", 50, 100));
            ownShift.Children.Add(Small(" % of the redline"));
            dash.Children.Add(ownShift);
            dash.Children.Add(Row("Rev bar starts at", Combo("revStart", new string[][] {
                new string[] { "0", "Nothing (0 rpm)" }, new string[] { "25", "25% of the redline" }, new string[] { "50", "50% of the redline" },
                new string[] { "60", "60% of the redline" }, new string[] { "70", "70% of the redline" } }, delegate(string v) { Put("revStart", int.Parse(v)); })));

            dash.Children.Add(Title("Race dashboard: standings"));
            dash.Children.Add(Row("Gap column", Combo("standingsGap", new string[][] { new string[] { "leader", "Gap to the leader" }, new string[] { "ahead", "Gap to the car ahead" } }, delegate(string v) { Put("standingsGap", v); })));
            dash.Children.Add(Row("Time column", Combo("standingsTime", new string[][] { new string[] { "last", "Last lap" }, new string[] { "best", "Best lap" } }, delegate(string v) { Put("standingsTime", v); })));
            dash.Children.Add(Row("Names up to (letters)", Number("nameMaxStandings", 4, 40)));

            dash.Children.Add(Title("Race dashboard: relative"));
            dash.Children.Add(DashCheck("showLicence", "Licence and iRating"));
            dash.Children.Add(DashCheck("showIrChange", "iRating gain / loss (official races)"));
            dash.Children.Add(Row("Names up to (letters)", Number("nameMaxRelative", 4, 40)));

            dash.Children.Add(Title("Race dashboard: timing"));
            dash.Children.Add(Row("Delta to", Combo("deltaTo", new string[][] {
                new string[] { "session", "My best lap this session" }, new string[] { "alltime", "My best lap ever (this car and track)" }, new string[] { "game", "The game's own delta" } }, delegate(string v) { Put("deltaTo", v); })));

            dash.Children.Add(Title("Race dashboard: gear box"));
            ignition.Width = 50;
            ignition.MaxLength = 1;
            ignition.HorizontalAlignment = System.Windows.HorizontalAlignment.Left;
            ignition.LostFocus += delegate { if (!loading) Put("ignitionKey", ignition.Text.Trim().ToUpperInvariant()); };
            dash.Children.Add(Row("A tap on it presses", ignition));
            dash.Children.Add(Note("The game's ignition key: I in iRacing. Leave it empty and a tap does nothing."));

            dash.Children.Add(Title("Race dashboard: background"));
            var bgOn = new System.Windows.Controls.CheckBox();
            bgOn.Content = "Light up the background for flags and more";
            bgOn.Margin = new System.Windows.Thickness(0, 4, 0, 4);
            bgOn.Click += delegate { backgroundOn = bgOn.IsChecked == true; PutBackground(); };
            checks["background.enabled"] = bgOn;
            dash.Children.Add(bgOn);
            var lowFuel = new System.Windows.Controls.TextBox();
            lowFuel.Width = 50;
            lowFuel.HorizontalAlignment = System.Windows.HorizontalAlignment.Left;
            System.Action setLow = delegate
            {
                double v;
                if (!loading && double.TryParse(lowFuel.Text.Trim().Replace(',', '.'), System.Globalization.NumberStyles.Float, System.Globalization.CultureInfo.InvariantCulture, out v))
                {
                    lowFuelLaps = Math.Max(0.5, Math.Min(10, v));
                    lowFuel.Text = lowFuelLaps.ToString(System.Globalization.CultureInfo.InvariantCulture);
                    PutBackground();
                }
            };
            lowFuel.LostFocus += delegate { setLow(); };
            lowFuel.KeyDown += delegate(object o, System.Windows.Input.KeyEventArgs e) { if (e.Key == System.Windows.Input.Key.Enter) setLow(); };
            numbers["background.lowFuelLaps"] = lowFuel;
            dash.Children.Add(Row("Low fuel: under (laps of fuel)", lowFuel));
            dash.Children.Add(Note("Each signal: on or off, its colour, how it shows (an edge glow, the whole background or a frame), steady, flashing or pulsing, how strong, and for how many seconds (0: as long as it lasts). Higher in the list wins when two happen at once."));
            dash.Children.Add(signalRows);

            var reset = new System.Windows.Controls.Button();
            reset.Content = "Put every dashboard setting back as it started";
            reset.Padding = new System.Windows.Thickness(12, 5, 12, 5);
            reset.Margin = new System.Windows.Thickness(0, 18, 0, 0);
            reset.HorizontalAlignment = System.Windows.HorizontalAlignment.Left;
            reset.Click += delegate
            {
                var ok = System.Windows.MessageBox.Show("Put every Apex Overlays dashboard setting back as it started (the background signals too)? The boxes keep what they show.", "Apex Overlays", System.Windows.MessageBoxButton.YesNo);
                if (ok != System.Windows.MessageBoxResult.Yes) return;
                var body = new JavaScriptSerializer().Serialize(new Dictionary<string, object> { { "reset", true } });
                ThreadPool.QueueUserWorkItem(delegate
                {
                    try { ApexOverlays.Http("PUT", "/api/simhub-dash", body); } catch { }
                    Dispatcher.BeginInvoke(new Action(Load));
                });
            };
            dash.Children.Add(reset);
            root.Children.Add(dash);

            // The idle page: kept here, by the plugin.
            var idle = plugin.Idle;
            root.Children.Add(Title("Idle page"));
            root.Children.Add(Note("Over every Apex Overlays dashboard while no game is running."));
            root.Children.Add(Check("Show the idle page when no game is running", idle.Enabled, delegate(bool v) { idle.Enabled = v; }));
            var msg = new System.Windows.Controls.TextBox();
            msg.Text = idle.Message;
            msg.MinWidth = 300;
            msg.TextChanged += delegate { idle.Message = msg.Text; plugin.SaveIdle(); };
            root.Children.Add(Row("Message", msg));
            root.Children.Add(Check("Clock", idle.Clock, delegate(bool v) { idle.Clock = v; }));
            root.Children.Add(Check("24-hour clock", idle.Clock24, delegate(bool v) { idle.Clock24 = v; }));
            root.Children.Add(Check("Date", idle.Date, delegate(bool v) { idle.Date = v; }));
            root.Children.Add(Check("Apex Overlays logo (when there is no logo of your own)", idle.Logo, delegate(bool v) { idle.Logo = v; }));

            // A logo of your own, large in the middle of the page (a PNG keeps its transparency).
            var logoName = new System.Windows.Controls.TextBlock();
            logoName.Opacity = 0.75;
            logoName.VerticalAlignment = System.Windows.VerticalAlignment.Center;
            logoName.Margin = new System.Windows.Thickness(10, 0, 0, 0);
            System.Action showLogo = delegate
            {
                var has = !string.IsNullOrEmpty(idle.CustomLogo) && File.Exists(idle.CustomLogo);
                logoName.Text = has ? "Set: shown large in the middle, the clock, date and message under it" : "None: the Apex Overlays logo over the clock";
            };
            showLogo();
            var choose = new System.Windows.Controls.Button();
            choose.Content = "Choose a logo…";
            choose.Padding = new System.Windows.Thickness(12, 4, 12, 4);
            choose.Click += delegate
            {
                var pick = new Microsoft.Win32.OpenFileDialog();
                pick.Title = "A logo for the idle page";
                pick.Filter = "PNG pictures (*.png)|*.png";
                if (pick.ShowDialog() != true) return;
                var problem = plugin.SetCustomLogo(pick.FileName);
                if (problem != null) System.Windows.MessageBox.Show(problem, "Apex Overlays");
                showLogo();
            };
            var removeLogo = new System.Windows.Controls.Button();
            removeLogo.Content = "Remove";
            removeLogo.Padding = new System.Windows.Thickness(12, 4, 12, 4);
            removeLogo.Margin = new System.Windows.Thickness(6, 0, 0, 0);
            removeLogo.Click += delegate { plugin.SetCustomLogo(null); showLogo(); };
            var logoRow = new System.Windows.Controls.StackPanel();
            logoRow.Orientation = System.Windows.Controls.Orientation.Horizontal;
            logoRow.Children.Add(choose);
            logoRow.Children.Add(removeLogo);
            logoRow.Children.Add(logoName);
            root.Children.Add(Row("Your own logo", logoRow));
            root.Children.Add(Note("A PNG with a clear background looks best. It is copied in, so the file can be moved afterwards. It is never stretched: it fits the middle of the page in its own shape."));
            root.Children.Add(Check("Whether Apex Overlays is running (bottom left)", idle.Status, delegate(bool v) { idle.Status = v; }));
            var idleAccent = new System.Windows.Controls.TextBox();
            idleAccent.Text = idle.Accent;
            root.Children.Add(Row("Accent colour", Colour(idleAccent, delegate(string c) { idle.Accent = c; plugin.SaveIdle(); })));
            var bg = new System.Windows.Controls.ComboBox();
            bg.MinWidth = 180;
            foreach (var b in new string[][] { new string[] { "#0B0D12", "Dark" }, new string[] { "#000000", "Black" }, new string[] { "#1A1D24", "Graphite" } })
            {
                var it = new System.Windows.Controls.ComboBoxItem();
                it.Content = b[1];
                it.Tag = b[0];
                bg.Items.Add(it);
                if (string.Equals(b[0], idle.Background, StringComparison.OrdinalIgnoreCase)) bg.SelectedItem = it;
            }
            bg.SelectionChanged += delegate { var it = bg.SelectedItem as System.Windows.Controls.ComboBoxItem; if (it != null) { idle.Background = (string)it.Tag; plugin.SaveIdle(); } };
            root.Children.Add(Row("Background", bg));

            var scroll = new System.Windows.Controls.ScrollViewer();
            scroll.VerticalScrollBarVisibility = System.Windows.Controls.ScrollBarVisibility.Auto;
            scroll.Content = root;
            Content = scroll;

            // The dashboards' settings now, and what shows (a hotkey changing it shows here).
            Loaded += delegate { Load(); };
            var timer = new System.Windows.Threading.DispatcherTimer();
            timer.Interval = TimeSpan.FromMilliseconds(500);
            timer.Tick += delegate { Live(); };
            Loaded += delegate { timer.Start(); };
            Unloaded += delegate { timer.Stop(); };
        }

        static System.Windows.Controls.Image Logo(double size)
        {
            try
            {
                var path = ApexOverlays.LogoPath();
                if (!File.Exists(path)) return null;
                var bmp = new System.Windows.Media.Imaging.BitmapImage();
                bmp.BeginInit();
                bmp.CacheOption = System.Windows.Media.Imaging.BitmapCacheOption.OnLoad;
                bmp.UriSource = new Uri(path);
                bmp.EndInit();
                var img = new System.Windows.Controls.Image();
                img.Source = bmp;
                img.Width = size;
                img.Height = size;
                return img;
            }
            catch { return null; }
        }

        static System.Windows.Controls.TextBlock Text(string s, double size, bool bold)
        {
            var t = new System.Windows.Controls.TextBlock();
            t.Text = s;
            t.FontSize = size;
            if (bold) t.FontWeight = System.Windows.FontWeights.SemiBold;
            return t;
        }

        static System.Windows.Controls.TextBlock Small(string s)
        {
            var t = Text(s, 13, false);
            t.VerticalAlignment = System.Windows.VerticalAlignment.Center;
            return t;
        }

        static System.Windows.Controls.TextBlock Title(string s)
        {
            var t = Text(s, 16, true);
            t.Margin = new System.Windows.Thickness(0, 24, 0, 4);
            return t;
        }

        static System.Windows.Controls.TextBlock Note(string s)
        {
            var t = Text(s, 12, false);
            t.Opacity = 0.7;
            t.TextWrapping = System.Windows.TextWrapping.Wrap;
            t.Margin = new System.Windows.Thickness(0, 0, 0, 8);
            return t;
        }

        static System.Windows.FrameworkElement Row(string label, System.Windows.UIElement control)
        {
            var g = new System.Windows.Controls.Grid();
            g.Margin = new System.Windows.Thickness(0, 4, 0, 4);
            var c0 = new System.Windows.Controls.ColumnDefinition();
            c0.Width = new System.Windows.GridLength(220);
            g.ColumnDefinitions.Add(c0);
            g.ColumnDefinitions.Add(new System.Windows.Controls.ColumnDefinition());
            var l = Text(label, 13, false);
            l.VerticalAlignment = System.Windows.VerticalAlignment.Center;
            g.Children.Add(l);
            System.Windows.Controls.Grid.SetColumn(control, 1);
            g.Children.Add(control);
            return g;
        }

        // A tick box of the idle page (kept by the plugin).
        System.Windows.Controls.CheckBox Check(string label, bool value, Action<bool> set)
        {
            var c = new System.Windows.Controls.CheckBox();
            c.Content = label;
            c.IsChecked = value;
            c.Margin = new System.Windows.Thickness(0, 4, 0, 4);
            c.Click += delegate { set(c.IsChecked == true); plugin.SaveIdle(); };
            return c;
        }

        // A tick box of the dashboards (kept by the app): `key` its setting.
        System.Windows.Controls.CheckBox DashCheck(string key, string label)
        {
            var c = new System.Windows.Controls.CheckBox();
            c.Content = label;
            c.Margin = new System.Windows.Thickness(0, 4, 0, 4);
            c.Click += delegate { if (!loading) Put(key, c.IsChecked == true); };
            checks[key] = c;
            return c;
        }

        // A list to pick from: (value, label) pairs.
        System.Windows.Controls.ComboBox Combo(string key, string[][] options, Action<string> picked)
        {
            var box = new System.Windows.Controls.ComboBox();
            box.MinWidth = 240;
            box.HorizontalAlignment = System.Windows.HorizontalAlignment.Left;
            box.SelectedValuePath = "Tag";
            foreach (var o in options)
            {
                var it = new System.Windows.Controls.ComboBoxItem();
                it.Content = o[1];
                it.Tag = o[0];
                box.Items.Add(it);
            }
            box.SelectionChanged += delegate { if (!loading && box.SelectedValue != null) picked((string)box.SelectedValue); };
            combos[key] = box;
            return box;
        }

        // A whole number from `min` to `max` (`key` its setting), sent when left or on Enter.
        System.Windows.Controls.TextBox Number(string key, int min, int max)
        {
            var box = new System.Windows.Controls.TextBox();
            box.Width = 50;
            box.HorizontalAlignment = System.Windows.HorizontalAlignment.Left;
            box.VerticalContentAlignment = System.Windows.VerticalAlignment.Center;
            System.Action send = delegate
            {
                int v;
                if (loading || !int.TryParse(box.Text.Trim(), out v)) return;
                v = Math.Max(min, Math.Min(max, v));
                box.Text = v.ToString();
                Put(key, v);
            };
            box.LostFocus += delegate { send(); };
            box.KeyDown += delegate(object o, System.Windows.Input.KeyEventArgs e) { if (e.Key == System.Windows.Input.Key.Enter) send(); };
            numbers[key] = box;
            return box;
        }

        // Buttons for the choices of one setting (`key`): the one set is shown pressed.
        readonly Dictionary<string, List<System.Windows.Controls.Primitives.ToggleButton>> choiceButtons = new Dictionary<string, List<System.Windows.Controls.Primitives.ToggleButton>>();

        System.Windows.UIElement Choices(string[][] options, string key)
        {
            var p = new System.Windows.Controls.StackPanel();
            p.Orientation = System.Windows.Controls.Orientation.Horizontal;
            var list = new List<System.Windows.Controls.Primitives.ToggleButton>();
            foreach (var o in options)
            {
                var b = new System.Windows.Controls.Primitives.ToggleButton();
                b.Content = o[1];
                b.Tag = o[0];
                b.MinWidth = 90;
                b.Padding = new System.Windows.Thickness(10, 4, 10, 4);
                b.Margin = new System.Windows.Thickness(0, 0, 6, 0);
                var id = o[0];
                b.Click += delegate { Put(key, id); Pressed(key, id); };
                list.Add(b);
                p.Children.Add(b);
            }
            choiceButtons[key] = list;
            return p;
        }

        void Pressed(string key, string id)
        {
            List<System.Windows.Controls.Primitives.ToggleButton> list;
            if (!choiceButtons.TryGetValue(key, out list)) return;
            foreach (var b in list) b.IsChecked = string.Equals((string)b.Tag, id, StringComparison.OrdinalIgnoreCase);
        }

        // A colour: swatches to pick from and a box for any "#RRGGBB".
        static System.Windows.UIElement Colour(System.Windows.Controls.TextBox box, Action<string> set)
        {
            var p = new System.Windows.Controls.WrapPanel();
            foreach (var s in Swatches)
            {
                var b = new System.Windows.Controls.Button();
                b.Width = 24;
                b.Height = 24;
                b.Margin = new System.Windows.Thickness(0, 0, 6, 0);
                b.ToolTip = s[1];
                b.Background = Brush(s[0]);
                var c = s[0];
                b.Click += delegate { box.Text = c; set(c); };
                p.Children.Add(b);
            }
            box.Width = 90;
            box.Margin = new System.Windows.Thickness(6, 0, 0, 0);
            box.VerticalContentAlignment = System.Windows.VerticalAlignment.Center;
            box.LostFocus += delegate { var c = Hex(box.Text); if (c != null) set(c); };
            box.KeyDown += delegate(object o, System.Windows.Input.KeyEventArgs e) { if (e.Key == System.Windows.Input.Key.Enter) { var c = Hex(box.Text); if (c != null) set(c); } };
            p.Children.Add(box);
            return p;
        }

        static System.Windows.Media.Brush Brush(string hex)
        {
            try { return new System.Windows.Media.SolidColorBrush((System.Windows.Media.Color)System.Windows.Media.ColorConverter.ConvertFromString(hex)); }
            catch { return System.Windows.Media.Brushes.Gray; }
        }

        // "#RRGGBB" from what was typed (with or without the #), or null.
        static string Hex(string s)
        {
            s = (s ?? "").Trim().TrimStart('#');
            if (s.Length != 6) return null;
            foreach (var ch in s) if (!Uri.IsHexDigit(ch)) return null;
            return "#" + s.ToUpperInvariant();
        }

        // Sends one setting to the app (a text, number, yes/no, list or the background).
        void Put(string key, object value)
        {
            if (loading) return;
            var body = new JavaScriptSerializer().Serialize(new Dictionary<string, object> { { key, value } });
            ThreadPool.QueueUserWorkItem(delegate
            {
                try { ApexOverlays.Http("PUT", "/api/simhub-dash", body); }
                catch { }
            });
        }

        // The background: on or off, low fuel, and every signal in its order.
        void PutBackground()
        {
            var list = new List<object>();
            foreach (var s in signals) list.Add(s);
            Put("background", new Dictionary<string, object> { { "enabled", backgroundOn }, { "lowFuelLaps", lowFuelLaps }, { "signals", list } });
        }

        static string Str(Dictionary<string, object> d, string key, string or)
        {
            object v;
            return d != null && d.TryGetValue(key, out v) && v is string ? (string)v : or;
        }

        static double Num(Dictionary<string, object> d, string key, double or)
        {
            object v;
            if (d == null || !d.TryGetValue(key, out v) || v == null) return or;
            try { return Convert.ToDouble(v, System.Globalization.CultureInfo.InvariantCulture); }
            catch { return or; }
        }

        static bool Bool(Dictionary<string, object> d, string key, bool or)
        {
            object v;
            return d != null && d.TryGetValue(key, out v) && v is bool ? (bool)v : or;
        }

        static string NameOf(object[] names, string id)
        {
            foreach (object[] n in names) if ((string)n[0] == id) return (string)n[1];
            return id;
        }

        static List<string> Strings(object o)
        {
            var list = new List<string>();
            var a = o as object[];
            if (a == null) { var l = o as System.Collections.ArrayList; if (l != null) a = l.ToArray(); }
            if (a != null) foreach (var x in a) if (x is string) list.Add((string)x);
            return list;
        }

        void Load()
        {
            loading = true;
            try
            {
                var json = new JavaScriptSerializer();
                var v = json.DeserializeObject(ApexOverlays.Http("GET", "/api/simhub-dash", null)) as Dictionary<string, object>;
                var d = v == null ? null : v["dash"] as Dictionary<string, object>;
                if (d == null || !(v["views"] is object[])) throw new Exception();
                viewNames = (object[])v["views"];
                chipNames = v.ContainsKey("chips") && v["chips"] is object[] ? (object[])v["chips"] : new object[0];
                signalNames = v.ContainsKey("signals") && v["signals"] is object[] ? (object[])v["signals"] : new object[0];

                foreach (var box in new System.Windows.Controls.ComboBox[] { left, right })
                {
                    box.Items.Clear();
                    box.SelectedValuePath = "Tag";
                    foreach (object[] w in viewNames)
                    {
                        var it = new System.Windows.Controls.ComboBoxItem();
                        it.Content = (string)w[1];
                        it.Tag = (string)w[0];
                        box.Items.Add(it);
                    }
                }
                left.SelectedValue = Str(d, "left", "STANDINGS");
                right.SelectedValue = Str(d, "right", "RELATIVE");
                accent.Text = Str(d, "accent", "").ToUpperInvariant();
                Pressed("which", Str(d, "which", "RACE"));
                Pressed("evoView", Str(d, "evoView", "TIMING"));

                // The views a tap goes through (none set: all of them).
                views = Strings(d.ContainsKey("views") ? d["views"] : null);
                if (views.Count == 0) foreach (object[] w in viewNames) views.Add((string)w[0]);
                viewChecks.Children.Clear();
                foreach (object[] w in viewNames)
                {
                    var id = (string)w[0];
                    var c = new System.Windows.Controls.CheckBox();
                    c.Content = (string)w[1];
                    c.IsChecked = views.Contains(id);
                    c.Margin = new System.Windows.Thickness(0, 2, 14, 2);
                    c.Click += delegate
                    {
                        if (c.IsChecked == true) { if (!views.Contains(id)) views.Add(id); }
                        else if (views.Count > 1) views.Remove(id);
                        else c.IsChecked = true;
                        // In the boxes' own order.
                        var ordered = new List<object>();
                        foreach (object[] x in viewNames) if (views.Contains((string)x[0])) ordered.Add((string)x[0]);
                        Put("views", ordered);
                    };
                    viewChecks.Children.Add(c);
                }

                // The eight chips.
                chips = Strings(d.ContainsKey("chips") ? d["chips"] : null);
                chipRow.Children.Clear();
                for (int i = 0; i < chips.Count; i++)
                {
                    var at = i;
                    var cell = new System.Windows.Controls.StackPanel();
                    cell.Margin = new System.Windows.Thickness(0, 2, 10, 6);
                    var n = Text(i == 7 ? "8 (wide)" : (i + 1).ToString(), 11, false);
                    n.Opacity = 0.7;
                    cell.Children.Add(n);
                    var box = new System.Windows.Controls.ComboBox();
                    box.MinWidth = 150;
                    box.SelectedValuePath = "Tag";
                    foreach (object[] k in chipNames)
                    {
                        var it = new System.Windows.Controls.ComboBoxItem();
                        it.Content = (string)k[1];
                        it.Tag = (string)k[0];
                        box.Items.Add(it);
                    }
                    box.SelectedValue = chips[i];
                    box.SelectionChanged += delegate
                    {
                        if (loading || box.SelectedValue == null) return;
                        chips[at] = (string)box.SelectedValue;
                        var list = new List<object>();
                        foreach (var c in chips) list.Add(c);
                        Put("chips", list);
                    };
                    cell.Children.Add(box);
                    chipRow.Children.Add(cell);
                }

                // Lists, numbers and tick boxes.
                combos["shiftLights"].SelectedValue = Str(d, "shiftLights", "car");
                ownShift.Visibility = Str(d, "shiftLights", "car") == "percent" ? System.Windows.Visibility.Visible : System.Windows.Visibility.Collapsed;
                combos["revStart"].SelectedValue = ((int)Num(d, "revStart", 0)).ToString();
                combos["standingsGap"].SelectedValue = Str(d, "standingsGap", "leader");
                combos["standingsTime"].SelectedValue = Str(d, "standingsTime", "last");
                combos["deltaTo"].SelectedValue = Str(d, "deltaTo", "session");
                foreach (var key in new string[] { "shiftFirst", "shiftAt", "nameMaxStandings", "nameMaxRelative" })
                    numbers[key].Text = ((int)Num(d, key, 0)).ToString();
                checks["showLicence"].IsChecked = Bool(d, "showLicence", true);
                checks["showIrChange"].IsChecked = Bool(d, "showIrChange", true);
                ignition.Text = Str(d, "ignitionKey", "");

                // The background.
                var bgd = d.ContainsKey("background") ? d["background"] as Dictionary<string, object> : null;
                backgroundOn = Bool(bgd, "enabled", true);
                lowFuelLaps = Num(bgd, "lowFuelLaps", 2);
                checks["background.enabled"].IsChecked = backgroundOn;
                numbers["background.lowFuelLaps"].Text = lowFuelLaps.ToString(System.Globalization.CultureInfo.InvariantCulture);
                signals = new List<Dictionary<string, object>>();
                var sl = bgd != null && bgd.ContainsKey("signals") ? bgd["signals"] as object[] : null;
                if (sl != null) foreach (var s in sl) { var sd = s as Dictionary<string, object>; if (sd != null) signals.Add(sd); }
                Signals();

                dash.IsEnabled = true;
            }
            catch
            {
                dash.IsEnabled = false;
            }
            loading = false;
        }

        // A row for each of the background's signals, in their order.
        void Signals()
        {
            signalRows.Children.Clear();
            for (int i = 0; i < signals.Count; i++)
            {
                var at = i;
                var s = signals[i];
                var row = new System.Windows.Controls.StackPanel();
                row.Orientation = System.Windows.Controls.Orientation.Horizontal;
                row.Margin = new System.Windows.Thickness(0, 3, 0, 3);

                var on = new System.Windows.Controls.CheckBox();
                on.IsChecked = Bool(s, "on", true);
                on.VerticalAlignment = System.Windows.VerticalAlignment.Center;
                on.Width = 26;
                on.Click += delegate { s["on"] = on.IsChecked == true; PutBackground(); };
                row.Children.Add(on);

                var name = Small(NameOf(signalNames, Str(s, "id", "")));
                name.Width = 170;
                row.Children.Add(name);

                var chip = new System.Windows.Controls.Border();
                chip.Width = 18;
                chip.Height = 18;
                chip.CornerRadius = new System.Windows.CornerRadius(3);
                chip.Background = Brush(Str(s, "color", "#FFFFFF"));
                chip.VerticalAlignment = System.Windows.VerticalAlignment.Center;
                row.Children.Add(chip);
                var colour = new System.Windows.Controls.TextBox();
                colour.Width = 78;
                colour.Margin = new System.Windows.Thickness(4, 0, 8, 0);
                colour.Text = Str(s, "color", "#FFFFFF").ToUpperInvariant();
                System.Action setColour = delegate
                {
                    var c = Hex(colour.Text);
                    if (c == null) return;
                    s["color"] = c.ToLowerInvariant();
                    chip.Background = Brush(c);
                    PutBackground();
                };
                colour.LostFocus += delegate { setColour(); };
                colour.KeyDown += delegate(object o, System.Windows.Input.KeyEventArgs e) { if (e.Key == System.Windows.Input.Key.Enter) setColour(); };
                row.Children.Add(colour);

                row.Children.Add(SignalChoice(s, "style", new string[][] { new string[] { "glow", "Edge glow" }, new string[] { "fill", "Whole background" }, new string[] { "border", "Frame" } }, 130));
                row.Children.Add(SignalChoice(s, "effect", new string[][] { new string[] { "steady", "Steady" }, new string[] { "flash", "Flash" }, new string[] { "pulse", "Pulse" } }, 90));

                row.Children.Add(SignalNumber(s, "intensity", 10, 100, "%"));
                row.Children.Add(SignalNumber(s, "hold", 0, 120, "s"));

                var up = new System.Windows.Controls.Button();
                up.Content = "▲";
                up.Width = 26;
                up.ToolTip = "Higher priority";
                up.IsEnabled = at > 0;
                up.Click += delegate { Move(at, -1); };
                var down = new System.Windows.Controls.Button();
                down.Content = "▼";
                down.Width = 26;
                down.Margin = new System.Windows.Thickness(4, 0, 0, 0);
                down.ToolTip = "Lower priority";
                down.IsEnabled = at < signals.Count - 1;
                down.Click += delegate { Move(at, 1); };
                row.Children.Add(up);
                row.Children.Add(down);
                signalRows.Children.Add(row);
            }
        }

        System.Windows.Controls.ComboBox SignalChoice(Dictionary<string, object> s, string key, string[][] options, double width)
        {
            var box = new System.Windows.Controls.ComboBox();
            box.Width = width;
            box.Margin = new System.Windows.Thickness(0, 0, 8, 0);
            box.SelectedValuePath = "Tag";
            foreach (var o in options)
            {
                var it = new System.Windows.Controls.ComboBoxItem();
                it.Content = o[1];
                it.Tag = o[0];
                box.Items.Add(it);
            }
            box.SelectedValue = Str(s, key, options[0][0]);
            box.SelectionChanged += delegate { if (box.SelectedValue != null) { s[key] = (string)box.SelectedValue; PutBackground(); } };
            return box;
        }

        System.Windows.UIElement SignalNumber(Dictionary<string, object> s, string key, int min, int max, string unit)
        {
            var p = new System.Windows.Controls.StackPanel();
            p.Orientation = System.Windows.Controls.Orientation.Horizontal;
            p.Margin = new System.Windows.Thickness(0, 0, 8, 0);
            var box = new System.Windows.Controls.TextBox();
            box.Width = 40;
            box.VerticalContentAlignment = System.Windows.VerticalAlignment.Center;
            box.Text = ((int)Math.Round(Num(s, key, min))).ToString();
            System.Action send = delegate
            {
                int v;
                if (!int.TryParse(box.Text.Trim(), out v)) return;
                v = Math.Max(min, Math.Min(max, v));
                box.Text = v.ToString();
                s[key] = v;
                PutBackground();
            };
            box.LostFocus += delegate { send(); };
            box.KeyDown += delegate(object o, System.Windows.Input.KeyEventArgs e) { if (e.Key == System.Windows.Input.Key.Enter) send(); };
            p.Children.Add(box);
            p.Children.Add(Small(" " + unit));
            return p;
        }

        void Move(int at, int by)
        {
            var to = at + by;
            if (to < 0 || to >= signals.Count) return;
            var x = signals[at];
            signals[at] = signals[to];
            signals[to] = x;
            PutBackground();
            Signals();
        }

        void Live()
        {
            var up = plugin.AppUp;
            status.Text = up ? "Connected to Apex Overlays (" + ApexOverlays.AddressNow() + ")" : "Apex Overlays is not running: start it to use its dashboards and change them here";
            if (up && !dash.IsEnabled) Load();
            if (!up) dash.IsEnabled = false;
            var which = plugin.Value("Dash.Which") as string;
            var view = plugin.Value("Dash.EvoView") as string;
            showing.Text = up
                ? "Showing now: all-in-one " + Label(which) + ", Apex Evo " + Label(view) + ". A hotkey or wheel button set in Apex Overlays changes this as you press it."
                : "";
            Pressed("which", which);
            Pressed("evoView", view);
        }

        static string Label(string id)
        {
            switch (id)
            {
                case "PIT": return "pit stop";
                case "RACE": return "race";
                case "EVO": return "Apex Evo";
                case "TIMING": return "timing";
                case "CAR": return "car";
                default: return "—";
            }
        }
    }
