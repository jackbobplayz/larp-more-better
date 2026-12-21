// Reads the state block the engine publishes on every present when
// LARP_QA_REMOTE is on (crates/larp-gpu/src/qa_remote.rs, version 1).
// Kept to C# 5, which is what Windows PowerShell 5.1 compiles.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.IO.MemoryMappedFiles;
using System.Runtime.InteropServices;
using System.Threading;

namespace LarpVramTest
{
    public struct Snap
    {
        public long PresentSeq, UnixMs;
        public uint Screen, Flags, OutW, OutH, RenderW, RenderH, Draws, Making, Upscaler, FgBackend, FgShown, IntervalUs;
        public float UsedMib, BudgetMib, SharedMib, RamMib, TexPoolMib, TexTakenMib;
    }

    public sealed class Result
    {
        public string EndReason = "";
        public long Frames, MissedFrames, VramRows;
    }

    public static class Recorder
    {
        public const uint Playing = 5, Loading = 3;
        const uint Focused = 1, F10Open = 16;
        const int Bytes = 0x130;

        [DllImport("winmm.dll")] static extern uint timeBeginPeriod(uint ms);
        [DllImport("winmm.dll")] static extern uint timeEndPeriod(uint ms);

        // A torn or not yet written block gives false.
        public static bool TryRead(MemoryMappedViewAccessor view, byte[] b, out Snap s)
        {
            s = new Snap();
            for (int attempt = 0; attempt < 32; attempt++)
            {
                long before = view.ReadInt64(0x10);
                if (before == 0 || (before & 1) != 0) { Thread.SpinWait(20); continue; }
                Thread.MemoryBarrier();
                view.ReadArray(0, b, 0, Bytes);
                Thread.MemoryBarrier();
                if (view.ReadInt64(0x10) != before) continue;
                if (b[0] != 'L' || b[1] != 'R' || b[2] != 'Q' || b[3] != 'A') return false;
                if (BitConverter.ToUInt32(b, 4) != 1 || BitConverter.ToUInt32(b, 8) != 4096) return false;
                s.PresentSeq = BitConverter.ToInt64(b, 0x30);
                s.UnixMs = BitConverter.ToInt64(b, 0x38);
                s.Screen = BitConverter.ToUInt32(b, 0x40);
                s.Flags = BitConverter.ToUInt32(b, 0x44);
                s.OutW = BitConverter.ToUInt32(b, 0x50);
                s.OutH = BitConverter.ToUInt32(b, 0x54);
                s.RenderW = BitConverter.ToUInt32(b, 0x58);
                s.RenderH = BitConverter.ToUInt32(b, 0x5C);
                s.Draws = BitConverter.ToUInt32(b, 0x80);
                s.Making = BitConverter.ToUInt32(b, 0x88);
                s.Upscaler = BitConverter.ToUInt32(b, 0x90);
                s.FgBackend = BitConverter.ToUInt32(b, 0x98);
                s.FgShown = BitConverter.ToUInt32(b, 0xA0);
                s.IntervalUs = BitConverter.ToUInt32(b, 0xA8);
                s.UsedMib = BitConverter.ToSingle(b, 0xB0);
                s.BudgetMib = BitConverter.ToSingle(b, 0xB4);
                s.SharedMib = BitConverter.ToSingle(b, 0xB8);
                s.RamMib = BitConverter.ToSingle(b, 0xBC);
                s.TexPoolMib = BitConverter.ToSingle(b, 0xC0);
                s.TexTakenMib = BitConverter.ToSingle(b, 0xC4);
                return true;
            }
            return false;
        }

        static string F(float v) { return v.ToString("0.0", CultureInfo.InvariantCulture); }

