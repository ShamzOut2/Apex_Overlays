# Changelog

The section for each version is shown in the in-app update pop-up and on the GitHub release.
Each version groups its changes under `### New features`, `### Improvements` and `### Fixes`
(plus `### Performance` or `### Removed` when needed).

## Unreleased

### New features
- Race engineer: a team radio sound for the natural voices (the voice band of a radio, a little grit and compression, and a squelch as the key is pressed and released), which also hides the synthetic edge of the voice. Radio sound: Team radio (the default), Light or Off, at the same volume as the clean voice
- Race engineer: Delivery (Calm, Natural, Lively), how much the natural voice varies its pitch and rhythm; Natural (the default) is livelier than before, with shorter pauses between sentences

### Improvements
- Race engineer: talks more like a person. Callouts and answers reworded ("Box next lap, box next lap. We'll put in 45 litres and four new tyres", "That's a 4x, contact with Kovalchik at turn 5. You're on 6 of 17", "Moreau's ahead by four tenths"), with a few ways of saying the common ones so it does not repeat itself word for word

### Fixes
- Race engineer: the natural voices never downloaded on Windows ("no TLS backend is configured"), so Windows' own voice spoke instead. Downloads now use Windows' secure connections as the rest of the app does
- Overlays may play sound without being clicked first (the race engineer's voice could otherwise be held back by WebView2's autoplay rule)

## 2.3.4

### New features
- Stream chat: Kick. Chat from → Kick channel, and your channel name: Kick's own pop-out chat shown in the overlay (as an OBS browser source shows it), its header, top-gifter card and message box trimmed off so only the messages show (both trims adjustable, for a pinned message or if Kick changes its page). Kick's chat is only for Kick's own pages, so its look and filters are Kick's

### Fixes
- Stream chat: switching from Twitch to another source (or to another Twitch channel) left the old Twitch connection running in the background, reconnecting for good; it now closes the moment the settings change
- Stream chat: highlight words matched inside other words ("ash" lit up "crash"); now whole words only
- Stream chat: a Twitch channel name with a typo (a space, a stray character) was sent to Twitch as it was, leaving it trying to connect forever; it now says the name is not valid
- Settings backups kept the Streamlabs chat box URL (it holds a private key), unlike shared layouts; backups leave it out now, as they do the Garage 61 token (paste it again after restoring)

## 2.3.3

### New features
- Stream chat: YouTube chat (and Twitch and more) through your Streamlabs chat box. Chat from → Streamlabs chat box, and paste the widget URL you use in OBS: the overlay shows it as OBS does, styled, faded and filtered as set in Streamlabs. Only streamlabs.com widget addresses are loaded, and the URL (it holds a private key) stays on this PC: never in shared layouts, exported files or the Layout Market. The overlay is now called Stream chat

