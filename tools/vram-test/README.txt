VRAM TEST PACKAGE FOR LARP-MORE-BETTER v0.8.1
=============================================

This compares video memory use and frame times between builds. It needs your
own game folder. No game files are included. Builds in this package are in
vram-test\builds, and each build.json gives the source commit and SHA-256.

SET UP (once)
1. Unpack a fresh official LarpMoreBetter-0.8.1.zip into a new folder.
2. Unpack this package into the same folder, so that you have
   larp-launcher.exe, bin\ and vram-test\ next to each other.
3. Open larp-launcher.exe, choose your game folder, set 2560x1440 and turn
   frame generation off. Leave the rest at the defaults. Accept the NVIDIA
   shader cache prompt. Close the launcher.
4. Open vram-test\vram-test.cmd and type:  use baseline
   Windows may warn about an unknown program, because the build is not signed.
5. Start the game from larp-launcher.exe once and let the shaders finish.

EACH TEST
Close other games, browsers and overlays. Open vram-test\vram-test.cmd, type
the test name, and follow the text it shows.

  load     Start it BEFORE the game. Records the first 5 minutes.
  area     Heaviest area you know. Move around a few minutes, then press Q.
  reload   Load the same save 50 times. Stay 20 seconds in gameplay after
           each load, then press Q.
  frames   10 minutes on a route you can repeat.

Then type  use candidate  and repeat the same tests with the same save, route
and settings.

SEND BACK
The .zip files in vram-test\results. Each holds the memory log (one row a
second), the frame times, a summary, your settings, and your GPU, driver,
CPU, RAM and Windows build. Your Windows user name and PC name are removed.
Also say if anything looked wrong, with a screenshot or short clip.

WHEN YOU ARE DONE
Close the game and the launcher, open vram-test\vram-test.cmd and type:
restore

NEW EXPERIMENTAL SETTINGS IN THIS PACKAGE
LARP_VRAM_SLIM_MARGIN (off by default): lets the game use more of the video
memory budget. "use candidate" turns it on, "use baseline" keeps it off.
