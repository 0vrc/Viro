# Tweaks

<!-- Written by `cargo test -p viro-core` from crates/viro-core/src/catalog. Do not edit. -->

VIRO offers 158 tweaks. Each one can be undone, and undo returns the exact value
that was there before VIRO.

## Windows

### Game Mode

`gaming.game-mode`, Recommended, Low risk

Lets Windows favour the game you are playing over background work. While a game is in front, Windows holds back driver installs, restart prompts and some background work. Windows turns this on by default.

- **Benefit.** Steadier frame times when something else is busy. Little change on an idle PC.
- **Downside.** Background work such as streaming or rendering can slow down while you play.
- **Choices.** Off, On. The Windows default is On. VIRO recommends On.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Gaming, Game Mode.
- **Writes.**
  - `HKCU\Software\Microsoft\GameBar\AutoGameModeEnabled`

### Game Bar recording

`gaming.game-recording`, Recommended, Low risk

Controls whether Game Bar can record clips and take screenshots. Turns off the capture part of Game Bar. Recording tools from NVIDIA, AMD or OBS are not affected.

- **Benefit.** Removes the recorder's cost in games if it was running.
- **Downside.** Game Bar can no longer record or take screenshots.
- **Choices.** Off, On. The Windows default is On. VIRO recommends Off.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Gaming, Captures, Record what happened.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\GameDVR\AppCaptureEnabled`
  - `HKCU\System\GameConfigStore\GameDVR_Enabled`

### Optimizations for windowed games

`gaming.windowed-games`, Recommended, Low risk

Gives DirectX 10 and 11 games in a window the faster path that full screen uses. Moves older windowed and borderless games to the modern flip presentation model.

- **Benefit.** Lower latency in windowed DirectX 10 and 11 games. DirectX 12 games already work this way.
- **Downside.** A few older games can show visual glitches. Turn it off for those games in Windows Settings.
- **Choices.** Off, Windows decides, On. The Windows default is Windows decides. VIRO recommends On.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, System, Display, Graphics, Optimizations for windowed games.
- **Writes.**
  - `HKCU\Software\Microsoft\DirectX\UserGpuPreferences\DirectXUserGlobalSettings [SwapEffectUpgradeEnable]`

### Variable refresh rate

`gaming.variable-refresh`, Optional, Low risk

Lets full-screen DirectX 11 games that lack support use a G-Sync or FreeSync display. Adds variable refresh to games that do not offer it themselves. It does nothing on a display without G-Sync, FreeSync or Adaptive-Sync.

- **Benefit.** Less tearing and stutter on a supported display.
- **Downside.** Some games or displays can flicker.
- **Choices.** Off, On. The Windows default is Off.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, System, Display, Graphics, Variable refresh rate.
- **Writes.**
  - `HKCU\Software\Microsoft\DirectX\UserGpuPreferences\DirectXUserGlobalSettings [VRROptimizeEnable]`

### Auto HDR

`gaming.auto-hdr`, Optional, Low risk

Adds HDR to DirectX 11 and 12 games made for standard displays. It does nothing unless the display supports HDR and HDR is on.

- **Benefit.** Brighter highlights and more colour on an HDR display.
- **Downside.** A small graphics cost, and some games look wrong with it.
- **Choices.** Off, On. The Windows default is Off.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, System, Display, Graphics, Auto HDR.
- **Writes.**
  - `HKCU\Software\Microsoft\DirectX\UserGpuPreferences\DirectXUserGlobalSettings [AutoHDREnable]`

### Hardware-accelerated GPU scheduling

`gaming.gpu-scheduling`, Optional, Moderate risk

Moves the job of queuing graphics work from the processor to the graphics card. The driver chooses the default. NVIDIA frame generation needs this on.

- **Benefit.** Can lower latency when the processor is the limit. Results differ between games.
- **Downside.** Uses a little more video memory. A few older drivers were less stable with it.
- **Choices.** Off, Driver decides, On. The Windows default is Driver decides.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Settings, System, Display, Graphics, Hardware-accelerated GPU scheduling.
- **Writes.**
  - `HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers\HwSchMode`

### Controller button opens Game Bar

`gaming.controller-button`, Optional, Low risk

Controls whether the Xbox button on a controller opens Game Bar. Useful to turn off when Steam or a game uses the same button.

- **Benefit.** Stops Game Bar from opening over a game by accident.
- **Downside.** You need the keyboard, Windows key and G, to open Game Bar.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Gaming, Game Bar.
- **Writes.**
  - `HKCU\Software\Microsoft\GameBar\UseNexusForGameBarEnabled`

### Power plan

`power.plan`, Optional, Low risk

Chooses the Windows power plan. High performance keeps the processor at a high clock and stops parking its cores. Many newer PCs only include Balanced.

- **Benefit.** Can smooth frame times on a desktop. Modern processors already boost quickly on Balanced.
- **Downside.** More power, heat and fan noise, even when idle.
- **Choices.** Balanced, High performance. The Windows default is Balanced.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** The same switch is in Windows: Control Panel, Power Options.
- **Writes.**
  - `Active power plan`

### Power mode while plugged in

`power.mode`, Optional, Low risk

Chooses how strongly Windows favours speed over saving energy. The same choice as Settings, System, Power. It works on top of the power plan and does not change battery use.

- **Benefit.** Higher sustained clocks, mostly on laptops.
- **Downside.** More heat and fan noise while plugged in.
- **Choices.** Efficiency, Balanced, Performance. The Windows default is Balanced.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/win32/api/powrprof/nf-powrprof-powersetuserconfiguredacpowermode).
- **Writes.**
  - `Power mode while plugged in`

### Core parking while plugged in

`power.core-parking`, Advanced, Moderate risk

Keeps processor cores awake instead of letting idle ones sleep. Sets the minimum share of unparked cores to 100% in the current power plan. On processors with two kinds of core, this covers the efficient ones.

- **Benefit.** Can reduce small stutters when a game suddenly needs more cores.
- **Downside.** More power and heat, which can lower the top speed of the busiest cores.
- **Choices.** Plan default, Never park. The Windows default is Plan default.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows-hardware/customize/power-settings/static-configuration-options-for-core-parking).
- **Writes.**
  - `Power setting 54533251-82be-4824-96c1-47b60b740d00 0cc5b647-c1df-4637-891a-dec35c318583`

### Processor energy preference while plugged in

`power.energy-preference`, Advanced, Low risk

Tells the processor to favour speed over saving energy. Sets the energy performance preference hint to 0 in the current power plan. The processor still decides its own clock speed.

- **Benefit.** The processor raises its clock sooner.
- **Downside.** More power and heat during light use.
- **Choices.** Plan default, Favour speed. The Windows default is Plan default.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows-hardware/customize/power-settings/options-for-perf-state-engine-perfenergypreference).
- **Writes.**
  - `Power setting 54533251-82be-4824-96c1-47b60b740d00 36687f9e-e3a5-4dbf-b1dc-15eb381c6863`

### Minimum processor speed while plugged in

`power.minimum-state`, Advanced, Low risk

Stops the processor from lowering its clock when it is idle. Sets the minimum processor state to 100% in the current power plan.

- **Benefit.** Can remove a short delay when a light game suddenly needs speed.
- **Downside.** More power, heat and noise at all times. Little gain on recent processors.
- **Choices.** Plan default, Always full speed. The Windows default is Plan default.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows-hardware/customize/power-settings/options-for-perf-state-engine-minperformance).
- **Writes.**
  - `Power setting 54533251-82be-4824-96c1-47b60b740d00 893dee8e-2bef-41e0-89c6-b55d0929964c`

### Processor boost while plugged in

`power.boost`, Advanced, Low risk

Turns the processor's boost clock off, for a cooler and quieter PC. Boost raises the clock above the base speed for short periods. Turning it off lowers performance on purpose.

- **Benefit.** Much less heat and noise on laptops that overheat.
- **Downside.** Lower FPS in most games.
- **Choices.** Off, Plan default. The Windows default is Plan default.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows-hardware/customize/power-settings/options-for-perf-state-engine-perfboostmode).
- **Writes.**
  - `Power setting 54533251-82be-4824-96c1-47b60b740d00 be337238-0d82-4146-a960-4f3749d470c7`

### PCI Express power saving while plugged in

`power.pci-express`, Optional, Low risk

Keeps the link to the graphics card and drives fully awake. Turns off link state power management in the current power plan.

- **Benefit.** Avoids a tiny wake-up delay, and can fix some device dropouts.
- **Downside.** Slightly more power when idle.
- **Choices.** Off, Plan default. The Windows default is Plan default.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows-hardware/customize/power-settings/pci-express-settings-link-state-power-management).
- **Writes.**
  - `Power setting 501a4d13-42af-4429-9fd1-a8218c268e20 ee12f906-d277-404b-b6da-e5fa1a576df5`

### USB selective suspend while plugged in

`power.usb-suspend`, Optional, Low risk

Stops Windows from putting idle USB devices to sleep. Turns off selective suspend in the current power plan.

- **Benefit.** Can fix a mouse, headset or controller that drops out or wakes slowly.
- **Downside.** Slightly more power when idle. No gain if your devices already work well.
- **Choices.** Off, Plan default. The Windows default is Plan default.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows-hardware/drivers/usbcon/usb-selective-suspend).
- **Writes.**
  - `Power setting 2a737441-1930-4402-8d77-b2bebba308a3 48e6b7a6-50f5-4782-a5d4-53bb8f07e226`

### Fast startup

`power.fast-startup`, Optional, Low risk

Controls whether Shut down saves part of Windows to disk for a quicker start. With fast startup on, only Restart gives Windows and its drivers a completely fresh start.

- **Benefit.** Turning it off gives a clean start every time, which can clear driver problems.
- **Downside.** The PC takes a little longer to start.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** The same switch is in Windows: Control Panel, Power Options, Choose what the power buttons do.
- **Writes.**
  - `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power\HiberbootEnabled`

### Enhance pointer precision

`input.pointer-acceleration`, Optional, Low risk

Controls whether moving the mouse faster also moves the pointer further. This is mouse acceleration. Games that read the mouse directly ignore it.

- **Benefit.** With it off, the same hand movement always gives the same pointer movement.
- **Downside.** The pointer feels different on the desktop until you get used to it, most of all on a touchpad.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfow).
- **Writes.**
  - `Pointer thresholds and acceleration`

### Sticky, Filter and Toggle Keys shortcuts

`input.accessibility-shortcuts`, Recommended, Low risk

Stops repeated Shift or Num Lock presses from opening a pop-up. Only the keyboard shortcuts change. The features stay available in Settings, Accessibility, Keyboard.

- **Benefit.** Holding or tapping Shift in a game no longer drops you to the desktop.
- **Downside.** People who use these features must turn them on in Settings.
- **Choices.** Off, On. The Windows default is On. VIRO recommends Off.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfow).
- **Writes.**
  - `Sticky Keys shortcut`
  - `Filter Keys shortcut`
  - `Toggle Keys shortcut`

### Keyboard repeat delay

`input.keyboard-delay`, Optional, Low risk

Sets how long a key must be held before it starts repeating. Steps of about a quarter of a second. This affects typing and menus, not how quickly a key press registers.

- **Benefit.** Held keys repeat sooner in text and menus.
- **Downside.** Letters can repeat by accident if you press keys slowly.
- **Choices.** Shortest, Short, Long, Longest. The Windows default is Short.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfow).
- **Writes.**
  - `Keyboard repeat delay`

### Animation effects

`interface.animations`, Optional, Low risk

Controls the fades and slides when windows, menus and lists open. Windows and many apps check this switch before they animate, VIRO included.

- **Benefit.** Windows feels quicker because nothing waits for an animation.
- **Downside.** Windows looks more abrupt.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfow).
- **Writes.**
  - `Animation effects`

### Menu delay

`interface.menu-delay`, Optional, Low risk

Sets how long Windows waits before opening a submenu. Windows waits 400 milliseconds by default. Only classic menus use this.

- **Benefit.** Submenus in classic menus open sooner.
- **Downside.** Submenus can open by accident as the pointer passes over them.
- **Choices.** 100 ms, 200 ms, 400 ms. The Windows default is 400 ms.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfow).
- **Writes.**
  - `Menu delay in milliseconds`

### DNS provider

`network.dns`, Optional, Moderate risk

Chooses who turns website names into addresses for the connection in use. Sets the IPv4 DNS servers of the active connection. IPv6 keeps using the servers from your router.

- **Benefit.** Can make sites and game stores start loading sooner. It does not change ping inside a game.
- **Downside.** The provider sees the names you look up. Some work, school and hotel networks need their own DNS.
- **Choices.** Automatic, Cloudflare, Google, Quad9. The Windows default is Automatic.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Network and internet, adapter properties, DNS server assignment.
- **Writes.**
  - `DNS servers`

### Energy-Efficient Ethernet

`network.energy-efficient-ethernet`, Optional, Low risk

Stops the wired network adapter from sleeping between packets. Changes the standard *EEE property of the network adapter in use.

- **Benefit.** Can fix short dropouts and latency spikes with some routers and switches.
- **Downside.** Slightly more power. No gain if your connection is already stable.
- **Choices.** Off, Driver default. The Windows default is Driver default.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows-hardware/drivers/network/standardized-inf-keywords-for-power-management).
- **Writes.**
  - `Network adapter property *EEE`

### Interrupt moderation

`network.interrupt-moderation`, Advanced, Moderate risk

Makes the network adapter report each packet at once instead of in groups. Changes the standard *InterruptModeration property of the network adapter in use.

- **Benefit.** Can save a fraction of a millisecond per packet.
- **Downside.** More processor time during downloads, which can lower FPS on slower processors.
- **Choices.** Off, Driver default. The Windows default is Driver default.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows-hardware/drivers/network/interrupt-moderation).
- **Writes.**
  - `Network adapter property *InterruptModeration`

### File name extensions

`interface.file-extensions`, Optional, Low risk

Shows or hides endings such as .exe and .txt in File Explorer. Windows hides the endings of known file types by default.

- **Benefit.** You can tell a real document from a program that only looks like one.
- **Downside.** Renaming a file can change its ending by accident.
- **Choices.** Hide, Show. The Windows default is Hide.
- **Applies to.** Your account only. Takes effect after Explorer restarts.
- **Evidence.** The same switch is in Windows: File Explorer, View, Show, File name extensions.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\HideFileExt`

