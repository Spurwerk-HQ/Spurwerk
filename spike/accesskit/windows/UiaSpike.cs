// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

using System;
using System.IO;
using System.Text;
using System.Windows.Automation;

/// <summary>Reads what the spike window exposes through UI Automation: the tree and its events.</summary>
public static class UiaSpike
{
    /// <summary>Finds the top-level window with this title, waiting up to ten seconds.</summary>
    public static AutomationElement FindWindow(string title)
    {
        var condition = new PropertyCondition(AutomationElement.NameProperty, title);
        for (int i = 0; i < 50; i++)
        {
            var window = AutomationElement.RootElement.FindFirst(TreeScope.Children, condition);
            if (window != null) return window;
            System.Threading.Tasks.Task.Delay(200).Wait();
        }
        return null;
    }

    /// <summary>The raw-view tree below the window, one element per line.</summary>
    public static string Dump(AutomationElement window)
    {
        var sb = new StringBuilder();
        Walk(TreeWalker.RawViewWalker, window, 0, sb);
        return sb.ToString();
    }

    static void Walk(TreeWalker walker, AutomationElement element, int depth, StringBuilder sb)
    {
        if (depth > 40) return;
        sb.Append(' ', depth * 2).AppendLine(Describe(element));
        var child = walker.GetFirstChild(element);
        while (child != null)
        {
            Walk(walker, child, depth + 1, sb);
            child = walker.GetNextSibling(child);
        }
    }

    /// <summary>Control type, name and the states a screen reader reads from one element.</summary>
    public static string Describe(AutomationElement e)
    {
        var sb = new StringBuilder();
        // Each part is read on its own, so that one property the client cannot convert names itself.
        void Add(string what, Func<string> read)
        {
            try { sb.Append(read()); }
            catch (Exception ex) { sb.Append(" !").Append(what).Append(':').Append(ex.GetType().Name); }
        }
        string Prop(AutomationProperty property)
        {
            var v = e.GetCurrentPropertyValue(property, true);
            return v == null || v == AutomationElement.NotSupported ? null : v.ToString();
        }
        string Pattern<T>(AutomationPattern pattern, Func<T, string> read) where T : BasePattern
        {
            return e.TryGetCurrentPattern(pattern, out object p) ? read((T)p) : "";
        }
        Add("type", () => e.GetCurrentPropertyValue(AutomationElement.ControlTypeProperty, true) is ControlType t
            ? t.ProgrammaticName.Replace("ControlType.", "") : "?");
        Add("name", () => " \"" + Prop(AutomationElement.NameProperty) + "\"");
        Add("lct", () => Prop(AutomationElement.LocalizedControlTypeProperty) is string s && s.Length > 0 ? " lct=" + s : "");
        Add("focusable", () => Prop(AutomationElement.IsKeyboardFocusableProperty) == "True" ? " focusable" : "");
        Add("focused", () => Prop(AutomationElement.HasKeyboardFocusProperty) == "True" ? " FOCUSED" : "");
        Add("enabled", () => Prop(AutomationElement.IsEnabledProperty) == "False" ? " disabled" : "");
        Add("offscreen", () => Prop(AutomationElement.IsOffscreenProperty) == "True" ? " offscreen" : "");
        Add("help", () => Prop(AutomationElement.HelpTextProperty) is string s && s.Length > 0 ? " help=\"" + s + "\"" : "");
        Add("labelledby", () => e.GetCurrentPropertyValue(AutomationElement.LabeledByProperty, true) is AutomationElement l
            ? " labelledby=\"" + l.Current.Name + "\"" : "");
        Add("selected", () => Pattern<SelectionItemPattern>(SelectionItemPattern.Pattern, p => p.Current.IsSelected ? " selected" : " unselected"));
        Add("toggle", () => Pattern<TogglePattern>(TogglePattern.Pattern, p => " toggle=" + p.Current.ToggleState));
        Add("value", () => Pattern<ValuePattern>(ValuePattern.Pattern, p => " value=\"" + p.Current.Value + "\""));
        Add("range", () => Pattern<RangeValuePattern>(RangeValuePattern.Pattern,
            p => " range=" + p.Current.Value + " [" + p.Current.Minimum + ".." + p.Current.Maximum + "]"));
        Add("expand", () => Pattern<ExpandCollapsePattern>(ExpandCollapsePattern.Pattern, p => " expand=" + p.Current.ExpandCollapseState));
        Add("invoke", () => Pattern<InvokePattern>(InvokePattern.Pattern, _ => " invoke"));
        Add("selection", () => Pattern<SelectionPattern>(SelectionPattern.Pattern, _ => " selection-container"));
        Add("text", () => Pattern<TextPattern>(TextPattern.Pattern, _ => " text"));
        Add("grid", () => Pattern<GridPattern>(GridPattern.Pattern, p => " grid=" + p.Current.RowCount + "x" + p.Current.ColumnCount));
        Add("table", () => Pattern<TablePattern>(TablePattern.Pattern, _ => " table"));
        Add("scroll", () => Pattern<ScrollPattern>(ScrollPattern.Pattern, _ => " scroll"));
        Add("window", () => Pattern<WindowPattern>(WindowPattern.Pattern, p => p.Current.IsModal ? " modal" : " window"));
        return sb.ToString();
    }

    /// <summary>
    /// Logs focus and live-region events of the window for <paramref name="seconds"/> and writes a
    /// tree dump at each time in <paramref name="dumpAt"/> (seconds after the start).
    /// </summary>
    public static string Watch(string title, int seconds, string eventsPath, double[] dumpAt, string dumpPrefix)
    {
        var window = FindWindow(title);
        if (window == null) return "window not found";
        int pid = window.Current.ProcessId;
        var start = DateTime.Now;
        using var writer = TextWriter.Synchronized(new StreamWriter(eventsPath) { AutoFlush = true });
        void Log(string s)
        {
            writer.WriteLine($"{(DateTime.Now - start).TotalSeconds,9:F3}s  {s}");
        }
        Automation.AddAutomationFocusChangedEventHandler((s, _) =>
        {
            if (s is AutomationElement el && el.Current.ProcessId == pid) Log("focus: " + Describe(el));
        });
        Automation.AddAutomationEventHandler(AutomationElementIdentifiers.LiveRegionChangedEvent, window, TreeScope.Subtree,
            (s, _) => { if (s is AutomationElement el) Log("live region changed: " + Describe(el)); });
        Automation.AddAutomationEventHandler(AutomationElementIdentifiers.NotificationEvent, window, TreeScope.Subtree,
            (s, _) => { if (s is AutomationElement el) Log("notification: " + Describe(el)); });
        Log("watching " + Describe(window));
        int n = 0;
        foreach (var at in dumpAt)
        {
            var wait = start.AddSeconds(at) - DateTime.Now;
            if (wait > TimeSpan.Zero) System.Threading.Tasks.Task.Delay(wait).Wait();
            n++;
            File.WriteAllText($"{dumpPrefix}-tree-{n}.txt", Dump(window));
            Log($"tree dump {n} written");
        }
        var rest = start.AddSeconds(seconds) - DateTime.Now;
        if (rest > TimeSpan.Zero) System.Threading.Tasks.Task.Delay(rest).Wait();
        Automation.RemoveAllEventHandlers();
        return "done";
    }
}
