# Tweaks

<!-- Written by `cargo test -p viro-core` from crates/viro-core/src/catalog. Do not edit. -->

VIRO offers 56 tweaks. Each one can be undone, and undo returns the exact value
that was there before VIRO.

## Gaming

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
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-applicationmanagement).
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
- **Evidence.** [Documentation](https://support.microsoft.com/en-us/windows/optimizations-for-windowed-games-in-windows-11-3f006843-2c7e-4ed0-9a5e-f9389e535952).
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
- **Evidence.** [Documentation](https://devblogs.microsoft.com/directx/hardware-accelerated-gpu-scheduling/).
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

## Power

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

## Input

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

## Network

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

## Interface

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

## Privacy

### Advertising ID

`privacy.advertising-id`, Recommended, Low risk

Controls the ID that apps can use to follow you for ads. Each account has one ID that Store apps can read.

- **Benefit.** Apps can no longer link your activity through this ID.
- **Downside.** Ads still appear. They are less personal.
- **Choices.** Off, On. The Windows default is On. VIRO recommends Off.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/privacy/manage-connections-from-windows-operating-system-components-to-microsoft-services).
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
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/privacy/manage-connections-from-windows-operating-system-components-to-microsoft-services).
- **Writes.**
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\Start_TrackProgs`

### Feedback requests

`privacy.feedback-requests`, Optional, Low risk

Controls whether Windows asks for your feedback. Sets the feedback frequency to Never.

- **Benefit.** No feedback pop-ups.
- **Downside.** None for most people.
- **Choices.** Never, Automatic. The Windows default is Automatic.
- **Applies to.** Your account only. Takes effect at once.
- **Evidence.** [Documentation](https://learn.microsoft.com/en-us/windows/privacy/manage-connections-from-windows-operating-system-components-to-microsoft-services).
- **Writes.**
  - `HKCU\Software\Microsoft\Siuf\Rules\NumberOfSIUFInPeriod`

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

## Updates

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
| Win32PrioritySeparation | Unproven | It changes how long programs run before taking turns. We found no current documentation of the values other tools recommend. |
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