### Hidden files

`interface.hidden-files`, Optional, Low risk

Shows or hides hidden files and folders in File Explorer. Protected system files stay hidden either way.

- **Benefit.** You can reach folders such as AppData without typing their path.
- **Downside.** More clutter, and some hidden files should not be deleted.
- **Choices.** Hide, Show. The Windows default is Hide.
- **Applies to.** Your account only. Takes effect after Explorer restarts.
- **Evidence.** The same switch is in Windows: File Explorer, View, Show, Hidden items.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\Hidden`

### File Explorer opens to

`interface.explorer-start`, Optional, Low risk

Chooses what File Explorer shows first. Home lists recent and pinned files. This PC lists drives.

- **Benefit.** Opens where you usually begin.
- **Downside.** Recent files are one click further away with This PC.
- **Choices.** Home, This PC. The Windows default is Home.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: File Explorer, Options, General, Open File Explorer to.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\LaunchTo`

### Taskbar alignment

`interface.taskbar-alignment`, Optional, Low risk

Places Start and taskbar icons on the left or in the centre. The Windows 11 default is the centre.

- **Benefit.** Start stays in the same corner however many apps are open.
- **Downside.** None beyond personal taste.
- **Choices.** Left, Centre. The Windows default is Centre.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Personalization, Taskbar, Taskbar behaviors.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarAl`

### Taskbar search

`interface.taskbar-search`, Optional, Low risk

Chooses how much room search takes on the taskbar. Search still opens when you press the Windows key and type.

- **Benefit.** More room for open apps.
- **Downside.** No visible search button when hidden.
- **Choices.** Hidden, Icon, Box. The Windows default is Box.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Personalization, Taskbar, Search.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Search\SearchboxTaskbarMode`

### Task View button

`interface.task-view`, Optional, Low risk

Shows or hides the Task View button on the taskbar. The Windows key and Tab still open Task View.

- **Benefit.** One less icon on the taskbar.
- **Downside.** No visible button for virtual desktops.
- **Choices.** Hide, Show. The Windows default is Show.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Personalization, Taskbar, Task view.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\ShowTaskViewButton`

### Transparency effects

`interface.transparency`, Optional, Low risk

Turns the see-through look of the taskbar, Start and windows on or off. Games in full screen do not draw these effects.

- **Benefit.** Slightly less graphics work on the desktop, and clearer text.
- **Downside.** Windows looks flatter.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Personalization, Colors, Transparency effects.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\EnableTransparency`

### End task on the taskbar

`interface.end-task`, Optional, Low risk

Adds End task to the menu when you right-click an app on the taskbar. It closes a frozen game or app without opening Task Manager.

- **Benefit.** A faster way out of a frozen game.
- **Downside.** Unsaved work in that app is lost.
- **Choices.** Off, On. The Windows default is Off.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, System, For developers, End Task.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings\TaskbarEndTask`

### Snap layouts on hover

`interface.snap-layouts`, Optional, Low risk

Controls the layout menu that appears over a window's maximize button. Dragging windows to the edges still works.

- **Benefit.** No pop-up when you reach for maximize.
- **Downside.** You need the Windows key and Z to see the layouts.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, System, Multitasking, Snap windows.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\EnableSnapAssistFlyout`

### Windows colour mode

`interface.dark-mode`, Optional, Low risk

Chooses light or dark for the taskbar, Start and apps that follow Windows. Sets both halves of the Windows setting, the one for Windows and the one for apps.

- **Benefit.** Less glare at night, and less power on OLED screens.
- **Downside.** Some older apps stay light.
- **Choices.** Light, Dark. The Windows default is Light.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Personalization, Colors, Choose your mode.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\AppsUseLightTheme`
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\SystemUsesLightTheme`

### Start menu layout

`interface.start-layout`, Optional, Low risk

Chooses how Start divides its space between pinned apps and recommendations. Newer Start menus that show every app on one page can ignore this.

- **Benefit.** More pins adds a row for your own apps.
- **Downside.** Fewer recent files in Start.
- **Choices.** More pins, Default, More recent. The Windows default is Default.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Personalization, Start, Layout.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\Start_Layout`

### Taskbar buttons

`interface.taskbar-labels`, Optional, Low risk

Chooses when windows of one app share a taskbar button. Never also shows the window title next to the icon.

- **Benefit.** You reach the right window with one click.
- **Downside.** Labels take more room on the taskbar.
- **Choices.** Combine, When full, Never. The Windows default is Combine.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Personalization, Taskbar, Combine taskbar buttons and hide labels.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarGlomLevel`

### Seconds in the taskbar clock

`interface.clock-seconds`, Optional, Low risk

Shows or hides seconds in the taskbar clock. Windows itself warns that this uses more power.

- **Benefit.** You can time things to the second.
- **Downside.** The clock redraws every second, which costs a little battery.
- **Choices.** Hide, Show. The Windows default is Hide.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Personalization, Taskbar, Show seconds in system tray clock.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\ShowSecondsInSystemClock`

### Compact view in File Explorer

`interface.compact-view`, Optional, Low risk

Reduces the space between files in File Explorer. Windows 11 spaces rows for touch screens by default.

- **Benefit.** More files fit on the screen.
- **Downside.** Rows are harder to hit by touch.
- **Choices.** Off, On. The Windows default is Off.
- **Applies to.** Your account only. Takes effect after Explorer restarts.
- **Evidence.** The same switch is in Windows: File Explorer, View, Compact view.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\UseCompactMode`

### Recent files in File Explorer

`interface.explorer-history`, Optional, Low risk

Shows or hides recent files and frequent folders on the first page of File Explorer. The files themselves stay where they are.

- **Benefit.** File Explorer opens without a list of what you worked on.
- **Downside.** You must browse to recent files yourself.
- **Choices.** Hide, Show. The Windows default is Show.
- **Applies to.** Your account only. Takes effect after Explorer restarts.
- **Evidence.** The same switch is in Windows: File Explorer, Options, General, Privacy.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\ShowRecent`
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\ShowFrequent`

### Snap suggestions

`interface.snap-suggestions`, Optional, Low risk

Controls whether Windows offers other windows after you snap one. Snapping itself keeps working.

- **Benefit.** The window you snapped keeps the focus.
- **Downside.** You must snap the second window yourself.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, System, Multitasking, Snap windows, When I snap a window, suggest what I can snap next to it.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\SnapAssist`

### Title bar window shake

`interface.title-bar-shake`, Optional, Low risk

Controls whether shaking a window minimizes all the others. Windows 11 turns this off by default. Windows 10 had it on.

- **Benefit.** A quick way to clear the desktop.
- **Downside.** Moving a window quickly can minimize everything by accident.
- **Choices.** Off, On. The Windows default is Off.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, System, Multitasking, Title bar window shake.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\DisallowShaking`

### Scroll bars

`interface.scrollbars`, Optional, Low risk

Chooses whether scroll bars in Windows apps shrink when you do not use them. Affects Settings and other modern apps. Games and browsers draw their own.

- **Benefit.** Full scroll bars are easier to see and grab.
- **Downside.** They take slightly more room.
- **Choices.** Shrink, Always show. The Windows default is Shrink.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Accessibility, Visual effects, Always show scrollbars.
- **Writes.**
  - `HKCU\Control Panel\Accessibility\DynamicScrollbars`

### Advertising ID

`privacy.advertising-id`, Recommended, Low risk

Controls the ID that apps can use to follow you for ads. Each account has one ID that Store apps can read.