### Fixes
- Driver inputs: the graph and the whole overlay jolted when changing gear (and with the speed, the throttle's 0 to 100 and the steering angle), most with wider overlay fonts (Orbitron, Kanit, Chakra Petch...). The gear, speeds, pedal values and steering angle each have a fixed width now, so their text can no longer resize the graph or the wheel. The RPM readout keeps one width too
- Standings (fit the width to the columns): the whole overlay jumped wider and back as a pit tag, a penalty or a long name came and went. The driver column grows at once when something needs the room and narrows only after two minutes without it
- Live readouts that shifted what sits beside them as their text got narrower (in fonts whose digits are not all one width): the session details in the Standings and Relative headers (which could also drop to a second line and back, changing the overlay's height), the Session overlay's items, the Fuel calculator's tank and coach figures, and the Delta bar's top line (a 1 px jiggle of the bar). Each keeps the widest it has been (reset when the overlay is resized)
- Stint planner: during a pit stop the live plan worked from the stint just ended while the tank filled, so the next stop's fuel and lap moved about (and "Next stop as planned" pressed in the box set the wrong fuel). In the pit lane the stop under way is now the next stop, its fuel what is still to go in; the overlay shows "This stop" and the race engineer "This is the stop"

## 2.3.2

### New features
- Stint planner (Settings → Race weekend → Stint planner): plan a race before it starts. The race length (minutes or laps) and start time, your lap time, fuel a lap, tank and fuel kept spare, the pit lane, fuelling and tyre times, the drivers with their minimum and maximum drive times, the longest stint, stints in a row each and new tyres every so many stops. The app lays out the stints as evenly as the tank allows, with each stint's laps, race time and clock time, the fuel to start on and to add at each stop, tyres, stop times and driver changes, each driver's total and share, and warnings when a rule or the tank is broken. Change any stint's driver, laps or tyres and the rest fit around it. A timed race ends as the app's chequered flag has it: the overall leader (its lap time filled in from the fastest class here, as in multiclass) crosses the line after the clock runs out, in iRacing runs the white flag lap, takes the flag, and your race ends at your next crossing. "Use this session's figures" fills in your lap time, fuel use, tank, the measured pit lane and this car's measured stop times. A plan for a car and track is used by itself there (or choose one)
- The live stint planner follows your plan: the Stint planner overlay works it out again from your real laps and fuel as the race goes, with the stint you are on, when to box, who takes over, the fuel to add and tyres, how that compares with the plan, and a warning when the fuel will not reach the planned stop or a stop more is needed, or a note when one stop fewer is within reach
- The race engineer calls the stops from the plan ("Box next lap. Hartmann takes over. 45 litres, four tyres"), answers "when do I pit" from it, tells you when the plan changes, and reads the plan in the pre-race briefing
- "Next stop as planned": a pit hotkey, wheel button and SimHub button (PLANNED STOP) that sets iRacing's pit menu to the plan's next stop, its fuel and tyres

### Fixes
- Fuel calculator, laps to go and the race's length in iRacing timed races: one lap short. When the clock runs out, iRacing shows the white flag at the leader's next crossing and the race runs one more lap (as the app's chequered flag already had it); the fuel to the finish, laps to go, stops and the estimated laps ("Lap 12/~43") now count that lap, and once the white flag is out, the lap the leader is on is the last. Le Mans Ultimate (the race ends at that crossing) is unchanged

## 2.3.1

### New features
- Stream chat overlay (Twitch): your chat on screen while you drive, from just your channel name (no login, nothing posted). Messages fade after a while (45 s by default) and the overlay hides when chat is quiet; deleted messages and timed-out or banned users vanish as they do on Twitch. Emotes, badges (streamer, mod, VIP, sub), /me messages, name colours made readable on a dark overlay; subs, raids and cheers, first-time chatters, channel-point highlights and your own highlight words stand out. Chat bots and !commands hidden (on by default), plus any names you add. Reconnects by itself

## 2.3.0

### New features
- Race engineer natural voices: eight voices that sound like people, not Windows' robot (Northern English, Cori, Jenny, Southern English, Norman, Bryce, John, Kristin; British and American, male and female). They run on your PC with no internet once downloaded: the first time a voice is used the app downloads it (about 60 MB, Cori 114 MB) and the voice engine (22 MB), each checked before use. Windows' voices speak until then, or should it ever fail, and stay as a choice
- Race engineer: a briefing before the race starts (gridding, warm-up, parade laps): the track and race length, your grid slot and the field, the weather, and the strategy (fuel a lap, laps a tank, how many stops and around which laps, what to add), where to be careful on lap one, and the incident limit. Also on a button or by voice: "briefing", "what's the plan"
- Race engineer with Windows' voices: female, male or Windows' default (a particular voice can still be named), English voices first
- Ask the race engineer: a hotkey or wheel button for each question (Settings → Hotkeys → Race engineer): position, gaps, who is ahead or behind (with anything remembered about them), fuel, laps or time left, last and best lap, when to pit, where you would rejoin, weather, incidents, traffic, undercut, where you are losing time, goals, and say that again. Or push to talk and ask out loud ("how's the fuel", "gap ahead", "where would I rejoin"): Windows' own speech recognition in the desktop app, offline, listening only for these questions
- The race engineer tells you your incidents as they come and who with: "4x. Contact with Moreau at turn 5. You're on 6, limit 17", loss of control, off track, and a warning near the limit
- Race engineer language: clean, a bit salty, or swearing like a pit wall (strong language only if you choose it), for incidents, contact, lost time and the rain
- Race engineer names: tidied up before they are said (names in capitals are no longer spelled out, numbers, team tags, nicknames and initials left out, "Jr." dropped, "van der Linde" kept whole) and Polish, Czech, Nordic, Dutch, Spanish and Portuguese spellings said the way they sound ("Kowalczyk" as "Kovalchik", "Szymon" as "Shimon", "Kjærgaard" as "Kyairgawrd", "Muñoz" as "Munyoz"), only for names in those languages; your own spellings still come first
- Race engineer (voice): your engineer on the radio, in Windows' voices: a faster class car about to catch you and where, where you would rejoin if you boxed now (and on pit road where you will come out, and any faster car arriving), drivers worth knowing about as they come close (they dived on you before, they go off a lot, they were near your incidents), the corner your last lap lost most in, fuel saving and where to lift, tyre calls in the rain, box next lap and driver changes, undercuts, where it goes wrong at the track at the start, and practice goals reached. Names said as last name, full name, first name or car number, with your own spellings for any it gets wrong ("Vanthoor = Van-tor"). It waits while you brake hard, shows a subtitle while it speaks and is hidden the rest of the time. Moving overlays gives a radio check
- Strategy calls overlay: the same on screen, a line each: undercut (or the car behind that could undercut you), where you would rejoin and who is there, fuel to save and where to lift, the tyre call, stops to go and the next driver
- Undercut: while a stop is still to come and its window is open, how far ahead of the car in front in your class you would come out by pitting first (at a fresh-tyre gain of 1.5 s a lap), and when the car behind could do the same to you
- Rejoin traffic forecast: who is within three seconds of where you would come out if you stopped now, and a faster class car reaching you on your out-lap
- Opponent profiles: the app remembers the drivers you race (sessions together, laps, how often they go off track, dives on you, incidents of yours with them close) and tells you when one worth knowing about comes close
- Corner coaching: after each lap, the corner you lost most in against your best
- Fuel-saving coach: how much to save a lap to cut a stop (to go to the end without stopping, with one stop left), as seconds of lift and coast a lap, and the braking zones after the longest straights to do it in (from your car's measured fuel flow at full throttle)
- Weather calls: wets or slicks now, or soon, from the track's wetness and whether it is getting wetter or drying
- Stint plan: stops to go, laps a stint and the lap of the next stop, worked out again every lap; in team events who should drive next on a fair share, and a reminder before the change
- Progress: on Race history, for each car and track you have driven more than once, your best lap's trend and a realistic lap to aim for next
- Incident map: where cars go off and where you pick up incidents at each track, round the lap, in each session's debrief, and named by the engineer at the start
- Race history: every session you drive is saved lap by lap as you go (Race weekend → Race history), with a debrief for each: your position and lap times lap by lap with incidents and pit laps marked, best lap, consistency, incidents, fuel a lap, and your iRating and SR change, estimated at the line and filled in with the actual change once your next session loads. Search by track, car or session; delete what you do not want to keep
- Traffic overlay: in multiclass races, the faster car that will catch you next and the corner where it will, and the slower car you will catch and where, so you can choose where to let one by or set up a pass. Hidden until one is coming within the time you set
- Practice goals: for each car and track, a lap time to beat, how consistent your clean laps should be and clean laps in a row (Race history → Practice goals). The Practice goals overlay shows how close you are, with a tick as you reach each; the session's report says which you met

### Improvements
- Licence badges and iRating pills have a rim in the driver's licence colour that follows the badge's shape (slanted in Modern), whether or not the iRating is shown in the licence colour; Pro's black gets a light rim so it stands out too

### Fixes
- Shift lights: the learned change-up point no longer comes thousands of rpm early in gears where the tyres, not the engine, limit the pull (an LMP2's 2nd and 3rd said 5,000 rpm); it is now the highest rpm where the gear still clearly pulls harder. A learned point far below the car's own shift-light rpm from the game uses the game's instead

### Performance
- Overlays with nothing to show are no longer drawn at all while hidden (Safety, Spotter, Flags, Incidents, Pit, Radar and the others that hide themselves only faded out before)
- New "only when needed" options, hidden and not drawn in between: Lap times, Sector compare and Corner times only for a few seconds after each lap; Battle box only with a car within a set gap; Fuel calculator only when the fuel left is down to a set number of laps; Weather only when it rains or the track is wet; Shift lights only while the lights are lit. Measured: the Battle box about 30% less, Lap times about 20% less

## 2.2.1

### New features
- Layouts for your car: each saved layout can be for car classes (GT3, GT4, TCR, GTP / Hypercar, LMP2, LMP3, GTE, Porsche Cup, MX-5, formula, stock cars; as many as you like), a game's own class name, or particular cars, under Layouts → 🏎. Getting into one of those cars switches to that layout, together with its session types if you tick them. When more than one fits, the most particular wins: that very car, then its class, each with the session type ahead of without. Shared layout files carry the cars and classes too
- Start with the essentials: a new install's Overlays page adds Relative, Standings, Fuel calculator, Delta bar and Driver inputs in one click, laid out on your main monitor with none over another
- Privacy: General → App → Privacy says in short what the app sends from your PC (no accounts, analytics or tracking; the update check, a licence key if you enter one, shared shift points and pit times if on, Garage 61 and iRacing only if connected), with the full privacy notice (PRIVACY.md) a click away
- Layout Market: a Report button on each layout, to ask for one that uses your work without permission (or should not be listed) to be taken down. Sharing a layout now asks you to confirm it is yours to share

### Improvements
- Professional design: tighter spacing, tiles closer together and rows 25 px instead of 26.4 px at the standard size; text and columns the same size
- Standings: cars within the close gap are joined by a bracket at the end of their rows with the gap between them on it, in every look (it was a thin line by the class stripe, Modern only). Colours → Battle brackets
- Standings and Relative: the top three in each class have their positions in gold, silver and bronze with a glow, in every look (Colours → Gold, silver and bronze)
- Each overlay design has its own typeface (Theme → Overlay font → As the design, the new default): Classic a broadcast timing screen in Titillium Web, Modern a pit wall in Archivo Narrow with Barlow Condensed figures, Professional an engineer's data sheet in IBM Plex Sans Condensed. All keep their digits one width, and overlays keep their size. The Segoe UI and other fonts are still there to pick
- Small print is easier to read at a glance: labels and column heads are never smaller than about 9.5 px at the standard size, and notes such as the delta bar's reference a little larger and brighter
- The licence badge and iRating in the licence colour are now a tint and rim of it, the figures in the text colour, so they no longer outshout position, driver and gap
- Positions in Standings and Relative are bigger figures (about a third larger), with rows and the column the same size as before
- An overlay appearing (getting in the car, a session starting) settles in once, its header, rows and footer a beat apart
- The settings window's text is set in Titillium Web, to go with the Barlow Condensed headings
- Move & resize says what to do while it is on (drag on your screen, corner to resize, how to finish), and is greyed out until there is an overlay to move
- With no game running, the overlay preview says why it is empty
- The number on a settings tab (how many settings differ from the defaults) is no longer red, so it does not read as an alert

### Fixes
- A new install no longer opens with "What's new" (nothing is new to someone who has not used it yet), and the "Saved" sign shows only after a change you made, not when a page opens
- Lap times: the footer keeps each figure with its label (CLASS no longer wraps away from its time), the current lap shortens instead of running off a narrow window, and the columns share the room so a narrow window keeps them all
- Relative / Standings: the licence column is wide enough for your SR change in the Modern look, and the Professional look's car numbers no longer clip at the edge
- General: a fresh install no longer shows "1" changed setting on the Hotkeys tab (the tyre pressure step read as changed when it wasn't)

### Performance
- One window for all overlays: each monitor's window now covers only where its overlays are, with a margin, instead of the whole monitor (the whole monitor only while you move them), so Windows has less to draw

## 2.2.0

### New features
- One window for all your overlays: they share one see-through window on each monitor, each where you put it (your layouts are kept as they are), so Windows draws one surface instead of one for each overlay and the app uses less processor and memory. Moving, resizing, moving all together, edit mode and overlays with buttons work as before; in VR each overlay keeps its own window. General → Performance → Overlay windows goes back to a window for each
- Your safety rating change beside your licence in the Standings and Relative (green ▲ / red ▼, as the iRating's gain or loss beside it): Layout → Column style → Your safety rating change next to your licence

### Improvements
- The overlay windows are drawn as WebView2 chooses again: forcing them onto the graphics card (2.1.1) made their drawing cost more on a measured PC, not less
- The SR estimate (that and the SR ± column) follows iRacing's beginners' guide: the corners per incident each licence class needs for 2.00, 3.00, 4.00 and 4.99, from your current rating, by your share of the 2300 corners it is averaged over. It was a rough guess that took no account of your rating now

### Fixes
- Standings and Relative now change with Theme → Design. The ones you had before 2.0.9 stayed on the Modern look whatever the design; changing the design brings them along (Layout → Look still sets one apart)

## 2.1.1

### New features
- SimHub dashboards' idle page: a logo of your own (SimHub → Apex Overlays → Idle page → Your own logo; a PNG keeps its transparency), large in the middle of the page with the clock, date and message under it. It keeps its own shape on every screen size, and is copied in so the file can be moved afterwards

### Improvements
- The SimHub dashboards are set up in SimHub: the Apex Overlays tab in SimHub's left menu has every setting of the dashboards (the race dashboard's accent, its boxes and what a tap goes through, the chips along the bottom, the shift lights and rev bar, the standings, relative and timing views, the gear box's ignition key, the background that lights up for flags with each signal's colour, style, effect, strength, time and order, and the reset), with which dashboard the all-in-one shows and the idle page. Apex Overlays' settings window points there (the dashboards' hotkeys stay under Hotkeys)
- The overlay windows are always drawn on the graphics card (GPU rasterization, zero-copy): the "Draw overlays on the graphics card" setting is gone

### Fixes
- SimHub's left menu showed the Apex Overlays icon as a white square: the icon is now made through SimHub's own icon maker, as its own plugins' are (else loaded keeping its transparency), so it shows the Apex mark
- Race positions: a car the game stops sending a position for (not in the world here) but goes on crediting with laps is still racing: it is moved on from its last credited lap at its pace instead of being left where it was last seen, where you would pass it in the order without passing it on track. Cars that stop being credited with laps (in the garage, retired) stay where they were

## 2.1.0

### Fixes
- Relative gaps (and the battle box, safety alert and standings gaps) on long tracks and in multi-class races: they now come from each car's own time round the lap, taken from its last clean lap: a car ahead by how long you take to get to where it is, a car behind by how long it takes to get to you. In a multi-class race a much faster car behind shows as closer than a slower one the same distance back, as it is. They came from iRacing's estimated times against each class's lap-time estimate, which on a long track with several classes (the Nürburgring 24h layout) could put them many seconds out. Until you have driven a clean lap they are worked out as before

### Improvements
- Race positions: when the app's position for you and iRacing's differ by three places or more at the line, the log lists the cars of your class the two put in a different order, with their laps, where they are on the lap and whether they are in the pits, so the cause can be found

## 2.0.9

### New features
- Theme → Design: Classic, Modern or Professional for the data overlays (Standings, Relative, Fuel calculator, Battle box, Lap times, Sector compare, Corner times, Rival, Incident tracker, Session info, Pit strategy, Stint planner, Pit rejoin, Virtual energy, Tyre advisor, Tyre data, Delta bar, In-Car Setup, Weather forecast, Performance monitor). Modern: the pit-wall look the standings and relative had, now on all of them: condensed figures, slanted chips and an accent slash. Professional: no single panel, each part on its own rounded tile with the game showing between; the header a bar of its own on one line; in the standings and relative the car number on the class colour, a class bar on every row, gold, silver and bronze for the top three and the column titles on a bar of their own. Start lights, shift lights, flags, the spotter and the other signal overlays look the same in every design
- Standings and Relative: Layout → Look can follow Theme → Design, or keep a look of its own (Modern, Classic or Professional). Those set up before keep the modern look they had

### Fixes
- Standings and Relative headers: in a narrow overlay the session details go on a line of their own under the title instead of being cut down to almost nothing (since 2.0.6, keeping the title and session badge whole squeezed them out)
- Light update rate: the car's data back to 30 times a second (2.0.8 made it 20, and Driver inputs lagged behind the pedals)

### Removed
- Theme → Blur the game behind the overlays: on many PCs it turned the overlays black instead. Frosted glass (drawn by the overlays themselves) stays

## 2.0.8

### New features
- Smoothness setting on Driver inputs, Input graph and Track map: how many times a second they redraw (as the update rate allows, 30, 20 or 15). Fewer is less drawing work for your PC; these are the overlays that redraw most. The input trace keeps the same length of time on screen at any rate
- General → Performance → Drawing: "Draw overlays on the graphics card" has WebView2 draw the overlay windows on the graphics card instead of the processor. It can take a good part of the Drawing and Pages CPU off the processor, depending on your PC and driver. Takes effect when the app next starts; compare a drive in Monitoring

### Fixes
- The input trace kept a point per update, not per sixtieth of a second: with the Light update rate (30 a second) it showed twice the time set in Trace length

### Performance
- Overlay update rates retuned for the least work each mode can do. Light: the car's data, spotter and radar 20 times a second, the map 15, relative 5, standings 2, the session clock twice a second, fuel, tyres and laps once. Balanced: the car's data stays 60 (shift lights, inputs), spotter and radar 30, the map 20, relative 10 (was 20), standings 5 (was 10). Every tick: tables 20–30 and slow figures 10 a second instead of 60, which showed nothing more
- Data box and the Garage 61 overlay take the car's data 10 times a second (was 20): they show numbers

## 2.0.7

### New features
- Monitoring records what the app uses while you drive (in the car, off pit road), with the settings window closed: back in the pits, "While you drive" shows the average and the busiest second (when, and how busy your whole PC was then), time spent above 8%, and the busiest overlays over the drive and at the peak. Each drive is also summed up in the log
- Monitoring splits Windows CPU into Drawing (WebView2 putting the windows on screen) and Pages (the overlays themselves), to see which way the windows' cost goes

### Improvements
- The log notes your race position after each lap, the app's (in class and overall) beside iRacing's own, so a position that looks wrong can be checked afterwards
- Car classes in hosted sessions: when a session has more than one class (a multiclass official, or a hosted session with a class per car) and iRacing leaves the classes without colours of their own (all white, black or the same), they get iRacing's multiclass colours by speed, fastest first: yellow, blue, pink, purple, green. Classes iRacing has coloured keep their colours

### Fixes
- Race positions in Standings and Relative go by the laps iRacing credits each car with, which its own positions and results use. They went by iRacing's count of laps started, which a tow, a reset or a lap not credited can leave a lap or more ahead for the rest of the race: those cars, you included, showed places higher than they were until the flag
- Overlay update rate Light no longer speeds up overlays that run slower than 10 updates a second (Weather and Garage cover went from 5 to 10 a second)

## 2.0.6

### New features
- Monitoring (General → Performance) lists each overlay window's own work, busiest first: milliseconds of script a second (10 ms/s is 1% of one CPU core) and updates drawn a second, so you can see which overlays the CPU goes on. The performance widget can show the busiest overlay too

### Performance
- Overlay windows are woken up less: the app sends each window only as many updates a second as it draws (before, every window was sent everything and threw most of it away), so quiet overlays use about a third of the CPU they did
- Hidden overlays get their data once a second (enough to be up to date when they show) instead of at full rate
- Overlays set to show only in the car, or not on pit road, know when from a small message sent only when that changes, instead of taking the car's 60 Hz data 10 times a second each
- Garage cover, Pit lane, Safety and Weather update only as often as what they show needs (5, 15, 10 and 5 times a second)

### Fixes
- Overlay headers: when the session details are too long for the header, they're cut short (…) instead of running over the title and session badge (Relative's QUALIFYING badge under "SOF 2628")

## 2.0.5

### Fixes
- Accented driver names (Šedivý, Dvořák…) could still show garbled ("Å edivÃ½") when anything else in iRacing's session info wasn't UTF-8: each part is now read on its own, so names are UTF-8 whatever else the session holds

## 2.0.4

### Fixes
- Driver and team names with accents (č, ř, š, ő, á, é, ñ…) show correctly in Standings, Relative and everywhere else: iRacing's session info is now read as UTF-8, which is what it sends, with Windows-1252 kept for older files
- Japanese, Chinese and Korean names use Windows' own fonts for those scripts (Yu Gothic, Microsoft YaHei, Malgun Gothic) whatever overlay font is chosen, instead of whichever fallback the system picks

## 2.0.3

### Improvements
- Track map: the pit lane is clearer: iRacing's dashes drawn as one smooth lane (in order along it, doubled lines merged) that leaves and rejoins the track, a little wider and brighter, with an edge like the track's (Track → Pit lane width, Pit lane edge)
- Track map: the road on from the pit exit to the blue line (where iRacing's map has one: 196 layouts), drawn on from PIT OUT beside the track up to the blue line, which is marked across the track (Road Atlanta: round the inside of T1, back on the circuit on the way to T2)
- Track map: pit entry and exit marked on every track with an official map: a marker at each end of the pit lane, and PIT IN / PIT OUT where it leaves and rejoins the track (taken from the ends of iRacing's pit lane until the app has seen cars drive in and out)

### Fixes
- Track map turn numbers: checked against iRacing's own map of every layout (424). On 42 layouts a turn number sat on the wrong stretch of track, where its label is drawn between two (Laguna Seca's T3 at the end of the lap, Pocono East's T9, COTA West's T12, Jerez's T14…): each label now goes to the stretch that keeps the numbers in order round the lap. Lettered turns show as iRacing writes them (Road Atlanta's T10a and T10b, Road America's T3a, T11a, T11b and T13a, VIR's 4a, 4b, 17a–d…) instead of being left out. Maps the app built before are built again
- Garage 61 overlay: it never appeared: the app still held its window back from when Garage 61 was not ready. It opens now
- Garage 61: the app ran into Garage 61's limits on how often it may ask ("rate limit"), and then the delta bar's Garage 61 laps and the Garage 61 overlay showed nothing. It now waits as long as Garage 61 asks (and stops before running out), keeps answers for the refresh interval instead of asking again whenever something changes, looks up analysis laps a few at a time, and tries again once the wait is over rather than giving up until the next refresh. A refresh that fails keeps what was shown
- Garage 61 could stop altogether in the first hour after the PC was started (the app's Garage 61 link closed on starting), so the delta bar said it was not connected. Fixed, with the same fix for wheel buttons and VR
- Delta bar: what it says while there is no Garage 61 lap now tells what is going on (loading your laps, waiting for a car and track, not on Garage 61, or Garage 61's own message) instead of "not connected"
- Fuel: the average per lap ran high in races, so the calculator asked for fuel you did not need (about 0.08 L a lap over, 2 L by the end of one race). Practice and qualifying laps, often driven harder, stayed in the race's average until enough race laps replaced them; now the race uses its own laps from its second clean lap. The newest laps also count most (use drifts down through a stint), and a lap far from the others (stuck in traffic, a spin) is left out. "Average every lap" still counts every lap

## 2.0.2

### New features
- Dive-bomb alert (new overlay): while you brake for a corner, warns if the car close behind is closing so fast it cannot stop behind you, before you turn in, so you can leave room or defend. How early it warns (early, normal, late), how far back and how fast it closes, an optional beep, Modern or Classic look
- Pre-race check (new overlay): on the grid before a race, your fuel against what the race needs, and your brake bias, traction control, ABS and maps against your last race start in this car (kept by itself at each race's green flag). What differs stands out; only what needs a look if you like
- Start practice (new overlay): times every start. Race starts from the lights: reaction to the green, launch revs (and whether the engine bogged down), 0–100 km/h, 200 m and places gained by the first corner. In practice, stop on track, wait a second and launch. Your best, average and whether you are getting quicker, per car, with your last starts as bars
- Track map: colour the track by how consistent you are (Consistency): from your last clean laps this session, green where you drive a stretch the same every lap and red where it varies, so you see which corners to work on; how much variation shows fully red, and your colours

## 2.0.1

### New features
- What's new: the first time a new version opens, a screen with its key changes, everything in it, and Show me the changes: a short tour that goes to each change in the app and points it out (Back, Next, or End tour). Also from Settings → General → Updates. What came in the version is marked NEW in the overlay lists and beside its settings, with a tooltip
- Delta bar: compare with your Garage 61 best, the fastest lap in your Garage 61 teams or your Garage 61 analysis lap (Compare with, and the second line)
- Data box: Garage 61 fields: your best here, your optimal lap, your teams' best, and your best against your teams'
- Braking points (new overlay): counts down to where the Garage 61 reference lap brakes for the next corner, as the boards beside a track (3, 2, 1, then BRAKE) or the distance, with the gear and lowest speed the reference lap takes through the corner. How far before it shows, braking earlier or later than the reference, and Modern or Classic look
- Speed trace (new overlay): your speed round the lap against the Garage 61 reference lap's, your last lap shaded red where you were slower and green where faster, the lap under way on top and where you are. The whole lap or the stretch around you, with a speed scale and your own colours
- Garage 61: the reference lap into iRacing too (Settings → Garage 61 → Put the reference lap into iRacing too): its ghost lap file goes into iRacing's lap files as G61-<driver>, so iRacing's own delta can compare with it (Options → Split time delta). Your own best lap file is left alone, and the app's iRacing best keeps reading yours
- Garage 61 analyses: pick the lap to drive against (Settings → Garage 61 → Analyses): every lap of your recent analyses in the car and track you drive, each with Drive against, or Automatic (the fastest in your latest analysis). The lap picked becomes the live delta, the ghost car, the braking points, the reference pedals and the Garage 61 corner times and sector colours; at another car or track the automatic choice is used. Laps whose telemetry is not shared are marked and cannot be picked

### Improvements
- Overlay list: grouped by what the overlays are for (Timing, Driving, Track & session, Car & strategy, Garage 61, Stream & tools), each group with its icon and how many of its overlays are on, a coloured edge for each overlay, and a search once you have more than six
- Add overlay: the same groups, with a search and a chip to jump to each group
- Garage 61 overlay redesigned: the live delta leads with the lap it predicts (Delta → The lap it predicts), your best, session best, optimal lap, teams' best and fuel per lap as tiles with the gap to your best, the leaderboard with the leader and your row marked, and the stats in a footer; in the Modern and Classic looks

### Removed
- Garage 61 team setups (data packs): the app no longer asks Garage 61 for your teams' data packs, and the setups list, its Install buttons and the automatic install are gone. Setups already installed stay in iRacing's setups folder. Connecting Garage 61 now asks for your driving data and your analyses only

## 2.0.0

### New features
- Delta bar: compare with your fastest lap in conditions like now (Compare with → My fastest lap in conditions like now (Garage 61)): from the laps your Garage 61 settings cover (and your teams' with the team leaderboard on), the fastest with the track temperature within your range, the same dry or wet track and about as much rubber. With none, it searches wider (without the rubber, then twice the temperature range), and it looks again when the conditions change. The bar says which conditions it found the lap in. Also for the second line
- Garage 61: ghost car on the track map, where the Garage 61 reference lap was at this point of your lap (Track map → Garage 61 → Ghost car)
- Garage 61: the reference lap's braking points (red) and back-on-the-throttle points (green) on the track map (Track map → Garage 61)
- Garage 61: the reference lap's throttle and brake drawn fainter under yours in the input graph and driver inputs (Trace → Garage 61 reference lap’s pedals)
- Garage 61: track map sector colours against the reference lap, so they work from your first lap (Sectors measured against → The Garage 61 reference lap), and corner times against it (Corner times → Against → The Garage 61 reference lap)
- Garage 61: the reference lap's gear and lowest speed through each corner under the corner times (What to show → Garage 61 reference: gear and lowest speed per corner)
- Garage 61: your optimal lap here (your best sectors from your Garage 61 laps put together) and your teams' best as targets: in the Garage 61 overlay, the lap times overlay's footer (Garage 61: my optimal lap and my teams’ best), new session fields (G61 best, G61 optimal, G61 team) for the session info overlay and the relative and standings headers, and the SimHub dashboard (the timing view's last cell shows your Garage 61 optimal when there is one; new chips: Garage 61 delta, optimal, team best and laps here)
- Garage 61: fuel per lap from your clean laps here on Garage 61 plans your fuel until you have driven the car here with the app (shown as "From Garage 61")
- Garage 61: a G61 column in the standings and relative with the best lap here of each driver in your Garage 61 teams, for team events
- Garage 61: your driving stats (last 12 months, and in this car here) on the Garage 61 settings page and in the Garage 61 overlay (Layout → My driving stats)
- Garage 61: your analyses: the laps of your latest analyses in this car here on the Garage 61 settings page, and the fastest of them as the lap to drive against (Live delta compares with → The fastest lap in my latest Garage 61 analysis)
- Garage 61: team setups from your teams' data packs: the setups for the car you drive listed on the Garage 61 settings page with an Install button each, or installed automatically (Install my teams’ setups automatically), into Documents\iRacing\setups\<car>\Garage 61\<data pack> for iRacing's garage. The Garage 61 overlay can list them too. Analyses and data packs need Garage 61 to allow them: connect Garage 61 again to give the app access (where Garage 61 does not offer it yet, the sign-in carries on with driving data only)

### Improvements
- Garage 61 overlay: Modern (pit wall) and Classic looks, as the standings and relative (Layout → Look), with the figures font choice; its team best says whose it is
- Garage 61 settings page: Connect first, then the laps and reference lap settings, team setups and analyses, a "Where it shows" list of every overlay setting that uses Garage 61, and the personal access token last. Its status says what is going on in words (Working — the car and track, Loading your laps…, Not connected) and updates by itself, so an installed setup shows as installed
- Garage 61 refreshes in the background without the overlays losing their reference lap meanwhile, and a refresh that fails (Garage 61 busy, the network) keeps the last laps instead of clearing them
- Garage 61: a missing permission now says which (analyses, a team's data packs: only its data pack managers can share them) instead of "token rejected"
- Input graph and driver inputs: how strong the Garage 61 reference pedals are drawn, and whether thinner than yours (Trace)
- Track map: sectors measured against the Garage 61 lap use your session best while there is no Garage 61 lap (instead of all purple)
- Delta bar: the conditions the Garage 61 lap was found in kept short on the reference line
- Standings and relative (modern look): the G61 column's lap times in the condensed figures like the other times

### Fixes
- Garage 61's settings page and overlay were still hidden in 1.9.8, so Connect Garage 61 could not be reached: both are back (Settings → Garage 61; Overlays → Add overlay → Garage 61)

## 1.9.8

### New features
- Garage 61: Connect Garage 61 (Settings → Garage 61): sign in on garage61.net and allow Apex Overlays, no token to make; the app renews the sign-in itself. Your password never reaches the app. A personal access token still works
- Track map: sector colours measured against your best this session, your best ever in the car and track, or the fastest anyone in your class has driven each sector this session (Sectors → Sectors measured against)
- Short team names: without one from the Team builder, one is made from the full name (Team, Racing, Esports and the like left out: "Williams Esports" → Williams, "Mercedes-AMG Team Petronas Esports" → Mercedes-AMG)
- Team names with driver names: the relative, standings, battle box, rival, pit rejoin and safety overlays can show the team then the driver (Team Redline · Max Verstappen), or the team alone, always or only in team races (Driver column shows / Names show), with full or short team names (Team builder) and your own separator
- Shift lights: the best rpm to change up in each gear, learned for each car from driving: at full throttle on the straights the app measures how hard the car pulls at each rpm in each gear, and the lights flash where the next gear would pull harder (Shift point: Best for each gear, learned). The engine's curve is shared between everyone (Settings → General → Racing data → Shift points: the game, the car and the curve's numbers, nothing about you), so with your own gearing the lights know the best point in a car you have not driven much yet; your own laps take over once they say it gear by gear. iRacing's and Le Mans Ultimate's cars are kept apart. Until there is either, the car's own point. The SimHub dashboards' shift lights use it too
- Icons for the session details: in the relative and standings headers (Header → Icons beside the session details) and in the session info overlay (Layout → Show icons), a small icon for each (a clock for the time of day, thermometers for the temperatures, a drop for the wetness…), each on or off
- SimHub: the Apex Overlays entry in SimHub's left menu shows the Apex mark (it showed as a white square). Install the SimHub plugin again
- Each overlay says how much of your PC it takes (Low, Moderate or High CPU, beside its name when adding one and in its settings), measured overlay by overlay on live race data; the theme's frosted glass, blur and text shadow say so too
- Theme: a frosted glass background for every overlay (Theme → Transparency → Frosted glass background): a milky veil with a light grain, a light edge and a sheen along the top; the rows all one colour. Frost sets how milky, the background opacity how see-through
- Theme: Blur the game behind the overlays (Theme → Transparency), on its own or with the frosted glass: Windows blurs what is behind each overlay on your screen (not in OBS, where nothing is behind a browser source)
- Class badges for every class: a class with no badge of its own (a league's Rookie, Silver Cup, Division 1…) gets one made from its name, in the same style and colours as the built-in ones, on the standings' class headers and in the class column. A league class uses a built-in badge only when its name is that badge (GT3, Pro-Am); otherwise its whole name, so Silver Cup reads SILVER CUP, not CUP. The League builder shows each class's badge as you name it

### Improvements
- Overlay update rate (Settings → General → Performance), each mode tuned by measuring it: Light now also slows the pit lane, radar, car settings, tyres, fuel, session and other slow numbers, and halves again the overlays' own slower rates (data box, weather, delta, Garage 61); Every tick keeps driving aids and the map at 60 a second but the standings, relative, battle and safety tables at 30, where a full table redraw 60 times a second cost about three times as much and showed nothing more

### Performance
- Delta: its readout and bar update 30 times a second instead of 60 (the bar still eases smoothly), about a third less work
- Driver inputs, delta, weather, spotter and Garage 61: their moving bars, steering wheel and compass turn and slide on the graphics card instead of being redrawn
- Pulsing glows (a new best lap on the delta, a hazard on the safety overlay) and the start lights' blink fade on the graphics card instead of being redrawn every frame
- Frosted glass no longer blurs inside the overlay (nothing there to blur): it now costs no more than a plain background

### Fixes
- The log now records the track's rubber state as the game gives it for each session (and when that changes), to check the track state shown against the game's

## 1.9.7

### New features
- Garage cover (new overlay): hides your setup on stream. While the garage (setup) screen is up, in iRacing or Le Mans Ultimate, it covers the setup menu (the larger of the two games', or the whole window, or an area you set) with your message and the logo, or with your own picture (a setup sponsor's artwork, say: chosen from your PC, any size, scaled to fit whole or to fill the cover). It stays a moment after the garage closes so no frame of the setup shows. Size its window over the game, or add it over the game capture in OBS; while moving overlays it shows its outline to line it up

## 1.9.6

### New features
- Standings: class headers down the side (Header → Class headers): a bar in the class colour beside each class's rows, the badge and the name (as set in Class badge in class headers) turned to read upwards. The names are all one size, filling the bar's width; only a class too short for it gets a smaller name (in a class of a row or two the name gives way to the badge). Hotkeys to swap them with the headers across, and to swap the standings between one overall list and by class (Settings → Hotkeys → Standings)
- SimHub: the plugin has its own tab in SimHub (Apex Overlays, with its logo, in the left menu): switch the all-in-one dashboard and the Apex Evo view, pick the race dashboard's boxes and accent colour, and see what shows as your hotkeys change it
- SimHub: an idle page over every Apex Overlays dashboard while no game is running: the logo, the time and date, your message and whether Apex Overlays is running, set up in the plugin's tab (message, clock, 24-hour, date, logo, accent and background colours, or off). Install the SimHub plugin again to get it

### Improvements
- SimHub: the 1280 x 400 dashboards now say so in their name, like the other sizes (“Apex Overlays Race 1280x400”, “Apex Evo 1280x400”…); installing the plugin again replaces the old ones, so pick them again for your screen in SimHub
- Settings: a new look for picking and ordering columns and fields (standings, relative, the headers' session details, the session overlay, car settings, the monitor): the shown ones in one numbered list beside a searchable list of the rest, with the order as the overlay's header reads above them. Drag to reorder or to place one, + to add, ↑ ↓ ✕ on hover. Shorter names, with an ⓘ beside each for what it shows

### Fixes
- Pit lane: the pit entry sign could come up far from the pit entry (the game saying you were heading for the pits: a stop asked for in Le Mans Ultimate, a long pit approach in iRacing). It now shows only within 700 m of the pit entry line, once the app knows where that is

## 1.9.5

### Fixes
- SimHub: the dashboard hotkeys (Apex Evo timing / car, all-in-one pit stop / race / Evo) did nothing in games the app does not read itself, such as Assetto Corsa EVO: the dashboard's settings only reached SimHub while iRacing or Le Mans Ultimate was running. They now reach it with any game, or none

## 1.9.4

### Improvements
- Apex Evo: the rev band fills smoothly with the revs (the slice at the revs grows with them) instead of in steps; the boost gauge follows the boost (from the game's own share of the maximum where it gives one, the boost in bar or kPa otherwise) in finer steps, where it was only ever empty or full
- Apex Evo: the drive mode shows the car's own preset name from the game (e.g. QUALIFYING, WET), the pill sized to it; the mode and map sit centred over the speed, and the speed is in the middle of the screen (the gear box beside it)
- Apex Evo: tyre colours follow the game's own ideal for the tyre (how warm it is against its compound's window) instead of fixed temperatures, so a tyre the game shows as in its window is green here too
- Apex Evo: the hazards telltale blinks with the indicators, its inner triangle centred in the outer one
- Apex Evo: text a touch bigger throughout for easier reading, and a bigger fuel gauge

### Fixes
- Apex Evo: the gear was one too high (N showed as 1, 1st as 2)
- Apex Evo: a lit telltale (TC, ABS…) no longer lights the edge of the ones beside it
- Apex Evo: the damage chip reads the game's damage figures right (it showed heavy damage for light knocks)

### New features
- SimHub, Apex Evo: switch between its timing and car views with a hotkey or wheel button (Settings → Hotkeys → SimHub race dashboard → Apex Evo: timing / car), or a tap on its chips; it stays on the view last shown
- SimHub: “Apex Overlays All” (and its 800x480 and 854x480 sizes), the pit stop, race and Apex Evo dashboards in one: set it on your screen once, then switch between them with a hotkey or wheel button (Settings → Hotkeys → SimHub race dashboard → All-in-one dashboard). The pit stop one is 1280 x 400 only; on the smaller sizes it steps between race and Evo. Install the SimHub plugin again to get them

## 1.9.3

### Fixes
- SimHub: the race and Apex Evo dashboards still would not open: SimHub could not read their rounded corners' sizes ("2.5" where it wants a whole number). Install the SimHub plugin again

## 1.9.2

### Fixes
- SimHub: only the pit stop dashboard got installed (the race and Apex Evo dashboards showed in the list but would not open, “this dash does not exist anymore”): with all the dashboards and their type, the copy into SimHub's folder was too long a command for Windows and stopped part way. Everything is now copied in one go. The old “Apex Overlays Race 480x854” is taken away. Install the SimHub plugin again

## 1.9.1

### Improvements
- SimHub: the plugin takes the app's numbers 60 times a second (was 5), so the dashboards' delta, gaps, track map cars and the rest move as smoothly as SimHub draws them; every item on the dashboards is drawn every frame. Install the SimHub plugin again to get it
- Standings, Relative and the other overlays with a session header: the session details (time left, laps, cars, SOF, incidents...) are brighter, a little bigger and bolder, each with more room round its separator, and the header has a little more space. The class rows in the standings (SOF, cars, best lap) read more clearly too

### Fixes
- SimHub: the dashboards would not open (a flash of black, then back to the list): SimHub could not read some of their numbers ("400.0" where it wants 400). Install the SimHub plugin again to get the fixed dashboards

### New features
- SimHub: “Apex Evo”, a dashboard for Assetto Corsa EVO: a road-car cluster with a curved rev band in the car's range (lit to the revs, its redline zone, the limiter pulsing red), shift lights, indicators (and hazards), the drive mode and engine map, speed and gear with shift-up / shift-down chevrons, the boost gauge (greyed without a turbo), oil, water, oil pressure and exhaust with their warning colours, the car with each tyre in its temperature's colour and its pressure and brake temperature, fuel, and ten telltales (lights, rain light, hazards, wipers, TC, ABS, ESC, pit limiter, launch control). Two screens: timing (lap, delta, best, TC, ABS, BB, position, lap) and the car (engine brake, diff, battery, air, TC, ABS, ESC, BB, damage). In three sizes, each laid out for its screen: “Apex Evo” (1280 x 400), “Apex Evo 800x480” and “Apex Evo 854x480”. The plugin reads the game's own numbers from its shared memory; type: Inter Display (installed with it; restart SimHub after installing)
- SimHub: the race dashboard for two more screen sizes, each its own dashboard to pick in Dash Studio: “Apex Overlays Race 800x480” and “Apex Overlays Race 854x480” (the revs along the top, a box beside the gear box, the chips in two rows). They follow the same settings; the other full pages stay on the 1280 x 400 one. Install the SimHub plugin again to get them

## 1.9.0

### New features
- SimHub race dashboard: a new main page. Shift lights and a slanted rev bar across the top, both in the car's own range (iRacing's shift-light points for each car: the first light, the last, blinking blue at the shift point), with the scale in thousands to its redline. The gear sits in a slanted box: red when running (SHIFT at the shift point), grey with IGN OFF when the ignition is off, red and blinking when stalled, filled blue with PIT LIMITER on the limiter; a tap on it is the ignition. Revs and speed with it (no thousands commas)
- SimHub race dashboard: the boxes either side show standings, relative (licence and iRating, cars a lap ahead or behind greyed), fuel calculator, track map, incidents (count, how many to the limit, clean laps, the last three with lap and corner), pit strategy (the window, the lap to box, fuel, tyres, time lost, where you rejoin, the pit lane limit), timing, tyres or gaps. Tap a box, or use the hotkeys, to change it
- SimHub race dashboard, track map: the outline is one smooth line coloured by sector (your best purple, the lap under way green), with the start line; each class's leader has a P1 tag in its class colour on the inside of the track, following it round; flags too (a yellow where a car caused one, the meatball, a black flag)
- SimHub race dashboard: along the bottom TC (blue), TC2 (cyan), ABS (yellow), BB (red) and MAP (green), each fading out from its colour; a change flashes the chip, sweeps a line along it and grows the figure for a moment. Then air, track and session time
- SimHub race dashboard: an accent colour of your choice for the lines, title marks, your row in the standings and relative, and the air, track and session chips (Settings → App → SimHub race dashboard)
- SimHub race dashboard: the background lights up for flags and more: chequered, red, black, meatball, yellow, debris, blue, white, green, pit limiter, low fuel. Each can be switched off, given its own colour, a glow round the edges, the whole background or a frame, steady, flashing or pulsing, how strong, for how long, and put higher or lower in the order (Settings → App → SimHub race dashboard)
- SimHub race dashboard, standings and relative: each car's number on a slanted badge in its class colour (the league's class colours from the League builder, where set), the number dark or white to suit; a car with a secondary class (a Rookie Cup, a Pro-Am trophy) has a tab of the same slant in that class's colour at the badge's end. Your row's highlight runs round the badge (and its tab), in your accent colour
- SimHub race dashboard: the iRating each driver would gain or lose if the race finished now (official races; green up, red down). In the relative it sits in the licence badge ("C 1.9k +12", the badge only a little wider so the names keep their room), or on its own where a driver has no licence to show; in the standings, which have no licence badge, it has a column of its own. Long names are cut short ("A. Papadopo…") to stay in their column: how many letters, for the standings and the relative, in Settings → App → SimHub race dashboard (12 and 17 to start with)
- Standings and Relative overlays: a driver with a secondary class (League builder → roster) has a tab in its colour at the end of their car number, slanted with it on the modern look (Secondary class tab on the number, on by default; with the number in the secondary class's colour, the tab is the main class's)
- SimHub race dashboard settings (Settings → App → SimHub race dashboard), laid out by part of the dashboard, each with a line on what it does:
  - Boxes: what each shows, and which views a tap goes through (untick the ones you never want)
  - Along the bottom: what each of the eight chips shows: TC, TC 2, ABS, brake bias, throttle map, fuel mix, air or track temperature, session time left, laps left, lap of the race, laps of fuel, class position, incidents, delta, last or best lap, the time of day, or nothing
  - Revs: the shift lights from the car's own points or set by you (first light and shift point as a share of the redline); where the rev bar starts (0 to 70% of the redline)
  - Standings: the gap to the leader or to the car ahead, last or best lap, how long names are
  - Relative: the licence badge and the iRating change on or off, how long names are
  - Timing: the delta to your best this session, your best ever, or the game's own (the delta chip too)
  - Gear box: the key a tap on it presses (I, iRacing's ignition, to start with; none to switch it off)
  - A button to put them all back as they started
- SimHub: the dashboard's slants, fades and gear box are pictures, smooth at any size. The dashboard's type is now also put where SimHub loads type from (DashFonts); restart SimHub after installing

## 1.8.1

### Improvements
- SimHub race dashboard, main page: the boxes either side now show a view each instead of keys to other pages: standings, relative, map, timing (delta, last, best, predicted), fuel (laps, spare or short, per lap, at the finish, to add), tyres (temperatures, pressures, tread) or gaps (ahead, behind, closing or pulling away, to the leader). A tap on a box shows its next view; hotkeys or wheel buttons can step either box forwards or back (Settings → Hotkeys → SimHub race dashboard, or the ApexOverlays.dashLeftNext... actions in SimHub). Each box keeps its view between sessions. The full pages are a tap away ("ALL PAGES ›"), each with a key to the next page and back to the main one. Install the SimHub plugin again to get it
- SimHub race dashboard: the car's settings (BB, TC, TC2, ABS, MAP, MIX) sit in the middle of the main page, under laps left, as chips each filled in its own colour (BB red, TC blue, TC2 cyan, ABS yellow, MAP purple, MIX green; faded when the car hasn't got it). The same colours on the Drive and Car pages

## 1.8.0

### New features
- SimHub (and other apps): many more numbers, all as ApexOverlays.* properties. The cars ahead and behind in your class (gap, trend, laps to catch, last lap, name, number, position) and where they are on the lap, gaps to the class leader and leader, delta to your session and all-time best and iRacing's, predicted lap, lap times, stint lap; the car: speed, gear, revs and shift point, pedals, steering, G, every setting (brake bias, TC, TC2, ABS, throttle map, fuel mix and more), the engine (running, stalled, limiter, warning lights); each tyre (tread temperatures, pressure, wear, brake, carcass); the track and corner you are in, weather; fuel at the finish, target per lap, this lap's fuel; time and laps left, cars, incidents; the standings of your class, the relative (3 ahead, 3 behind) and the track map (the outline and every car on it). Install the SimHub plugin again (Settings → App → SimHub) to get them
- SimHub: two dashboards, installed with the plugin, 1280 × 400 for a wheel or dash screen (or a phone on its side). The race dashboard looks like a car's dash: black, the gear big in the middle, a few big figures either side with small labels, thin lines between, settings along the bottom; colour only where it means something (shift lights, green or red delta and fuel at the finish, a purple best lap, tyre temperatures cold / right / warm / hot). The pit stop dashboard is big keys that fill green while on. Type: Barlow Condensed (installed with them)
  - "Apex Overlays Pit Stop": set up your iRacing stop with a button for each change (fuel stepper, fuel to the finish, fill up, refuel / auto fuel / tear-off / fast repair toggles, each tyre, all / front / rear, pressure stepper, compound, clear all), what is set (fuel and the tank after the stop, tyres lit, pressures, compound) and what the last press did
  - "Apex Overlays Race": a main page with what you need to drive (shift lights, a revs bar and figure, the gear inside a ring in the engine's colour: green running, grey off, red stalled, amber pit limiter; a tap on it is the ignition; speed, laps left) and a dock either side to jump to any other page; each other page has a key back to the main one. The page shown is kept by the plugin, so wheel buttons can change it too (SimHub actions ApexOverlays.Page.MAIN, .DRIVE..., .Next and .Previous)
    - Drive: the gear big in the middle with speed, delta, last and best lap, position, lap and time left, fuel laps (spare or short), TC / TC2 / ABS / BB / MAP / MIX
    - Relative: three cars ahead of you on track, you, three behind, with position, number, name, licence and iRating, the gap; a car a lap ahead in red, a lap behind in blue, cars in the pits marked
    - Standings: your class, the top of it or the leaders and the cars round you: position, number, name, gap, interval, last lap (class best in purple), stops or PIT; class, cars, strength of field, class best
    - Map: the track with every car in its class colour (dimmed in the pits) and you in white; the corner you are in, how far round the lap, your position, the cars ahead and behind
    - Car: the settings, the engine with ignition and starter, warnings, pedals, speed, revs, steering, G
    - Tyres: each tyre's tread temperatures (cold / right / warm / hot), pressure, tread, brake; compound and conditions
    - Strategy: fuel, fuel at the finish, what to add, stops and the pit window, the next stop as set up

## 1.7.0

### New features
- Pit stop controls: set up your next stop in iRacing without the black box, from hotkeys or wheel buttons (Settings → Hotkeys → Pit stop: fuel / tyres)
  - Fuel: the Fuel calculator's amount to the finish (plus extra laps if you want), add more, add less, fill up, fuel on / off; windscreen tear-off and fast repair on / off; clear everything
  - Tyres: all four, fronts, rears, lefts, rights or each tyre on / off; pressures up and down (the tyres ticked, or all four); next compound
  - What each press did shows on the Pit strategy overlay, and on the Fuel calculator for fuel, with the fuel set for the stop (ticked when it is enough for the finish)
  - Auto fuel on / off (iRacing's own auto fuel, through its chat)
  - How changes reach iRacing: directly (iRacing's pit commands, the default) or through iRacing's chat as pit macros (#fuel 42l), the way a driver would; for chat, iRacing must be the active window
- Wheel and button box buttons as hotkeys: every hotkey has a 🎮 box next to it; click it and press the button. Any wheel, button box or controller Windows knows, read while the game has the focus
- SimHub: Settings → App → SimHub installs an Apex Overlays plugin made for your SimHub. Every Apex Overlays action (show / hide, layouts, the pit stop controls) under SimHub's Controls and events, and the fuel calculator and pit stop numbers as SimHub properties for dashboards
- Other apps on this PC (Stream Deck and the like) can run any action with a web request (`POST http://127.0.0.1:<port>/api/action/<id>`, the list at `/api/actions`) and read the numbers at `/api/external`

### Fixes
- Fuel calculator, races over a set number of laps: it counted one lap too few to go (the lap you are on was taken as done), so the fuel to the finish was a lap short and only the safety margin covered it
- Fuel calculator, pit window with two or more stops to go: it opened after it closed. It now opens once the full tanks left after the next stop reach the finish

## 1.6.3

### Fixes
- Starting Apex Overlays a second time while it runs no longer moves the running copy's log aside (it went on in apex.previous.log) or briefly starts a second copy: the running one just shows its settings
- Pit time: being reset to the pits (or towed, or back from the garage) and sitting in the box no longer shows as a pit stop
- Update check and shared pit stop times: tried again a few minutes later when the network is not up yet (just after Windows starts), and the log says why it failed
- Chequered flag (iRacing timed races): drivers were again shown as finished a lap early. When the clock runs out, iRacing shows the white flag at the leader's next crossing and the race runs one more lap; 1.6.2 took that crossing as the finish. Now the finish is the leader's crossing after the white flag (or after its last lap in a race over a set number of laps), and each driver's first crossing after that

## 1.6.2

### Improvements
- Log file easier to read: each line shows the session and lap it happened on, problems stand out as ERROR and WARN (everything else is "info"), each game session starts with a heading and ends with a list of its problems, and the top says how the last run went (errors, warnings, crashes)
- Settings → App → Logs → View log: the log in the app, problems in colour, "Problems only", and buttons to step through them
- Problems that were logged as normal information (shared pit data not reachable, track map download failed, licence not confirmed) are now warnings

### Fixes
- Chequered flag: a driver shows as finished only once the leader has taken the flag and they cross the line after it. In a timed race the game can show the flag as soon as the clock runs out, which marked drivers finished a lap early
- Pit time in the standings and relative: stops by cars far from yours are now counted. The game drops their pit road flag for a moment during a stop, which split the stop or lost it, so few drivers had a pit time
- Fuel: the lap from the grid or out of the pits (no lap time) no longer counts towards the fuel average. A short first race lap pulled the average down

## 1.6.1

### Changes
- Licence: Apex Overlays is now proprietary software, licensed, not sold (LICENSE.txt, shown when installing). It may not be sold, redistributed or modified, and its source code may not be used elsewhere. Earlier versions keep the licence they were released under
- Downloads and updates come from the public Apex Overlays page, which holds the releases, changelog and licence but no source code. Updates work as before: the app finds them and shows what's new
- The open-source libraries in the app and their licences are installed with it (THIRD_PARTY_LICENSES.txt)
- The app no longer uses Lovely Sim Racing's community track and car data (its licence does not allow it in an app like this one). Instead, all of its own:
  - Track map and corner times: the corners are the turns iRacing's own map numbers, named from the app's own list (Spa, Monza, Silverstone, Brands Hatch, Donington, Suzuka, Road America, Laguna Seca, Mugello, Bathurst, Zandvoort, Snetterton and more; other tracks show turn numbers), with Kemmel, Hangar, Wellington, Conrod and Mountain straights named. Your own corner lists are kept and still come first
  - Pit entry and exit on the track map and the pit lane overlay: learned from the cars driving in and out, as the pit lane overlay already did (after the first cars have pitted)
  - Track map fitted where iRacing's drawing is out of scale (Circuit of the Americas, Mexico City): from your own recorded lap of the track, so after one clean lap there
  - Shift lights: iRacing's own shift-light points for the car (no more per-gear colours from the community list)
  - Short class names (GT3, TCR, LMP2): the app's own rules; one-make cups keep their names
  - Le Mans Ultimate: no corner names or pit lines from the community data; pit lines are learned, and corners can be added under General → Track map & corners
  - The downloaded community files are removed from your PC when the app starts

### Fixes
- Track map: a track iRacing has rebuilt under a new number (Road America, Mid-Ohio and the Milwaukee Mile in 2026 Season 4) showed only the round map until you drove a clean lap. Its earlier version's map is now found by the track and layout names the session gives ("Road America", "Full Course"), not only by its folder name, and shown at once (Road America Full and Bend; Mid-Ohio Full, Chicane and Short; the Milwaukee Mile's oval). Layouts that are new (Road America's Short East and West, the Milwaukee Mile road course) still record from one clean lap until iRacing's own map is found
- Corner names: more tracks (Barcelona, Hockenheim, Red Bull Ring, Road Atlanta, VIR, Donington National, Canadian Tire Motorsport Park)
- Standings and Relative, Pit time: most cars showed none. At tracks whose pit lane starts just before the line (Monza), the lap count and the car's place on the lap can turn over a moment apart, so a car driving into the pits read as jumping a lap and its stop was left out. Cars the game never shows in their pit stall now get their stop too (the longest one after driving in)
- Updates, downloads, track map data and the Layout Market now come from the Overlay-Releases page

## 1.6.0

### New features
- Delta bar: a second line under the main delta, with its own delta, bar and lap time. With an iRacing lap as the main reference it shows the other one (your iRacing best above, your iRacing optimal below, or the other way round); or pick any reference, or none (Reference lap → And a second line with)

### Fixes
- Track map: tracks newer than the app's list of iRacing's maps had no map until you drove a clean lap. That is every track or layout iRacing has added or re-issued since May 2026, including Mid-Ohio, Road America and the Milwaukee Mile, which 2026 Season 4 rebuilt under new track numbers. Now a track missing from the list gets its map from where iRacing keeps it, worked out from the track's number and name (no login). A rebuilt track shows its earlier version's map at once in the meantime (Mid-Ohio Full, Chicane and Short; Road America Full and Bend), until its own map or your own recorded outline replaces it
- Track map: a recorded outline starts wherever you are on track and is done one clean lap later, rather than waiting for the start/finish line first (up to a lap sooner, e.g. on leaving the pits). Still recorded for the few layouts iRacing's own maps cannot give (Monza's combined layouts with the oval, and new layouts not yet on iRacing's site)
- Delta bar: your iRacing lap files were not found when Windows keeps Documents somewhere else (another drive, OneDrive, a name in another language), or when the lap files folder or a track folder is a junction or link. The Documents folder is now read from Windows' own setting, links are followed, and lap files are matched by the car and track written inside them, however their folders are named. What was found, and where it looked, is written to the log
- Delta bar: a new best lap you drove here showed as your reference a lap or two late, and sometimes with the wrong time. iRacing's last lap time still shows the lap before for a while after the line, and when the two were close the new lap was saved with the old one's time. Each lap is now timed from line to line by the app itself, and iRacing's time used only when it agrees
- Standings and Relative, Pit time: a stop could read too short or too long. A jump of a few metres in another car's reported position while it was serviced split the stop, and only the last part was shown; a wait in a queue in the pit lane, the last metres rolling into the box and the first rolling out counted as standing; and a car that started the session in its box (or was towed or reset there) showed all the time it sat there. Now only time stood in the car's own pit stall after driving in counts, from the moment it stopped to the moment it rolled away, and a brief jump in its position no longer splits the stop

## 1.5.9

### New features
- Track map: flags where they happened. A yellow flag where a car is causing a yellow (off track, stopped or crawling), pinned to that spot and gone once it clears; a meatball flag where a car was given the meatball, until the flag is lowered. Each can be turned off, and sized (Track map → Flags)
- Lap races show laps left, not time: the session's time / laps left and the lap counter (Lap 12/20) go by whatever ends the session. iRacing gives most lap races a time cap as well; the app now works out which comes first at racing pace and counts down the laps (the time in timed races, as before)
- Theme: your car on the track map can have a colour of its own (Theme → Colours), apart from the highlight colour used in the standings and relative. A track map can still pick its own in its settings
- Theme: the settings window can have an accent colour of its own (Theme → Settings window), apart from the overlays' accent. Kept when you pick a preset
- Delta bar: your optimal lap, the best time you have driven in each sector on clean laps added up, this session, ever (this car and track) or both (What to show → Optimal lap)
- Delta bar: flashes purple when you beat your best: a personal best, or a session best too (Best lap flash). The new time shows in the bar while it flashes
- League builder rebuilt as Apex Commentator's: your leagues down the side (the one in use marked Active, drivers and classes counted, duplicate ⧉ for a new season, delete), and the league open on tabs: Drivers, Classes, Points and League info, with Teams one click away. Build a league from the session (named as you like), start a blank one, or import one as a new league or in place of one you have. Save, Use in overlays, Copy from… (another league's classes and points) and Export league along the top (changes are also saved as you make them)
- League builder, Drivers: sort by any column (again for Z to A, a third time as added; remembered), add drivers from the session, import a sign-up sheet, and the roster out to a spreadsheet (CSV) and back. A driver's Class can be — (no class): with no 2nd class either, they are left off every overlay (a safety car), unless the league shows them
- League builder, Classes: each class on a card in its colour, with the iRacing classes it takes (GT3, LMP2) by name. A tag in front of a name picks the class it names: (P) Pro, (SP) Semi-Pro, (PA) Pro-Am, (AM) Am, (G) Gold, (S) Silver, (B) Bronze, or the class's own name. The other ways to match (car numbers, customer IDs, names, teams, cars) under More. Apex Commentator league files bring their iRacing classes, — picks and no-class setting across
- Start-up screen: the Apex Overlays logo and start lights (red one by one, then all green, green until the app opens) when the app starts from closed, then the settings window (not when it is opened again from the tray). General → This window → Start-up screen turns it off

### Fixes
- Fuel: a safety car no longer makes the calculator ask for too little fuel in timed races. The laps left were worked out from the leader's last few laps, so after a few laps behind the safety car the race looked laps shorter than it would be once it went green. Laps under a caution or safety car (and through the pits) are now left out of the leader's pace, your lap time and the race length; the race is planned at racing pace, so a caution still out only leaves fuel spare. Caution laps no longer go into the fuel kept for this car and track either. In iRacing and Le Mans Ultimate (its full course yellow and safety car)
- Session: the estimated laps left and race length in timed races leave laps behind the safety car out of the leader's pace too
- Delta bar: the delta jumped at the line, to a gap other than the one it showed just before. It timed your lap with iRacing's lap timer but your best laps by the moment the lap counter turned over, and the two run apart. Both now count from the moment you crossed the line (placed between the two ticks either side of it), so the delta at the line is the gap between your lap and your best
- Colour pickers: picking a colour could do nothing in the desktop app, which hands the picker to Windows. Every colour box (overlay settings, theme, classes, teams) now opens the app's own picker: a colour square, a hue bar, the hex code, the eyedropper, a palette and your recent colours

## 1.5.8

### New features
- Standings and Relative: Driver column shows (Column style): driver names, team names in team races (endurance: iRacing's team events), or team names always. Short or full team names as set for the Team column; a car with no team name keeps its driver's

- Rival (new overlay): one car you are racing. The gap now and whether you are catching it (and in how many laps), a graph of the gap lap by lap, your sectors against theirs, and their last and best laps. Pick your rival under Race control (Rival column) or with the new “Rival: the car ahead” hotkey; with none, the car ahead in your class (or choose the car ahead or behind)
- Sector compare (new overlay): your sectors against the car ahead and the car behind in your class, last lap and this lap as you both complete them, with a row for the whole lap
- Stint planner (new overlay): your stint's time, laps and average, a countdown to your longest stint (amber near it, red past it), who has driven the car and their share in team races (with a fair-share minimum), and the laps, stops and time in the pits left
- Bookmarks: a hotkey (General → Hotkeys → Bookmark this moment) or a button marks a moment; Race control lists them (lap, where, car) and Replay jumps iRacing's replay there, a few seconds before
- Delta: “My fastest lap on iRacing” as the lap to compare with, from iRacing's records for this car and track (with the iRacing login set up). iRacing gives only the time, so where it goes round the lap comes from your own best lap here, or an even pace if you have none
- Delta: your iRacing best now comes from iRacing's own lap files (Documents\iRacing\lapfiles, the .blap iRacing saves for your best lap), no login needed, with your time every 2 m round the lap, so the bar follows that lap exactly. Reloaded when iRacing saves a new best. New “My optimal lap on iRacing” option: iRacing's best sectors joined (the .olap). With no lap file, iRacing's records as before

### Fixes
- Track map: rotation and mirroring set for one track were used on every track. The overlay editor took the track from when it was opened and only while a session was running; otherwise the change went to the default for all tracks. It now always edits the track you are at, or were last at (the one the map shows), follows you when the track changes, and says which track a change is saved for
- Track map: at Circuit of the Americas (and Mexico City) your car ran ahead of itself on the straights, round the next corner while you were still on the straight. iRacing's drawing of those tracks is not to scale along the lap (turn 1 at 8.5% of the drawing, 12% of the real lap). Where the corner data shows a drawing is out (six corners or more, half of them over 1.5% of the lap away), the outline is fitted to where the corners really are; other tracks are left as they are
- Standings and Relative (modern look): a car number chip could grow into a tall block over the rows below. Chips now always stay on one line and inside their row

## 1.5.7

### New features
- Pit strategy (new overlay, iRacing): your next stop as set in the black box. Fuel to add (and the tank after it; what fits when you ask for more), the four tyres, lit when ticked (LF, RF, LR, RR, or NSF, OSF, NSR, OSR), in blue for wets, with the pressures set if you like, the compound, windscreen tear-off, and fast repair with how many you have left of the limit. Repair time still to do shows in the corner. Only what the black box says, nothing worked out

## 1.5.6

### New features
- Pit rejoin (new overlay): if you pitted now, the position you would drop to (class, overall or both) and the cars you would come out between, with gaps. A stop's cost is the pit lane time lost, measured from every car driving through it here (kept per track), plus your stop: your last one, else the middle of your class's, or a time you set. The track map can show a ring where you would come out (Cars → Where you would rejoin after a stop)
- Corner times (new overlay): after each lap, where you gained and lost time against your best (this session or ever), corner by corner with iRacing's turn numbers; each corner counts with the straight after it, so the figures add up to the lap. Every corner in order, or the worst ones first
- Fuel save coach (fuel overlay, on by default): as you drive, this lap against the fuel per lap you can use (the target that skips a stop when saving would, else your average), green under, red over, and what the lap will use at this rate. Judged by how your last clean lap used fuel round the lap, so a straight does not read as overspending

- Pit rejoin times the stop you have set in iRacing's black box: the fuel to add (no more than fits) and the tyres ticked, with how long each takes in your car, learned from your own stops (the fuel level rising while you stand gives the fill rate; the time beyond it, the tyres; and whether the crew does them together or one after the other). Mandatory repairs left are added. The overlay shows the parts ("62 L 24.8 s ‖ 4 tyres 21.5 s")
- Shared stop times (opt-in, off unless you switch it on: General → Racing data → Pit stop times, or the Pit rejoin settings). Each stop you make is sent as six numbers: the car, tyres changed, litres added, how long the fuel took, when it started, and how long you stood. Nothing about you, your session or your track: no name, iRacing ID, key or install ID. With "Use shared stop times" on (only the car's ID is sent), others' stops time a stop in a car you have not stopped in yet; your own stops always come first

### Fixes
- Private qualifying: Le Mans Ultimate's qualifying was always taken to be private, so open qualifying (everyone on track together) also lost the other cars on the relative, track map, radar, spotter, battle box and safety alert. The game does not say which it is, so the app now tells by the cars: in private qualifying the others are not really on track with you and pass straight through each other, which cars never do in open qualifying. Qualifying shows everyone until that is seen (a few times, on track, at the same point of the lap), then leaves the others off for the rest of the session. iRacing still goes by the session: Lone Qualify private, Open Qualify open

## 1.5.5

### New features
- Standings: Always show cars behind you (Layout). The list keeps its number of rows; once you are near the bottom of it, the cars just below the top ones make way so that many cars behind you always show (10 rows, top 3, 3 behind, you 10th: P1–3, then P7–13). 0 keeps the old way (the rows follow you, centred, once you are past the last row)

### Fixes
- Standings and Relative: the Pit time of most other cars showed a second or two instead of their 35–40 s stop. A stop was only counted while iRacing said the car was in its stall and its speed (worked out from its position) was nil; other cars' positions wobble a little while they are serviced, which read as moving and stopped the clock. A car now counts as standing in its box while it stays within 2 m of where it stopped on pit road, the whole stop. Each finished stop is written to the log (car, time stood, time serving a penalty)

## 1.5.4

### New features
- In-Car Setup: every setting you choose shows, in your order, even when the car does not have it or the game gives no value for it: those show a dimmed dash (—) and keep their place. "Settings your car does not have" can hide them again

### Fixes
- Driver inputs: the steering wheel ran off the bottom of the overlay and covered its steering angle when turned. The formula-style wheel is wider than tall, and turned a quarter it is as tall as it is wide; it was sized straight. It is now sized for its turning circle, so it stays inside the overlay and under its angle at any steering angle, and it is fitted to the window with the wheel, speeds and gear stacked too (it had a fixed size there)
- In-Car Setup: brake bias jumped to the setup's value when moved more than 8% from it in the car (Audi RS 3 LMS TCR: 40.3 then 48.3 instead of 39.9). The reading is now used however far it is from the setup's bias

## 1.5.3

### New features
- League builder: classes no longer have a kind (main or secondary). Each driver has a Main class and a 2nd class, both picked in the roster from all the league's classes, so any class can be a main class for some drivers and a 2nd class (a Rookie Cup, a Pro-Am trophy) for others. A driver with no main class picked still gets the first class whose rules match. Leagues made before work as they did: their secondary classes become plain classes, kept as each driver's 2nd class. The sign-up sheet import asks whether the sheet's class column is each driver's main or 2nd class
- Standings: the colour bar by each driver can be switched off (Colour bar by each driver), as on the relative. On both, the bar and the car number take their colour from the main class, the 2nd class or the team

### Fixes
- Relative and standings: with the bar coloured by the 2nd class or the team, drivers without one had no bar at all; they keep their main class colour, as the setting says

## 1.5.2

### New features
- Start lights: a new look. A gantry of five columns, two red lenses and a green one each, every lens a cluster of LEDs behind a hooded visor, with a status strip under it (Apex badge, READY / SET / GO, lights lit). Or a compact strip, one lens per column, for a screen corner (Look). It works as before: the countdown shows on the gantry, the reds come on for ready and set, green or lights out for the go, and for rolling starts amber on the pace laps, flashing on the last one, green when the flag drops. It scales to fit its window
- Race length in timed races now reads "Lap 6/12.89" (was "6-12.89"), and what goes between the two is yours to set (Between the lap and the race length: /, -, "of"…)
- Fuel calculator: Average every lap, clean or not (in the fuel overlay and Strategy → Fuel). Off, as before, only clean laps count; on, pit-lane and caution laps count too. A lap you refuelled on never does, as what it used cannot be measured. It applies at once, to the laps already driven too

- Session details and overlay headers: the incident count is coloured by how close it is to the next limit: green under half way, orange from 50% to 74%, red from 75% (the Data box already did). Past a penalty limit it starts again towards the next one (e.g. after 17x, from 17x towards 25x). The three colours are settings, and it can be switched off
- The Car settings overlay is now called In-Car Setup

### Fixes
- Track map: "Turn numbers" showed corner names at about half the iRacing tracks, whose corner data has names but no numbers. The numbers now come from iRacing's own track map (built into the app for every layout, and taken from the map download), so each corner shows the number iRacing gives it (Spa's Raidillon T3-4, the Bus Stop T18-19), turns the corner data leaves out get a number of their own, and "Turn numbers" shows only numbers. Your own corners in Settings → General keep the numbers you gave them
- Start lights: the countdown was a second behind the timer. It rounded the seconds left up (9.4 s showed 10) where iRacing's timer and the app's own clock cut them down (0:09); it now counts like them, and the first number shows for a whole second
- Driver inputs: the steering wheel no longer runs off the bottom of the overlay. It was sized before the steering angle above it had its first reading, so it ended up too tall; it now sizes itself to the window, and again whenever the angle line or the window changes
- Car settings: the pop-up after a change fills the whole overlay, however big or small: it covers it edge to edge and its text and meter scale up or down to the room there is, so nothing is cut off and a big overlay gets a big read-out

## 1.5.1

### New features
- Lap count in timed races: a new choice, "Lap 6-12.89": the lap you are on, and how long the race is in laps at the leader's pace (laps done plus what the time left allows). It counts up with the laps rather than down, and the length moves as the leader speeds up or slows down. Decimals as set for the estimated laps (headers and the session overlay)
- Standings and Relative: a Pit lap column, the lap each car last came into the pits on (L12)
- Standings and Relative: flags and penalties can go at the end of each row (Flags & penalties: where to show → At the end of each row), as well as next to the name or, for the standings, outside the overlay
- Track map: Hide cars in the pits (Cars). Cars on pit road disappear from the map until they rejoin; your own car always shows
- Safety alert: "Private qualifying: hide other cars" (Behaviour), the same switch as the relative, track map, radar, spotter and battle box: in LMU's online qualifying and iRacing's Lone Qualify it stays quiet
- Safety alert: Warn about: clear dangers only (new default: stopped or crawling cars, and cars stuck off the track) or every car off the track or slowing
- The fuel calculator writes each lap to the log (Open logs): the fuel at the line when the lap began and ended, what it used, whether it counts towards the average (and if not, why), and the average, to check its figures against the game's

### Fixes
- Yellow flags (the safety alert and the yellow marks by drivers) were too eager: a car running wide or through a run-off at speed for a second counted. It now takes 2.5 seconds off the track, or being off it below about 43 km/h (was 1 second, or below 72 km/h)
- Car settings (iRacing): the ABS could show an absurd number and the brake bias stop following changes made in the car. After changing car or session the app could keep reading the settings from where the previous car had them; it now looks them up again with every new session. A value no setting has is left out rather than shown
- Car settings (iRacing): brake bias is read against the setup's bias, whatever scale the car uses (a %, a fraction, hundredths of a %, or an adjustment from the setup), so it follows each click of the adjuster; an adjustment of +0.5 no longer reads as 50%
- Track map: corner numbers were wrong on tracks whose data names its corners (Spa's La Source, Eau Rouge…) rather than numbering them: they were numbered in list order, so Spa's Bus Stop read T15. Those corners now show their name; real turn numbers are kept. Track data is fetched again so the fix applies to tracks already seen
- Manufacturer logos: Ligier shows Ligier Automotive's current logo instead of the old Ligier Automobiles one

## 1.5.0

### New features
- Overlay settings, reorganised (every setting and what it does stays the same, and saved layouts keep working):
  - The same tabs on every overlay, always in this order: Essentials, Content, Layout, Style, Behaviour and Window (a tab with nothing in it for that overlay is left out). The settings that used to be spread over 45 differently named tabs are now sections inside these
  - Essentials: the handful of settings most people change for that overlay, plus Show and Text size, on one page
  - Options sit under the switch that turns them on, indented with a line, instead of appearing elsewhere in the list
  - A section that one switch turns on and off (Shift lights, Corner speeds…) has that switch in its header; switched off, it folds down to the header
  - A chevron on each section folds its options away to save space while leaving it on ("3 settings hidden"); folded sections are remembered per overlay type
  - What you have changed is easy to see: a dot by each changed setting, "1 changed" and Reset section on each section, a count on each tab, and Changed only to list every change on the overlay
  - Search covers every tab of the overlay, with results under "Tab › Section"
  - Click a part of the preview (the gear, the wheel, the speed boxes, a row of the relative, a header…) to open its settings; hovering outlines what you can click
- General, reorganised the same way (every setting and button is still there):
  - Tabs instead of one long page: Essentials (game, units, update rate, the show/hide hotkey, and how updates and your licence stand), Racing data (units, short class names, ratings, private qualifying, game, track map & corners), Performance (the live readings, update rate, this window, monitoring), Hotkeys, VR and App (licence, updates, server, backup, logs)
  - Sections fold away, change dots, counts on tabs and sections, Reset section, Changed only, and a search across every tab that finds buttons too (e.g. "export")
  - Hotkeys: "Set only" shows just the hotkeys you use, and a hotkey used twice is named in a banner at the top
  - VR: "Show overlays in VR" is in the section header; off, the whole tab is one line
  - The live readings are on the Performance tab, so the other tabs are not redrawing graphs; Reset everything sits apart, at the end of Backup

### Fixes
- Incident tracker: "Lap and session time" could not be changed (it shared its name with the Show setting)
- Relative: the colour choice under "Colour bar by each driver" is now called "Bar colour from" instead of repeating the same name

## 1.4.0

### New features
- Driver inputs, new layout: the steering wheel on its own with its angle above it, your speed in a box between the top speed into the last corner and the lowest speed through it, and a big gear, side by side next to the pedals (as on a wheel-and-dash setup). The wheel is sized to the room it has
- Driver inputs: choose the layout under Layout: side by side or stacked, the order of the wheel, speeds and gear, and whether they sit right or left of the pedals
- Driver inputs: the steering wheel is now a formula-style sim wheel (a photo on a see-through background, turning with your steering). Wheel style also offers a drawn round wheel (rim with textured grips, three spokes, a hub with buttons, a top marker) and the old simple outline
- Input trace (Driver inputs and Input graph): faint lines across at 25%, 50% and 75% of input (Trace → Lines at 25%, 50% and 75%)
- Input trace: the steering line now fills the graph at the car's own steering lock rather than your wheel's full range (in iRacing that was often 900°, so the line barely moved). The lock is learned as you drive: the furthest you have turned in this car, at least 90° each way, growing if you turn further and starting again in another car. Or pick your wheel's full range, or a set angle (Trace → Steering fills the graph at)
- Driver inputs: colours for the wheel's top marker, the gear, the speed box and the two corner-speed boxes. The steering angle and corner speeds are now on by default

## 1.3.9

### New features
- "Private qualifying: hide other cars" now works in iRacing too: in Lone Qualify (each driver alone on track, as in official races) the other cars are left off the relative, track map, radar, spotter and battle box, as they already were in Le Mans Ultimate's online qualifying. Open Qualify, with everyone out together, is not affected. The switch is no longer marked LMU only

### Fixes
- "Private qualifying: hide other cars" is now also in the settings of the overlays it affects (Relative → Layout, Track map → Cars, Radar → View, Spotter → Behaviour, Battle box → Cars), not only under General → Display. It is the same switch everywhere: changing it in one place changes it for all

## 1.3.8

### Performance
- Relative, modern look: the gap bar moves in 5% steps and is drawn without re-laying out the row, so the modern look costs the same as the classic one (measured with both overlays running: 13.5% vs 13.9% of a CPU core in the test browser; before this, the bar alone doubled the time spent restyling)

### Fixes
- The hotkey on the Move & resize button (and other main buttons) was a dark box on the red button; it is now in the button's text colour on a light tint

## 1.3.7

### New features
- A modern look for the Relative and Standings (Layout → Look; Classic keeps the old one): positions, numbers, gaps and lap times in Barlow Condensed (or your overlay font), car numbers in slanted chips of their class colour, slanted session badge and PIT tags, class headers as a slanted class chip with a fading line, and your row marked down its left edge in your highlight colour. The iRating, licence and class chips are slanted too; the iRating still fills with the licence colour when the licence column is hidden
- Relative, modern look: a gap bar fills in behind a car as it gets closer to you and turns the "close" colour within a second (or the gap you set), with the gap itself in that colour; an arrow by the gap shows whether it is moving your way (green) or not (red). The bar, its range and both colours are settings (Colours)
- Standings, modern look: a line joins cars within a second (or the gap you set) of the car ahead, with their interval in the same colour (its colour is a setting), and the top three positions in gold, silver and bronze
- Relative and Standings: set the driver column's width (Column style → Set the driver column width); longer names are cut short with …
- Shift lights overlay: the car's rev lights on their own, with the RPM if you want it (under, above or beside the lights). The same lights as in Driver inputs, with all their settings: the car's own pattern and per-gear shift points where known, the light order, number, size, flash speed and colours; the RPM turns the "shift now" colour at the car's shift point
- Choose the monitor your overlays are on: the screen map on the Overlays page lists your monitors with their resolution (and scaling, e.g. Monitor 2 · 1920 × 1080 · 125%); picking one moves every overlay there, each at the same place on the screen and kept inside it. The map shows the monitor they are on
- Little moments in the settings window, each played once when it happens and then still (nothing loops): the lights go out as the game connects; a red-and-white kerb runs in under the page title and the page settles in when you open it; the page you are on lights three sector lights; switches sweep their colour across and light an LED in the knob; the line under the open tab glides to the one you pick; hovering an overlay draws a racing line under it and lights it on the screen map; General's readings roll to their new values like a timing board; a pit board saying SAVED slides in when a change is saved. Slanted main buttons and tags, and a cut corner and accent mark on the panels. Turn them off under General → Display → Animations in this window (Windows' "Animation effects: off" turns them off too)
- A new look for the settings window: the app's own Inter for everything you read and Barlow Condensed for titles, labels and readings, flatter panels, one accent colour and cyan for what is live. Colours still follow your theme
- Sidebar: a connection card at the top (the game, the session type, track, cars and time left, and the game switch), the pages in groups (On screen, Race weekend, App), the version under the name, and a switch at the bottom to show or hide every overlay, with its hotkey. The window opens on Overlays
- Every page has a header: its title, with its main buttons on the right (on Overlays: Layouts, Move & share and Move & resize with its hotkey; on General: Open logs and Back up settings)
- Overlays page: a small map of your screen shows where every overlay sits (click one to open it; switched-off ones are dashed); each overlay in the list shows its type and size and why it may not be on screen (Hidden in pits, In the car only, Races only); the editor shows the overlay's name with what it does under it, the settings search at the end of the tab row, and values in fixed boxes. "When it shows" is one choice (Show: whenever the game is running, not on pit road, only in the car, in the car not on pit road, or always) instead of three switches; it sets the same settings, so overlays behave as before. Showing and hiding every overlay is the switch at the foot of the sidebar
- General page: live readings across the top (app CPU, memory, data out, engine time, each with its last minute as a small graph), then Display and Server on the left and the overlay update rate (three cards to pick from), Licence and Updates on the right; everything else (game, hotkeys, VR, monitoring, logs, corners, backup) below
- The settings window goes to the tray when you drive out of the pits (General → Performance, on by default), so it uses no CPU or memory while you race; your overlays keep running. Opened again from the tray while on track, it stays open until you next leave the pits
- Closing the settings window during a session asks whether to minimise it to the tray instead, as that keeps your overlays and frees what the window uses

### Performance
- The settings window uses far less CPU while open: a pulsing "connected" dot redrew the window 60 times a second, and the General page received your car's data 60 times a second for one button. Measured with a game connected: about 15% of a CPU core down to 1.4% on most pages, General 19% to about 3.5%, Overlays 22% to 12–14% (its live preview). The time left in the sidebar changes once a minute, so it does not redraw the window every second. Blur and gradient effects are gone too
- Minimising to the tray now closes the settings window rather than hiding it: hidden, it still used about 5% of a core and 180 MB of memory; closed, nothing

### Fixes
- The D and W in the tyre circles (Relative and Standings) sit in the middle of the circle with every overlay font; they were a little high or low depending on the font
- The Ray FF1600's class showed an F1 badge in the Standings: its class is called "F1.6" in the car data, and "F1" matched. It now shows the FF1600 badge (so does a class named "Formula 1600")
- Le Mans Ultimate private qualifying: the other drivers (each in their own session) are now also left off the track map, the spotter and the battle box, as they already were off the relative and radar (General → Private qualifying: hide other cars)

## 1.3.6

### New features
- Driver inputs: corner speeds (Corner speeds, off by default). Above your speed, in the brake colour, the top speed going into the last corner, stored when you brake; below it, in the throttle colour, the lowest speed through the corner, stored when you are back on the throttle (dimmed while you are still in the next corner). The brake and throttle levels that mark a corner can be set (10% and 20%); light touches of the brake, the pit lane and spins are not counted
- Standings and relative: header text size (50–250%: the title, session badge and details together) and header height (0 fits the text; taller keeps the text centred), under Header

## 1.3.5

### Improvements
- The log file (General → Open logs) now says what the overlays are doing, so a report can be looked into from the log alone: at start-up which overlays are on and any setting that hides one (hidden in pits, only in the car, races only…) or hotkey for one; each overlay being hidden and why (on pit road, not in the car, no game connected, all overlays hidden…) and shown again; overlays switched on or off, added or removed, and layouts applied; hotkeys pressed; edit mode; overlay windows opened and closed; an overlay's window fitted to almost nothing; an overlay losing its connection to the app; and every 10 minutes a line saying the app is still running and what it is reading

### Fixes
- Standings: no longer shrink to almost nothing (looking as if switched off) for the moments there are no cars to show, such as between sessions or while the game reloads; the last table stays until there are cars again
- Standings, My class only: keeps showing your class while you are in the garage or the menus, or after a reset (it emptied when your car was not on track)

## 1.3.4

### Improvements
- Licence (General page): your key is hidden once it's added, so it isn't on screen while you stream. Press Show to see it

### Fixes
- Licence: Get your key opens the Apex Labs website's key page again (it went to an old address that no longer works)

## 1.3.3

### New features
- Estimated laps for timed sessions: a new header detail, Estimated laps left (~31.7 laps: the time left over your lap time), for the session details, standings and relative, and in the fuel calculator (Extra details) and the virtual energy calculator. Its decimals can be set (1 by default)
- Lap count in timed races can show the estimated length: Lap 12/~43 (the lap the clock runs out on, which the leader finishes), as well as Lap 12/∞ and Lap 12
- Flags & penalties (standings and relative) are set with two choices: where to show them (next to the driver's name, outside the overlay as an extension of it on the standings, or not at all) and on which side (left or right of the name, or the overlay's left or right side). These replace the separate "Flags next to drivers" and "Penalties next to drivers" switches
- Theme: session badge colour (RACE, QUALIFYING, PRACTICE in headers): the accent colour for every session (default), or a colour per session type as before

### Fixes
- Track map: the built-in iRacing map no longer disappears after leaving a session, iRacing disconnecting or joining a new session (a test session, say) at the same track, which asked for a clean lap instead. It is kept for the track and sent again whenever you join it
- Standings: flags and penalties set to show outside the table no longer disappear when the "next to drivers" switches were off
- The PRACTICE and QUALIFYING badges in headers no longer take the Gaining / good and Fastest lap colours unless you choose that (they follow the accent colour)
- Headers no longer show "Lap -1" when the leading car is in the garage
- Monitoring: on Windows, the first CPU reading after opening the Monitoring section or the performance widget showed the app at close to 0%. It now shows the real use from the first reading

## 1.3.2

### New features
- Licence (General page): paste your free Apex Labs key, which you get by signing in with Discord on the Apex Labs website. It is optional during early access, nothing is locked without one, and the same key works in Apex Commentator

## 1.3.1

### New features
- Endurance races: the incident tracker keeps your last 300 incidents instead of 100 once a race over 5 hours is detected (by its time limit, or its laps at your lap time). Only the newest 30 (the most it shows) are sent to the overlay, so its updates stay small
- Fuel calculator: the number of laps in the average can be set in the calculator's own settings (the same setting as Strategy → Fuel), and the average is labelled AVG / LAP
- Fuel calculator: the compact layout can show details under the bar too (Details under the bar): the average, laps to go and the extra details you pick
- Standings: flags and penalties (meatball, black flag, SLOW, DT, S&G…) can sit outside the table, just past the right edge of each driver's row, instead of next to the name (Columns → Flags & penalties)
- Pit time column for the relative and standings (PIT TIME): how long each car stood still in its pit box at its last stop, counting live (in the pit colour) during a stop. A penalty stop is told apart from a service stop: a stop-and-go served under the black flag shows as "S&G 30.0" in red; a stop for fuel, tyres or repairs shows its time; a stop that was both shows the service time marked +P (hover for both). iRacing and Le Mans Ultimate, every car
- Fuel calculator: estimates the race before it starts. In practice, qualifying and on the grid it shows how many laps the race will be (RACE LAPS: exact for a race set by laps, ~ for a timed race, worked out from its time and your lap time), the fuel for all of it with your safety margin (RACE FUEL; hover for what to start with) and the stops it takes starting with a full tank (RACE STOPS). On the grid the whole calculator (laps to go, fuel at the finish, pit window) plans the race. iRacing gives the race length from the start of the event; Le Mans Ultimate only once in the race session, so for its practice and qualifying you can set the race length (minutes or laps) in the calculator's settings or Strategy → Fuel
- Track map: rotation and mirroring (horizontal and vertical) are saved for each track. Set them while in a session and they apply to that track only; other tracks keep their own, or the overlay's setting if they have none

### Improvements
- iRacing track maps show the moment a track loads, with no lap to drive: the official outline of every track layout (421 of them) is now built into the app, so nothing has to be downloaded first (the app still fetches the latest map in the background when it can)
- Le Mans Ultimate track maps draw much sooner when you are alone on track (practice, testing): a fast car's samples are joined up instead of leaving gaps, so one clean lap is enough rather than several
- SOF in overlay headers shows in full below 10,000 (1539, 8320) and as 10.0k, 12.3k… from 10,000 up, the same in every header

### Fixes
- Car settings: brake bias no longer shows as 5500% on cars where iRacing gives it in hundredths (the Audi RS 3 LMS TCR and others); it is read in the right scale on every car and follows the changes you make in the car. On cars whose live value is not a percentage, the bias from the car's setup is shown instead. Values outside a believable range are hidden rather than shown wrong
- Text badges next to drivers have their words centred: SLOW, penalties (DT, S&G 40s, +5s…) and PIT
- The flag markers without text (meatball, black, blue, yellow, chequered, disqualified) are bigger and redrawn as sharp vector flags with a light sheen, crisp at any size or screen scaling
- Flags next to a driver's name no longer have the left edge of their outline cut off
- Le Mans Ultimate no longer flickers between "connected" and "waiting" when it is not running but another program (SimHub, CrewChief…) keeps its shared memory open: the app checks the game is really running before connecting, and waits a few seconds before looking again

## 1.3.0

### New features
- Game switch at the bottom of the sidebar, beside the Apex Labs logo: Auto (whichever game is running), iRacing or LMU, one click from any page. In Auto, the game being read is marked in green
- A fresh install starts with no overlays: add the ones you want (Add overlay) or start from a shared layout (Layout Market). Each new overlay goes to its usual spot on your screen rather than all in one place. Updating keeps your overlays as they are
- Layout Market (new page): browse overlay layouts other drivers have shared, each with a preview image of how it looks in the game (rendered with sample data once it is shared), the game it is for (iRacing or Le Mans Ultimate), the screen resolution it was made at, the sessions it is used in (all, or e.g. only qualifying) and who made it. Filter by game and resolution, search, and add one to your layouts in a click: its positions are fitted to your screen, its sessions are kept where your own layouts do not already have them, and your theme stays as it is. Share your own with Share my layout: choose the game, give your name, and the app makes a share code and opens the share form on GitHub (a free GitHub account), where it is checked and listed automatically within a few minutes. Layouts made with a newer version of the app are shown but wait for you to update
- Overlays fit their windows to their content by default, so nothing is cut off: the height follows what is shown, and the window widens when something would not fit (back to your width when it does). Not for the overlays drawn to fill their window (track map, radar, inputs, input graph, flags, spotter)
- Text size for each overlay (its General tab): 0 keeps the theme's size
- Fuel / energy left column for the relative and standings (FUEL): each car’s fuel, or virtual energy for the cars that race on it (shown in blue), as a % in Le Mans Ultimate; your own fuel in iRacing. Red when under 10%
- Tyre data: show one temperature per tyre instead of three: the core (carcass) temperature in Le Mans Ultimate, or the average across the tyre

### Improvements
- An overlay you delete stays deleted: updates no longer bring back overlay types you removed (each new type is offered once, switched off)
- A tidier, simpler settings window: overlay descriptions, settings and help texts are shorter and plainer (long explanations cut down, e.g. on General, VR, Race control and the League builder); every page and every overlay's settings checked at three window sizes so no text overlaps or is cut off
- Smaller settings windows: the sidebar and overlay list take less room, long overlay names wrap instead of being cut, the column picker shows each column's short code as a tag, and drop-down menus open towards the side with room
- The live preview in each overlay's settings fits the editor and shows the whole overlay (it was cut off on the right in narrower windows)
- Escape closes dialogs (Add overlay, Share a layout, previews)
- Sliders line up, with or without a unit next to them
- The overlay's name at the top of its settings no longer looks greyed out
- "Fit the window to the content" is no longer offered on overlays drawn to fill their window (track map, radar, inputs…), where it did nothing

### Fixes
- Radar: no longer stops drawing with an error ("radius is negative") when its window is very small or hidden for a moment
- The log no longer records the browser's harmless "ResizeObserver loop" note from the track map as an error
- Closing Le Mans Ultimate now hides the overlays, even when another program (SimHub, CrewChief...) keeps its shared memory open; the app checks the game is still running when its data stops
- Switching games: closing one and starting the other (LMU to iRacing or back) now switches to it, instead of staying with the game that was closed. iRacing closing without saying so (a crash) is noticed too
- Le Mans Ultimate’s private qualifying: cars driving in their own qualifying sessions no longer show on the relative and radar as if they were around you. A setting under General turns this off for open qualifying, where everyone is on track together
- Tyre data: temperatures and tread % no longer spill out of their boxes on narrower overlays or with wider fonts; the numbers shrink to fit

## 1.2.0

### New features
- Lap times overlay: your last laps with their sector times, personal bests in green and the class’s fastest lap in purple, the gap to your best, and the best possible lap (your best sectors added up). The lap under way fills in sector by sector, laps through the pit lane are tagged, and in Le Mans Ultimate laps taken away for track limits are struck out
- Virtual energy overlay (Le Mans Ultimate): virtual energy planned like fuel, for the classes that race on it (Hypercar, LMGT3): laps of energy left against laps to go on a bar with the finish marked, energy per lap, what you will have at the flag, how much to add at the stop, the pit window and the hybrid battery. It hides itself in cars without virtual energy and in iRacing
- Radar overlay (Le Mans Ultimate): the cars around you seen from above, exactly where they are, amber when close and red when alongside. It hides itself until a car is near
- Car settings overlay: the settings you change from the wheel (brake bias, ABS, traction control, engine map, fuel mixture, hybrid deploy... whichever your car has, in the order you choose), each on a card coloured by kind with a meter of its steps (brake bias front / rear), and a big pop-up showing the new value and the one before whenever you change one. It can also run as pop-ups only. In Le Mans Ultimate it can show how many steps each setting has
- Tyre data overlay: a card per wheel with the temperatures across the tyre as tall cells (blue when cold, green in the window, amber when hot, red-orange when critical), the pressure, tread left and brake temperature (coloured the same way), and a pill naming the worst problem (e.g. FR INNER 118°, TYRES COLD, RL TREAD 14%). Live in Le Mans Ultimate, which also gives each tyre’s ideal temperature (used for the window) and carcass temperature; iRacing measures tyres only at pit stops, so there it shows your last stop’s readings
- LMU badges: overlays, settings and buttons for Le Mans Ultimate carry a small LMU badge in the settings, including the fuel-added columns in the relative and standings (every car in LMU, only you in iRacing)

### Improvements
- The Spotter is now iRacing only (with an iRacing badge), as the Radar is Le Mans Ultimate only: each is left out of the other game’s overlay list and stays hidden while the other game runs
- Settings → Theme → Sponsored by Us: “the teams and leagues Apex Overlays sponsors” (JWB is a league)

## 1.1.2

### Improvements
- VCR theme: VCR’s new colours, yellow (#E9B949) in place of red, with its new logo on the theme card. Cars a lap ahead are now soft red, so they stand apart from your car’s yellow

## 1.1.1

### New features
- Nimbus Motorsport theme: black, lime green and grey
- Settings → Theme: the team themes (Gassed Up Motorsports, VCR, JWB and Nimbus Motorsport) have a section of their own, Sponsored by Us, and the teams’ cards show their logos (VCR with its full Virtual Circuit Racing logo)

## 1.1.0

### New features
- Secondary classes (League builder), as in the Apex Commentator app: a class running across the main ones, e.g. a Rookie Cup or a Pro-Am trophy. Each class is a main or a secondary one (Kind, or Add secondary class); secondary classes are never picked by rules, but for each driver in the roster’s new 2nd class column, and the driver keeps their main class everywhere. Switching a class’s kind moves its drivers to the other column. Re-importing a league from iRacing keeps them
- Car numbers by secondary class: Number colour → Secondary class in the relative, standings, battle box and safety alert (drivers without one show just the number). The little colour bar by each driver in the relative and standings (Colours → Colour bar by each driver) can show the main class (as before), the secondary class (no bar for drivers without one), the team’s colour (the class colour for a team with no colour) or follow the car number. And a 2nd class column shows each driver’s secondary class
- Sign-up sheets can bring in secondary classes (“The sheet’s classes are: Secondary classes”), and league files from the Apex Commentator app keep their classes’ kind and drivers’ secondary classes
- Team builder (League builder → Team builder), with the features of the Apex Commentator app’s: each team of a league gets a name, a short name (for tight spaces), a colour (optional) and a full and a small logo; drivers are added to and taken out of teams from the team’s card, with a list of who is not in a team. Renaming a team moves its drivers with it. The roster’s Team column suggests the league’s teams
- Teams in more than one league: tick another league under “Also in” to put the team, and its drivers who race there too, in that league as well; changes to the team (name, short name, colour, logos, new drivers) reach it from then on. ✕ takes the team out of that league
- Export and import teams (with their logos and who drives for each), as files either app can read; importing a league file from the Apex Commentator app now brings its teams and logos too
- Import a sign-up sheet (CSV) into a league: iRacing IDs, names, car numbers, teams, team colours, classes and nicknames, with the columns worked out from the headings (and checked before importing). Drivers already on the roster are updated, the rest added; new teams and classes are made
- Car numbers in team colours: Number colour → Team in the relative, standings, battle box and safety alert. Drivers in a team with no colour, or in no team, keep their class colour
- Team logo column in the relative and standings (the full or the small logo), and the Team column can show teams’ short names
- In the Team builder and on the roster, the arrow keys move between the boxes, as in a spreadsheet
- Log file for bug reports: Apex Overlays now writes what it does and every error it meets to apex.log, in the logs folder of its data folder. That covers the game connecting and each session, overlays that fail to open, downloads (Garage 61, track and car data, the LMU forecast), settings that cannot be saved, updates, VR, crashes (with where they happened) and script errors inside the overlays and the settings window. The previous run’s log is kept as apex.previous.log, so the log of a crash survives the restart. Settings → General → Logs opens the folder or copies the log, ready to paste into a report. The same error repeating is written once with a count, so the file stays small

## 1.0.2

### Performance
- Driver inputs and Input graph: the scrolling trace draws only its newest sliver each tick and slides the rest along, instead of redrawing every line in full 60 times a second. It looks the same, for about a third of the drawing work (the Input graph overlay uses around 55% less CPU)
- The iRating pills on the relative and standings no longer blur what is behind them: the blur had to be redrawn by the graphics card for every pill on every update, taking GPU time from the game
- The delta bar, the Garage 61 delta bar and the spotter’s car markers move without re-laying out the overlay on every tick
- Track map: the car dots are updated 30 times a second in Balanced (20 in Light) instead of 60: still smooth, as a car moves well under a pixel between updates, for about a third less work
- Overlays only take the live car data as often as they show it: the start lights look a few times a second until a start, grid or countdown comes up (then every tick, for exact timing), the weather compass 15 times a second, Garage 61 and the data box 20, and overlays set to hide when you are not driving or in the pits check that 10 times a second
- The Light update rate (previously “Fast”) is lighter: relative and safety alert 10 updates a second, standings and battle 5, track map 20, inputs, spotter and pit 30
- The drivers’ names, teams, cars and classes are no longer sent out to the overlays again each time iRacing updates the session info (every few seconds in a race, with each new result), only when one of them changes
- Le Mans Ultimate: the session details are built when the game’s scoring updates (5 times a second) instead of with every telemetry update (60 times a second)
- Monitoring: the readings look for the app’s own processes every 30 seconds (or when an overlay opens) instead of every 5, as listing every process on the PC was itself a small spike every few seconds while the Monitoring numbers were shown

## 1.0.1

### New features
- Fuel added column on the relative and standings: how much fuel each car put in at its last pit stop (FUEL+), and in total this session (FUEL Σ), lit up while the car is filling. In Le Mans Ultimate it shows for every car, as a share of a full tank (LMU tells every car’s fuel level, or virtual energy for the classes that run on it); in iRacing it shows for you, in litres or gallons, as iRacing does not tell other cars’ fuel. Turn the columns on under Columns

### Fixes
- Le Mans Ultimate: the gaps on the relative and standings (gap, interval and the relative’s time to each car) work: they showed 0 for every car
- Le Mans Ultimate: a car crossing the line counts its new lap straight away, so the gaps no longer jump for a moment at the line
- Le Mans Ultimate: gaps work from the first laps of a session, before the game has an estimated lap time for the class (the class’s best lap is used)

## 1.0.0

### Improvements
- VR in Le Mans Ultimate: the overlays show in the headset in LMU as in iRacing, drawn inside the game in OpenXR (with Virtual Desktop, Quest Link, Pimax, SteamVR’s OpenXR…) or as SteamVR overlays, picked automatically. The VR status names the game the overlays are showing in (“Connected to Le Mans Ultimate through OpenXR on Virtual Desktop”)
- Each game keeps its own VR screen layout (distance, size, raise/lower, left/right) along with its own overlays and VR positions, switching with the game; VR on or off and how stay the same for both

## 0.9.9

### New features
- Weather forecast overlay, for iRacing and Le Mans Ultimate: 4 or 5 tiles (you choose), the weather now and then every 15 or 30 minutes or every hour ahead (you choose), as modern cards with a sky icon (sun or moon by the time of day at the track), temperature and chance of rain, glowing blue when rain is likely. Le Mans Ultimate publishes a forecast for each session, read from the game; iRacing does not share its forecast with apps, so there the overlay shows the conditions now and says so. Turn it on under Overlays (it is added switched off)
- Le Mans Ultimate support. Every overlay works in LMU: relative, standings, track map, inputs, fuel, delta bar, start lights (rolling starts), pit lane, spotter, weather and the rest. Apex Overlays reads LMU’s built-in shared memory (turn on “Enable Plugins” in the game’s settings; nothing to install). LMU has no iRating, licences or incident points, so those stay empty
- Le Mans Ultimate track maps are drawn from where the cars actually are: LMU publishes every car’s position, so the map is built from all the cars on track at once (usually within a minute of a busy session, even while you sit in the garage or spectate), exact rather than reckoned from one lap of yours, with the pit lane drawn from cars driving through it, and sector lines from where cars change sector (also used for sector times). It is kept, so the next visit shows it straight away. LMU tracks also come from the shared map library (so a track mapped once is there for everyone: Settings → General → Game → Export my LMU track maps), and get corner names, pit entry and exit from Lovely Sim Racing’s LMU track data, as iRacing tracks do. iRacing’s track maps are unchanged
- Game switch (Settings → General → Game): Automatic switches to whichever game you start, iRacing or Le Mans Ultimate; or pick one to stay with it. The status at the bottom of the settings window names the game being read
- Each game has its own overlays and layouts: positions, sizes, settings and saved layouts made for iRacing stay with iRacing, and Le Mans Ultimate keeps its own. The first time a game is used it starts from a copy of your current setup; the Overlays page says which game’s overlays you are editing, and can copy the other game’s over

## 0.9.8

### Performance
- Less CPU and fewer periodic spikes. The relative, standings, safety alert and battle box no longer resend every driver’s name, team, car, class and licence many times a second: those details are sent once (and again only when they change), so the relative sends about a third of the data it did and the standings two thirds. The relative only sends as many cars as your relative overlays show. The overlays create far less garbage to clean up (the clean-ups were the spikes): the track map draws the track and its sector colours once and reuses them instead of redrawing them every frame, and the timing tables stop re-reading their text, colours and flags on every update
- With VR switched on but SteamVR not running, the app no longer starts up SteamVR’s client every 5 seconds just to find it is not there (a CPU spike every few seconds): it first checks whether SteamVR is running
- The Monitoring readings (Settings → General and the performance widget) no longer read the CPU and memory of every program on the PC each second, only Apex Overlays’ own, so watching the numbers no longer adds to them

### Improvements
- VR: overlays have their own positions in VR. While they show in the headset, moving or resizing them (in Edit mode or with the position boxes) only changes where they are in VR; your screen layout stays exactly as it was and comes back when you leave VR. Settings → General → VR can reset the VR positions to the screen layout, and each overlay can go back to its screen position in VR on its own
- Driver inputs: engine RPM can be shown in large bold figures under the shift lights (Elements → RPM, off by default). It turns the shift lights’ “shift now” colour and glows at the car’s shift point
- Driver inputs: the steering angle can be shown above the steering wheel, in degrees with L or R (Elements → Steering angle, off by default)

## 0.9.7

### Fixes
- Pit lane overlay: being put on the grid for the race start no longer flashes “TURN OFF PIT LIMITER”. Moving from the pit box to the grid is not driving out of the pit lane; only crossing the exit line under your own power counts
- Taskbar icon: Windows could keep showing the old icon (on a pinned taskbar shortcut especially) after updating. The installer now tells Windows to refresh its icons, and has the app’s icon itself

## 0.9.6

### New features
- Start lights overlay: five realistic start-light housings (LED lamps behind glass lenses, with a visor and glow) that appear only for the race start. First a countdown as a warning that the race is about to start (“RACE STARTS IN 10, 9, …”, from 10 seconds by default; it can be turned off), then “GET READY” with the lights dark while the grid forms, then red lights, all five red when set, and green (or lights out, if you prefer) for the go, after which it disappears. Rolling starts (where iRacing shows no lights) get their own sequence: amber lights with “ROLLING START” on the pace laps, pulsing with “1 LAP TO GREEN” on the last one, and green “GO” when the green flag drops (it can be turned off, and the amber colour changed). Updated 60 times a second, so the lights change on the same frame as in the sim. The lights have no background, so nothing else shows on screen. Choose 3 to 5 lights, the colours, and whether the wording is shown. Turn it on under Overlays (it is added switched off)
- Apex Overlays is now a tool by Apex Labs: a new app icon (taskbar, tray, installer and browser tabs), the Apex Labs logo in the settings window and the update pop-up (light or dark lettering to suit your theme), and Apex Labs as the publisher in Windows

### Improvements
- Relative and standings: when the licence column is hidden, each iRating pill takes the colour of the driver’s licence (A blue, B green, C yellow, D orange, R red, Pro black), so you can still see licences at a glance. On by default; switch it off under Column style
- Data box, Incidents: shows the incident limits still ahead of you after your count (“9x / 10x / 20x”, then “10x / 20x” once the first is reached), from the session’s penalty and disqualification limits. Your count is green up to half way to the next limit, orange to three quarters, then red, starting again from each limit reached, and it blinks a few times whenever you reach one. The Incidents session field lists the limits the same way
- Theme → “Keep overlay sizes when changing font” (on by default): each font’s letters are sized to take the room the standard font’s do, and lines keep the standard spacing, so overlays, rows and columns stay exactly the same size whatever font you choose (as in Apex Commentator)
- Track map: the pit lane, drawn beside the track as on iRacing’s map (official maps; 407 of 421 layouts have one). It can be turned off or recoloured under Track
- Update pop-up: when you are a few versions behind, it now lists what is new in every version since yours (newest first, each under its version number), not only the latest one. The Updates card on the General page does the same

### Fixes
- Relative and standings: the IR and Driver column titles are centred over their columns (IR looked right-aligned), and the iRating pills are centred under theirs
- Delta bar: it could count down to zero over the lap. iRacing’s lap timer still shows the previous lap’s time for a moment after the line, and the recorded reference lap took that as its time for most of the lap. Laps are now timed from the moment the lap begins, and broken reference laps saved before are thrown away (the next clean lap replaces them). The bar also ignores that moment just after the line
- Overlays with a see-through background no longer have a light outline round them: the outline and the header strip fade with the background
- Track state: “Carry over” now shows the actual state it carries over (the last state iRacing named in an earlier session of the event)
- Manufacturer logos no longer have a white glow round them. They now use Apex Commentator’s versions, made for dark overlays (light lettering for Audi, Toyota, Nissan, McLaren, Porsche, Volkswagen and others), so they need no outline. The optional plate behind them is now dark, for light themes or a see-through overlay over bright scenery

### Removed
- Garage 61, for now, until the integration is ready: its settings page, its overlay and the Garage 61 reference laps of the delta bar (which now compares with your best this session or your all-time best). Your Garage 61 settings are kept for when it comes back

## 0.9.5

### New features
- Theme → Overlay font: pick the font every overlay uses from a list, or type any installed font under Custom. The settings window keeps its own font. A font you had typed in before stays as Custom
- 20 fonts come with the app, so they work on any PC without installing anything: Barlow Condensed, Rajdhani, Oswald, Titillium Web, Chakra Petch, Saira Semi Condensed, Roboto Condensed, Exo 2, Inter, Montserrat, Teko, Kanit, Orbitron, Sora, Space Grotesk, Archivo Narrow, Big Shoulders Display, IBM Plex Sans Condensed, Fira Sans Condensed and Antonio. Plus Standard (Segoe UI) and Bahnschrift Condensed from Windows

### Removed
- Fuel calculator: its own font option. It now follows Theme → Overlay font (choose Bahnschrift Condensed there for the previous look)

## 0.9.4

### New features
- Fuel calculator: a new design. Laps of fuel left in large figures, a segmented bar with a line at the finish, per lap, laps to go and fuel at the finish, and a status pill: cyan “Makes the finish”, amber “Marginal” (under half a lap spare, adjustable) or red “Pit · add 4.7 L”. The colours can be changed. A compact mode shows just the laps, the bar and the fuel at the finish. Last lap, stops and pit window show underneath, and every other figure (usual here, max per lap, needed to finish, target and save per lap, laps per tank, per hour, history) can be added in the same style
- Track state: how much rubber is down (Clean, Low usage, Moderately high usage…, as iRacing reports it) as a new session detail. Pick it in the Session info overlay’s fields, in the relative and standings headers, in the data box, or as a readout in the weather overlay (off until you turn it on)

## 0.9.3

### New features
- League builder: “Import league file” also takes a league exported from the commentator app: its classes and colours, every driver (car number, class, nickname, team), the points system and bonuses, and the championship so far, worked out from the rounds’ results (per class or overall, with multipliers, adjustments, dropped rounds and penalties). Importing a league you already have (same iRacing league ID) offers to update it

### Improvements
- League builder: the championship standings are shown per class when points are scored per class

### Fixes
- League builder: a file that is not a league export now says so instead of doing nothing

### Removed
- League builder: the “Import a league from iRacing” section (it needed an iRacing API login most people cannot get). Use “Import league file” or “Create from current session” instead

## 0.9.2

### New features
- Virtual Desktop support without SteamVR: with Virtual Desktop’s own OpenXR runtime (VDXR) on a Quest, the overlays now show inside iRacing in OpenXR mode
- New VR mode “Automatic”, now the default: it draws inside iRacing whenever iRacing runs in OpenXR mode (Virtual Desktop, Quest Link, Pimax, Varjo, SteamVR…), and otherwise uses SteamVR overlays while SteamVR runs. Settings saved with the old default (SteamVR) switch to Automatic once; “OpenXR only” and “SteamVR overlays only” are still there
- The VR status now says when the overlays are showing inside iRacing and on which runtime (for example “Virtual Desktop (VDXR)”), or why they are not
- Track map: choose your own colour for your car’s dot (Cars → turn off “Your car: use the theme’s highlight colour”)
- Track map: iRacing’s official map for every track and layout (424 of them), straight away, with no iRacing login and no lap to record first. Tracks added to iRacing later are found automatically

### Improvements
- A refreshed, modern look for the settings window, laid out exactly as before: icons in the sidebar, rounded cards with soft shadows, a pill highlight for the page you are on, and a pulsing dot when iRacing is connected
- Smoother buttons, drop-downs, text boxes and switches, with hover effects and a clear focus ring for keyboard use
- The overlay settings tabs are now a segmented bar, the overlay list has card-style rows, and the settings search box has a search icon
- Pop-up menus and windows fade in, with the page behind blurred
- Works with every colour theme, light ones included

### Fixes
- OpenXR: if a runtime ever refuses the overlays, iRacing’s own frame is now sent unchanged instead of being lost, and the overlays try again a few seconds later; the reason shows in the VR status
- OpenXR: overlay rotations are kept exact, as strict runtimes such as Virtual Desktop’s require
- Track map: official maps now come out right on tracks iRacing draws differently: Monza, Suzuka and Oran Park (drawn as a thin filled shape, which doubled the lap), 40 newer maps such as Adelaide, Navarra, Sachsenring, Cadwell Park and Sonoma (start/finish line in the wrong place), and maps whose corner names contain numbers or whose two-digit turn numbers are drawn digit by digit (Monza’s Lesmos, Algarve, Cadwell Park). Mount Washington runs from its start line to its finish
- Track map: the direction of travel now follows iRacing’s turn numbers first (Spa’s classic pits layout ran the wrong way)
- Track map: outlines recorded from your laps came out mirrored (the Charlotte Roval ran clockwise). They are now recorded the right way round, and ones you recorded before, plus the shared library’s, are turned round automatically
- Track map: if iRacing’s map server does not answer, a copy of the same map is used, and a failed download is retried instead of giving up for the session
- On narrow windows, the unit after a slider (such as “px” for the font size) no longer spills past the edge of its box

## 0.9.1

### Improvements
- VR with OpenXR: works with NextLevelXR and other OpenXR layers. The overlays are now drawn in Direct3D 12 sessions as well as Direct3D 11 (NextLevelXR supports both), and the overlay images are shared in a way both can open. If the overlays do not show or get cropped with another layer, the VR card explains how to change the order of the layers

## 0.9.0

### New features
- **VR with OpenXR, no SteamVR needed**: General → VR → How → "OpenXR, inside iRacing". Your overlays are drawn inside iRacing's own OpenXR VR (Quest Link, Virtual Desktop, Pimax, Varjo, WMR and other OpenXR runtimes), with the same per-overlay VR placement (fixed in the car or following your head, as on your screen or where you set). The first time, Windows asks for permission to register Apex Overlays' OpenXR layer; restart iRacing after turning it on. "Recentre VR" places the overlays fixed in the car from where your head is

### Improvements
- Overlay settings only show what applies: options that depend on another choice appear when it is made and hide when it is not (for example the VR custom position only with "Where I set below", a custom header title only with "Custom text", shift-light options only with shift lights on, the delta bar's team only with "one of my teams"). Searching still finds every setting
- Relative and standings: column styling (flag style, manufacturer logos, class badges, iRating gain/loss, out-lap label, PIT tag…) has its own "Column style" tab, and only lists the options for columns you show
- VR: move the whole screen layout left or right (General → VR → "Screen layout: move left / right"), alongside raise / lower
- VR: each overlay's rotation (turn, tilt and a new roll) now works however it is placed, including "as on my screen", in SteamVR and OpenXR

## 0.8.0

### New features
- **VR (SteamVR)**: General → VR shows your overlays in the headset, looking and updating exactly as on your screen. Each overlay's new VR tab chooses whether it shows in VR, whether it is fixed in the car or follows your head, and where it goes: as on your screen (your monitor's layout on an imaginary screen in front of you, whose distance, size and height you set) or at a position, angle and size you set, with its own opacity. A "Recentre VR" hotkey resets the seated position. Needs SteamVR running; OpenXR without SteamVR comes later
- **Input graph overlay**: the scrolling throttle / brake / clutch trace on its own, so you can place and size it anywhere. Switch off "Input trace graph" in Driver inputs to split it from the pedal bars, wheel, gear and speed. It has the same trace options and colours, and is added (switched off) to existing setups

## 0.7.2

### New features
- **Remove Driver Class in Name** (League builder → Drivers): for leagues that put the class in front of names, such as “(P) Max Power” or “(PA) Max Power”. Tick it and the brackets and what is in them come out, the space in front goes, and the display name is filled with the driver's full name, so the overlays show “Max Power”. A nickname of the driver's own is kept (without a tag), drivers added later are cleaned up too, and drivers not on the roster show without the tag as well

### Fixes
- Standings as a single overall list: only overall P1 is the leader. Gap and interval are measured to the overall leader and the car ahead overall (they were per class, so every class leader showed "Leader"), and the list's header says Overall instead of showing a class badge

## 0.7.1

### New features
- **SLOW badge**: drivers serving a slow-down penalty get an orange SLOW badge next to their name in the standings, relative and safety alert. Hover it to see how long they have been slowing and roughly how much time they have given up
- **Possible overtake** (safety alert): when a car just ahead (3 s by default) is serving a slow-down, the alert shows it with how long it has been slowing, the time it has given up so far and its speed against yours. iRacing does not say how long a slow-down lasts, so the app measures the time given up from the car's own pace

### Improvements
- Standings list every driver in the session in practice, qualifying and the race, also those still in the garage or loading in (shown dimmed with OUT)
- Relative and standings: column titles are centred over their columns, numbers and times are centred under them, and the spacing between columns is tighter and even
- Manufacturer logos sit straight on the overlay (no white box), with a thin light outline so dark logos stay visible; the white background is still an option under Columns
- The Flags overlay calls iRacing's furled black flag what it is used for now: SLOW DOWN

### Fixes
- Yellow flags: cutting a chicane or running over the kerbs (Monza's turn 5, for example) no longer counts as causing a yellow. A car has to stay off track for over a second, or be slow off the track
- Dragging columns to reorder them works in the app on Windows (it showed a "not allowed" cursor)
- Manufacturer logos: the standings and relative could get stuck showing short names (BMW, CHE, MCL) instead of the logos. Each logo is now found in one request (your own image in the logos folder first, then the built-in one) and is tried again if it ever fails to load

## 0.7.0

### New features
- **Safety alert overlay**: stays hidden until something needs your attention
  - **Yellow and meatball ahead**: a car up to 10 s ahead (you choose how far) that is stopped, slow, off track or rejoining, or carrying the meatball, shows the waving yellow or meatball flag (the same flags as in the standings) with the driver (number, country, licence, iRating), their car, position, how far ahead they are in seconds and metres, and their speed. It disappears once you have passed them
  - **Faster class behind**: a car of a faster class closing on you shows its class, car, driver, the gap in seconds and metres, how much faster a lap it is and roughly when it will reach you
- **Delta bar overlay**: your live delta to a reference lap, with a bar (grows right when you are faster, left when slower), your predicted lap time and a gaining / losing arrow. Compare with:
  - your best lap this session
  - your all-time best: the fastest of the laps recorded by Apex Overlays (saved for every car and track) and your Garage 61 best
  - the fastest lap in one of your Garage 61 teams (pick the team), or in all your teams
  - the fastest lap on Garage 61 that you can see
  - until the chosen lap is available it can use your best this session
- **Fast update rate** (General → Performance): overlays update 20–30 times a second instead of up to 60, for the least CPU. Telemetry is still read 60 times a second

### Improvements
- The safety alert and delta bar have their own show / hide hotkeys (General → Hotkeys) and are added, switched off, to existing setups
- Layouts: overlays a saved layout does not have come along switched off when you switch to it, so every overlay's hotkey works in every layout

### Fixes
- "Fit the window width to the columns" only appears for overlays that have columns (relative and standings), not for the track map and others

## 0.6.0

### New features
- **Saved layouts**: save the overlays you have as a named layout (Race, Qualifying, Streaming…), set up others, and switch between them from Overlays → Layouts. Each layout remembers its own overlays, positions and settings
- **Session layouts**: tick P, Q, W or R next to a saved layout and it is switched to automatically when a Practice, Qualifying, Warmup or Race session starts
- **Share layouts**: export a saved layout to a file (⇩) and send it to other drivers; they import it as a new saved layout of their own, with its session types and, if they want, its colour theme
- **More hotkeys** (General → Hotkeys): next layout, one per saved layout, and one per overlay to show or hide it — all blank until you set them. Click a box (it shows Recording…), press the keys and it is saved straight away; a hotkey used twice is flagged
- **Monitoring** (General): live CPU and memory use of Apex Overlays and its overlay windows (with a one-minute CPU graph), your PC's CPU, data sent to the overlays, telemetry rate, engine time per update, windows open and uptime
- **Performance monitor overlay**: a small on-screen widget with the readings you pick and order; CPU turns amber or red above a level you choose
- **Flag abbreviations** (League builder → Drivers): every flag code the Flag box accepts, with the flag and country name — searchable, click a row to copy the code

### Improvements
- General is now the first page in the settings window
- Hotkeys apply straight away, no restart needed
- The update pop-up shows what's new grouped into new features, improvements and fixes

### Fixes
- iRating pill: the gain/loss (green ▲ / red ▼) now sits inside the pill with the rating

## 0.5.8

- iRating is shown in a soft frosted pill, with the estimated race gain (green ▲) or loss (red ▼) right next to it instead of in a separate column; switch it off with "iRating gain/loss next to iRating" in the Columns tab
- Columns: drag columns to rearrange them, or drag a hidden column into place (the ▲▼ buttons still work)
- Settings: long drop-down options no longer squash the setting's name (e.g. the overlay update rate under General)
- Closing the settings window now asks whether to close the overlays too or keep them running (from the tray icon), with "don't ask again"; the choice can be changed under General → When I close this window

## 0.5.7

- Shared track map library: tracks other drivers have recorded get their outline straight away, no clean lap needed (Road Atlanta, Brands Hatch, Virginia International Raceway and Charlotte Motor Speedway to start with). Your own recording always takes priority
- iRacing's official track maps: the list used to share them is now written as soon as the app starts (for when iRacing reopens API access)

## 0.5.6

- Track map: iRacing's official track maps no longer need the iRacing login — the app downloads the list of maps published with Apex Overlays, so every track has its real outline straight away instead of waiting for a clean lap (tracks missing from the list are still recorded from your driving)
- Overlay settings redesigned: each overlay's settings are split into tabs (What to show, Layout, Columns, Colours, Size & visibility…), with a search box, a live preview at the top and a ↺ button to put any setting back to its default; tabs with changed settings are marked
- Columns: the columns you show are listed in order (move or remove them), the others are one click away to add
- Overlay list: switch overlays on and off right in the list; "Add overlay" shows every overlay with what it does; moving all overlays and sharing layouts are in one "Layout & sharing" menu
- Faster: timing tables are sent at a sensible rate instead of 60 times a second (standings 10/s, relative 20/s, fuel and session 4/s; inputs, track map and spotter stay at 60/s) — about 70% less data, and the standings window uses about a fifth of the CPU it did; *General → Performance → Overlay update rate* switches back to everything 60 times a second
- Faster: overlays only read the newest update of each kind per screen refresh, skip drawing while hidden, and no longer receive the 60/s input data unless they need it; the settings window only receives live race data on the pages that show it

## 0.5.5

- New Pit lane overlay: a BRAKE sign and the distance to the pit entry line on the way in; your speed and a pit limiter light in the lane (solid green on, flashing red off); WAIT and a flashing GO in your box; the distance to the pit exit line; and a flashing "turn off pit limiter" once you cross it. It only appears when you head for the pits and hides 5 s after you leave
- New Incident tracker overlay: each incident with its likely type (off track, loss of control, wall, car contact), the points, who you made contact with, your total against the limit, and a replay button that jumps the iRacing replay to the moment (clickable while a replay is playing)
- Inputs: while ABS is working, the brake trace (thicker line and filled area) and the brake bar change to the ABS colour
- New Spotter overlay: left and right bars that only appear when a car is alongside you, showing where it overlaps your car; red when three wide or two cars on one side
- Garage 61: live delta to your Garage 61 best lap or your team's fastest lap, with sector deltas, using the lap's telemetry (downloaded once and cached)
- Garage 61: choose which laps are searched (all time, this season, this and last season, last 90/30/7 days); all time by default
- Garage 61: optionally only compare with laps driven in similar conditions (track temperature within a range, and the same dry or wet track)
- Garage 61: the team leaderboard shows the gap to the fastest lap, and the settings page tells you if your token is missing the driving data permission
- League class badges: Pro and Semi-Pro (also Semi Pro, SemiPro, Professional)
- League classes are matched by their name only: a league class with no matching badge shows its name instead of the badge of the cars in it (Pro and Semi Pro classes of GT3 cars showed the GT3 badge)

## 0.5.4

- League class badges: Gold, Silver, Bronze, Am and Pro-Am, coloured to match the league class colour; Amateur, Amatuer and Amz show as AM, Pro Am / ProAm / Pro-Amateur as PRO-AM
- Wide class badges are scaled to fit the class column instead of being cut off
- Shift lights: blank spots in a car's light bar no longer show as lights that are always on (Mercedes-AMG GT3 and GT4, BMW M4 GT3, Audi R8, McLaren 720S, Lamborghini Huracán, Acura NSX, Aston Martin Vantage GT4, Corvette C8.R and BMW M8 GTE, Mercedes W12/W13, Mustang GT4, Porsche 992 Cup); checked against all 84 cars in Lovely Car Data

## 0.5.3

- Fuel calculator remembers what each car uses at each track: in practice (or any session) it shows the usual consumption per lap, lap time and laps counted from earlier sessions, and plans with it until you've driven a clean lap
- Standings and other auto-sized overlays resize again after the app restarts or reconnects
- Team themes: Gassed Up Motorsports, VCR and JWB
- Standings class headers show just the class badge when there is one (the class name still shows for classes without a badge; the old badge-and-name look is an option)
- Shift lights are back to each car's own lights and shift points (the extra blue shift-point lights from 0.5.2 are gone), with a new light pattern option: as the car has it, left to right, right to left, outside in, or inside out

## 0.5.2

- Track map: iRacing's official track map outline, downloaded with your iRacing login (League builder → Import from iRacing), so the full circuit shows straight away; the outline recorded from your driving is still used without a login, or if you prefer it
- Class badges for 52 iRacing classes (GT3, LMP2, TCR, GTP, MX-5, oval and dirt classes…), coloured to match each class's colour in the session, in the standings class headers and the class column
- Shift lights finish with blue shift-point lights at the ideal shift RPM (in the middle for centre-out patterns), and only flash once you go past it
- Flags overlay: the writing on every flag is now readable (yellow, white and LED-style flags)
- iRating gain/loss estimate counts the whole field from the start, so it no longer shows large negative numbers while drivers are still loading in
- Before the start, the standings show the qualifying grid, including drivers who haven't loaded in yet; the grid is remembered if the app restarts

## 0.5.1

- Update pop-up: when a new version is out, Apex Overlays offers it at start-up — update now, remind me tomorrow or in a week, or skip that version
- Gaps in the relative, standings and battle box no longer jump when a car crosses the start/finish line
- League builder follows the session: a league is used only in sessions with its iRacing league ID (or always, if you choose)
- Shift lights in the driver inputs overlay, with per-gear shift points from Lovely Car Data
- Track map: corner names for more tracks, pit entry/exit markers and optional straight names
- Short class names (TCR, GT3, LMP2…), class logos in the standings, built-in manufacturer logos
- Flags for every country and territory, and a globe for the Global flair
- Column lists show each column's title (e.g. "— PTS")

## 0.5.0

- Track map sector colours (purple / green / yellow), driver input percentages, readable text on bright theme colours
- Spectated-car compass, D/W tyre badges, PIT tag next to names, auto-fit width, move all overlays together, overlay sharing

## 0.4.0

- Flags, weather and data box overlays, battle box modes, auto-fit height, timed-race laps (x/∞), in-app updates
- Driver flags and penalty box, race control page
