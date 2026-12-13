    // Apex Overlays' tab in SimHub (left menu): the dashboards' settings (kept by the app,
    // changed through its web address) and the idle page's (kept by the plugin).
    public class ApexTab : System.Windows.Controls.UserControl
    {
        readonly ApexOverlays plugin;
        readonly System.Windows.Controls.TextBlock status = new System.Windows.Controls.TextBlock();
        readonly System.Windows.Controls.TextBlock showing = new System.Windows.Controls.TextBlock();
        readonly System.Windows.Controls.StackPanel dash = new System.Windows.Controls.StackPanel();
        readonly System.Windows.Controls.ComboBox left = new System.Windows.Controls.ComboBox();
        readonly System.Windows.Controls.ComboBox right = new System.Windows.Controls.ComboBox();
        readonly System.Windows.Controls.TextBox accent = new System.Windows.Controls.TextBox();
        bool loading;

        static readonly string[][] Swatches = new string[][] {
            new string[] { "#A855F7", "Purple" }, new string[] { "#FF3D57", "Red" }, new string[] { "#3D9BFF", "Blue" },
            new string[] { "#2EE07F", "Green" }, new string[] { "#FFB21E", "Orange" }, new string[] { "#F4F1EA", "White" } };

        public ApexTab(ApexOverlays plugin)
        {
            this.plugin = plugin;
            var root = new System.Windows.Controls.StackPanel();
            root.Margin = new System.Windows.Thickness(20);
            root.MaxWidth = 760;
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

            // Dashboards: what the app keeps for them.
            root.Children.Add(Title("Dashboards"));
            root.Children.Add(Note("Changed here or in Apex Overlays (Settings → App → SimHub race dashboard); they show on the dashboards at once."));
            dash.Children.Add(Row("All-in-one dashboard shows", Choices(new string[][] { new string[] { "PIT", "Pit stop" }, new string[] { "RACE", "Race" }, new string[] { "EVO", "Apex Evo" } }, "which")));
            dash.Children.Add(Row("Apex Evo view", Choices(new string[][] { new string[] { "TIMING", "Timing" }, new string[] { "CAR", "Car" } }, "evoView")));
            left.MinWidth = 180;
            right.MinWidth = 180;
            left.SelectionChanged += delegate { if (!loading && left.SelectedValue != null) Put("left", (string)left.SelectedValue); };
            right.SelectionChanged += delegate { if (!loading && right.SelectedValue != null) Put("right", (string)right.SelectedValue); };
            dash.Children.Add(Row("Race dashboard: left box", left));
            dash.Children.Add(Row("Race dashboard: right box", right));
            dash.Children.Add(Row("Accent colour", Colour(accent, delegate(string c) { Put("accent", c.ToLowerInvariant()); })));
            showing.Opacity = 0.8;
            showing.Margin = new System.Windows.Thickness(0, 10, 0, 0);
            showing.TextWrapping = System.Windows.TextWrapping.Wrap;
            dash.Children.Add(showing);
            var more = new System.Windows.Controls.Button();
            more.Content = "All the dashboard settings in Apex Overlays…";
            more.Padding = new System.Windows.Thickness(12, 5, 12, 5);
            more.Margin = new System.Windows.Thickness(0, 12, 0, 0);
            more.HorizontalAlignment = System.Windows.HorizontalAlignment.Left;
            more.Click += delegate { try { System.Diagnostics.Process.Start(ApexOverlays.AddressNow()); } catch { } };
            dash.Children.Add(more);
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
            root.Children.Add(Check("Apex Overlays logo", idle.Logo, delegate(bool v) { idle.Logo = v; }));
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

        System.Windows.Controls.CheckBox Check(string label, bool value, Action<bool> set)
        {
            var c = new System.Windows.Controls.CheckBox();
            c.Content = label;
            c.IsChecked = value;
            c.Margin = new System.Windows.Thickness(0, 4, 0, 4);
            c.Click += delegate { set(c.IsChecked == true); plugin.SaveIdle(); };
            return c;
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

        void Put(string key, string value)
        {
            var body = new JavaScriptSerializer().Serialize(new Dictionary<string, object> { { key, value } });
            ThreadPool.QueueUserWorkItem(delegate
            {
                try { ApexOverlays.Http("PUT", "/api/simhub-dash", body); }
                catch { }
            });
        }

        void Load()
        {
            loading = true;
            try
            {
                var json = new JavaScriptSerializer();
                var v = json.DeserializeObject(ApexOverlays.Http("GET", "/api/simhub-dash", null)) as Dictionary<string, object>;
                var d = v == null ? null : v["dash"] as Dictionary<string, object>;
                var views = v == null ? null : v["views"] as object[];
                if (d == null || views == null) throw new Exception();
                foreach (var box in new System.Windows.Controls.ComboBox[] { left, right })
                {
                    box.Items.Clear();
                    box.SelectedValuePath = "Tag";
                    foreach (object[] w in views)
                    {
                        var it = new System.Windows.Controls.ComboBoxItem();
                        it.Content = (string)w[1];
                        it.Tag = (string)w[0];
                        box.Items.Add(it);
                    }
                }
                left.SelectedValue = d["left"] as string;
                right.SelectedValue = d["right"] as string;
                accent.Text = ((d["accent"] as string) ?? "").ToUpperInvariant();
                Pressed("which", d["which"] as string);
                Pressed("evoView", d["evoView"] as string);
                dash.IsEnabled = true;
            }
            catch
            {
                dash.IsEnabled = false;
            }
            loading = false;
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
                ? "Showing now: all-in-one "+ Label(which) + ", Apex Evo " + Label(view) + ". A hotkey or wheel button set in Apex Overlays changes this as you press it."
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