- **Benefit.** Apps can no longer link your activity through this ID.
- **Downside.** Ads still appear. They are less personal.
- **Choices.** Off, On. The Windows default is On. VIRO recommends Off.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Privacy and security, General, Let apps show me personalized ads by using my advertising ID.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo\Enabled`

### Tailored experiences

`privacy.tailored-experiences`, Recommended, Low risk

Controls whether Microsoft uses your diagnostic data for tips and offers. This does not change how much data Windows sends.

- **Benefit.** Your diagnostic data is not used to personalise suggestions.
- **Downside.** Tips are more general.
- **Choices.** Off, On. The Windows default is On. VIRO recommends Off.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Privacy and security, Tailored experiences.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Privacy\TailoredExperiencesWithDiagnosticDataEnabled`

### Suggested content in Settings

`privacy.suggested-content`, Recommended, Low risk

Controls suggestions and offers inside the Settings app. Covers the three content feeds that Settings shows.

- **Benefit.** Settings shows only settings.
- **Downside.** You do not see new features that Microsoft promotes there.
- **Choices.** Off, On. The Windows default is On. VIRO recommends Off.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Privacy and security, Show me suggested content in the Settings app.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager\SubscribedContent-338393Enabled`
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager\SubscribedContent-353694Enabled`
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager\SubscribedContent-353696Enabled`

### Tips and suggestions

`privacy.tips`, Recommended, Low risk

Controls notifications with tips while you use Windows. Security and update notifications are not affected.

- **Benefit.** Fewer interruptions.
- **Downside.** You miss tips about new features.
- **Choices.** Off, On. The Windows default is On. VIRO recommends Off.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, System, Notifications, Get tips and suggestions when using Windows.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager\SubscribedContent-338389Enabled`

### Promotions in Start

`privacy.start-recommendations`, Recommended, Low risk

Controls tips, shortcuts and new app suggestions in the Start menu. Recent files and apps stay in the Recommended area.

- **Benefit.** Start no longer promotes apps.
- **Downside.** None for most people.
- **Choices.** Off, On. The Windows default is On. VIRO recommends Off.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Personalization, Start, Show recommendations for tips, shortcuts, new apps, and more.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\Start_IrisRecommendations`

### App launch tracking

`privacy.app-launch-tracking`, Optional, Low risk

Controls whether Windows counts the apps you open to improve Start and search. The count stays on this PC.

- **Benefit.** Windows keeps no list of the apps you use most.
- **Downside.** Start and search no longer put your most used apps first.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Privacy and security, General, Let Windows improve Start and search results by tracking app launches.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\Start_TrackProgs`

### Feedback requests

`privacy.feedback-requests`, Optional, Low risk

Controls whether Windows asks for your feedback. Sets the feedback frequency to Never.

- **Benefit.** No feedback pop-ups.
- **Downside.** None for most people.
- **Choices.** Never, Automatic. The Windows default is Automatic.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Privacy and security, Diagnostics and feedback, Feedback frequency.
- **Writes.**
  - `HKCU\Software\Microsoft\Siuf\Rules\NumberOfSIUFInPeriod`

### Customer experience tasks

`privacy.improvement-tasks`, Advanced, Low risk

Turns two scheduled tasks that collect usage data on or off. They belong to the Customer Experience Improvement Program.

- **Benefit.** Two fewer background tasks.
- **Downside.** None for most people.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/privacy/manage-connections-from-windows-operating-system-components-to-microsoft-services).
- **Writes.**
  - `Scheduled task \Microsoft\Windows\Customer Experience Improvement Program\Consolidator`
  - `Scheduled task \Microsoft\Windows\Customer Experience Improvement Program\UsbCeip`

### Offers in File Explorer

`privacy.explorer-offers`, Recommended, Low risk

Controls messages from OneDrive and other sync providers inside File Explorer. Windows calls these sync provider notifications. Most of them promote OneDrive or Microsoft 365.

- **Benefit.** File Explorer shows only your files.
- **Downside.** You also miss real notices from a sync provider.
- **Choices.** Off, On. The Windows default is On. VIRO recommends Off.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: File Explorer, Options, View, Show sync provider notifications.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\ShowSyncProviderNotifications`

### Reminders to finish setup

`privacy.setup-suggestions`, Recommended, Low risk

Controls the full-screen page that asks you to finish setting up this PC. It offers Microsoft 365, OneDrive and Edge after some updates.

- **Benefit.** Windows goes straight to the desktop after an update.
- **Downside.** None for most people.
- **Choices.** Off, On. The Windows default is On. VIRO recommends Off.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, System, Notifications, Suggest ways to get the most out of Windows.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\UserProfileEngagement\ScoobeSystemSettingEnabled`

### Welcome pages after updates

`privacy.welcome-pages`, Recommended, Low risk

Controls the pages that show what is new after an update. Updates install the same way.

- **Benefit.** No extra page after an update.
- **Downside.** You do not see what changed.
- **Choices.** Off, On. The Windows default is On. VIRO recommends Off.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, System, Notifications, Show the Windows welcome experience.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager\SubscribedContent-310093Enabled`

### Tips on the lock screen

`privacy.lock-screen-tips`, Recommended, Low risk

Controls fun facts and tips over your lock screen picture. Applies when the lock screen shows a picture or a slideshow. Windows spotlight keeps its own text.

- **Benefit.** Your picture has no text on it.
- **Downside.** None for most people.
- **Choices.** Off, On. The Windows default is On. VIRO recommends Off.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Personalization, Lock screen, Get fun facts, tips, tricks, and more.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager\RotatingLockScreenOverlayEnabled`
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager\SubscribedContent-338387Enabled`

### Account notices in Start

`privacy.start-account-notices`, Optional, Low risk

Controls notices about your Microsoft account in the Start menu. These ask you to back up files or finish your account.

- **Benefit.** No badge on your account picture.
- **Downside.** You can miss a real problem with your account.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Personalization, Start, Show account-related notifications.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\Start_AccountNotifications`

### Recently opened items

`privacy.recent-items`, Optional, Low risk

Controls whether Start, jump lists and File Explorer list the files you opened. Turning it off can also clear the list. Undo turns the list back on, but cannot bring its old contents back.

- **Benefit.** Nobody sees your recent files by opening a menu.
- **Downside.** Right-clicking an app on the taskbar no longer offers its recent files.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Personalization, Start, Show recommended files in Start, recent files in File Explorer, and items in Jump Lists.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\Start_TrackDocs`

### Search highlights

`privacy.search-highlights`, Recommended, Low risk

Controls the daily pictures and articles in the search box and search page. Windows downloads new ones each day.

- **Benefit.** Search opens without news or adverts.
- **Downside.** None for most people.
- **Choices.** Off, On. The Windows default is On. VIRO recommends Off.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Privacy and security, Search permissions, Show search highlights.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\SearchSettings\IsDynamicSearchBoxEnabled`

### Cloud results in Windows Search

`privacy.cloud-search`, Optional, Low risk

Controls whether Windows Search includes your OneDrive, Outlook and work files online. Covers both personal and work or school accounts.

- **Benefit.** What you type in search is not sent to look through your accounts.
- **Downside.** You only find files that are on this PC.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Privacy and security, Search permissions, Cloud content search.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\SearchSettings\IsMSACloudSearchEnabled`
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\SearchSettings\IsAADCloudSearchEnabled`

### Search history on this PC

`privacy.search-history`, Optional, Low risk

Controls whether Windows remembers what you searched for. The history stays on this PC.

