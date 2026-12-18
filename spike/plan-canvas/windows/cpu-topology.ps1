# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

<#
.SYNOPSIS
Lists the physical cores and the L3 caches of processor group 0 with their logical-processor masks.

.DESCRIPTION
Reads GetLogicalProcessorInformationEx and prints one line per core (its SMT threads) and one line
per L3 cache (its size and the logical processors that share it). The reference profile takes the
four cores of the cache without 3D V-Cache from this output.
#>

Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;

public static class CpuTopology {
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool GetLogicalProcessorInformationEx(int relationship, IntPtr buffer, ref uint length);

    const int RelationProcessorCore = 0;
    const int RelationCache = 2;

    public static List<string> Read() {
        var lines = new List<string>();
        foreach (var relation in new[] { RelationProcessorCore, RelationCache }) {
            uint length = 0;
            GetLogicalProcessorInformationEx(relation, IntPtr.Zero, ref length);
            IntPtr buffer = Marshal.AllocHGlobal((int)length);
            try {
                if (!GetLogicalProcessorInformationEx(relation, buffer, ref length)) {
                    throw new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error());
                }
                int offset = 0;
                int core = 0;
                while (offset < length) {
                    IntPtr entry = IntPtr.Add(buffer, offset);
                    int kind = Marshal.ReadInt32(entry, 0);
                    int size = Marshal.ReadInt32(entry, 4);
                    if (kind == RelationProcessorCore) {
                        byte flags = Marshal.ReadByte(entry, 8);
                        byte efficiency = Marshal.ReadByte(entry, 9);
                        ulong mask = (ulong)Marshal.ReadInt64(entry, 8 + 2 + 20 + 2);
                        ushort group = (ushort)Marshal.ReadInt16(entry, 8 + 2 + 20 + 2 + 8);
                        lines.Add(String.Format("core {0,2}: group {1} mask 0x{2:X8} smt {3} efficiency {4}",
                            core++, group, mask, flags, efficiency));
                    } else if (kind == RelationCache) {
                        byte level = Marshal.ReadByte(entry, 8);
                        int cacheSize = Marshal.ReadInt32(entry, 8 + 4);
                        int type = Marshal.ReadInt32(entry, 8 + 8);
                        ulong mask = (ulong)Marshal.ReadInt64(entry, 8 + 12 + 18 + 2);
                        ushort group = (ushort)Marshal.ReadInt16(entry, 8 + 12 + 18 + 2 + 8);
                        if (level == 3) {
                            lines.Add(String.Format("L3: {0} MiB, type {1}, group {2} mask 0x{3:X8}",
                                cacheSize / (1024 * 1024), type, group, mask));
                        }
                    }
                    offset += size;
                }
            } finally {
                Marshal.FreeHGlobal(buffer);
            }
        }
        return lines;
    }
}
'@

[CpuTopology]::Read()