        // seconds: length of the recording, or 0 until the game or the user ends it.
        // fromGameplay: the clock and both files start at the first gameplay frame.
        public static Result Record(string map, int pid, string dir, int seconds, bool fromGameplay, bool interactive)
        {
            var result = new Result();
            var buffer = new byte[Bytes];
            Process game = Process.GetProcessById(pid);
            MemoryMappedFile file = null;
            timeBeginPeriod(1);
            try
            {
                Stopwatch wait = Stopwatch.StartNew();
                while (file == null)
                {
                    try { file = MemoryMappedFile.OpenExisting(map, MemoryMappedFileRights.Read); }
                    catch (FileNotFoundException)
                    {
                        if (game.HasExited) { result.EndReason = "game closed before recording started"; return result; }
                        if (wait.Elapsed.TotalSeconds > 1800) { result.EndReason = "recording is not enabled in this game"; return result; }
                        Thread.Sleep(100);
                    }
                }
                using (file)
                using (var view = file.CreateViewAccessor(0, 4096, MemoryMappedFileAccess.Read))
                using (var frames = new StreamWriter(Path.Combine(dir, "frames.csv")))
                using (var vram = new StreamWriter(Path.Combine(dir, "vram_1s.csv")))
                {
                    frames.WriteLine("present_seq,unix_ms,interval_us,screen,focused,f10_open,draws,pipelines_making,fg_shown");
                    vram.WriteLine("seconds,unix_ms,screen,used_mib,budget_mib,shared_mib,ram_mib,texture_pool_mib,texture_taken_mib,out_w,out_h,render_w,render_h,upscaler,fg_backend");
                    Stopwatch clock = null;
                    long last = 0, nextRow = 0, nextExitCheck = 0;
                    Stopwatch total = Stopwatch.StartNew();
                    while (true)
                    {
                        if (total.ElapsedMilliseconds >= nextExitCheck)
                        {
                            nextExitCheck = total.ElapsedMilliseconds + 250;
                            if (game.HasExited) { result.EndReason = "game closed"; break; }
                            if (interactive && Console.KeyAvailable && Console.ReadKey(true).Key == ConsoleKey.Q)
                            { result.EndReason = "stopped by user"; break; }
                        }
                        Snap s;
                        if (!TryRead(view, buffer, out s)) { Thread.Sleep(1); continue; }
                        if (clock == null)
                        {
                            if (fromGameplay && s.Screen != Playing) { Thread.Sleep(5); continue; }
                            clock = Stopwatch.StartNew();
                            last = s.PresentSeq;
                            Console.WriteLine("Recording.");
                        }
                        if (s.PresentSeq != last)
                        {
                            if (s.PresentSeq > last + 1) result.MissedFrames += s.PresentSeq - last - 1;
                            last = s.PresentSeq;
                            result.Frames++;
                            frames.WriteLine(string.Join(",", new string[] {
                                s.PresentSeq.ToString(), s.UnixMs.ToString(), s.IntervalUs.ToString(), s.Screen.ToString(),
                                (s.Flags & Focused) != 0 ? "1" : "0", (s.Flags & F10Open) != 0 ? "1" : "0",
                                s.Draws.ToString(), s.Making.ToString(), s.FgShown.ToString() }));
                        }
                        long ms = clock.ElapsedMilliseconds;
                        if (ms >= nextRow)
                        {
                            nextRow = (ms / 1000 + 1) * 1000;
                            result.VramRows++;
                            vram.WriteLine(string.Join(",", new string[] {
                                (ms / 1000).ToString(), s.UnixMs.ToString(), s.Screen.ToString(),
                                F(s.UsedMib), F(s.BudgetMib), F(s.SharedMib), F(s.RamMib), F(s.TexPoolMib), F(s.TexTakenMib),
                                s.OutW.ToString(), s.OutH.ToString(), s.RenderW.ToString(), s.RenderH.ToString(),
                                s.Upscaler.ToString(), s.FgBackend.ToString() }));
                            vram.Flush();
                        }
                        if (seconds > 0 && ms >= seconds * 1000L) { result.EndReason = "time reached"; break; }
                        Thread.Sleep(1);
                    }
                }
                return result;
            }
            finally { timeEndPeriod(1); }
        }
    }
}