- **Benefit.** No list of earlier searches.
- **Downside.** Windows no longer suggests your earlier searches.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Privacy and security, Search permissions, Search history on this device.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\SearchSettings\IsDeviceSearchHistoryEnabled`

### Language list for websites

`privacy.language-list`, Optional, Low risk

Controls whether websites can read the languages you set in Windows. Sites use it to choose a language for you.

- **Benefit.** One less detail that sites can use to recognise you.
- **Downside.** Some sites open in English instead of your language.
- **Choices.** Blocked, Allowed. The Windows default is Allowed.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Settings, Privacy and security, General, Let websites show me locally relevant content by accessing my language list.
- **Writes.**
  - `HKCU\Control Panel\International\User Profile\HttpAcceptLanguageOptOut`

### Hard disk sleep

`power.disk-timeout`, Optional, Low risk

Stops hard disks from switching off while the PC is in use and plugged in. Solid state drives have no motor, so nothing changes for them.

- **Benefit.** No pause of several seconds when a game reads from a sleeping hard disk.
- **Downside.** A hard disk uses more power and makes noise all the time.
- **Choices.** Never sleep, Plan default. The Windows default is Plan default.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** The same switch is in Windows: Control Panel, Power Options, Advanced settings, Hard disk.
- **Writes.**
  - `Power setting 0012ee47-9041-4b5d-9b77-535fba8b1442 6738e2c4-e8a5-4a42-b16a-e040e769756e`

### SATA link power saving

`power.sata-link`, Advanced, Low risk

Keeps the link to SATA drives at full power while plugged in. Windows hides this setting. NVMe drives do not use it.

- **Benefit.** SATA drives answer without waking the link first.
- **Downside.** Slightly more power use.
- **Choices.** Off, Plan default. The Windows default is Plan default.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows-hardware/customize/power-settings/disk-settings).
- **Writes.**
  - `Power setting 0012ee47-9041-4b5d-9b77-535fba8b1442 0b2d69d7-a2a1-449c-9680-f91c70521c60`

### Wake timers

`power.wake-timers`, Optional, Low risk

Stops scheduled tasks from waking the PC while plugged in. Windows Update uses wake timers to install updates at night.

- **Benefit.** The PC stays asleep until you wake it.
- **Downside.** Updates and backups wait until you use the PC again.
- **Choices.** Off, Plan default. The Windows default is Plan default.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** The same switch is in Windows: Control Panel, Power Options, Advanced settings, Sleep, Allow wake timers.
- **Writes.**
  - `Power setting 238c9fa8-0aad-41ed-83f4-97be242c8f20 bd3b718a-0680-4d9d-8ab2-e1d2b4ac806d`

### Hibernation

`power.hibernation`, Advanced, Moderate risk

Turns hibernation and its file on drive C on or off. The file hiberfil.sys takes a large share of your memory size in disk space. Fast startup needs it too.

- **Benefit.** Frees several gigabytes on drive C.
- **Downside.** No hibernate and no fast startup. A laptop that runs empty while asleep loses unsaved work.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/troubleshoot/windows-client/setup-upgrade-and-drivers/disable-and-re-enable-hibernation).
- **Writes.**
  - `Hibernation file`

### Flow control

`network.flow-control`, Advanced, Low risk

Stops the network adapter from obeying pause requests from the router or switch. Changes the standard *FlowControl property of the network adapter in use.

- **Benefit.** One busy device can no longer pause your traffic through the same switch.
- **Downside.** Large transfers can lose packets and slow down on a busy network.
- **Choices.** Off, Driver default. The Windows default is Driver default.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows-hardware/drivers/network/enumeration-keywords).
- **Writes.**
  - `Network adapter property *FlowControl`

### Receive segment coalescing

`network.segment-coalescing`, Advanced, Low risk

Stops the network adapter from joining several TCP packets into one before Windows sees them. Changes *RscIPv4 and *RscIPv6 on the network adapter in use. Games that use UDP do not change.

- **Benefit.** TCP packets reach the game without waiting for the next one.
- **Downside.** More processor time during fast downloads.
- **Choices.** Off, Driver default. The Windows default is Driver default.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows-hardware/drivers/network/standardized-inf-keywords-for-rsc).
- **Writes.**
  - `Network adapter property *RscIPv4`
  - `Network adapter property *RscIPv6`

### Wi-Fi packet coalescing

`network.packet-coalescing`, Optional, Low risk

Stops the adapter from holding back broadcast packets to save power. Changes the standard *PacketCoalescing property. Mostly found on Wi-Fi adapters.

- **Benefit.** Finding games and devices on your own network can be quicker.
- **Downside.** Slightly more power use on battery.
- **Choices.** Off, Driver default. The Windows default is Driver default.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows-hardware/drivers/network/standardized-inf-keywords-for-packet-coalescing).
- **Writes.**
  - `Network adapter property *PacketCoalescing`

### Large send offload

`network.send-offload`, Advanced, Low risk

Makes Windows cut large transfers into packets instead of the network adapter. Changes *LsoV2IPv4 and *LsoV2IPv6 on the network adapter in use.

- **Benefit.** Can fix slow or broken uploads with a faulty adapter driver.
- **Downside.** More processor time during uploads. No gain if uploads already work.
- **Choices.** Off, Driver default. The Windows default is Driver default.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows-hardware/drivers/network/using-registry-values-to-enable-and-disable-task-offloading).
- **Writes.**
  - `Network adapter property *LsoV2IPv4`
  - `Network adapter property *LsoV2IPv6`

### Wake on network traffic

`network.wake`, Optional, Low risk

Stops network traffic from waking this PC from sleep. Changes *WakeOnMagicPacket and *WakeOnPattern on the network adapter in use.

- **Benefit.** The PC stays asleep until you wake it.
- **Downside.** You cannot start this PC from another device.
- **Choices.** Off, Driver default. The Windows default is Driver default.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows-hardware/drivers/network/standardized-inf-keywords-for-power-management).
- **Writes.**
  - `Network adapter property *WakeOnMagicPacket`
  - `Network adapter property *WakeOnPattern`

### Restart after a blue screen

`system.crash-restart`, Optional, Low risk

Controls whether Windows restarts by itself after a blue screen. Windows saves the error details either way.

- **Benefit.** You have time to read the error code.
- **Downside.** The PC stays off line until you press the power button.
- **Choices.** Wait, Restart. The Windows default is Restart.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: System Properties, Advanced, Startup and Recovery, Automatically restart.
- **Writes.**
  - `HKLM\SYSTEM\CurrentControlSet\Control\CrashControl\AutoReboot`

### Remote Assistance

`system.remote-assistance`, Optional, Low risk

Controls whether you can invite someone to control this PC through Remote Assistance. This is the older Windows feature. Quick Assist is a separate app and keeps working.

- **Benefit.** One less way into the PC.
- **Downside.** Nobody can help you through Remote Assistance.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** The same switch is in Windows: System Properties, Remote, Allow Remote Assistance connections to this computer.
- **Writes.**
  - `HKLM\SYSTEM\CurrentControlSet\Control\Remote Assistance\fAllowToGetHelp`

### Game volume during calls

`system.call-volume`, Optional, Low risk

Chooses what Windows does to other sounds when a call starts. Windows lowers every other sound by 80% when it notices a call, which includes voice chat in some games.

- **Benefit.** Game sound stays at the level you set.
- **Downside.** Calls can be harder to hear.
- **Choices.** Mute, Lower 80%, Lower 50%, Do nothing. The Windows default is Lower 80%.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** The same switch is in Windows: Control Panel, Sound, Communications.
- **Writes.**
  - `HKCU\Software\Microsoft\Multimedia\Audio\UserDuckingPreference`

## Registry

### Power throttling

`power.throttling`, Advanced, Moderate risk

Stops Windows from slowing down background programs to save energy. Windows runs background programs at an efficient speed. This policy turns that off for every program.

- **Benefit.** Helps background work such as streaming or rendering. Games in front are not throttled.
- **Downside.** More power use. On processors with two kinds of core, background work can take faster cores from a game.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-power).
- **Writes.**
  - `HKLM\SYSTEM\CurrentControlSet\Control\Power\PowerThrottling\PowerThrottlingOff`

### Immediate TCP acknowledgement

`network.tcp-acknowledgement`, Experimental, Moderate risk

Confirms every TCP packet at once instead of waiting for a second one. Sets TcpAckFrequency to 1 on the connection in use. Other tools bundle this under the name Nagle's algorithm.

- **Benefit.** Only helps games that use TCP, such as some MMOs. Most shooters use UDP and do not change.
- **Downside.** More small packets, which can slow down large transfers.
- **Choices.** Windows default, Immediate. The Windows default is Windows default.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/troubleshoot/windows-server/networking/registry-entry-control-tcp-acknowledgment-behavior).
- **Writes.**
  - `Network connection setting TcpAckFrequency`

### Right-click menu

`interface.context-menu`, Optional, Low risk

Chooses between the Windows 11 right-click menu and the full classic one. The classic menu returns because Windows no longer finds the new one for your account. This is a workaround and not a Windows setting.

- **Benefit.** Every command is visible without Show more options.
- **Downside.** A future Windows update can stop this from working.
- **Choices.** Windows 11, Classic. The Windows default is Windows 11.
- **Applies to.** Your account only. Takes effect after Explorer restarts.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/answers/questions/2287432/(article)-restore-old-right-click-context-menu-in).
- **Writes.**
  - `HKCU\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32\(Default)`

### Gallery in File Explorer

`interface.gallery`, Advanced, Low risk

Shows or hides Gallery in the side bar of File Explorer. Windows has no switch for it. This hides the entry for your account and deletes nothing.

- **Benefit.** A shorter side bar.
- **Downside.** Photos no longer have their own page in File Explorer.
- **Choices.** Hide, Show. The Windows default is Show.
- **Applies to.** Your account only. Takes effect after Explorer restarts.
- **Evidence.** [Community source](https://github.com/ChrisTitusTech/winutil/blob/main/config/tweaks.json), not confirmed by Microsoft.
- **Writes.**
  - `HKCU\Software\Classes\CLSID\{e88865ea-0e1c-4e20-9aa6-edcd0212c87c}\System.IsPinnedToNameSpaceTree`

### Home in File Explorer

`interface.home`, Advanced, Low risk

Shows or hides Home in the side bar of File Explorer. Windows has no switch for it. Choose This PC under File Explorer opens to as well, or Explorer still starts at Home.

- **Benefit.** A shorter side bar without recent files.
- **Downside.** Pinned and recent files are harder to reach.
- **Choices.** Hide, Show. The Windows default is Show.
- **Applies to.** Your account only. Takes effect after Explorer restarts.
- **Evidence.** [Community source](https://github.com/ChrisTitusTech/winutil/blob/main/config/tweaks.json), not confirmed by Microsoft.
- **Writes.**
  - `HKCU\Software\Classes\CLSID\{f874310e-b6b7-47dc-bc84-b9e6b38f5903}\System.IsPinnedToNameSpaceTree`

### Automatic folder types

`interface.folder-types`, Advanced, Low risk

Controls whether File Explorer guesses a layout from what a folder contains. Explorer reads the files in a folder to decide between music, pictures and general layouts. General skips that for folders you have not opened yet.

- **Benefit.** Large download folders can open sooner.
- **Downside.** New picture folders open as a list instead of thumbnails.
- **Choices.** General, Automatic. The Windows default is Automatic.
- **Applies to.** Your account only. Takes effect after Explorer restarts.
- **Evidence.** [Community source](https://github.com/ChrisTitusTech/winutil/blob/main/config/tweaks.json), not confirmed by Microsoft.
- **Writes.**
  - `HKCU\Software\Classes\Local Settings\Software\Microsoft\Windows\Shell\Bags\AllFolders\Shell\FolderType`

### Web results in Start

`privacy.start-web-search`, Advanced, Low risk

Controls whether Start sends what you type to Bing and shows web results. Microsoft does not document this value, so a Windows update can make it stop working. The policy other tools use instead is marked for Windows 8.1 only.

- **Benefit.** Start finds only your apps, files and settings.
- **Downside.** No web answers in Start.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Your account only. Takes effect after signing out.
- **Evidence.** [Community source](https://github.com/ChrisTitusTech/winutil/blob/main/config/tweaks.json), not confirmed by Microsoft.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Search\BingSearchEnabled`

### Multiplane overlay

`gaming.overlays`, Advanced, Moderate risk

Stops Windows from handing windows directly to the graphics card as layers. Changes OverlayTestMode. Try this only if the screen flickers or stutters with a video or a chat beside your game.

- **Benefit.** Can stop flicker and black flashes with some drivers.
- **Downside.** Games in a window can gain latency, because Windows must combine every picture itself.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** [Community source](https://github.com/ChrisTitusTech/winutil/blob/main/config/tweaks.json), not confirmed by Microsoft.
- **Writes.**
  - `HKLM\SOFTWARE\Microsoft\Windows\Dwm\OverlayTestMode`

### Graphics driver timeout

`gaming.driver-timeout`, Advanced, Moderate risk

Gives the graphics card more time before Windows restarts its driver. Changes TdrDelay from 2 to 8 seconds. Microsoft documents it for testing, so use it only against this one error.

- **Benefit.** Can stop the error that the display driver stopped responding during heavy work.
- **Downside.** A graphics card that really hangs freezes the screen for longer.
- **Choices.** 2 seconds, 8 seconds. The Windows default is 2 seconds.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows-hardware/drivers/display/tdr-registry-keys).
- **Writes.**
  - `HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers\TdrDelay`

### IPv4 before IPv6

`network.address-preference`, Advanced, Low risk

Makes Windows try IPv4 first when a server offers both. Microsoft recommends this over turning IPv6 off, which breaks parts of Windows.

- **Benefit.** Can avoid slow connections when your provider's IPv6 is poor.
- **Downside.** Servers that are faster over IPv6 are reached the slower way.
- **Choices.** IPv4 first, Windows default. The Windows default is Windows default.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/troubleshoot/windows-server/networking/configure-ipv6-in-windows).
- **Writes.**
  - `HKLM\SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters\DisabledComponents`

### Programs from the motherboard

`system.firmware-apps`, Advanced, Moderate risk

Stops Windows from running a program that the PC's firmware hands over at startup. The feature is called the Windows Platform Binary Table. Microsoft documents the table, but not this switch.

- **Benefit.** Maker utilities stop coming back after you remove them.
- **Downside.** Anti-theft software in some laptops relies on it.
- **Choices.** Blocked, Allowed. The Windows default is Allowed.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** [Community source](https://github.com/ChrisTitusTech/winutil/blob/main/config/tweaks.json), not confirmed by Microsoft.
- **Writes.**
  - `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\DisableWpbtExecution`

### Delay before startup apps

`system.startup-delay`, Experimental, Low risk

Removes the pause Windows takes before it opens your startup apps. Windows waits so that the desktop is ready first. Microsoft does not document this value.

- **Benefit.** Startup apps can open a few seconds sooner.
- **Downside.** The desktop can feel slower right after you sign in.
- **Choices.** No delay, Windows default. The Windows default is Windows default.
- **Applies to.** Your account only. Takes effect after signing out.
- **Evidence.** [Community source](https://github.com/valleyofdoom/PC-Tuning), not confirmed by Microsoft.
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize\StartupDelayInMSec`

### Long file paths

`system.long-paths`, Optional, Low risk

Lets programs use file paths longer than 260 characters. Only programs that say they support long paths change. Game mods and developer tools often need this.

- **Benefit.** No more errors about a path that is too long.
- **Downside.** Older programs may not open files that newer ones created.
- **Choices.** Off, On. The Windows default is Off.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/win32/fileio/maximum-file-path-limitation).
- **Writes.**
  - `HKLM\SYSTEM\CurrentControlSet\Control\FileSystem\LongPathsEnabled`

### Last access time

`system.last-access`, Optional, Low risk

Controls whether Windows notes when each file was last read. Windows already turns this off by itself on large drives.

- **Benefit.** Slightly fewer writes when many files are read.
- **Downside.** Backup and cleanup tools that look for unused files get it wrong.
- **Choices.** Off, Windows decides. The Windows default is Windows decides.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/fsutil-behavior).
- **Writes.**
  - `HKLM\SYSTEM\CurrentControlSet\Control\FileSystem\NtfsDisableLastAccessUpdate`

### Short file names

`system.short-names`, Advanced, Moderate risk

Controls the old eight-letter name that Windows stores beside each file name. Existing short names stay. Only new files are affected.

- **Benefit.** Folders with very many files open slightly faster.
- **Downside.** Some very old installers fail without short names.
- **Choices.** Off, Set per drive. The Windows default is Set per drive.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/fsutil-behavior).
- **Writes.**
  - `HKLM\SYSTEM\CurrentControlSet\Control\FileSystem\NtfsDisable8dot3NameCreation`

### Details on the blue screen

`system.error-details`, Advanced, Low risk

Shows the technical values of an error on the blue screen. Windows saves the same values in the crash file either way.

- **Benefit.** You can look up an error without special tools.
- **Downside.** None beyond more text on the blue screen.
- **Choices.** Hide, Show. The Windows default is Hide.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** [Community source](https://github.com/ChrisTitusTech/winutil/blob/main/config/tweaks.json), not confirmed by Microsoft.
- **Writes.**
  - `HKLM\SYSTEM\CurrentControlSet\Control\CrashControl\DisplayParameters`

## Group Policy

### Sharing updates with other PCs

`network.delivery-optimization`, Recommended, Low risk

Controls whether Windows uploads updates to other PCs over your connection. Off makes Delivery Optimization download straight from Microsoft, with no sharing between PCs.

- **Benefit.** Windows can no longer use your upload bandwidth while you play.
- **Downside.** Several PCs in one home each download updates from the internet.
- **Choices.** Off, Windows decides. The Windows default is Windows decides. VIRO recommends Off.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-deliveryoptimization).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization\DODownloadMode`

### Widgets

`interface.widgets`, Optional, Low risk

Turns the Widgets board and its taskbar button on or off for this PC. Uses the Widgets policy, so Windows Settings shows it as managed.

- **Benefit.** Widgets and its background web processes no longer run.
- **Downside.** No weather or news on the taskbar, for every account on this PC.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after Explorer restarts.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-newsandinterests).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Dsh\AllowNewsAndInterests`

### Blur on the sign-in screen

`interface.sign-in-blur`, Optional, Low risk

Shows the sign-in picture sharp or blurred. Uses a Windows policy for the whole PC.

- **Benefit.** Your picture stays visible while you sign in.
- **Downside.** None beyond personal taste.
- **Choices.** Sharp, Blurred. The Windows default is Blurred.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-logon).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\System\DisableAcrylicBackgroundOnLogon`

### Notification centre

`interface.notification-center`, Advanced, Low risk

Removes the notification centre and its calendar from the taskbar. Pop-up notifications still appear. They are gone once they close.

- **Benefit.** No panel opens when you reach for the clock.
- **Downside.** You cannot look back at missed notifications, and the calendar goes with it.
- **Choices.** Removed, Shown. The Windows default is Shown.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after Explorer restarts.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-taskbar).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\Explorer\DisableNotificationCenter`

### Activity history

`privacy.activity-history`, Optional, Low risk

Controls whether Windows records the apps and files you open in a timeline. Uses a Windows policy, so Windows Settings shows it as managed.

- **Benefit.** Windows stores no activity timeline.
- **Downside.** Features that continue work from another device lose that history.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\System\PublishUserActivities`

### Diagnostic data

`privacy.diagnostic-data`, Optional, Low risk

Limits the data Windows sends to Microsoft to the required level. Required is the lowest level that Home and Pro allow. Other tools claim to turn it off, but those editions ignore that value.

- **Benefit.** Optional data, such as the sites and apps you use, is not sent.
- **Downside.** Microsoft has less to go on when it investigates a problem on your PC.
- **Choices.** Required only, Your setting. The Windows default is Your setting.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-system).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection\AllowTelemetry`

### Recall snapshots

`privacy.recall`, Optional, Low risk

Stops Windows from saving pictures of your screen for Recall. Only Copilot+ PCs have Recall. On other PCs this blocks it in advance.

- **Benefit.** No record of what was on your screen.
- **Downside.** Recall cannot search your past activity.
- **Choices.** Blocked, Your setting. The Windows default is Your setting.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsAI\DisableAIDataAnalysis`

### Inking and typing data

`privacy.typing-data`, Optional, Low risk

Stops Windows from sending what you write and type to improve recognition. Your personal dictionary on this PC keeps working.

- **Benefit.** Samples of your writing are not sent to Microsoft.
- **Downside.** None that you will notice.
- **Choices.** Blocked, Your setting. The Windows default is Your setting.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-textinput).
- **Writes.**
  - `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\TextInput\AllowLinguisticDataCollection`

### Online speech recognition

`privacy.online-speech`, Optional, Low risk

Stops apps from sending your voice to Microsoft to turn it into text. Speech recognition that runs on this PC keeps working.

- **Benefit.** Your voice stays on this PC.
- **Downside.** Voice typing with the Windows key and H can stop working.
- **Choices.** Blocked, Your setting. The Windows default is Your setting.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\InputPersonalization\AllowInputPersonalization`

### Location

`privacy.location`, Optional, Moderate risk

Turns off location for Windows and every app on this PC. Uses a Windows policy, so the switch in Settings is locked.

- **Benefit.** No app can ask where you are.
- **Downside.** Find my device, automatic time zone and local weather stop working.
- **Choices.** Blocked, Your setting. The Windows default is Your setting.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/privacy/manage-connections-from-windows-operating-system-components-to-microsoft-services).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\LocationAndSensors\DisableLocation`

### Settings sync

`privacy.settings-sync`, Optional, Low risk

Stops Windows from copying your settings between PCs through your account. Covers the theme, passwords, language and other Windows settings.

- **Benefit.** Changes on one PC, including the ones VIRO makes, do not reach another.
- **Downside.** A new PC does not pick up your settings.
- **Choices.** Blocked, Your setting. The Windows default is Your setting.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-settingsync).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\SettingSync\DisableSettingSync`
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\SettingSync\DisableSettingSyncUserOverride`

### Clipboard across devices

`privacy.clipboard-sync`, Optional, Low risk

Stops Windows from sending what you copy to your other devices. Clipboard history on this PC keeps working.

- **Benefit.** Passwords and text you copy stay on this PC.
- **Downside.** You cannot copy on one PC and paste on another.
- **Choices.** Blocked, Your setting. The Windows default is Your setting.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\System\AllowCrossDeviceClipboard`

### Cross-device experiences

`privacy.cross-device`, Advanced, Moderate risk

Stops other devices on your account from finding this PC and continuing your work on it. The policy is called Continue experiences on this device.

- **Benefit.** This PC does not announce itself to your other devices.
- **Downside.** Nearby sharing and Phone Link features can stop working.
- **Choices.** Blocked, Your setting. The Windows default is Your setting.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-grouppolicy).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\System\EnableCdp`

### Diagnostic access for apps

`privacy.app-diagnostics`, Optional, Low risk

Stops Store apps from reading details about other running apps. Ordinary desktop programs are not affected.

- **Benefit.** An app cannot see which other apps you run.
- **Downside.** Monitoring apps from the Store show less.
- **Choices.** Blocked, Your setting. The Windows default is Your setting.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\AppPrivacy\LetAppsGetDiagnosticInfo`

### Windows Error Reporting

`privacy.error-reports`, Optional, Low risk

Stops Windows from sending crash reports to Microsoft. Programs still close when they crash, without a report.

- **Benefit.** Crash reports can hold parts of open documents. They stay on this PC.
- **Downside.** Microsoft and app makers do not learn about the crash, and you get no suggested fix.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-errorreporting).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\Windows Error Reporting\Disabled`

### Program inventory

`privacy.app-inventory`, Optional, Low risk

Stops Windows from listing your programs, files and drivers for Microsoft. Covers the Inventory Collector and Application Telemetry. Microsoft uses the list to check whether programs work with the next Windows version.

- **Benefit.** One less scan in the background.
- **Downside.** Windows can miss a program that will not survive the next big update.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-appcompat).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\AppCompat\DisableInventory`
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\AppCompat\AITEnable`

### Online tips in Settings

`privacy.online-tips`, Optional, Low risk

Stops the Settings app from downloading tips and help for each page. The settings themselves are the same.

- **Benefit.** Settings does not contact Microsoft for tips.
- **Downside.** No help links beside settings.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-settings).
- **Writes.**
  - `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer\AllowOnlineTips`

### Account files in File Explorer

`privacy.cloud-files`, Optional, Low risk

Stops File Explorer from listing recent files from your account in the cloud. The policy is called Show files based on your account and cloud provider activity.

- **Benefit.** Home opens without contacting your account.
- **Downside.** Files that others shared with you no longer appear in Home.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after Explorer restarts.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-fileexplorer).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\Explorer\DisableGraphRecentItems`

### Notifications on the lock screen

`privacy.lock-screen-notifications`, Optional, Low risk

Stops apps from showing notifications while the PC is locked. They still wait for you after you sign in.

- **Benefit.** Nobody can read your messages on a locked PC.
- **Downside.** You must sign in to see them.
- **Choices.** Hidden, Shown. The Windows default is Shown.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowslogon).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\System\DisableLockScreenAppNotifications`

### Click to Do

`privacy.click-to-do`, Optional, Low risk

Turns off the AI actions that read what is on your screen. Only Copilot+ PCs have Click to Do. On other PCs this blocks it in advance.

- **Benefit.** Windows does not analyse your screen when you hold the Windows key and click.
- **Downside.** No AI actions for text and pictures on screen.
- **Choices.** Blocked, Your setting. The Windows default is Your setting.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after signing out.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsAI\DisableClickToDo`

### AI search in Settings

`privacy.settings-agent`, Optional, Low risk

Turns off the AI model that answers searches in the Settings app. Ordinary search in Settings keeps working.

- **Benefit.** The model does not load when you open Settings.
- **Downside.** You must search for a setting by its name.
- **Choices.** Blocked, Your setting. The Windows default is Your setting.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsAI\DisableSettingsAgent`

### AI tools in Paint

`privacy.paint-ai`, Optional, Low risk

Removes Image Creator, Cocreator and generative fill from Paint. Uses the three policies Windows has for Paint.

- **Benefit.** Pictures you open in Paint are not sent to a service.
- **Downside.** Paint can no longer generate pictures.
- **Choices.** Removed, Windows default. The Windows default is Windows default.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowsai).
- **Writes.**
  - `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint\DisableImageCreator`
  - `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint\DisableCocreator`
  - `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Paint\DisableGenerativeFill`

### Edge diagnostic data

`privacy.edge-diagnostics`, Optional, Low risk

Stops Microsoft Edge from sending data about how you use the browser. Uses the DiagnosticData policy. Edge then says that your organisation manages it, and applies it after Edge restarts.

- **Benefit.** Edge sends no usage or crash data of its own.
- **Downside.** Microsoft cannot use your crashes to fix Edge.
- **Choices.** Off, Required data only, Your setting. The Windows default is Your setting.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/deployedge/microsoft-edge-browser-policies/diagnosticdata).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Edge\DiagnosticData`

### Firefox telemetry

`privacy.firefox-telemetry`, Optional, Low risk

Stops Firefox from sending usage data and studies to Mozilla. Uses the DisableTelemetry policy. Only matters if you use Firefox, which then says that your organisation manages it.

- **Benefit.** Firefox sends no usage data and runs no studies.
- **Downside.** Mozilla cannot use your data to fix Firefox, and you cannot join studies.
- **Choices.** Off, Your setting. The Windows default is Your setting.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://mozilla.github.io/policy-templates/#disabletelemetry).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Mozilla\Firefox\DisableTelemetry`

### Visual Studio Customer Experience Improvement Program

`privacy.visual-studio`, Optional, Low risk

Stops Visual Studio from sending optional usage data to Microsoft. Uses the policy that Microsoft documents for the program. Only matters if Visual Studio or its build tools are installed.

- **Benefit.** Visual Studio sends no optional usage data.
- **Downside.** You can no longer change the choice inside Visual Studio while the policy is set.
- **Choices.** Off, Your setting. The Windows default is Your setting.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/visualstudio/ide/diagnostic-data-collection).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\VisualStudio\SQM\OptIn`

### Drivers from Windows Update

`updates.drivers`, Optional, Moderate risk

Controls whether Windows Update may replace your drivers. Security and feature updates continue as normal.

- **Benefit.** Windows cannot replace a graphics driver you chose with an older one.
- **Downside.** You must update drivers yourself, including ones that fix security flaws.
- **Choices.** Excluded, Included. The Windows default is Included.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-update).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\ExcludeWUDriversInQualityUpdate`

### Automatic restart for updates

`updates.restart`, Optional, Moderate risk

Stops a scheduled update from restarting the PC while someone is signed in. Updates still install. Windows waits for you to restart.

- **Benefit.** No restart in the middle of a game or a long task.
- **Downside.** Updates are not complete until you restart, so do not leave it for weeks.
- **Choices.** Wait for me, Windows decides. The Windows default is Windows decides.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/deployment/update/waas-restart).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU\NoAutoRebootWithLoggedOnUsers`

### Local name lookups

`network.local-names`, Optional, Low risk

Stops Windows from asking every PC on the network when DNS does not know a name. The policy is called Turn off multicast name resolution. Attackers on public Wi-Fi answer these questions to steal passwords.

- **Benefit.** Safer on networks you share with strangers.
- **Downside.** Some old devices cannot be reached by name.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-dnsclient).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows NT\DNSClient\EnableMulticast`

### DNS on every connection

`network.dns-everywhere`, Optional, Low risk

Stops Windows from asking every connection at once for a website address. The policy is called Turn off smart multi-homed name resolution. Windows normally asks all connections and takes the first answer.

- **Benefit.** While a VPN is on, names are not also sent to your normal provider.
- **Downside.** Lookups can be slower when one connection does not answer.
- **Choices.** Off, On. The Windows default is On.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-dnsclient).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows NT\DNSClient\DisableSmartNameResolution`

### Background apps

`system.background-apps`, Optional, Moderate risk

Stops every Store app from running while you are not using it. Uses a Windows policy. Ordinary desktop programs such as Discord and Steam are not affected.

- **Benefit.** Fewer apps wake up while you play.
- **Downside.** Mail, calendar, alarms and messages from Store apps arrive only while the app is open.
- **Choices.** Blocked, Your setting. The Windows default is Your setting.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-privacy).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\AppPrivacy\LetAppsRunInBackground`

### Microsoft Edge in the background

`system.edge-background`, Optional, Low risk

Stops Edge from starting with Windows and from running after you close it. Covers startup boost and background apps. Edge then says that your organisation manages it, because it sees a policy.

- **Benefit.** Frees the memory Edge holds while it is closed.
- **Downside.** Edge takes longer to open the first time.
- **Choices.** Off, Your setting. The Windows default is Your setting.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/deployedge/microsoft-edge-browser-policies/startupboostenabled).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Edge\StartupBoostEnabled`
  - `HKLM\SOFTWARE\Policies\Microsoft\Edge\BackgroundModeEnabled`

### Extras in Microsoft Edge

`system.edge-extras`, Optional, Low risk

Removes the side bar, shopping offers, rewards and recommendations from Edge. Uses four Edge policies. Edge then says that your organisation manages it.

- **Benefit.** Edge shows only web pages.
- **Downside.** No coupons or price history while you shop.
- **Choices.** Removed, Your setting. The Windows default is Your setting.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/deployedge/microsoft-edge-browser-policies/hubssidebarenabled).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Edge\HubsSidebarEnabled`
  - `HKLM\SOFTWARE\Policies\Microsoft\Edge\EdgeShoppingAssistantEnabled`
  - `HKLM\SOFTWARE\Policies\Microsoft\Edge\ShowMicrosoftRewards`
  - `HKLM\SOFTWARE\Policies\Microsoft\Edge\ShowRecommendationsEnabled`

### Edge browsing data for ads

`system.edge-personalization`, Optional, Low risk

Stops Edge from sending your browsing history to Microsoft for ads and news. The policy is PersonalizationReportingEnabled. Edge then says that your organisation manages it.

- **Benefit.** The sites you visit are not used to choose ads.
- **Downside.** Ads and news in Edge are less personal.
- **Choices.** Blocked, Your setting. The Windows default is Your setting.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/deployedge/microsoft-edge-browser-policies/personalizationreportingenabled).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Edge\PersonalizationReportingEnabled`

### Google Chrome in the background

`system.chrome-background`, Optional, Low risk

Stops Chrome from running after you close its last window. Only matters if you use Chrome. Chrome then says that your organisation manages it, because it sees a policy.

- **Benefit.** Chrome frees its memory when you close it.
- **Downside.** Extensions and web apps cannot notify you while Chrome is closed.
- **Choices.** Off, Your setting. The Windows default is Your setting.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://chromeenterprise.google/policies/background-mode-enabled/).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Google\Chrome\BackgroundModeEnabled`

### OneDrive file sync

`system.onedrive`, Advanced, Moderate risk

Stops OneDrive from syncing files on this PC. Files that exist only online stay in your account. You can reach them at onedrive.com.

- **Benefit.** OneDrive no longer runs or uploads in the background.
- **Downside.** Desktop and Documents stop being backed up. Files that show a cloud icon cannot be opened from this PC.
- **Choices.** Blocked, Allowed. The Windows default is Allowed.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-system).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\OneDrive\DisableFileSyncNGSC`

### Apps from device makers

`system.device-apps`, Optional, Low risk

Stops Windows from downloading the app that belongs to a device you plug in. Covers apps that arrive through device metadata. Drivers still install.

- **Benefit.** A new mouse or headset does not bring its own software with it.
- **Downside.** You must download a maker's app yourself if you want it.
- **Choices.** Blocked, Your setting. The Windows default is Your setting.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-deviceinstallation).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\Device Metadata\PreventDeviceMetadataFromNetwork`

### Automatic app updates

`system.store-updates`, Advanced, Moderate risk

Stops the Microsoft Store from updating apps by itself. You can still update apps by hand in the Store. Windows updates are separate and continue.

- **Benefit.** No app downloads while you play.
- **Downside.** Apps miss security fixes until you update them.
- **Choices.** Off, Your setting. The Windows default is Your setting.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-applicationmanagement).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\WindowsStore\AutoDownload`

### AutoPlay for drives

`system.autoplay`, Optional, Low risk

Stops Windows from acting by itself when you plug in a drive. Turns off AutoPlay and AutoRun for every kind of drive.

- **Benefit.** A bad USB stick cannot start anything by being plugged in.
- **Downside.** You must open a drive yourself.
- **Choices.** Off, Your setting. The Windows default is Your setting.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-autoplay).
- **Writes.**
  - `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer\NoDriveTypeAutoRun`
  - `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer\NoAutorun`

### Detailed startup messages

`system.status-messages`, Optional, Low risk

Shows what Windows is doing while it starts, signs you in and shuts down. Replaces Please wait with the name of each step.

- **Benefit.** You can see which step is slow.
- **Downside.** None beyond more text on screen.
- **Choices.** Off, On. The Windows default is Off.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-admx-logon).
- **Writes.**
  - `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System\VerboseStatus`

### Automatic sign-in after an update

`system.sign-in-after-restart`, Optional, Low risk

Stops Windows from signing you in by itself after an update restarts the PC. Windows normally signs you in and locks the screen, so that your apps can open first.

- **Benefit.** Nothing opens for your account until you sign in.
- **Downside.** Signing in after an update takes longer.
- **Choices.** Off, Your setting. The Windows default is Your setting.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-windowslogon).
- **Writes.**
  - `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System\DisableAutomaticRestartSignOn`

### Delay big Windows updates

`updates.feature-delay`, Optional, Low risk

Waits before installing a new yearly version of Windows. Monthly security updates are not delayed. Windows Home ignores this policy.

- **Benefit.** Others find the problems in a new version first.
- **Downside.** New features arrive later.
- **Choices.** No delay, 60 days, 180 days. The Windows default is No delay.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/deployment/update/waas-configure-wufb).
- **Writes.**
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\DeferFeatureUpdates`
  - `HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\DeferFeatureUpdatesPeriodInDays`

## Services

### Connected User Experiences and Telemetry

`services.diagnostics`, Optional, Moderate risk

Controls the service that sends diagnostic data to Microsoft. The service name is DiagTrack. Windows works without it.

- **Benefit.** One less background service, and no diagnostic uploads.
- **Downside.** Feedback Hub and some Windows Insider features stop working.
- **Choices.** Disabled, Automatic. The Windows default is Automatic.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/privacy/configure-windows-diagnostic-data-in-your-organization).
- **Writes.**
  - `Service DiagTrack`

### Downloaded Maps Manager

`services.offline-maps`, Optional, Low risk

Controls the service that updates offline maps. The service name is MapsBroker. With Manual, Windows starts it only when an app asks.

- **Benefit.** One less service at startup.
- **Downside.** Offline maps update only while an app uses them.
- **Choices.** Manual, Automatic. The Windows default is Automatic.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, Downloaded Maps Manager.
- **Writes.**
  - `Service MapsBroker`

### Windows Search indexing

`services.search-index`, Advanced, Moderate risk

Controls the service that indexes your files for search. The service name is WSearch. Indexing already slows down while you use the PC.

- **Benefit.** No background disk work from indexing. Mainly noticeable on hard disks.
- **Downside.** Searching files in Start and File Explorer is much slower, and Outlook search can stop working.
- **Choices.** Disabled, Automatic. The Windows default is Automatic.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, Windows Search.
- **Writes.**
  - `Service WSearch`

### SysMain app preloading

`services.preloading`, Advanced, Moderate risk

Controls the service that loads apps you often use into spare memory. Once called Superfetch. The memory it uses is released as soon as a game needs it.

- **Benefit.** Can stop constant disk activity on a PC with a hard disk.
- **Downside.** Apps open more slowly, and it can also turn off memory compression.
- **Choices.** Disabled, Automatic. The Windows default is Automatic.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, SysMain.
- **Writes.**
  - `Service SysMain`

### Print Spooler

`services.print-spooler`, Advanced, Moderate risk

Controls the service behind all printing. The service name is Spooler. Choose Disabled only if you never print.

- **Benefit.** One less background service, and no exposure to printing security flaws.
- **Downside.** Nothing can print, and Print to PDF stops working.
- **Choices.** Disabled, Automatic. The Windows default is Automatic.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, Print Spooler.
- **Writes.**
  - `Service Spooler`

### Xbox services

`services.xbox`, Advanced, Moderate risk

Controls the services behind Xbox sign-in, cloud saves and Xbox networking. Covers XblAuthManager, XblGameSave and XboxNetApiSvc. Windows starts them only when a game asks. The service for Xbox controllers is left alone.

- **Benefit.** Nothing Xbox runs if you play only on Steam, Epic or similar.
- **Downside.** Game Pass, Minecraft and every game with Xbox sign-in stop working.
- **Choices.** Disabled, Manual. The Windows default is Manual.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, Xbox Live Auth Manager.
- **Writes.**
  - `Service XblAuthManager`
  - `Service XblGameSave`
  - `Service XboxNetApiSvc`

### Diagnostic Policy Service

`services.diagnostic-policy`, Advanced, Moderate risk

Controls the service that looks for problems and powers the Windows troubleshooters. It also records which apps used the network and how much power they drew.

- **Benefit.** One less service that writes to disk.
- **Downside.** Troubleshooters stop working, and the app history in Task Manager stays empty.
- **Choices.** Disabled, Manual, Automatic. The Windows default is Automatic.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, Diagnostic Policy Service.
- **Writes.**
  - `Service DPS`

### Data Usage

`services.data-usage`, Advanced, Low risk

Controls the service that counts how much data each app uses. Windows also uses it for data limits and metered connections.

- **Benefit.** One less service at startup.
- **Downside.** The data usage page in Settings stops counting, and data limits no longer work.
- **Choices.** Disabled, Automatic. The Windows default is Automatic.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, Data Usage.
- **Writes.**
  - `Service DusmSvc`

### Distributed Link Tracking Client

`services.link-tracking`, Optional, Low risk

Controls the service that repairs shortcuts when a file moves to another drive or PC. Shortcuts to files that stay in place never need it.

- **Benefit.** One less service at startup.
- **Downside.** Shortcuts to files you move to another drive can break.
- **Choices.** Disabled, Manual, Automatic. The Windows default is Automatic.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, Distributed Link Tracking Client.
- **Writes.**
  - `Service TrkWks`

### Program Compatibility Assistant

`services.compatibility`, Advanced, Low risk

Controls the service that watches programs for known compatibility problems. It offers a fix when an older program fails to install or run.

- **Benefit.** Programs start without this check.
- **Downside.** Windows no longer offers fixes for old games and programs.
- **Choices.** Disabled, Manual. The Windows default is Manual.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, Program Compatibility Assistant Service.
- **Writes.**
  - `Service PcaSvc`

### Inventory and Compatibility Appraisal

`services.inventory`, Optional, Low risk

Controls the service that checks whether your programs fit the next Windows version. Windows 11 only. It scans installed programs and drivers.

- **Benefit.** One less scan in the background.
- **Downside.** Windows can miss a program that will not survive the next big update.
- **Choices.** Disabled, Manual, Automatic. The Windows default is Automatic.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, Inventory and Compatibility Appraisal service.
- **Writes.**
  - `Service InventorySvc`

### Windows AI Fabric

`services.ai-fabric`, Optional, Low risk

Controls the service that runs AI models for Windows and its apps. Only recent versions of Windows 11 have it.

- **Benefit.** No AI models load in the background.
- **Downside.** AI features in Windows, Photos and Paint stop working.
- **Choices.** Disabled, Manual, Automatic. The Windows default is Automatic.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, WSAIFabricSvc.
- **Writes.**
  - `Service WSAIFabricSvc`

### Sharing files and printers

`services.file-sharing`, Advanced, Moderate risk

Controls the service that lets other PCs open your shared folders and printers. The service name is LanmanServer, shown as Server. You can still open folders that other PCs share.

- **Benefit.** Other devices on the network cannot reach files on this PC.
- **Downside.** Your shared folders and printers disappear for everyone else.
- **Choices.** Disabled, Automatic. The Windows default is Automatic.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, Server.
- **Writes.**
  - `Service LanmanServer`

### IP Helper

`services.ip-helper`, Advanced, Moderate risk

Controls the service that carries IPv6 traffic over IPv4 networks. Xbox party chat uses it through Teredo, and WSL uses it to forward ports.

- **Benefit.** One less service at startup.
- **Downside.** Xbox party chat and port forwarding can fail.
- **Choices.** Disabled, Automatic. The Windows default is Automatic.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, IP Helper.
- **Writes.**
  - `Service iphlpsvc`

### Network device discovery

`services.device-discovery`, Advanced, Moderate risk

Controls the services that find TVs, speakers and routers on your network. Covers SSDPSRV and upnphost. Some games use them to open ports on your router.

- **Benefit.** This PC stops asking the network which devices are there.
- **Downside.** Casting stops finding devices. Games that open router ports through Windows can report a strict NAT.
- **Choices.** Disabled, Manual. The Windows default is Manual.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, SSDP Discovery.
- **Writes.**
  - `Service SSDPSRV`
  - `Service upnphost`

### Remote Desktop

`services.remote-desktop`, Advanced, Moderate risk

Controls the service that lets someone sign in to this PC from another one. The service name is TermService. Connecting from this PC to others keeps working.

- **Benefit.** One less way into the PC.
- **Downside.** Nobody can sign in to this PC remotely, you included.
- **Choices.** Disabled, Manual. The Windows default is Manual.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, Remote Desktop Services.
- **Writes.**
  - `Service TermService`

### Remote Registry

`services.remote-registry`, Optional, Low risk

Controls the service that lets other PCs change this PC's registry. Windows ships with it disabled. Turn it off if another program turned it on.

- **Benefit.** One less way into the PC.
- **Downside.** Company tools that manage PCs from a distance can need it.
- **Choices.** Disabled, Manual. The Windows default is Disabled.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, Remote Registry.
- **Writes.**
  - `Service RemoteRegistry`

### Web folders

`services.web-folders`, Optional, Low risk

Controls the service that opens WebDAV folders on the internet like a drive. The service name is WebClient. Ordinary web browsing does not use it.

- **Benefit.** Attackers have used this service to run files from the internet.
- **Downside.** Network drives that use a web address stop working.
- **Choices.** Disabled, Manual. The Windows default is Manual.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, WebClient.
- **Writes.**
  - `Service WebClient`

### Offline Files

`services.offline-files`, Optional, Low risk

Controls the service that keeps copies of files from a company server. The service name is CscService. It has nothing to do with OneDrive.

- **Benefit.** One less service that can start.
- **Downside.** Files from a company server are not available offline.
- **Choices.** Disabled, Manual. The Windows default is Manual.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, Offline Files.
- **Writes.**
  - `Service CscService`

### Windows Media Player sharing

`services.media-sharing`, Optional, Low risk

Controls the service that streams your media library to other devices. The service name is WMPNetworkSvc. Playing music on this PC does not use it.

- **Benefit.** Your library is not offered on the network.
- **Downside.** TVs and consoles cannot play files from this PC through Windows.
- **Choices.** Disabled, Manual. The Windows default is Manual.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, Windows Media Player Network Sharing Service.
- **Writes.**
  - `Service WMPNetworkSvc`

### Mobile hotspot

`services.hotspot`, Optional, Low risk

Controls the service that shares this PC's internet with other devices. The service name is icssvc. It starts only when you turn the hotspot on.

- **Benefit.** Nobody can turn this PC into a hotspot.
- **Downside.** The mobile hotspot switch stops working.
- **Choices.** Disabled, Manual. The Windows default is Manual.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, Windows Mobile Hotspot Service.
- **Writes.**
  - `Service icssvc`

### Phone service

`services.phone`, Optional, Low risk

Controls the service that handles calls on this PC. The service name is PhoneSvc. Phone Link uses it for calls.

- **Benefit.** One less service that can start.
- **Downside.** Calls through Phone Link stop working.
- **Choices.** Disabled, Manual. The Windows default is Manual.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, Phone Service.
- **Writes.**
  - `Service PhoneSvc`

### Payments and NFC

`services.payments`, Optional, Low risk

Controls the service for contactless payments and NFC readers. The service name is SEMgrSvc. Most desktop PCs have no NFC hardware.

- **Benefit.** One less service that can start.
- **Downside.** Tapping a card or phone on this PC does nothing.
- **Choices.** Disabled, Manual. The Windows default is Manual.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, Payments and NFC/SE Manager.
- **Writes.**
  - `Service SEMgrSvc`

### Smart cards

`services.smart-card`, Optional, Low risk

Controls the service that reads smart cards. The service name is SCardSvr. It also serves national ID cards and some security keys.

- **Benefit.** One less service that can start.
- **Downside.** Signing in with a company badge or an ID card stops working.
- **Choices.** Disabled, Manual. The Windows default is Manual.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, Smart Card.
- **Writes.**
  - `Service SCardSvr`

### Sensors

`services.sensors`, Optional, Low risk

Controls the services that read light, motion and position sensors. Covers SensrSvc, SensorService and SensorDataService. Only useful on tablets and some laptops.

- **Benefit.** Three fewer services that can start.
- **Downside.** Automatic brightness and screen rotation stop working.
- **Choices.** Disabled, Manual. The Windows default is Manual.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, Sensor Service.
- **Writes.**
  - `Service SensrSvc`
  - `Service SensorService`
  - `Service SensorDataService`

### Scanners and cameras

`services.scanners`, Optional, Low risk

Controls the service that gets pictures from scanners and some cameras. The service name is stisvc. Webcams do not need it.

- **Benefit.** One less service that can start.
- **Downside.** Scanning stops working.
- **Choices.** Disabled, Manual. The Windows default is Manual.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, Windows Image Acquisition (WIA).
- **Writes.**
  - `Service stisvc`

### Bluetooth

`services.bluetooth`, Advanced, Moderate risk

Controls the service that finds and connects Bluetooth devices. The service name is bthserv. Choose Disabled only if nothing you own uses Bluetooth.

- **Benefit.** One less radio service if you never use Bluetooth.
- **Downside.** Bluetooth controllers, headsets, mice and keyboards stop working.
- **Choices.** Disabled, Manual. The Windows default is Manual.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, Bluetooth Support Service.
- **Writes.**
  - `Service bthserv`

### Windows Insider

`services.insider`, Optional, Low risk

Controls the service behind preview versions of Windows. The service name is wisvc. Only PCs in the Insider Program use it.

- **Benefit.** This PC cannot join the Insider Program by accident.
- **Downside.** Preview versions stop arriving.
- **Choices.** Disabled, Manual. The Windows default is Manual.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, Windows Insider Service.
- **Writes.**
  - `Service wisvc`

### Retail demo

`services.retail-demo`, Optional, Low risk

Controls the service for PCs on display in a shop. The service name is RetailDemo. It never runs at home.

- **Benefit.** One less service that can start.
- **Downside.** None, unless this PC stands in a shop.
- **Choices.** Disabled, Manual. The Windows default is Manual.
- **Applies to.** Every account on the PC, and needs administrator access. Takes effect after a restart.
- **Evidence.** The same switch is in Windows: Services, Retail Demo Service.
- **Writes.**
  - `Service RetailDemo`

## Profiles

### Balanced

Every change VIRO recommends, and nothing else. Safe on laptops. Game Bar can no longer record. Everything else keeps working.

- Game Mode: On
- Game Bar recording: Off
- Optimizations for windowed games: On
- Sticky, Filter and Toggle Keys shortcuts: Off
- Sharing updates with other PCs: Off
- Advertising ID: Off
- Tailored experiences: Off
- Suggested content in Settings: Off
- Tips and suggestions: Off
- Promotions in Start: Off
- Offers in File Explorer: Off
- Reminders to finish setup: Off
- Welcome pages after updates: Off
- Tips on the lock screen: Off
- Search highlights: Off

### Gaming

Smoother play with no real loss on the desktop. More power and fan noise while plugged in.

- Game Mode: On
- Game Bar recording: Off
- Optimizations for windowed games: On
- Hardware-accelerated GPU scheduling: On
- Variable refresh rate: On
- Controller button opens Game Bar: Off
- Sticky, Filter and Toggle Keys shortcuts: Off
- Sharing updates with other PCs: Off
- Power mode while plugged in: Performance
- PCI Express power saving while plugged in: Off
- Automatic restart for updates: Wait for me

### Competitive Gaming

Gaming, plus steadier input and network latency. More power and heat while plugged in. The desktop pointer feels different.

- Game Mode: On
- Game Bar recording: Off
- Optimizations for windowed games: On
- Hardware-accelerated GPU scheduling: On
- Controller button opens Game Bar: Off
- Sticky, Filter and Toggle Keys shortcuts: Off
- Enhance pointer precision: Off
- Sharing updates with other PCs: Off
- Energy-Efficient Ethernet: Off
- Power mode while plugged in: Performance
- PCI Express power saving while plugged in: Off
- USB selective suspend while plugged in: Off
- Processor energy preference while plugged in: Favour speed
- Automatic restart for updates: Wait for me

### Maximum Performance

Competitive Gaming, plus power settings made for desktop PCs. Clearly more power, heat and fan noise, even when idle. A hot laptop can end up slower.

- Game Mode: On
- Game Bar recording: Off
- Optimizations for windowed games: On
- Hardware-accelerated GPU scheduling: On
- Controller button opens Game Bar: Off
- Sticky, Filter and Toggle Keys shortcuts: Off
- Enhance pointer precision: Off
- Animation effects: Off
- Transparency effects: Off
- Sharing updates with other PCs: Off
- Energy-Efficient Ethernet: Off
- Power plan: High performance
- Core parking while plugged in: Never park
- Processor energy preference while plugged in: Favour speed
- Minimum processor speed while plugged in: Always full speed
- Power mode while plugged in: Performance
- PCI Express power saving while plugged in: Off
- USB selective suspend while plugged in: Off
- Connected User Experiences and Telemetry: Disabled
- Downloaded Maps Manager: Manual
- Automatic restart for updates: Wait for me

## Tweaks VIRO refuses

| Tweak | Verdict | Why |
|---|---|---|
| SystemResponsiveness set to 0 | Placebo | Microsoft documents that Windows treats any value below 10 as 20, which is the default. |
| Timer resolution tools | Placebo | Since Windows 10 version 2004, one program's timer request no longer speeds up another. Games that need a finer timer ask for it themselves. |
| Unlocking 20% reserved bandwidth | Placebo | The limit applies only to programs that use Windows quality of service. Nothing is held back from ordinary downloads or games. |
| Mouse and keyboard data queue size | Placebo | This sets how many events can wait in line. It does not make any of them arrive sooner. |
| NetworkThrottlingIndex | Unproven | It limits network traffic only while media plays. We found no current documentation and no measurement that shows a gain in games. |
| Win32PrioritySeparation | Unproven | It changes how long programs run before taking turns. The value most tools set, 26 in hexadecimal, spells out what desktop Windows already does. We found no measurement that favours another one. |
| Games task priorities in the registry | Placebo | Microsoft documents that GPU Priority is not used yet, and Windows already ships with the value 8 that other tools set. The task only affects programs that register for it. |
| Policies that remove Windows tips and suggested apps | Placebo | Windows applies DisableWindowsConsumerFeatures and DisableSoftLanding on Enterprise and Education only. VIRO uses the switches that work on Home and Pro. |
| ConnectedSearchUseWeb and DisableWebSearch | Placebo | Windows' own policy file marks these for Windows 8.1 and older. |
| Forcing message signaled interrupts | Harmful | Current graphics and network drivers turn this on themselves. Forcing it on a device that cannot do it can stop Windows from starting. |
| A fixed high priority for every game | Unproven | Windows already favours the program in front. A fixed priority needs a registry key that security software watches because malware uses it. |
| Pinning devices to processor cores | Unproven | The best core differs on every PC and changes with drivers. We found no measurement that holds across PCs. |
| Dynamic tick, HPET and platform clock switches | Harmful | Microsoft documents these boot options for debugging. Forcing the platform clock makes every time check slower. |
| Priority tags on game traffic (DSCP) | Unproven | Internet providers and most home routers ignore the tags, so nothing changes beyond your own PC. |
| Stopping Windows from splitting service hosts | Harmful | It saves some memory, but then one failing service takes others down with it. |
| Closing frozen apps at once when you shut down | Harmful | Programs that are still saving look frozen too, so this loses work. |
| Turning off automatic maintenance | Harmful | It also stops drive optimization, which solid state drives need to stay fast. |
| Turning off SmartScreen or the Mark of the Web | Harmful | Windows would no longer warn you about a downloaded program that is known to be bad. |
| Clearing standby memory | Harmful | Standby memory is already free for games to use. Clearing it makes Windows read the same files from disk again. |
| Turning off the page file | Harmful | Games and apps crash when memory runs out, even on PCs with a lot of it. |
| Turning off TCP auto-tuning | Harmful | It caps download speed on fast connections. |
| Turning off processor idle states | Harmful | Every core runs hot all the time, which leaves less room for the boost clock that games need. |
| Realtime priority for games or csrss | Harmful | It can starve the mouse, keyboard and sound of processor time. |
| Turning off Spectre and Meltdown protection | Harmful | Other programs, including web pages, could read passwords from memory. |
| Turning off Defender, Firewall or Windows Update | Harmful | The risk is far greater than any gain. VIRO never does this. |
| Registry cleaners | Harmful | Unused entries cost nothing. Removing the wrong one breaks programs. |
| Removing Microsoft Edge by force | Harmful | Many apps use the same engine to draw their windows, VIRO included. |
| Scripts that disable dozens of services | Harmful | Most of those services do not run until something needs them, so little is saved and features break later. |
| Turning off dynamic interrupt steering | Unproven | Windows 11 version 24H2 moves interrupts between cores. Microsoft documents no switch for it, and the tools that turn it off do not even agree on the registry value. |
| Turning off Virtualization-based Security and Hyper-V | Harmful | It removes the protection against drivers and malware that attack Windows itself, and some anti-cheat, WSL and Android apps need it. VIRO shows Memory Integrity and opens its Windows page instead. |
| Timing, DPC and latency presets | Unproven | They bundle timer, interrupt and priority changes that this list covers one by one. None of the bundles has a source or a measurement of its own. |
| Presentation latency and flip model registry values | Unproven | We found no documentation for these values. The switch Windows has is Optimizations for windowed games, which VIRO offers. |
| Turning off checksum and UDP offloads | Unproven | The network adapter does this work so that the processor does not have to. Turning it off moves the work back, and we found no measurement of a gain in games. |
| Changing the TCP congestion provider | Unproven | It shapes long downloads and uploads, not the small packets of a game, and Windows already uses a modern provider. |
| Memory management values such as LargeSystemCache and DisablePagingExecutive | Harmful | LargeSystemCache favours the file cache over programs, which is the opposite of what games need. Windows rarely moves drivers out of memory anyway. |
| Forcing the native NVMe driver | Harmful | It swaps the driver of the drive Windows starts from through feature flags that Microsoft does not support on Windows 11, and newer builds block it. |
| Turning off NVIDIA HDCP or holding the card at full clock | Harmful | Without HDCP, protected video and some streaming apps stop playing. A fixed full clock adds heat and power use, and a card under load already runs at full clock. |
| Turning off NVIDIA telemetry | Unproven | The telemetry service that older guides switch off is no longer part of current drivers, and NVIDIA documents no other switch. |
| The Chrome policy for usage statistics | Placebo | Chrome reads it on Windows only when the PC belongs to an organisation's domain. Turn it off in Chrome's own settings instead. |
| USB polling rate overrides | Harmful | Raising the rate of a mouse that does not offer it needs a modified, unsigned USB driver. Mice that support a higher rate set it in their own software. |
| Changing firmware settings from Windows | Harmful | Each motherboard stores them differently, and a wrong value can leave the PC unable to start. Change them in the firmware setup, where the maker supports it. |
| Suspending programs while a game runs | Harmful | A suspended program misses messages and can drop its network connections or lose data. Game Mode already holds back background work. |
| Turning off Sleep Study | Unproven | It records how the PC sleeps and uses its battery. We found no measurement of a cost while the PC is awake. |
| Turning off disk quotas | Placebo | Quotas are off on every drive unless an administrator turned them on. |
| Bypassing the Windows 11 hardware check | Harmful | Microsoft does not support Windows 11 on those PCs, and they are not promised updates. |
| Changing the region to unlock European privacy choices | Unproven | Windows decides this from the region chosen during setup, so a later change does not reliably unlock anything, and it changes the Store and apps for your account. |
